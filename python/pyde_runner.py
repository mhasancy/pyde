"""PyDE program runner.

Runs a learner's script the way ``python script.py`` would. If the program
crashes, it also writes a structured JSON error report. The PyDE assistant
turns that report into a beginner-friendly explanation.

Usage::

    python -u -X utf8 pyde_runner.py --report REPORT.json [--display-name NAME] -- SCRIPT.py [ARGS...]
    python -u -X utf8 pyde_runner.py --wait     # pre-started: the arguments arrive as one JSON line
    python -I pyde_runner.py --tool             # editor helpers: one JSON request on stdin

Other options: ``--repl`` keeps an interactive shell open on the program's names
afterwards; ``--debug nice|fast`` steps (``sys.monitoring`` on 3.12+, ``bdb``
before); ``--trace FILE`` records values per line.

The report only contains facts: exception type, line, values of the variables
used on that line, a spelling suggestion. The words shown to learners live in
the TypeScript explainer (``src/features/assistant/explain``), so they can be
tested and translated without touching Python.

Rules for this file:
- standard library only, compatible with Python 3.10+;
- never let a bug in the report code hide the learner's real error.
"""

from __future__ import annotations

import argparse
import ast
import bdb
import builtins
import code as code_module
import collections
import copy
import difflib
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
# Expression steps shown at one debugger stop, and the longest one.
MAX_STEPS = 12
MAX_STEP_TEXT = 200
# How many executed lines the birdseye-style trace keeps (about 60 KB of JSON).
TRACE_LINES = 500
# How long the desktop has to connect to the debugger socket.
DEBUG_TIMEOUT = 30
DEBUG_PORT_PREFIX = "@PYDE_DEBUG "

RUNNER_FILE = os.path.normcase(os.path.abspath(__file__))

_type_name = type.__dict__["__name__"]

_SKIP_TYPES = (
    types.ModuleType,
    types.FunctionType,
    types.BuiltinFunctionType,
    types.MethodType,
    type,
)


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="pyde_runner", add_help=False)
    parser.add_argument("--report", required=True)
    parser.add_argument("--globals", default=None)
    parser.add_argument("--trace", default=None)
    parser.add_argument("--debug", choices=["nice", "fast"], default=None)
    parser.add_argument("--display-name", default=None)
    parser.add_argument("--repl", action="store_true")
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


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    script = os.path.abspath(args.script)
    for stream in (sys.stdout, sys.stderr):
        try:  # print "\n", not "\r\n", on Windows too; the UI expects plain newlines
            stream.reconfigure(newline="\n")
        except (AttributeError, ValueError):
            pass
    display = args.display_name or script

    with tokenize.open(script) as handle:  # honours BOMs and coding cookies
        source = handle.read()
    # Lets tracebacks show source lines even when the display name is not a real path.
    linecache.cache[display] = (len(source), None, source.splitlines(True), display)

    sys.argv = [display, *args.script_args]
    sys.path[0] = os.path.dirname(script)
    module = types.ModuleType("__main__")
    module.__dict__.update({"__file__": script, "__builtins__": builtins, "__cached__": None})
    sys.modules["__main__"] = module

    try:
        code = compile(source, display, "exec", dont_inherit=True)
    except SyntaxError as exc:
        traceback.print_exception(type(exc), exc, None)
        write_report(args.report, lambda: syntax_report(exc, display, []))
        return 1

    watch_threads(args.report, display)
    trace = None
    debug = None
    try:
        if args.debug:
            debug = attach_debugger(args.debug)
            if debug is not None:
                debug.exec_module(code, module.__dict__)
            else:
                # No way to talk to the desktop: run everything at once instead of hanging.
                sys.stderr.write("[PyDE] Debug session could not start; running without pause points.\n")
                exec(code, module.__dict__)
        else:
            if args.trace:
                trace = LineTrace(display)
                sys.settrace(trace.hook)
            exec(code, module.__dict__)
    except (SystemExit, bdb.BdbQuit) as exc:
        if isinstance(exc, SystemExit):
            raise
        # The debugger ended on purpose (PyDE went away); that is not a crash.
        return 0
    except BaseException as exc:  # learner code may raise anything, even KeyboardInterrupt
        tb = strip_runner_frames(exc.__traceback__)
        traceback.print_exception(type(exc), exc, tb)
        write_report(args.report, lambda: runtime_report(exc, tb, display))
        if not args.repl:
            return 1
    finally:
        if trace is not None:
            sys.settrace(None)
        # In every exit path (normal, SystemExit, crash) the names the program
        # created are what the Variables view shows.
        if args.globals:
            write_globals(args.globals, module.__dict__)
        if args.trace and trace is not None:
            write_trace(args.trace, trace)
        if debug is not None:
            debug.close()
    if args.repl:
        # The Shell: keep going with the program's names, like Thonny after a Run.
        console = code_module.InteractiveConsole(module.__dict__, filename="<shell>")
        console.interact(banner="", exitmsg="")
    return 0


