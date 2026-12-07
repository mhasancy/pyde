#!/usr/bin/env python3
"""PyDE's Python agent.

This is the only piece of the program that is not Rust. It runs the learner's
script, collects *facts* about a crash, and drives the step debugger. It never
writes learner-facing wording: that belongs to the Rust side (see
``pyde-core::explain``).

Modes
-----
``pyde_agent.py --report R [--globals G] [--trace T] [--debug nice|fast]
                [--display-name N] [--repl] -- SCRIPT [ARGS...]``
    Run the learner's script. On a crash write a JSON report to ``R``. With
    ``--globals`` also write the final top-level names to ``G``. With ``--trace``
    record the values each executed line leaves behind into ``T``.

``pyde_agent.py --wait``
    A pre-started agent. It reads one JSON line ``{"cwd": ..., "argv": [...]}``
    from stdin, changes into ``cwd`` and then behaves like the normal mode with
    that argv. This removes Python's start-up cost from the first Run.

``pyde_agent.py --serve``
    A long-lived helper. It answers JSON requests on stdin, one per line, and
    writes one JSON answer per line to stdout. Used for module member lists and
    builtin signatures.

``pyde_agent.py --debug nice|fast --breakpoints 3,7 ...``
    Continue runs on to the next of these lines instead of to the end.

``pyde_agent.py --debug-port PORT ...``
    Connect to ``127.0.0.1:PORT`` for the debugger channel. The desktop owns the
    listening socket, so the agent never prints anything to stdout that would
    have to be filtered out of the learner's own output.

``pyde_agent.py --repl --notify-port PORT ...``
    After the program ends, write the reports, send one JSON line
    ``{"code": N}`` to ``127.0.0.1:PORT`` and keep going as a ``>>>`` shell on
    the program's own names, as Thonny does. The line tells the desktop that
    the program is done while the process lives on.
"""

from __future__ import annotations

import argparse
import ast
import bdb
import collections
import difflib
import errno
import io
import itertools
import json
import keyword
import linecache
import os
import socket
import sys
import threading
import tokenize
import traceback
import types

REPORT_VERSION = 1

MAX_REPR = 120
MAX_VALUES = 12
MAX_LOCALS = 30
MAX_FRAMES = 30
MAX_KEYS = 10
MAX_STEPS = 12
MAX_STEP_TEXT = 200
TRACE_LINES = 500
DEBUG_TIMEOUT = 30

RUNNER_FILE = os.path.normcase(os.path.abspath(__file__))

# The exact `type.__name__` descriptor, so a learner-defined `__name__`
# property can never be triggered while we look at a type.
_type_name = type.__dict__["__name__"]

# Types we never look inside: modules, functions, methods and classes.
_SKIP_TYPES = (
    types.ModuleType,
    types.FunctionType,
    types.BuiltinFunctionType,
    types.MethodType,
    type,
)

_SCALARS = (type(None), bool, int, float, complex, str, bytes)

_SAFE_DIR_LIMIT = 120


# --------------------------------------------------------------------------- #
# Small helpers
# --------------------------------------------------------------------------- #


def type_name(kind) -> str:
    """The real name of a type, without calling anything the learner wrote."""
    return _type_name.__get__(kind)


def safe_str(value) -> str:
    try:
        return str(value)
    except Exception:
        return "<%s>" % type_name(type(value))


def safe_repr(value, depth: int = 3) -> str:
    """Preview only exact builtins.

    A learner's own ``__repr__``, ``__str__``, ``__len__``, ``__iter__`` or
    ``__getitem__`` must never run while we collect facts about their program.
    So a subclass of ``str`` or ``list`` is shown as an opaque placeholder.
    """
    kind = type(value)
    if value is None or any(kind is scalar for scalar in (bool, float, complex)):
        text = repr(value)
    elif kind is int:
        text = repr(value) if value.bit_length() <= MAX_REPR * 3 else "<large int>"
    elif kind is str or kind is bytes:
        text = repr(value[:80]) + ("..." if len(value) > 80 else "")
    elif kind is range:
        text = "range(" + ", ".join(safe_repr(n) for n in (value.start, value.stop, value.step)) + ")"
    elif any(kind is builtin for builtin in (list, tuple, dict, set, frozenset)):
        if depth == 0:
            return "..."
        if kind is dict:
            parts = [
                safe_repr(k, depth - 1) + ": " + safe_repr(v, depth - 1)
                for k, v in itertools.islice(value.items(), MAX_KEYS)
            ]
        else:
            parts = [safe_repr(v, depth - 1) for v in itertools.islice(value, MAX_KEYS)]
        if len(value) > MAX_KEYS:
            parts.append("...")
        content = ", ".join(parts)
        if kind is list:
            text = "[" + content + "]"
        elif kind is tuple:
            text = "(" + content + ("," if len(content) == 1 else "") + ")"
        elif kind is frozenset:
            text = "frozenset({" + content + "})" if content else "frozenset()"
        else:
            text = "{" + content + "}" if content else "set()"
    else:
        text = "<%s object>" % type_name(kind)[:80]
    return text if len(text) <= MAX_REPR else text[: MAX_REPR - 3] + "..."


