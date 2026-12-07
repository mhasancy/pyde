# PyDE

A fast, friendly Python IDE for beginners and students, inspired by
[Thonny](https://thonny.org/). **This is a rewrite in Rust**: the interface, the
code editor, the static analysis, the error explainer and the process handling
are all Rust. It runs on Windows, macOS and Linux and works fully offline.

- **Write and run Python.** A code editor with syntax colouring, undo per file,
  and a live check that underlines mistakes while you type, the first one
  clearest. Every use of the name under the cursor lights up, and a function's
  own names are in italics, as in Thonny. Run (<kbd>F5</kbd>)
  and Stop (<kbd>Ctrl</kbd>+<kbd>F2</kbd>); programs can ask for `input()` right
  where the prompt appears. Stop ends runaway loops and their child processes.
- **Errors explained in plain English.** When a program crashes, the Assistant
  explains what went wrong, points at the line, shows the values of the
  variables involved and gives hints to fix it. It covers 55+ of the most common
  beginner mistakes, with a "Learn more" link to Python's own documentation.
- **Learning tools.** A step debugger (Step over / into / out, Run to line,
  Continue, with a Debug button beside Run) and breakpoints: click beside a
  line number, or press <kbd>F9</kbd>, and Continue stops there. A bird's-eye
  trace of up to 500 line records that you can step back and forth through
  after the run, and a Shell: when your program ends, type its names at the
  `>>>` prompt to see their values, as in Thonny.
- **Works with a screen reader.** Narrator reads the code, the Shell line by
  line, the Assistant's explanation and the status bar;
  `tools/check-screen-reader.ps1` checks that nothing is left without a name.
- **Thonny's views.** A dock with Assistant and Variables on first start.
  View > Views adds Files, Outline, Stack, Program arguments, Plotter and the
  Bird's eye trace; More Views has Program tree, TODO, Exception, Heap and
  Object inspector.
- **Thonny-style menus.** File, Edit, View, Run, Tools and Help, including
  Manage packages (pip), Configure interpreter and a bug report.
- **Optional local tutor.** If [Ollama](https://ollama.com) is installed, you
  can ask a local model for a longer explanation. It runs on your computer, so
  your code never leaves it.
- **Python included.** The installers carry Python 3.14 with Tk and pip, so
  there is nothing else to install and `turtle` works. Packages you install go
  to PyDE's own folder, and you can still choose another Python under Run >
  Configure Interpreter.
- **Modern UI.** One Light theme and one Dark theme, or "Same as my computer".
- **Small and fast.** One native window with no browser and no JavaScript. A
  Python process is warmed up ahead of time, and output is streamed in batches
  so even endless `print` loops do not freeze the window. Open files and unsaved
  code come back after an unexpected close.

> The app is early. Installers are unsigned, and the work is not finished.

| The editor with a live check | The Assistant explaining a mistake |
| ---------------------------- | --------------------------------- |
| The mistake is underlined while you type | Plain English, with the values that were involved |

## What is different from the original

This is not a port. The behaviour is the same, but the parts that can be better
in Rust are better:

| Area | The original | Here |
| ---- | ----------- | ---- |
| **Live check** | A Python subprocess parsed the file with `ast`; names were matched in a flat list | A Rust parser ([`tree-sitter`](https://tree-sitter.github.io/tree-sitter/)) reads the file. It understands **scopes**, so it can tell "used before it gets a value" from "never created", and it needs **no Python at all** |
| **Debugger channel** | The agent printed its port on stdout, and the desktop filtered that line out of the learner's output — including the case where the line was split in half | The desktop owns the socket and passes the port to the agent, so nothing is ever printed |
| **Standard library help** | A new Python process was started for every completion list | One long-lived helper answers every question |
| **Editor** | CodeMirror 6 in a web view | GPUI Kit's Rust code editor, with tree-sitter highlighting, painted on the GPU by GPUI |
| **Interface** | A web view with a JavaScript bundle, a renderer process and a GPU process | One native window. No browser, no JavaScript, no renderer |
| **Output** | The newest 400,000 characters and 2,000 line breaks | The same limits, and a carriage return still rewrites the line |

## Install and run

You need **Rust 1.100 or newer** and **Python 3.10 or newer**. A development
build runs programs with the system's Python; only the installers carry their
own. `python tools/fetch_python.py` downloads that one, for the installers and
for the tests that check it.

```sh
cargo run --release -p pyde-app
```

On Windows, use the MSVC toolchain, because the Python parser is written in C:

```powershell
.\tools\build.ps1 --release
```

The script loads the Visual Studio build tools first. To build by hand:

```powershell
cargo +stable-x86_64-pc-windows-msvc build --release
```

## Getting started

1. Start the app. It opens with a small program that asks your name.
2. Press **F5**, or use the **Run** button, to run it.
3. Type your answer in the Shell, right under the question, and press
   **Enter**.
4. Change the program and run it again.
5. Break it on purpose: change `name` to `nam` and run it. The Assistant
   explains the mistake.

## Run it

On Windows:

```powershell
.\tools\run.ps1                              # the app
.\tools\run.ps1 --debug                      # without the optimisations
.\tools\run.ps1 .\examples\debug_demo.py     # with a file open
```

The first release build takes a minute or two, because the whole program is
optimised together. After that it starts straight away.

On macOS and Linux:

```sh
cargo run --release -p pyde-app
```

> **Why a script on Windows?** The Python parser is written in C, and the GNU
> toolchain that rustup ships on Windows has no C compiler, so a plain
> `cargo build` fails there. The script loads the Visual Studio build tools
> and uses the MSVC toolchain instead. `cargo +stable-x86_64-pc-windows-msvc`
> does the same thing by hand.

## Check it

A list of things to try, in the order that makes them easiest to see:

| What | How | What should happen |
| ---- | --- | ---- |
| The program runs | Press **F5** | The Shell asks your name |
| You can answer | Type `Ada` and press **Enter** | `Hello, Ada!` appears, your answer in green |
| Mistakes are found | Change `name` to `nam`, press **F5** | The Assistant explains it, and the line is marked in red |
| Mistakes are found early | Type `print(nme)` without running | It is underlined straight away, before you even press F5 |
| Examples open | **File** > **New from Example** > **Guessing Game** | A new tab with the game; press F5 and guess |
| Names light up | Put the cursor on a name | Its other uses get a soft background |
| The Plotter draws | Open **Plotter**, then run `for i in range(20): print(i * i)` | A line rises as the program prints |
| The debugger steps | Press **Ctrl+F5**, then **F6** | A bar appears with the step buttons, and the Variables view shows the names in scope |
| Breakpoints stop | Click beside line 3's number, press **Ctrl+F5**, then **Ctrl+F12** | A red mark sits beside the line, and Continue stops on it |
| A run replays | **Run** > **Record Values on Every Line**, then the arrows in **Bird's Eye Trace** | Each step marks its line in the editor, going back as well as forward |
| A screen reader can follow | Start Narrator (**Ctrl+Win+Enter**), press **F5** | It reads the Shell's lines and the Assistant's explanation |
| The shell works | Run `score = 7`, then type `score * 2` below the output | `>>>` appears after the run, and the answer is `14` |
| The themes work | Click the **◐** button | Pick Light or Dark, and an accent colour |
| The views work | **View** > **Views** | Files, Outline, Stack, Variables, Program arguments, Plotter; **More Views** has Program tree, TODO, Exception, Heap, Object inspector |
| Files come back | Close the app, start it again | The files you had open are open again |

Run the tests with:

```powershell
.\tools\build.ps1 test --workspace
```


## Keyboard shortcuts

(<kbd>⌘</kbd> replaces <kbd>Ctrl</kbd> on macOS.)

| Action                       | Shortcut                                                                 |
| ---------------------------- | ------------------------------------------------------------------------ |
| Run                          | <kbd>F5</kbd>                                                              |
| Debug (nicer / faster)       | <kbd>Ctrl</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F5</kbd>             |
| Step over / into / out       | <kbd>F6</kbd> / <kbd>F7</kbd> / <kbd>F8</kbd>                              |
| Run to line / Continue       | <kbd>Ctrl</kbd>+<kbd>F8</kbd> / <kbd>Ctrl</kbd>+<kbd>F12</kbd>             |
| Set or take away a breakpoint | <kbd>F9</kbd>                                                            |
| Stop                         | <kbd>Ctrl</kbd>+<kbd>F2</kbd>                                             |
| New / Open / Save / Save as  | <kbd>Ctrl</kbd>+<kbd>N</kbd> / <kbd>Ctrl</kbd>+<kbd>O</kbd> / <kbd>Ctrl</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> |
| Save all / Close / Close all | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> |
| Go to line                   | <kbd>Ctrl</kbd>+<kbd>G</kbd>                                              |
| Clear the output             | <kbd>Ctrl</kbd>+<kbd>L</kbd>                                              |
| Bigger / smaller text        | <kbd>Ctrl</kbd>+<kbd>=</kbd> / <kbd>Ctrl</kbd>+<kbd>-</kbd>                |
| Settings                     | <kbd>Ctrl</kbd>+<kbd>,</kbd>                                              |
| Next file                    | <kbd>Ctrl</kbd>+<kbd>Tab</kbd>                                            |

The Edit menu lists more (comment toggles, find and replace, indent), each with
its shortcut. In the Shell, <kbd>Ctrl</kbd>+<kbd>D</kbd> sends end-of-file to
the program, and the up and down arrows recall earlier answers.

## Project layout

```
crates/pyde-core/       everything that is not the window
  python/pyde_agent.py  the Python agent: runs the program, reports the facts
  src/
    analysis.rs         the live check
    bundled.rs          the Python inside the installers, and the packages folder
    examples.rs         File > New from Example
    explain/            the rules that turn facts into plain English
    i18n.rs             the learner's words in the learner's language
    names.rs            which name each word means, for lighting up its uses
    plot.rs             the numbers the Plotter draws
    process.rs          starting, watching and killing processes
    python.rs           finding an interpreter
    runner.rs           the run pipeline: output, warm start, debugger, shell
    search.rs           Find and Replace, with whole words and regular expressions
    syntax.rs           the parser: outline, program tree, missing names
    theme.rs            the palettes, the accents and the contrast floor
crates/pyde-app/        the window
  src/
    workspace/          the window's content: files, editing, find, run, views
    document.rs         one open file and its editor
    code_help.rs        the completion list and the parameter hint
    console.rs          the Shell panel and its answer line
    menus.rs            the menu bar and the shortcuts
    panels.rs           which views are open and where the panels sit
    tools.rs            the Run, Tools and Help dialogs
examples/               the programs File > New from Example opens
packaging/              the Windows, macOS and Debian installers
tools/                  build helpers: the bundled Python, the screen reader check
```

More detail: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) ·
adding error explanations: [`docs/ERROR_EXPLAINER.md`](docs/ERROR_EXPLAINER.md)

## Commands

| Command                                | What it does                                       |
| -------------------------------------- | -------------------------------------------------- |
| `cargo test --workspace`               | Run every test                                     |
| `cargo test -p pyde-core`              | The core on its own                                |
| `cargo run -p pyde-app`                | The app                                            |
| `cargo run -p pyde-core --example dump -- file.py` | Print the parse tree of a file        |

On Windows, use `tools/build.ps1`, which loads the Visual Studio build tools
first. The Python parser is written in C, and the GNU toolchain that rustup
ships on Windows has no C compiler.

## What still needs work

- The learner's code runs with the learner's own permissions. It is **not**
  sandboxed.
- The installers have no paid code signature, so Windows and macOS warn on
  first start.
- PyDE speaks English only. Thonny ships in many languages. The words go
  through `pyde_core::i18n` (the status bar does already), so a language is a
  new table there, but most screens still need moving onto it.
- The editor's fold arrows have no name for a screen reader; they come from
  GPUI Kit, the widget library.
- The macOS and Debian installers are built in CI only; this has not yet been
  tried on a real Mac or Linux desktop.

## License

[MIT](LICENSE) © 2026 Mahadi Hasan
