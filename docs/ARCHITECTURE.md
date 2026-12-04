# How PyDE works

```
┌────────────────────────── the window (egui) ──────────────────────────┐
│  Menu bar · file tabs · debug bar · editor · output · views · status  │
│                                                                         │
│  app.rs     the state and the commands                                │
│  window.rs  the layout                                                 │
│  editor.rs  the code editor                                           │
│  views.rs   the dock of views                                         │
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
   remembered), and prepares a per-run folder.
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

`window.rs` draws the whole window:

- a menu bar with the Run button and the theme button,
- the strip of open files,
- the debug bar, while the debugger waits,
- the editor,
- the output panel, with the Output and Shell tabs,
- the dock of views, with a rail of buttons on the left,
- the status bar.

Panels are egui's own, so they can be dragged and remembered.

The editor owns the keyboard while the code is being edited; the answer box
owns it while the program waits for an answer. The two never fight over it.

## The colours

`theme.rs` holds eight palettes and fifteen accents, the same set the original
used. Before a colour is used, it is mixed towards the text colour until it
reaches a contrast of 4.5 to 1 against every surface it can sit on. A test
checks all 120 combinations.

## Security notes

- The learner's code runs as a normal child process with the learner's own
  permissions. It is **not sandboxed**, exactly like the original.
- The local tutor only talks to a loopback address, with no proxy and no
  redirects, and only to a model that is installed on the computer.
- The agent never evaluates the learner's code in the app's own process.