def describe(name: str, value) -> dict:
    kind = type(value)
    item = {"name": name, "type": type_name(kind), "repr": safe_repr(value)}
    if any(kind is builtin for builtin in (str, bytes, list, tuple, dict, set, frozenset, range)):
        try:
            item["length"] = len(value)
        except OverflowError:
            pass
    if kind is dict:
        item["keys"] = [safe_repr(key) for key in itertools.islice(value, MAX_KEYS)]
    return item


def snapshot(namespace, is_module: bool) -> list[dict]:
    """The visible names of a namespace, bounded in both directions."""
    items: list[dict] = []
    # A generated namespace can hold millions of hidden names, so even the scan
    # has to be bounded.
    for name, value in itertools.islice(namespace.items(), MAX_LOCALS * 4):
        if type(name) is not str or name.startswith("__") or (is_module and name.startswith("_")):
            continue
        if issubclass(type(value), _SKIP_TYPES):
            continue
        items.append(describe(name, value))
        if len(items) >= MAX_LOCALS:
            break
    return items


def _names_in(source_line: str) -> list[str]:
    names: dict[str, None] = {}
    try:
        for token in tokenize.generate_tokens(io.StringIO(source_line).readline):
            if token.type == tokenize.NAME and not keyword.iskeyword(token.string):
                names[token.string] = None
    except (tokenize.TokenError, SyntaxError, IndentationError):
        pass
    return list(names)


def line_values(frame, source_line: str) -> list[dict]:
    """The names used on one line, with their current values."""
    values: list[dict] = []
    for name in _names_in(source_line):
        if name in frame.f_locals:
            value = frame.f_locals[name]
        elif name in frame.f_globals:
            value = frame.f_globals[name]
        else:
            continue
        if issubclass(type(value), _SKIP_TYPES):
            continue
        values.append(describe(name, value))
        if len(values) >= MAX_VALUES:
            break
    return values


def _safe_dir(obj) -> list[str]:
    """The attribute names of an object, without calling ``dir()``.

    ``dir()`` can run a learner's ``__dir__`` method, so the class dictionaries
    are read directly instead.
    """
    names: list[str] = []
    kind = type(obj)
    is_class = issubclass(kind, type)
    bases = obj if is_class else kind
    namespaces = [
        type.__dict__["__dict__"].__get__(base)
        for base in itertools.islice(type.__dict__["__mro__"].__get__(bases), MAX_LOCALS)
    ]
    if not is_class:
        for namespace in namespaces:
            descriptor = namespace.get("__dict__")
            if type(descriptor) is not types.GetSetDescriptorType:
                continue
            try:
                attributes = descriptor.__get__(obj, kind)
            except (AttributeError, TypeError):
                continue
            if type(attributes) is dict:
                namespaces.insert(0, attributes)
            break
    for namespace in namespaces:
        for name in itertools.islice(namespace, _SAFE_DIR_LIMIT - len(names)):
            if type(name) is str:
                names.append(name)
    return names


def suggest(name: str, candidates) -> str | None:
    """The closest known name, or ``None``.

    A case-insensitive exact match wins over a fuzzy one, so ``true`` suggests
    the builtin ``True`` rather than something that merely looks similar.
    """
    pool = [c for c in candidates if isinstance(c, str) and c != name and not c.startswith("__")]
    lowered = {c.lower(): c for c in pool}
    if name.lower() in lowered:
        return lowered[name.lower()]
    matches = difflib.get_close_matches(name, pool, n=1, cutoff=0.75)
    return matches[0] if matches else None


def _quoted_name(message: str):
    start = message.find("'")
    end = message.find("'", start + 1)
    return message[start + 1 : end] if 0 <= start < end else None