def wait_for_request() -> list[str]:
    """A pre-started runner sits here until PyDE hands it a program, so Run skips
    Python's start-up time. The request is one JSON line: ``{"cwd", "argv"}``."""
    line = sys.stdin.readline()
    if not line:
        sys.exit(0)  # PyDE closed without using this process
    request = json.loads(line)
    os.chdir(request["cwd"])
    return [str(arg) for arg in request["argv"]]


# --------------------------------------------------------------------------- editor tools


def run_tool(path: str | None = None) -> int:
    """Answer one editor request (live check, module names): JSON from a file, or stdin."""
    try:
        if path:
            with open(path, encoding="utf-8") as handle:
                request = json.load(handle)
        else:
            request = json.loads(sys.stdin.read())
        kind = request.get("kind")
        if kind == "lint":
            answer = lint(str(request.get("code", "")))
        elif kind == "members":
            answer = module_members(str(request.get("module", "")))
        else:
            answer = []
    except Exception:
        answer = []
    sys.stdout.write(json.dumps(answer, ensure_ascii=False))
    return 0


MAX_PROBLEMS = 50


def lint(source: str) -> list[dict]:
    """Facts for the live check: the first syntax error, or names used but never
    created anywhere in the file. Nothing runs; the code is only parsed."""
    try:
        tree = ast.parse(source)
    except SyntaxError as exc:
        return [
            {
                "kind": "syntax",
                "line": exc.lineno or 1,
                "column": exc.offset or 1,
                "endLine": getattr(exc, "end_lineno", None),
                "endColumn": getattr(exc, "end_offset", None),
                "message": exc.msg,
            }
        ]
    except (ValueError, RecursionError):
        return []
    bound = set(dir(builtins)) | {"__file__", "__name__", "__doc__", "__builtins__", "__spec__"}
    used = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Name):
            if isinstance(node.ctx, ast.Load):
                used.append(node)
            else:
                bound.add(node.id)
        elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            bound.add(node.name)
        elif isinstance(node, ast.arg):
            bound.add(node.arg)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            for alias in node.names:
                if alias.name == "*":
                    return []  # a star import could bring any name
                bound.add(alias.asname or alias.name.split(".")[0])
        elif isinstance(node, (ast.Global, ast.Nonlocal)):
            bound.update(node.names)
        elif isinstance(node, ast.ExceptHandler) and node.name:
            bound.add(node.name)
        elif type(node).__name__ in ("MatchAs", "MatchStar") and getattr(node, "name", None):
            bound.add(node.name)
        elif type(node).__name__ == "MatchMapping" and getattr(node, "rest", None):
            bound.add(node.rest)
    problems = []
    for node in used:
        if node.id in bound:
            continue
        problems.append(
            {
                "kind": "undefined",
                "name": node.id,
                "suggestion": suggest(node.id, bound),
                "line": node.lineno,
                "column": node.col_offset + 1,
                "endLine": node.end_lineno,
                "endColumn": (node.end_col_offset or node.col_offset) + 1,
            }
        )
        if len(problems) >= MAX_PROBLEMS:
            break
    return problems


def module_members(name: str) -> list[str]:
    """Public names of a standard-library module, for `math.` completions. Only the
    standard library is imported, so no learner or third-party code runs here."""
    if name not in getattr(sys, "stdlib_module_names", ()) or name in ("antigravity", "this"):
        return []
    import importlib

    try:
        module = importlib.import_module(name)
    except Exception:
        return []
    return sorted(n for n in dir(module) if not n.startswith("_"))


