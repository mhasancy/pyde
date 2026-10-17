# PyDE task list

This is a living checklist. The rule for everyone working on this repo:
before starting work, add the tasks you are about to do here. Tick each one as soon as it is finished,
and add newly discovered tasks as they appear. See `AGENTS.md`.

Legend: `[x]` done · `[ ]` to do · `[~]` started / partial

## Phase 0: Scaffold

- [x] Frontend toolchain: Vite+ (`vp`) + React 19 + TypeScript + Tailwind CSS v4
- [x] shadcn/ui set up (`components.json`, `@/` alias, base components)
- [x] Catppuccin themes: Latte, Frappé, Macchiato, Mocha + all 14 accents, UI and editor
- [x] App shell: toolbar, editor / output / assistant panels, status bar, About dialog with author info
- [x] CodeMirror 6 Python editor with error-line highlight and shortcuts
- [x] Tauri 2 desktop shell (`src-tauri/`) with icons and capabilities
- [x] Rust process runner: run / stream output / stdin / stop (kills the process tree)
- [x] Python discovery (`PYDE_PYTHON`, `py -3`, `python3`, `python`), version ≥ 3.10
- [x] Python runner script that writes a structured error report (JSON)
- [x] Rule-based beginner error explainer (TypeScript) with tests (45+ rules, real-Python fixtures)
- [x] Optional local model help via Ollama (off until Ollama is installed and the learner presses Ask)
- [x] Open / Save / Save As for `.py` files
- [x] Tests: Vitest (frontend logic), unittest (Python runner), cargo test (Rust)
- [~] CI workflow (web, Python matrix, Rust on Linux/Windows/macOS) and draft release workflow. The
  release workflow hasn't been run yet; run it once from the Actions tab and check the installers.
- [x] Docs: README, AGENTS.md (handoff rules), ARCHITECTURE, ERROR_EXPLAINER
- [x] Checked end to end in the real window (Linux, Xvfb): run, input, error explanation, stop, themes, About

## Phase 1: MVP polish (next up)

- [ ] Interactive Python shell (REPL) tab next to Output, sharing the same backend process model
- [ ] Settings dialog: Python interpreter path, editor font size, tab size, local model
      (`src/lib/settings.ts` already stores `pythonPath` and `localModel`; only the UI is missing)
- [ ] Persist settings with `@tauri-apps/plugin-store` instead of `localStorage`
- [ ] Multiple editor tabs + "unsaved changes" prompt on window close (`onCloseRequested`)
- [ ] Recent files list
- [ ] Bundle a standalone CPython (python-build-standalone via `uv`) so no install is needed
- [ ] Pre-warm the next Python process while idle, so Run starts instantly
- [ ] Virtualize the output view for very large outputs
- [ ] Support `\r` (carriage return) progress output in the Output panel (overwrite the line)
- [ ] Inline input in the output panel (type where the prompt is, like Thonny) instead of a separate box
- [ ] Hide the window until the first paint (`visible: false` + show) so Latte users don't see a dark flash
- [ ] More error rules (see `docs/ERROR_EXPLAINER.md` → "Wanted rules")
- [ ] Explain exceptions raised in background threads (`threading.excepthook` in the runner)
- [ ] Verify release builds on real Windows, macOS and Linux machines

## Phase 2: Learning tools

- [ ] Debugger using `sys.monitoring` (Python 3.12+), with `sys.settrace` fallback: step over / into / out
- [ ] Variables panel (live while debugging, snapshot after a crash; the data is already in the report)
- [ ] Step-through expression evaluation (Thonny-style)
- [ ] Package manager UI backed by `uv pip`
- [ ] Live linting with `ruff` and autocomplete (jedi or a language server)
- [ ] "Learn more" links from explanations to lessons

## Phase 3: Later

- [ ] Time-travel (rewind) debugging and a memory/heap visualizer
- [ ] Code signing / notarization for Windows and macOS installers
- [ ] Auto-update (`@tauri-apps/plugin-updater`)
- [ ] Translations of explanations (e.g. Bangla)