def _module_details(name, path) -> dict:
    """Detect a learner file that hides a standard-library module."""
    if type(name) is not str or type(path) is not str or not name or not path:
        return {}
    root = name.split(".")[0]
    script_dir = os.path.normcase(os.path.abspath(sys.path[0] or "."))
    module_dir = os.path.normcase(os.path.dirname(os.path.abspath(path)))
    stdlib = getattr(sys, "stdlib_module_names", ())
    if module_dir == script_dir and root in stdlib:
        return {"shadowedModule": root, "shadowPath": path}
    return {}


# --------------------------------------------------------------------------- #
# The error report
# --------------------------------------------------------------------------- #


def base_report(kind: str, exc: BaseException, display: str) -> dict:
    return {
        "version": REPORT_VERSION,
        "kind": kind,
        "type": type(exc).__name__,
        "message": safe_str(exc),
        "file": display,
        "line": None,
        "column": None,
        "endLine": None,
        "endColumn": None,
        "sourceLine": None,
        "frames": [],
        "values": [],
        "locals": [],
        "details": {},
        "python": "%d.%d.%d" % sys.version_info[:3],
    }


def _column(zero_based):
    return None if zero_based is None else zero_based + 1


def syntax_report(exc: SyntaxError, display: str, frames: list[dict]) -> dict:
    report = base_report("syntax", exc, display)
    lineno = exc.lineno
    report.update(
        {
            "message": exc.msg or safe_str(exc),
            "file": exc.filename or display,
            "line": lineno,
            "column": exc.offset,
            "endLine": getattr(exc, "end_lineno", None),
            "endColumn": getattr(exc, "end_offset", None),
            "sourceLine": (exc.text or "").rstrip("\r\n") or None,
            "frames": frames,
        }
    )
    if lineno and lineno > 1 and exc.filename:
        previous = linecache.getline(exc.filename, lineno - 1).rstrip("\r\n")
        report["details"]["previousLine"] = previous or None
    return report


def exception_details(exc: BaseException, frame, frames: list[dict]) -> dict:
    details: dict = {}
    if isinstance(exc, NameError):
        name = getattr(exc, "name", None) or _quoted_name(safe_str(exc))
        details["name"] = name
        if name and frame is not None:
            candidates = set(frame.f_locals) | set(frame.f_globals) | set(dir(__builtins__))
            details["suggestion"] = suggest(name, candidates)
    elif isinstance(exc, AttributeError):
        name = getattr(exc, "name", None)
        details["name"] = name
        if name is not None and hasattr(exc, "obj"):
            obj = exc.obj
            details["objectType"] = type_name(type(obj))
            details["suggestion"] = suggest(name, [n for n in _safe_dir(obj) if not n.startswith("_")])
            if type(obj) is types.ModuleType:
                namespace = vars(obj)
                details.update(_module_details(namespace.get("__name__"), namespace.get("__file__")))
    elif isinstance(exc, ImportError):
        details["name"] = exc.name
        details.update(_module_details(exc.name, exc.path))
    elif isinstance(exc, KeyError):
        details["key"] = safe_repr(exc.args[0]) if exc.args else None
    elif isinstance(exc, OSError) and exc.filename is not None:
        details["filename"] = str(exc.filename)
        details["cwd"] = os.getcwd()
        if isinstance(exc, FileNotFoundError) and not os.path.isabs(str(exc.filename)):
            try:
                details["suggestion"] = suggest(os.path.basename(str(exc.filename)), os.listdir("."))
            except OSError:
                pass
    elif isinstance(exc, RecursionError):
        counts = collections.Counter(f["function"] for f in frames if f["isUser"])
        if counts:
            details["function"] = counts.most_common(1)[0][0]
    return details