# --------------------------------------------------------------------------- report


def write_report(path: str, build) -> None:
    try:
        report = build()
    except Exception as exc:  # a broken report must never hide the real error
        report = base_report("internal", exc, "")
        report["type"] = "ReportError"
        report["message"] = repr(exc)
    tmp = f"{path}.tmp"
    with open(tmp, "w", encoding="utf-8") as handle:
        json.dump(report, handle, ensure_ascii=False)
    os.replace(tmp, path)


def write_globals(path: str, namespace: dict) -> None:
    """The name/value desk after the program ends, for the Variables view."""
    try:
        variables = snapshot(namespace, is_module=True)
    except Exception:
        return  # a broken snapshot must never stop the program from finishing
    if not variables:
        return
    tmp = f"{path}.tmp"
    with open(tmp, "w", encoding="utf-8") as handle:
        json.dump({"version": REPORT_VERSION, "variables": variables}, handle, ensure_ascii=False)
    os.replace(tmp, path)


def write_trace(path: str, trace: "LineTrace") -> None:
    try:
        payload = {"version": REPORT_VERSION, "lines": trace.records, "skipped": trace.skipped}
    except Exception:
        return  # a broken trace must never stop the program from finishing
    tmp = f"{path}.tmp"
    with open(tmp, "w", encoding="utf-8") as handle:
        json.dump(payload, handle, ensure_ascii=False)
    os.replace(tmp, path)


def watch_threads(report_path: str, display: str) -> None:
    """A crash in a background thread does not end the program, and Python's
    default hook only prints it. Report it too, so the assistant can explain it."""

    def hook(args) -> None:
        if args.exc_type is SystemExit or args.exc_value is None:
            return  # sys.exit() in a thread just ends that thread
        tb = strip_runner_frames(args.exc_traceback)
        name = args.thread.name if args.thread is not None else None
        sys.stderr.write(f"Exception in thread {name or '?'}:\n")
        traceback.print_exception(args.exc_type, args.exc_value, tb)
        if os.path.exists(report_path):
            return  # the first crash is the one to explain

        def build() -> dict:
            report = runtime_report(args.exc_value, tb, display)
            report["details"]["thread"] = name
            return report

        write_report(report_path, build)

    threading.excepthook = hook


# --------------------------------------------------------------------------- debug


class DebugChannel:
    """Carries debugger stop reports and step commands between the runner and
    the desktop over a localhost socket, so the learner's own stdin/stdout stay
    free for the running program."""

    def __init__(self):
        server = socket.socket()
        server.bind(("127.0.0.1", 0))
        server.listen(1)
        print(DEBUG_PORT_PREFIX + str(server.getsockname()[1]), flush=True)
        server.settimeout(DEBUG_TIMEOUT)
        conn, _ = server.accept()
        server.close()
        self.conn = conn
        self.reader = conn.makefile("r", encoding="utf-8", newline="\n")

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
            "locals": snapshot(frame.f_locals, is_module=frame.f_code.co_name == "<module>"),
            "values": line_values(frame, source) if self.nice else [],
            "steps": expression_steps(frame, source) if self.nice else [],
        }
        return self.channel.send(payload)

    def frame_stack(self, frame) -> list[dict]:
        frames = []
        while frame is not None and len(frames) < MAX_FRAMES:
            filename = frame.f_code.co_filename
            if is_internal(filename):
                break  # that's the debugger or us; everything above is PyDE's own code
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

    def close(self) -> None:
        self.channel.close()


