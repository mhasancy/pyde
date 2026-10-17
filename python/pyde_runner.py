"""PyDE program runner.

Runs a learner's script the way ``python script.py`` would. If the program
crashes, it also writes a structured JSON error report. The PyDE assistant
turns that report into a beginner-friendly explanation.

Usage::

    python -u -X utf8 pyde_runner.py --report REPORT.json [--display-name NAME] -- SCRIPT.py [ARGS...]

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
import builtins
import collections
import difflib
import io
import json
import keyword
import linecache
import os
import reprlib
import sys
import tokenize
import traceback
import types

REPORT_VERSION = 1
MAX_REPR = 120
MAX_VALUES = 12
MAX_LOCALS = 30
MAX_FRAMES = 30
MAX_KEYS = 10

RUNNER_FILE = os.path.normcase(os.path.abspath(__file__))

_repr = reprlib.Repr()
_repr.maxstring = 80
_repr.maxother = 80
_repr.maxlist = 10
_repr.maxtuple = 10
_repr.maxdict = 10
_repr.maxset = 10
_repr.maxlevel = 3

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
    parser.add_argument("--display-name", default=None)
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

    try:
        exec(code, module.__dict__)
    except SystemExit:
        raise
    except BaseException as exc:  # learner code may raise anything, even KeyboardInterrupt
        tb = strip_runner_frames(exc.__traceback__)
        traceback.print_exception(type(exc), exc, tb)
        write_report(args.report, lambda: runtime_report(exc, tb, display))
        return 1
    return 0


# --------------------------------------------------------------------------- report


def write_report(path: str, build) -> None:
    try:
        report = build()
    except Exception as exc:  # a broken report must never hide the real error
        report = {"version": REPORT_VERSION, "kind": "internal", "type": "ReportError", "message": repr(exc)}
    tmp = f"{path}.tmp"
    with open(tmp, "w", encoding="utf-8") as handle:
        json.dump(report, handle, ensure_ascii=False)
    os.replace(tmp, path)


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
            details["objectType"] = type(obj).__name__
            details["suggestion"] = suggest(name, [n for n in _safe_dir(obj) if not n.startswith("_")])
            if isinstance(obj, types.ModuleType):
                details.update(_module_details(obj.__name__, getattr(obj, "__file__", None)))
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
    if not name or not path:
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
        if isinstance(value, _SKIP_TYPES):
            continue
        values.append(describe(name, value))
        if len(values) >= MAX_VALUES:
            break
    return values


def snapshot(namespace, is_module: bool) -> list[dict]:
    items = []
    for name, value in list(namespace.items()):
        if name.startswith("__") or (is_module and name.startswith("_")):
            continue
        if isinstance(value, _SKIP_TYPES):
            continue
        items.append(describe(name, value))
        if len(items) >= MAX_LOCALS:
            break
    return items


def describe(name: str, value) -> dict:
    item = {"name": name, "type": type(value).__name__, "repr": safe_repr(value)}
    if isinstance(value, (str, bytes, list, tuple, dict, set, frozenset, range)):
        item["length"] = len(value)
    if isinstance(value, dict):
        item["keys"] = [safe_repr(key) for key in list(value)[:MAX_KEYS]]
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
    try:
        return dir(obj)
    except Exception:
        return []


def safe_repr(value) -> str:
    try:
        text = _repr.repr(value)
    except Exception:
        text = f"<{type(value).__name__} object>"
    return text if len(text) <= MAX_REPR else text[: MAX_REPR - 3] + "..."


def safe_str(exc: BaseException) -> str:
    try:
        return str(exc)
    except Exception:
        return f"<{type(exc).__name__}>"


def strip_runner_frames(tb):
    while tb is not None and os.path.normcase(os.path.abspath(tb.tb_frame.f_code.co_filename)) == RUNNER_FILE:
        tb = tb.tb_next
    return tb


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