def runtime_report(exc: BaseException, tb, display: str) -> dict:
    pairs = list(traceback.walk_tb(tb))[-MAX_FRAMES:]
    summaries = traceback.extract_tb(tb)[-MAX_FRAMES:]
    frames = []
    user_index = None
    for index, ((frame, lineno), summary) in enumerate(zip(pairs, summaries)):
        filename = frame.f_code.co_filename
        is_user = filename == display
        if is_user:
            user_index = index
        frames.append(
            {
                "file": filename,
                "line": lineno,
                "function": frame.f_code.co_name,
                "code": (summary.line or "").strip() or None,
                "isUser": is_user,
            }
        )

    if isinstance(exc, SyntaxError):
        # A broken module the learner imported.
        return syntax_report(exc, display, frames)

    report = base_report("runtime", exc, display)
    report["frames"] = frames
    user_frame = None
    if user_index is not None:
        user_frame = pairs[user_index][0]
        summary = summaries[user_index]
        report["line"] = pairs[user_index][1]
        report["sourceLine"] = frames[user_index]["code"]
        report["column"] = _column(getattr(summary, "colno", None))
        report["endLine"] = getattr(summary, "end_lineno", None)
        report["endColumn"] = _column(getattr(summary, "end_colno", None))
        report["values"] = line_values(user_frame, report["sourceLine"] or "")
        report["locals"] = snapshot(
            user_frame.f_locals, is_module=user_frame.f_code.co_name == "<module>"
        )
    report["details"] = exception_details(exc, user_frame, frames)
    return report


def write_report(path: str, build) -> None:
    """Write the report atomically. A broken report must never hide the error."""
    try:
        report = build()
    except Exception as exc:  # noqa: BLE001 - the real error matters more
        report = base_report("internal", exc, "")
        report["type"] = "ReportError"
        report["message"] = repr(exc)
    tmp = "%s.tmp" % path
    try:
        with open(tmp, "w", encoding="utf-8") as handle:
            json.dump(report, handle, ensure_ascii=False)
        os.replace(tmp, path)
    except OSError:
        pass


def strip_runner_frames(tb):
    """Drop our own frames from a traceback."""
    keep = []
    while tb is not None:
        if os.path.normcase(tb.tb_frame.f_code.co_filename) == RUNNER_FILE:
            tb = tb.tb_next
            continue
        keep.append(tb)
        tb = tb.tb_next
    return keep[0] if keep else None


def watch_threads(report_path: str, display: str) -> None:
    """Report a crash in a background thread too.

    Python's default hook only prints it; the program keeps running, so the
    learner would never learn what went wrong.
    """

    def hook(args) -> None:
        if args.exc_type is SystemExit or args.exc_value is None:
            return  # sys.exit() in a thread just ends that thread
        tb = strip_runner_frames(args.exc_traceback)
        name = args.thread.name if args.thread is not None else None
        sys.stderr.write("Exception in thread %s:\n" % (name or "?"))
        traceback.print_exception(args.exc_type, args.exc_value, tb)
        if os.path.exists(report_path):
            return  # the first crash is the one to explain

        def build() -> dict:
            report = runtime_report(args.exc_value, tb, display)
            report["details"]["thread"] = name
            return report

        write_report(report_path, build)

    threading.excepthook = hook


# --------------------------------------------------------------------------- #
# The debugger
# --------------------------------------------------------------------------- #


class DebugChannel:
    """Newline-delimited JSON between the agent and the desktop.

    The desktop owns the listening socket, so the agent connects to it. The
    learner's own stdin and stdout stay free for their program.
    """

    def __init__(self, port: int):
        self.conn = socket.create_connection(("127.0.0.1", port), timeout=DEBUG_TIMEOUT)
        self.conn.settimeout(None)
        self.reader = self.conn.makefile("r", encoding="utf-8", newline="\n")

    def send(self, payload: dict) -> bool:
        """False means the desktop is gone; the caller then stops pausing."""
        try:
            self.conn.sendall((json.dumps(payload, ensure_ascii=False) + "\n").encode("utf-8"))
            return True
        except OSError:
            return False

    def recv(self) -> dict | None:
        try:
            line = self.reader.readline()
        except OSError:
            return None
        if not line:
            return None
        try:
            message = json.loads(line)
        except ValueError:
            return None
        return message if isinstance(message, dict) else None

    def close(self) -> None:
        try:
            self.conn.close()
        except OSError:
            pass


def is_internal(filename: str) -> bool:
    """True for our own frames and for ``bdb``'s."""
    if os.path.normcase(filename) == RUNNER_FILE:
        return True
    base = os.path.basename(filename)
    return base in ("bdb.py", "pdb.py")