class MonitorDebugger(PauseReport):
    """Python 3.12+ stepping with ``sys.monitoring``: only LINE events, switched off
    for every line outside the learner's file and entirely while the program runs
    freely, so Continue runs at full speed (``bdb`` slows every line forever)."""

    def __init__(self, channel: DebugChannel, display: str, mode: str):
        self.channel = channel
        self.display = display
        self.nice = mode == "nice"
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
            return self.mon.DISABLE  # library or import: never look at this line again
        if not self.nice and code.co_name != "<module>" and not (
            self.action == "run_to" and line == self.target
        ):
            return None  # faster mode steps whole functions (Run to cursor still stops inside)
        try:
            frame = sys._getframe(1)
            depth = _depth(frame)
            action = self.action
            stop = (
                action == "into"
                or (action == "over" and depth <= self.depth)
                or (action == "out" and depth < self.depth)
                or (action == "run_to" and line == self.target)
            )
            if stop:
                if self.send_pause(frame):
                    self.wait(depth)
                else:
                    self.run_free()
        except Exception:
            self.run_free()  # a debugger bug must never break the learner's program
        return None

    def wait(self, depth: int) -> None:
        command = self.channel.recv()
        action = str(command.get("action", "")) if command else ""
        self.depth = depth
        if action in ("over", "out", "into"):
            self.action = action
        elif action == "run_to" and command and int(command.get("line") or 0) > 0:
            self.action, self.target = "run_to", int(command["line"])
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
    """Steps a learner program with ``bdb`` (Python 3.10/3.11): every executed line
    of their file is one stop, with the stack and the names the desktop shows."""

    def __init__(self, channel: DebugChannel, display: str, mode: str):
        bdb.Bdb.__init__(self)
        self.channel = channel
        self.display = display
        self.nice = mode == "nice"  # faster mode skips the insides of functions
        self.run_to: int | None = None  # "Run to cursor" target; stops even in faster mode

    def canonic(self, filename):
        # bdb makes names absolute, which turns the display name of unsaved code
        # ("untitled.py") into a path that exists nowhere, so breakpoints were refused.
        return filename if filename == self.display else super().canonic(filename)

    def do_clear(self, arg):
        # bdb calls this to drop a temporary ("Run to cursor") breakpoint once it is hit.
        self.clear_bpbynumber(arg)

    # ---- what the learner sees: file lines only
    def user_line(self, frame):
        if frame.f_code.co_filename != self.display:
            return  # inside a module import or another library: keep tracing, don't stop
        target = self.run_to is not None and frame.f_lineno == self.run_to
        if not self.nice and frame.f_code.co_name != "<module>" and not target:
            return  # faster mode steps whole functions, not their insides
        self.run_to = None
        if self.send_pause(frame):
            self.wait(frame)

    def wait(self, frame) -> bool:
        """Read one command and continue; nothing else to do at this stop."""
        command = self.channel.recv()
        if command is None:
            # The desktop is gone (window closed, crash). Detach and let the
            # program finish on its own instead of killing it.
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

    # Program running under stepping must never pause on returns/exceptions by itself.
    def user_return(self, frame, return_value):
        pass

    def user_exception(self, frame, exception_info):
        pass

    def exec_module(self, code, module_globals) -> None:
        """Run the learner's code object with stepping, keeping its real file name."""
        self.run(code, module_globals)


def attach_debugger(mode: str):
    """Open the control channel and wrap it in a debugger; None when the desktop
    could not be reached. ``PYDE_BDB=1`` forces the old one (tests compare both)."""
    try:
        channel = DebugChannel()
    except (OSError, socket.timeout):
        return None
    if hasattr(sys, "monitoring") and not os.environ.get("PYDE_BDB"):
        return MonitorDebugger(channel, sys.argv[0], mode)
    return Debugger(channel, sys.argv[0], mode)


