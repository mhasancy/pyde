# How PyDE works

```
┌────────────────────────── the window (GPUI) ──────────────────────────┐
│  Title band · file tabs · editor · output · views · status bar        │
│                                                                       │
│  workspace/    the main window, its layout and its views              │
│  panels.rs     which views are open and where the panels sit          │
│  tools.rs      the Tools and Help dialogs                             │
│  menus.rs      the menus and the shortcuts                            │
│  platform/     everything that differs between systems                │
│  appearance.rs the themes, the fonts and the settings                 │
└───────────┬──────────────────────────────────────────┬─────────────────┘
            │                                          │
            ▼                                          ▼
   ┌────────────────────┐                   ┌──────────────────────┐
   │  pyde-core         │                   │  the Python agent    │
   │  analysis.rs       │  reads the        │  pyde_agent.py       │
   │  syntax.rs         │  source           │                      │
   │  explain/          │                   │  runs the program,   │
   │  theme.rs          │                   │  reports the facts,  │
   │  runner.rs         │  starts and       │  drives the debugger │
   │  process.rs        │  watches Python   │                      │
   └────────────────────┘                   └──────────┬───────────┘
                                                       │ spawn
                                            ┌──────────▼───────────┐
                                            │  python -u -X utf8   │
                                            │  pyde_agent.py       │
                                            └──────────────────────┘
```

## The rule that shapes everything

**The Python agent reports facts; the Rust side explains them.**

The agent never writes learner-facing wording. It reports what happened — the
error type, the message, the line, the values on that line, the call stack — as
JSON. The rules in `crates/pyde-core/src/explain/` turn those facts into plain
English.

The reason is simple: Python's error messages change between versions, and a
learner should never see "TypeError: unsupported operand type(s)". Keeping the
two apart means a change in Python cannot rewrite an explanation, and an
explanation can never make a fact wrong.

## When the learner presses Run

1. `app.rs` builds a `RunRequest`. A saved file is saved first and run from its
   own folder, the way a terminal would. An unsaved document is sent as
   `code`, and the runner writes it into a private folder.
2. `runner.rs` resolves Python through `PythonCache` (probed once, then
   remembered), and prepares a per-run folder. An installed PyDE carries its
   own Python (see below), which comes before any on the system.
3. If a warm Python is waiting for a program, it is handed one over a JSON
   line and its start-up cost is skipped. Otherwise a new process is started.
4. The child gets its own process group (Unix) or a job object (Windows), so
   Stop and closing the app always end it.
5. Two reader threads take the output off the pipes. They share one allowance
   of four megabytes, reserved before the text is queued, so a slow window can
   never grow an endless queue. After the allowance the pipes keep draining,
   so Python never blocks.
6. A forwarder batches the output into about sixty events a second, never
   mixing the two streams in one event.
7. A waiter thread reaps the process, reads the report, deletes the run folder
   and sends `Exited`.
8. The interface appends the output, and on `Exited` the explainer picks the
   first rule that matches.

## The Python that comes with PyDE

Every installer carries a full CPython from
[python-build-standalone](https://github.com/astral-sh/python-build-standalone),
with Tk and pip, so a learner installs nothing else and `turtle` works.
`tools/fetch_python.py` downloads it, checks its pinned SHA-256, leaves out
Python's own test suites and compiles every module ahead of time. It sits in a
`python` folder: next to `pyde.exe` on Windows, in `Contents/Resources` in the
Mac app and in `/usr/lib/pyde` for the Debian package. `bundled.rs` finds it
from the program's own path.

That folder may be read-only and every update replaces it, so the learner's
packages never go there. On first use `bundled.rs` makes a virtual environment,
`packages`, in PyDE's data folder. It borrows the bundled standard library, Tk
and pip (`--system-site-packages`), so it takes one short process. Programs,
the Shell, Manage Packages and Run in a Terminal all use its interpreter, so
pip installs into it without an environment variable that a Mac terminal
window would not pass on.

Each start reads its `pyvenv.cfg`. If PyDE was moved (a Mac app dragged out of
its disk image) or the file shows venv was cut short, venv runs again with
`--upgrade` and the packages stay. If the bundled Python is a new feature
release, the old folder is renamed `packages-python3.X` and a new one is made,
because compiled packages for the old release may not load. A new environment
is made under `packages.partial` and renamed when done, so closing PyDE midway
never leaves half of one.

A development build has no `python` folder and uses the system's Python, as
before.

## The live check

`analysis.rs` never runs the learner's code and never starts a Python.

`syntax.rs` parses the file with `tree-sitter` and answers three questions:

- **Can Python read it?** The parse tree says where the syntax breaks.
- **Which names does it use?** A walker collects every use of a name, and
  every place a name is created — in the module, in a function, in a class, in
  a loop, in a `with`, in an `except`, in a comprehension, in a parameter list,
  in a `global` statement, in an import, in a walrus.
- **Is every name there when it is used?** Each use is looked up in the scope it
  happens in, and then in the scopes around it. A name that is created only
  later in the same function is reported differently from a name that is never
  created at all, because they are different mistakes.

The check runs a moment after the last keystroke, so it never gets in the way.

## The step debugger

The desktop opens a socket on `127.0.0.1` and passes its port to the agent.
The agent connects to it. Nothing is printed, so the learner's own output is
never touched.

The agent uses `sys.monitoring` on Python 3.12 and newer, and `bdb` before that.
Only line events are used, and they are switched off for every code object
outside the learner's file, so the cost of running freely is almost nothing.

A stop sends the line, the call stack, the names in scope, the values on the
line and the expression steps. The interface draws the line and shows the
names in the Variables view.

The values are collected carefully: only **exact** built-in types are looked
inside, so a learner's own `__repr__`, `__len__` or `__getitem__` is never
called while their program is being inspected.

## The error report

The agent writes a JSON report when the program crashes. It holds the type, the
message, the line and column, the line of source, the call stack, the values of
the variables named on that line, the names in the innermost frame, and the
facts that only some errors have — the spelling suggestion, the missing
dictionary key, the file that hides a standard library module, the working
directory, and the line before a syntax error.

## The interface

`workspace.rs` draws the main window, built with GPUI and GPUI Kit:

- the title band, with the menus (Windows and Linux), the Run button and the
  theme button; macOS keeps its menus in the system menu bar,
- the strip of open files,
- the editor, GPUI Kit's code editor with tree-sitter highlighting,
- the output panel, with the Output and Shell tabs,
- the rail of views and the open view (the Assistant first),
- the status bar.

Everything that differs between macOS, Windows and Linux, such as where the
window buttons sit, which menu holds Settings, and the order of dialog
buttons, is answered by `platform/`. The rest of the app never asks.

`components.rs` holds the small parts every screen uses. Their sizes are in
`rem`, which follows the "Interface size" setting, so the whole window grows
and shrinks together.

The editor owns the keyboard while the code is being edited; the answer box
owns it while the program waits for an answer. The two never fight over it.

## The colours

`theme.rs` holds one Light and one Dark theme, with the values listed in
[DESIGN.md](DESIGN.md). The window reads them from
`crates/pyde-app/themes/pyde.json`, and a test checks that file against
`theme.rs`, so the two never drift apart. Tests check that text and code reach a contrast of
4.5 to 1, and that the accent, which draws the focus ring, reaches 3 to 1.

## Security notes

- The learner's code runs as a normal child process with the learner's own
  permissions. It is **not sandboxed**, exactly like the original.
- The local tutor only talks to a loopback address, with no proxy and no
  redirects, and only to a model that is installed on the computer.
- The agent never evaluates the learner's code in the app's own process.