class PauseReport:
    """What one debugger stop tells the desktop, shared by both debuggers."""

    channel: DebugChannel
    display: str
    nice: bool

    def send_pause(self, frame) -> bool:
        source = linecache.getline(self.display, frame.f_lineno)
        payload = {
            "kind": "paused",
            "line": frame.f_lineno,
            "frames": self.frame_stack(frame),
            "locals": snapshot(
                frame.f_locals, is_module=frame.f_code.co_name == "<module>"
            ),
            "values": line_values(frame, source) if self.nice else [],
            "steps": expression_steps(frame, source) if self.nice else [],
        }
        return self.channel.send(payload)

    def frame_stack(self, frame) -> list[dict]:
        frames: list[dict] = []
        while frame is not None and len(frames) < MAX_FRAMES:
            filename = frame.f_code.co_filename
            if is_internal(filename):
                break  # that is the debugger or us; everything above is ours too
            frames.append(
                {
                    "file": filename,
                    "line": frame.f_lineno,
                    "function": frame.f_code.co_name,
                    "code": linecache.getline(filename, frame.f_lineno).strip() or None,
                    "isUser": filename == self.display,
                }
            )
            frame = frame.f_back
        return frames


class MonitorDebugger(PauseReport):
    """Python 3.12+ stepping with ``sys.monitoring``.

    Only LINE events are used. They are switched off for every code object
    outside the learner's file, and entirely while the program runs freely, so
    Continue runs at full speed.
    """

    def __init__(self, channel: DebugChannel, display: str, mode: str, breaks=()):
        self.channel = channel
        self.display = display
        self.nice = mode == "nice"
        self.break_lines = frozenset(breaks)
        self.mon = sys.monitoring  # type: ignore[attr-defined]
        self.tool = self.mon.DEBUGGER_ID
        self.action = "into"  # stop on the very first line
        self.depth = 0
        self.target = 0

    def exec_module(self, code, module_globals) -> None:
        mon = self.mon
        mon.use_tool_id(self.tool, "pyde")
        mon.register_callback(self.tool, mon.events.LINE, self.on_line)
        mon.set_events(self.tool, mon.events.LINE)
        try:
            exec(code, module_globals)
        finally:
            mon.set_events(self.tool, 0)
            mon.register_callback(self.tool, mon.events.LINE, None)
            mon.free_tool_id(self.tool)

    def on_line(self, code, line):
        if code.co_filename != self.display:
            return self.mon.DISABLE  # library or import: never look at this again
        at_break = line in self.break_lines
        if (
            not self.nice
            and code.co_name != "<module>"
            and not at_break
            and not (self.action == "run_to" and line == self.target)
        ):
            return None  # faster mode steps whole functions
        try:
            frame = sys._getframe(1)
            depth = _depth(frame)
            action = self.action
            stop = (
                at_break
                or action == "into"
                or (action == "over" and depth <= self.depth)
                or (action == "out" and depth < self.depth)
                or (action == "run_to" and line == self.target)
            )
            if stop:
                if self.send_pause(frame):
                    self.wait(depth)
                else:
                    self.run_free()
        except Exception:  # noqa: BLE001 - a debugger bug must not break the program
            self.run_free()
        return None

    def wait(self, depth: int) -> None:
        command = self.channel.recv()
        action = str(command.get("action", "")) if command else ""
        self.depth = depth
        if action in ("over", "out", "into"):
            self.action = action
        elif action == "run_to" and command and int(command.get("line") or 0) > 0:
            self.action, self.target = "run_to", int(command["line"])
        elif command is not None and self.break_lines:
            # Continue runs on to the next breakpoint, so lines stay watched.
            self.action = "resume"
        else:  # resume, desktop gone, anything unknown
            self.run_free()

    def run_free(self) -> None:
        self.action = "resume"
        self.mon.set_events(self.tool, 0)


def _depth(frame) -> int:
    depth = 0
    while frame is not None:
        depth += 1
        frame = frame.f_back
    return depth