# --------------------------------------------------------------------------- expression steps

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
    """Thonny-style: how the current line's expressions boil down to values, one
    innermost part at a time (``total + price * 2`` -> ``10 + 3 * 2`` -> ``10 + 6``
    -> ``16``). Only literal values and exact built-in scalar names are evaluated,
    so properties and overloaded operators cannot change the learner's state."""
    try:
        tree = ast.parse(source_line.strip())
    except (SyntaxError, ValueError):
        return []  # e.g. the first line of a multi-line statement
    parents: dict[int, tuple[ast.AST, str, int | None]] = {}
    order: list[ast.expr] = []
    scope = dict(frame.f_globals)
    scope.update(frame.f_locals)
    # shortcut: names are scalar-only; container previews need recursive safe-type checks.
    scope = {
        name: value for name, value in scope.items()
        if any(type(value) is scalar for scalar in (type(None), bool, int, float, complex, str, bytes))
    }

    def visit(node: ast.AST) -> bool:
        for field, value in ast.iter_fields(node):
            items = value if isinstance(value, list) else [value]
            for index, child in enumerate(items):
                if isinstance(child, ast.AST):
                    parents[id(child)] = (node, field, index if isinstance(value, list) else None)
        children_ok = [visit(child) for child in ast.iter_child_nodes(node)]
        if not isinstance(node, ast.expr):
            return not isinstance(node, (ast.stmt, ast.keyword, ast.comprehension, ast.arguments))
        ok = all(children_ok) and isinstance(node, _STEP_NODES)
        if isinstance(node, ast.Name) and node.id not in scope:
            ok = False
        if isinstance(node, (ast.Name, ast.Subscript)) and not isinstance(node.ctx, ast.Load):
            ok = False  # an assignment target is not a value yet
        if ok and not isinstance(node, ast.Constant):
            order.append(node)
        return ok

    visit(tree)
    values = []
    for node in order:
        try:
            expression = ast.fix_missing_locations(ast.Expression(body=copy.deepcopy(node)))
            value = eval(compile(expression, "<step>", "eval"), {"__builtins__": {}}, scope)
        except Exception:
            break  # e.g. a name that does not exist yet: stop where Python would
        values.append((node, safe_repr(value)))
    steps: list[str] = []
    try:
        previous = ast.unparse(tree)
        for node, text in values:
            parent, field, index = parents[id(node)]
            replacement = ast.Name(id=text, ctx=ast.Load())  # unparse prints the id as is
            if index is None:
                setattr(parent, field, replacement)
            else:
                getattr(parent, field)[index] = replacement
            current = ast.unparse(tree)
            if current != previous:
                if not steps:
                    steps.append(previous[:MAX_STEP_TEXT])
                steps.append(current[:MAX_STEP_TEXT])
                previous = current
            if len(steps) >= MAX_STEPS:
                break
    except Exception:
        return []
    return steps


# --------------------------------------------------------------------------- trace


class LineTrace:
    """Birds-eye-style helper: records the values each executed line leaves
    behind, without pausing anything. The values are captured when the program
    moves on, so ``x = 1`` shows ``x = 1`` and not the empty before-state."""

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
            return self.line  # inside an imported module or library call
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
        self.pending[frame] = (frame.f_lineno, linecache.getline(self.display, frame.f_lineno))
        return self.line

    def flush(self, frame) -> None:
        line_no, source = self.pending.pop(frame, (None, None))
        if line_no is None:
            return
        values = line_values(frame, source)
        if values and len(self.records) < TRACE_LINES:
            self.records.append({"line": line_no, "values": values})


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

    if isinstance(exc, SyntaxError):  # e.g. a broken module imported by the learner's script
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
        report["locals"] = snapshot(user_frame.f_locals, is_module=user_frame.f_code.co_name == "<module>")
    report["details"] = exception_details(exc, user_frame, frames)
    return report


def _column(zero_based):
    return None if zero_based is None else zero_based + 1


def exception_details(exc: BaseException, frame, frames: list[dict]) -> dict:
    details: dict = {}
    if isinstance(exc, NameError):
        name = getattr(exc, "name", None) or _quoted_name(safe_str(exc))
        details["name"] = name
        if name and frame is not None:
            candidates = set(frame.f_locals) | set(frame.f_globals) | set(dir(builtins))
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


def _module_details(name, path) -> dict:
    """Detect a learner file that hides a standard-library module, e.g. ``random.py``."""
    if type(name) is not str or type(path) is not str or not name or not path:
        return {}
    root = name.split(".")[0]
    script_dir = os.path.normcase(os.path.abspath(sys.path[0] or "."))
    module_dir = os.path.normcase(os.path.dirname(os.path.abspath(path)))
    stdlib = getattr(sys, "stdlib_module_names", ())
    if module_dir == script_dir and root in stdlib:
        return {"shadowedModule": root, "shadowPath": path}
    return {}


def _quoted_name(message: str):
    start = message.find("'")
    end = message.find("'", start + 1)
    return message[start + 1 : end] if 0 <= start < end else None


def suggest(name: str, candidates) -> str | None:
    pool = [c for c in candidates if isinstance(c, str) and c != name and not c.startswith("__")]
    lowered = {c.lower(): c for c in pool}
    if name.lower() in lowered:  # true -> True, Print -> print
        return lowered[name.lower()]
    matches = difflib.get_close_matches(name, pool, n=1, cutoff=0.75)
    return matches[0] if matches else None


