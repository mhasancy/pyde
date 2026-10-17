# PyDE

A fast, friendly Python IDE for beginners and students, inspired by [Thonny](https://thonny.org/).
It runs on Windows, macOS and Linux and works fully offline.

- **Write and run Python.** CodeMirror 6 editor with Python highlighting, Run (<kbd>F5</kbd>) and Stop (<kbd>Shift</kbd>+<kbd>F5</kbd>).
  Programs can ask for `input()`, and Stop always ends runaway loops.
- **Errors explained in plain English.** When a program crashes, the Assistant panel explains what went wrong,
  points at the line, shows the values of the variables involved and gives hints to fix it. It covers 45+ of
  the most common beginner mistakes.
- **Optional local tutor.** If [Ollama](https://ollama.com) is installed, you can ask a local model for a
  longer explanation. It runs on your computer, so your code never leaves it.
- **Modern UI** built with [shadcn/ui](https://ui.shadcn.com), with every [Catppuccin](https://catppuccin.com)
  flavor (Latte, Frappé, Macchiato, Mocha) and all 14 accent colors.
- **Small and fast.** [Tauri 2](https://tauri.app) app (no bundled browser), Rust process management,
  output streamed in batches so even endless `print` loops don't freeze the window.

> Status: early scaffold (v0.1). See [`docs/TASKS.md`](docs/TASKS.md) for what's done and what's next.

| Catppuccin Mocha                                                                     | Catppuccin Latte                                                             |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| ![PyDE explaining a ValueError in the Mocha theme](docs/screenshots/mocha-error.png) | ![The same explanation in the Latte theme](docs/screenshots/latte-error.png) |

## Requirements

| For              | Needs                                                                                                                                                                                         |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Running programs | Python **3.10+** on `PATH` (`py -3`, `python3` or `python`), or `PYDE_PYTHON=/path/to/python`. Bundling Python is planned.                                                                    |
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
    editor/          CodeMirror editor + Catppuccin editor theme
    runner/          run state, output buffer, Output panel
    files/           open / save
    theme/           Catppuccin flavors and accents → shadcn/ui tokens
    about/           About dialog (author info lives in src/config/about.ts)
    workspace/       toolbar and status bar
  lib/backend/       the only bridge to the desktop side (Tauri commands)
  components/ui/     shadcn/ui components
src-tauri/           Rust: process runner, Python discovery, files, local model
python/              pyde_runner.py (runs learner code, writes error reports) + tests
docs/                TASKS (roadmap/checklist), ARCHITECTURE, ERROR_EXPLAINER
```

More detail: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) · adding error explanations:
[`docs/ERROR_EXPLAINER.md`](docs/ERROR_EXPLAINER.md) · contributor rules: [`AGENTS.md`](AGENTS.md).

## Keyboard shortcuts

| Action                      | Shortcut                                                                                                           |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Run                         | <kbd>F5</kbd>                                                                                                      |
| Stop                        | <kbd>Shift</kbd>+<kbd>F5</kbd> or <kbd>Ctrl</kbd>+<kbd>F2</kbd>                                                    |
| New / Open / Save / Save as | <kbd>Ctrl</kbd>+<kbd>N</kbd> / <kbd>O</kbd> / <kbd>S</kbd> / <kbd>Shift</kbd>+<kbd>S</kbd> (<kbd>⌘</kbd> on macOS) |
| Bigger / smaller text       | <kbd>Ctrl</kbd>+<kbd>=</kbd> / <kbd>Ctrl</kbd>+<kbd>-</kbd>                                                        |
| End input (EOF)             | <kbd>Ctrl</kbd>+<kbd>D</kbd> in an empty input box                                                                 |

## Author

**Md. Mahadi Hasan**, Front-End Developer, Narayanganj, Bangladesh.
[GitHub](https://github.com/mhasancy) · [Website](https://mhasan.web.app/)

## License

[MIT](LICENSE) © 2026 Md. Mahadi Hasan