class Debugger(PauseReport, bdb.Bdb):
    """Steps a learner program with ``bdb`` (Python 3.10 and 3.11)."""

    def __init__(self, channel: DebugChannel, display: str, mode: str, breaks=()):
        bdb.Bdb.__init__(self)
        self.channel = channel
        self.display = display
        self.nice = mode == "nice"
        self.break_lines = frozenset(breaks)
        self.run_to: int | None = None

    def canonic(self, filename):
        # bdb makes names absolute, which would turn the display name of
        # unsaved code ("untitled.py") into a path that exists nowhere.
        return filename if filename == self.display else super().canonic(filename)

    def do_clear(self, arg):
        # CPython's bdb raises NotImplementedError here, and it calls this when a
        # temporary breakpoint fires.
        self.clear_bpbynumber(arg)

    def user_line(self, frame):
        if frame.f_code.co_filename != self.display:
            return  # inside an import or a library: keep tracing, do not stop
        target = self.run_to is not None and frame.f_lineno == self.run_to
        at_break = frame.f_lineno in self.break_lines
        if not self.nice and frame.f_code.co_name != "<module>" and not (target or at_break):
            return  # faster mode steps whole functions
        self.run_to = None
        if self.send_pause(frame):
            self.wait(frame)

    def wait(self, frame) -> bool:
        command = self.channel.recv()
        if command is None:
            # The desktop is gone. Let the program finish on its own.
            self.set_continue()
            return True
        action = str(command.get("action", ""))
        if action == "over":
            self.set_next(frame)
        elif action == "out":
            self.set_return(frame)
        elif action == "into":
            self.set_step()
        elif action == "run_to":
            line = int(command.get("line") or 0)
            if line > 0 and self.set_break(self.display, line, temporary=True) is None:
                self.run_to = line
            self.set_continue()
        else:  # resume, stop, anything unknown: run to the end
            self.set_continue()
        return True

    def user_return(self, frame, return_value):
        pass

    def user_exception(self, frame, exception_info):
        pass

    def exec_module(self, code, module_globals) -> None:
        for line in self.break_lines:
            self.set_break(self.display, line)
        self.run(code, module_globals)


def attach_debugger(port: int, display: str, mode: str, breaks=()):
    """Open the control channel and wrap it in a debugger."""
    try:
        channel = DebugChannel(port)
    except (OSError, socket.timeout):
        return None
    if hasattr(sys, "monitoring") and not os.environ.get("PYDE_BDB"):
        return MonitorDebugger(channel, display, mode, breaks)
    return Debugger(channel, display, mode, breaks)


def parse_lines(text: str | None) -> list[int]:
    """``"3,7"`` as ``[3, 7]``; anything that is not a line number is left out."""
    lines = []
    for part in (text or "").split(","):
        part = part.strip()
        if part.isdigit() and int(part) > 0:
            lines.append(int(part))
    return lines


# --------------------------------------------------------------------------- #
# Thonny-style expression steps
# --------------------------------------------------------------------------- #

_STEP_NODES = (
    ast.Name,
    ast.Subscript,
    ast.Slice,
    ast.BinOp,
    ast.UnaryOp,
    ast.BoolOp,
    ast.Compare,
    ast.List,
    ast.Tuple,
    ast.Set,
    ast.Dict,
    ast.Constant,
)


def expression_steps(frame, source_line: str) -> list[str]:
    """How the current line's expressions boil down to values.

    Only literal values and exact built-in scalar names are evaluated, so a
    property or an overloaded operator cannot change the learner's state.
    """
    try:
        tree = ast.parse(source_line.strip())
    except (SyntaxError, ValueError):
        return []  # e.g. the first line of a multi-line statement
    scope = dict(frame.f_globals)
    scope.update(frame.f_locals)
    scope = {
        name: value
        for name, value in scope.items()
        if any(type(value) is scalar for scalar in _SCALARS)
    }
    steps: list[str] = []
    seen: set[str] = set()

    def record(text: str) -> None:
        if len(steps) >= MAX_STEPS:
            return
        text = text[:MAX_STEP_TEXT]
        if text not in seen:
            seen.add(text)
            steps.append(text)

    def evaluate(node) -> bool:
        """True when this node could be evaluated on its own."""
        if not isinstance(node, _STEP_NODES):
            return False
        if isinstance(node, ast.Name):
            if not isinstance(node.ctx, ast.Load):
                return False
            return node.id in scope
        for child in ast.iter_child_nodes(node):
            if not evaluate(child):
                return False
        return True

    def walk(node) -> None:
        for child in ast.iter_child_nodes(node):
            walk(child)
        if evaluate(node):
            try:
                value = eval(
                    compile(ast.Expression(node), "<step>", "eval"),
                    {"__builtins__": {}},
                    scope,
                )
            except Exception:  # noqa: BLE001 - a failed step is simply skipped
                return
            if not isinstance(value, (int, float, complex, bool, str, bytes, type(None))):
                return
            try:
                text = ast.unparse(node)
            except Exception:  # noqa: BLE001
                return
            record(text)
            replacement = ast.Name(id=repr(value), ctx=ast.Load())
            ast.copy_location(replacement, node)
            ast.fix_missing_locations(replacement)
            for parent in ast.walk(tree):
                for field, child in ast.iter_fields(parent):
                    if child is node:
                        setattr(parent, field, replacement)
                        return

    try:
        record(ast.unparse(tree))
        walk(tree)
    except Exception:  # noqa: BLE001
        return steps
    return steps


