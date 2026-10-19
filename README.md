# PyDE

A fast, friendly Python IDE for beginners and students, inspired by [Thonny](https://thonny.org/).
It runs on Windows, macOS and Linux and works fully offline.

- **Write and run Python.** CodeMirror 6 editor in Thonny-style tabs, with highlighting, completions and a live
  check that underlines mistakes while you type. Run (<kbd>F5</kbd>) and Stop (<kbd>Ctrl</kbd>+<kbd>F2</kbd>);
  programs can ask for `input()` right where the prompt appears, and Stop always ends runaway loops.
- **Errors explained in plain English.** When a program crashes, the Assistant explains what went wrong,
  points at the line, shows the values of the variables involved and gives hints to fix it. It covers 55+ of
  the most common beginner mistakes, with a "Learn more" link to Python's own documentation.
- **Learning tools.** A step debugger (Step over / into / out, Run to cursor, Resume), a bird's-eye trace of
  every line, and a Shell tab (interactive Python prompt) next to Output.
- **Thonny's views.** A dock with Assistant, Files, Outline, Program tree, TODO, Notes, Exception, Stack,
  Variables, Heap, Object inspector, Program arguments and Plotter.
- **Thonny-style menus.** File, Edit, View, Run, Tools and Help, including Manage packages (pip), Configure
  interpreter, Run in terminal and a bug report that opens a pre-filled GitHub issue.
- **Optional local tutor.** If [Ollama](https://ollama.com) is installed, you can ask a local model for a
  longer explanation. It runs on your computer, so your code never leaves it.
- **Modern UI** built with [shadcn/ui](https://ui.shadcn.com): Light, Dark or "same as my computer",
  neutral macOS light and dark looks by default, PyLabs' own looks, every [Catppuccin](https://catppuccin.com) flavor (Latte,
  Frappé, Macchiato, Mocha), the PyLabs teal accent and all 14 Catppuccin accent colors.
- **Small and fast.** [Tauri 2](https://tauri.app) app (no bundled browser), Rust process management,
  a Python process warmed up ahead of time, and output streamed in batches so even endless `print` loops
  don't freeze the window. Open files and unsaved code come back after an unexpected close.
- **Desktop behavior.** Native macOS menus and traffic lights, a separate Settings window, remembered
  panel sizes and views, keyboard navigation, readable theme colors, reduced motion, and interface sizes
  from 100% to 200%. The editor and output share their own text-size control.
  Mac window chrome uses native Liquid Glass where available, with an older-system material fallback.
- **Open Python files from your computer.** The installer registers PyDE for `.py` and `.pyw` files.
  Choose **Open with > PyDE** to edit a file. It runs only when you press Run.

> Status: early (v0.1). See [`docs/TASKS.md`](docs/TASKS.md) for what's done and what's next.

| Catppuccin Mocha                                                                     | Catppuccin Latte                                                             |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| ![PyDE explaining a ValueError in the Mocha theme](docs/screenshots/mocha-error.png) | ![The same explanation in the Latte theme](docs/screenshots/latte-error.png) |

## Requirements

| For              | Needs                                                                                                                                                                                         |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Running programs | Python **3.10+**: the interpreter set in Tools > Settings, `PYDE_PYTHON=/path/to/python`, the Python bundled in release installers, or `py -3` / `python3` / `python` on `PATH`.              |
| Developing       | Node.js **22.18+**, pnpm (version pinned in `package.json`, `corepack enable` is enough), Rust (stable), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS |

On Debian/Ubuntu the Tauri prerequisites are:

```sh
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

## Getting started

```sh
pnpm install
pnpm app:dev        # desktop app with hot reload
```

`pnpm dev` opens only the UI in a browser at http://localhost:1420. That's handy for layout and theme work,
but Python can't run there.

## Commands

| Command                                          | What it does                                                                               |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| `pnpm app:dev`                                   | Run the desktop app in development mode                                                    |
| `pnpm app:build`                                 | Build installers for the current OS (`src-tauri/target/release/bundle/`)                   |
| `pnpm dev`                                       | UI only, in the browser                                                                    |
| `pnpm check`                                     | Format check, lint and type-check ([Vite+](https://viteplus.dev): Oxfmt, Oxlint, tsgolint) |
| `pnpm fix`                                       | Format and auto-fix                                                                        |
| `pnpm test`                                      | Frontend unit tests (Vitest via Vite+)                                                     |
| `pnpm build`                                     | Production build of the UI into `dist/`                                                    |
| `python -m unittest discover -s python/tests`    | Tests for the Python runner                                                                |
| `cargo test` (in `src-tauri/`)                   | Rust tests, including real Python runs                                                     |
| `python python/tools/make_explainer_fixtures.py` | Regenerate explainer test fixtures from real Python errors                                 |

## Project layout

```
src/                 React UI (TypeScript)
  features/
    assistant/       error explainer rules, Assistant panel, local tutor prompt
    editor/          CodeMirror editor, tabs, edit commands, Catppuccin editor theme
    runner/          run state, output buffer, Output + Shell panels, debug bar
    files/           documents, open / save, recent files, session restore, close guard
    views/           the View dock: Files, Outline, Variables, Stack, Plotter, …
    theme/           Light / Dark / system modes, Catppuccin flavors and accents → shadcn/ui tokens
    about/           About dialog (author info lives in src/config/about.ts)
    workspace/       title bar (menus, Run), status bar, settings, packages, interpreter, help dialogs
  lib/backend/       the only bridge to the desktop side (Tauri commands)
  components/ui/     shadcn/ui components
src-tauri/           Rust: process runner, Python discovery, files, terminal/pip, local model
python/              pyde_runner.py (runs learner code, debugger, shell, error reports) + tests
docs/                TASKS (roadmap/checklist), ARCHITECTURE, ERROR_EXPLAINER
```

More detail: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) · adding error explanations:
[`docs/ERROR_EXPLAINER.md`](docs/ERROR_EXPLAINER.md) · contributor rules: [`AGENTS.md`](AGENTS.md).

## Keyboard shortcuts

(<kbd>⌘</kbd> replaces <kbd>Ctrl</kbd> on macOS.)

| Action                       | Shortcut                                                                                                                   |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Run                          | <kbd>F5</kbd>                                                                                                              |
| Debug (nicer / faster)       | <kbd>Ctrl</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F5</kbd>                                                             |
| Step over / into / out       | <kbd>F6</kbd> / <kbd>F7</kbd> / <kbd>F8</kbd>                                                                              |
| Run to cursor / Resume       | <kbd>Ctrl</kbd>+<kbd>F8</kbd> / <kbd>Ctrl</kbd>+<kbd>F12</kbd>                                                             |
| Stop                         | <kbd>Ctrl</kbd>+<kbd>F2</kbd>                                                                                              |
| Run in a terminal window     | <kbd>Ctrl</kbd>+<kbd>T</kbd>                                                                                               |
| New / Open / Save / Save as  | <kbd>Ctrl</kbd>+<kbd>N</kbd> / <kbd>O</kbd> / <kbd>S</kbd> / <kbd>Shift</kbd>+<kbd>S</kbd>                                 |
| Save all / Close / Close all | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> |
| Print                        | <kbd>Ctrl</kbd>+<kbd>P</kbd>                                                                                               |
| Go to line                   | <kbd>Ctrl</kbd>+<kbd>G</kbd>                                                                                               |
| Clear shell / output         | <kbd>Ctrl</kbd>+<kbd>L</kbd>                                                                                               |
| Focus editor / shell         | <kbd>Alt</kbd>+<kbd>E</kbd> / <kbd>Alt</kbd>+<kbd>S</kbd>                                                                  |
| Bigger / smaller text        | <kbd>Ctrl</kbd>+<kbd>=</kbd> / <kbd>Ctrl</kbd>+<kbd>-</kbd>                                                                |
| End input (EOF)              | <kbd>Ctrl</kbd>+<kbd>D</kbd> before typing an answer                                                                       |

The Edit menu lists more (comment toggles, Find & Replace, indent), each with its shortcut.

On macOS, use **Command** in place of Ctrl and **Option** in place of Alt in the table, except:

| Action                         | macOS shortcut                      |
| ------------------------------ | ----------------------------------- |
| New tab                        | Command+T                           |
| Run in a terminal window       | Command+Option+T                    |
| Close all files / Close window | Command+Option+W / Command+Shift+W  |
| Focus editor / Shell           | Command+Option+1 / Command+Option+2 |
| Full screen                    | Control+Command+F                   |

On every platform, **Ctrl+Tab** switches files and **Command+,** (macOS) or **Ctrl+,** opens Settings.
On Windows/Linux, **F11** toggles full screen. Arrow keys move between menus, tabs, and view buttons;
Home/End select the first/last file tab. Closing a macOS window keeps PyDE available in the Dock;
**Command+Q** quits after checking for unsaved changes.

## License

[MIT](LICENSE) © 2026 Md. Mahadi Hasan