def line_values(frame, source_line: str) -> list[dict]:
    values = []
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


def snapshot(namespace, is_module: bool) -> list[dict]:
    items = []
    # Bound scanning too: a generated namespace may contain millions of hidden names.
    for name, value in itertools.islice(namespace.items(), MAX_LOCALS * 4):
        if type(name) is not str or name.startswith("__") or (is_module and name.startswith("_")):
            continue
        if issubclass(type(value), _SKIP_TYPES):
            continue
        items.append(describe(name, value))
        if len(items) >= MAX_LOCALS:
            break
    return items


def type_name(kind) -> str:
    return str.__getitem__(_type_name.__get__(kind), slice(0, MAX_REPR))


def describe(name: str, value) -> dict:
    kind = type(value)
    item = {"name": name, "type": type_name(kind), "repr": safe_repr(value)}
    if any(kind is builtin for builtin in (str, bytes, list, tuple, dict, set, frozenset, range)):
        try:
            item["length"] = len(value)
        except OverflowError:  # ranges can be longer than sys.maxsize
            pass
    if kind is dict:
        item["keys"] = [safe_repr(key) for key in itertools.islice(value, MAX_KEYS)]
    return item


def _names_in(source_line: str) -> list[str]:
    names: dict[str, None] = {}
    try:
        for token in tokenize.generate_tokens(io.StringIO(source_line).readline):
            if token.type == tokenize.NAME and not keyword.iskeyword(token.string):
                names[token.string] = None
    except (tokenize.TokenError, SyntaxError, IndentationError):
        pass  # partial statements (e.g. the first line of a multi-line call)
    return list(names)


def _safe_dir(obj) -> list[str]:
    # Read class dictionaries directly: dir() can execute a learner's __dir__ method.
    names = []
    kind = type(obj)
    is_class = issubclass(kind, type)
    bases = obj if is_class else kind
    namespaces = [type.__dict__["__dict__"].__get__(base)
                  for base in itertools.islice(type.__dict__["__mro__"].__get__(bases), MAX_LOCALS)]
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
        for name in itertools.islice(namespace, MAX_LOCALS * 4 - len(names)):
            if type(name) is str:
                names.append(name)
    return names


def safe_repr(value, depth: int = 3) -> str:
    """Preview only exact builtins; learner methods must never run during inspection."""
    kind = type(value)
    if value is None or any(kind is builtin for builtin in (bool, float, complex)):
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
            parts = [safe_repr(k, depth - 1) + ": " + safe_repr(v, depth - 1)
                     for k, v in itertools.islice(value.items(), MAX_KEYS)]
        else:
            parts = [safe_repr(v, depth - 1) for v in itertools.islice(value, MAX_KEYS)]
        if len(value) > MAX_KEYS:
            parts.append("...")
        content = ", ".join(parts)
        if kind is list:
            text = "[" + content + "]"
        elif kind is tuple:
            text = "(" + content + ("," if len(value) == 1 else "") + ")"
        elif kind is frozenset:
            text = "frozenset({" + content + "})" if value else "frozenset()"
        else:
            text = "{" + content + "}" if value or kind is dict else "set()"
    else:
        text = f"<{type_name(kind)[:80]} object>"
    return text if len(text) <= MAX_REPR else text[: MAX_REPR - 3] + "..."


def safe_str(exc: BaseException) -> str:
    try:
        return str(exc)
    except Exception:
        return f"<{type(exc).__name__}>"


BDB_FILE = os.path.normcase(os.path.abspath(bdb.__file__))


def is_internal(filename: str) -> bool:
    """Frames of this runner or of the debugger it wraps the program in."""
    return os.path.normcase(os.path.abspath(filename)) in (RUNNER_FILE, BDB_FILE)


def strip_runner_frames(tb):
    while tb is not None and is_internal(tb.tb_frame.f_code.co_filename):
        tb = tb.tb_next
    return tb


if __name__ == "__main__":
    if sys.argv[1:2] == ["--tool"]:
        sys.exit(run_tool(sys.argv[2] if len(sys.argv) > 2 else None))
    sys.exit(main(wait_for_request() if sys.argv[1:2] == ["--wait"] else sys.argv[1:]))