# --------------------------------------------------------------------------- #
# Bird's-eye trace
# --------------------------------------------------------------------------- #


class LineTrace:
    """Records the values each executed line leaves behind.

    The values are captured when the program moves on, so ``x = 1`` shows
    ``x = 1`` and not the empty before-state.
    """

    def __init__(self, display: str):
        self.display = display
        self.records: list[dict] = []
        self.skipped = False
        self.pending: dict[types.FrameType, tuple[int, str]] = {}

    def hook(self, frame, event, arg):
        if event == "call":
            return self.line if frame.f_code.co_filename == self.display else None
        return self.line

    def line(self, frame, event, arg):
        if frame.f_code.co_filename != self.display:
            return self.line
        if len(self.records) >= TRACE_LINES:
            self.skipped = True
            self.pending.clear()
            sys.settrace(None)
            return None
        if event == "return":
            self.flush(frame)
            return self.line
        if event != "line":
            return self.line
        self.flush(frame)
        self.pending[frame] = (
            frame.f_lineno,
            linecache.getline(self.display, frame.f_lineno),
        )
        return self.line

    def flush(self, frame) -> None:
        line_no, source = self.pending.pop(frame, (None, None))
        if line_no is None:
            return
        values = line_values(frame, source)
        self.records.append({"line": line_no, "values": values})


# --------------------------------------------------------------------------- #
# The helper server
# --------------------------------------------------------------------------- #


def module_members(name: str) -> list[str]:
    """The public names of a standard-library module.

    Only the standard library is imported, so no learner or third-party code
    runs here.
    """
    if not name or name not in getattr(sys, "stdlib_module_names", ()):
        return []
    if name in ("antigravity", "this"):
        return []  # importing these has side effects
    import importlib

    try:
        module = importlib.import_module(name)
    except Exception:  # noqa: BLE001
        return []
    return sorted(n for n in dir(module) if not n.startswith("_"))


def builtin_signature(name: str) -> str | None:
    """The signature of a builtin function, for the parameter-info popup."""
    import builtins

    function = getattr(builtins, name, None)
    if not isinstance(function, types.BuiltinFunctionType):
        return None
    try:
        return str(__import__("inspect").signature(function))
    except (TypeError, ValueError):
        return None


def serve() -> int:
    """Answer one JSON request per line on stdin."""
    out = sys.stdout
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            request = json.loads(line)
            kind = request.get("kind")
            if kind == "members":
                answer: object = module_members(str(request.get("module", "")))
            elif kind == "signature":
                answer = builtin_signature(str(request.get("name", "")))
            else:
                answer = []
        except Exception:  # noqa: BLE001
            answer = []
        out.write(json.dumps(answer, ensure_ascii=False))
        out.write("\n")
        out.flush()
    return 0


# --------------------------------------------------------------------------- #
# Running the learner's program
# --------------------------------------------------------------------------- #


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="pyde_agent", add_help=False)
    parser.add_argument("--report", required=True)
    parser.add_argument("--globals", default=None)
    parser.add_argument("--trace", default=None)
    parser.add_argument("--debug", choices=["nice", "fast"], default=None)
    parser.add_argument("--debug-port", type=int, default=None)
    parser.add_argument("--breakpoints", default=None)
    parser.add_argument("--display-name", default=None)
    parser.add_argument("--repl", action="store_true")
    parser.add_argument("--notify-port", type=int, default=None)
    parser.add_argument("script")
    parser.add_argument("script_args", nargs=argparse.REMAINDER)
    if "--" in argv:
        split = argv.index("--")
        options, rest = argv[:split], argv[split + 1 :]
    else:
        options, rest = argv, []
    args = parser.parse_args(options + rest[:1])
    args.script_args = rest[1:]
    return args


def wait_for_request() -> list[str]:
    """A pre-started agent waits here for its program.

    The request is one JSON line: ``{"cwd": ..., "argv": [...]}``. Keeping the
    interpreter warm removes Python's start-up cost from the first Run.
    """
    line = sys.stdin.readline()
    if not line:
        sys.exit(0)  # the desktop closed without using this process
    request = json.loads(line)
    os.chdir(request["cwd"])
    return [str(arg) for arg in request["argv"]]


def write_globals(path: str, namespace: dict) -> None:
    """The final top-level names, for the Variables view."""
    values = snapshot(namespace, is_module=True)
    payload = {"version": REPORT_VERSION, "variables": values}
    tmp = "%s.tmp" % path
    try:
        with open(tmp, "w", encoding="utf-8") as handle:
            json.dump(payload, handle, ensure_ascii=False)
        os.replace(tmp, path)
    except OSError:
        pass


def write_trace(path: str, records: list[dict], skipped: bool) -> None:
    payload = {"version": REPORT_VERSION, "lines": records, "skipped": skipped}
    tmp = "%s.tmp" % path
    try:
        with open(tmp, "w", encoding="utf-8") as handle:
            json.dump(payload, handle, ensure_ascii=False)
        os.replace(tmp, path)
    except OSError:
        pass


def notify_finished(port: int, status: int) -> None:
    """Tell the desktop the program is done; the shell comes next.

    The output is flushed first, so everything the program printed is in the
    pipes before the desktop hears that it ended.
    """
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.flush()
        except (OSError, ValueError):
            pass
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=5) as conn:
            conn.sendall((json.dumps({"code": status}) + "\n").encode("utf-8"))
            # The desktop answers once it has shown that the program ended,
            # so the first prompt never comes before that.
            conn.recv(16)
    except OSError:
        pass


def run_repl(namespace: dict) -> None:
    """An interactive console on the program's own names."""
    import code

    console = code.InteractiveConsole(namespace)
    console.interact(banner="", exitmsg="")


def finish(args: argparse.Namespace, namespace: dict, status: int) -> int:
    if args.repl:
        if args.notify_port:
            notify_finished(args.notify_port, status)
        try:
            run_repl(namespace)
        except SystemExit:
            pass
    return status


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    script = os.path.abspath(args.script)
    display = args.display_name or script
    namespace: dict = {"__name__": "__main__", "__file__": script, "__builtins__": __builtins__}

    sys.argv = [display] + list(args.script_args)
    # The learner's file must be importable by name, so that relative imports
    # and ``__file__`` behave the way the learner expects.
    sys.path.insert(0, os.path.dirname(script))

    watch_threads(args.report, display)

    source = ""
    try:
        with open(script, "r", encoding="utf-8", errors="replace") as handle:
            source = handle.read()
    except OSError as exc:
        sys.stderr.write("Could not read %s: %s\n" % (script, exc))
        return 2

    # The learner's file is compiled under its display name, so tracebacks and
    # the debugger use the name the learner sees.
    linecache.cache[display] = (len(source), None, source.splitlines(True), display)

    try:
        code = compile(source, display, "exec")
    except SyntaxError as exc:
        sys.stderr.write("".join(traceback.format_exception_only(type(exc), exc)))
        report = syntax_report(exc, display, [])
        write_report(args.report, lambda: report)
        return finish(args, namespace, 1)

    debugger = None
    if args.debug and args.debug_port:
        debugger = attach_debugger(
            args.debug_port, display, args.debug, parse_lines(args.breakpoints)
        )

    tracer = None
    if args.trace:
        tracer = LineTrace(display)

    namespace["__builtins__"] = __builtins__

    status = 0
    try:
        if debugger is not None:
            debugger.exec_module(code, namespace)
        else:
            if tracer is not None:
                sys.settrace(tracer.hook)
            try:
                exec(code, namespace)
            finally:
                if tracer is not None:
                    sys.settrace(None)
        status = 0
    except SystemExit as exc:
        status = exc.code if isinstance(exc.code, int) else 0
    except BaseException as exc:  # noqa: BLE001 - every crash must be explained
        tb = strip_runner_frames(exc.__traceback__)
        if tb is None:
            tb = exc.__traceback__
        sys.stderr.write("".join(traceback.format_exception(type(exc), exc, tb)))
        write_report(args.report, lambda: runtime_report(exc, tb, display))
        status = 1

    if tracer is not None:
        write_trace(args.trace, tracer.records, tracer.skipped)
    if args.globals:
        write_globals(args.globals, namespace)
    return finish(args, namespace, status)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--serve"]:
        sys.exit(serve())
    if sys.argv[1:2] == ["--wait"]:
        sys.exit(main(wait_for_request()))
    sys.exit(main(sys.argv[1:]))
