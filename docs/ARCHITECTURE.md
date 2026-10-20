# PyDE architecture

```
┌──────────────────────── Tauri window (system web view) ────────────────────────┐
│  React UI (src/)                                                               │
│   Title bar · CodeMirror tabs · Output/Shell · Views dock · Status bar         │
│        │                                   ▲                                   │
│        │ backend.run(request, onEvent)     │ RunEvent stream (Tauri Channel)   │
│        ▼                                   │                                   │
│  src/lib/backend  ── the only place that calls Tauri (`invoke`, plugins)       │
└────────┬───────────────────────────────────┴───────────────────────────────────┘
         │ Tauri commands (IPC)
┌────────▼──────────────────────── Rust (src-tauri/src) ─────────────────────────┐
│  python.rs  find + cache an interpreter (settings → PYDE_PYTHON → bundled →    │
│             py/python3/python) · pip list                                      │
│  runner.rs  one process per Run · stdin/stdout/stderr pipes · Stop = kill tree │
│             warm spare process · debugger socket · --tool checks · Shell (REPL)│
│  process.rs kill tree, die-with-parent, bounded probes   utf8.rs  stream decode│
│  terminal.rs Run in terminal · system shell · pip install/uninstall windows    │
│  files.rs   read / atomic save / rename / list    ai.rs  local Ollama (local)  │
└────────┬───────────────────────────────────────────────────────────────────────┘
         │ spawn: python -u -X utf8 pyde_runner.py --report R.json -- script.py
┌────────▼──────────────────── Python process (python/) ─────────────────────────┐
│  pyde_runner.py  runs the learner's script as __main__, prints the normal      │
│                  traceback, and on a crash writes a JSON error report; also    │
│                  the debugger/trace, the Shell (--repl) and --tool checks      │
└────────────────────────────────────────────────────────────────────────────────┘
```

## What happens when the learner presses Run

1. `App.tsx` builds a `RunRequest`. A saved file is saved first and run from its own folder, like Thonny
   does. An unsaved document is sent as `code` with the display name `untitled.py`; code over 5 MB is
   refused before anything is written, like opening a file.
2. `desktopBackend.run` opens a Tauri `Channel` and invokes `run_program`.
3. `run_program` (Rust, on a blocking thread):
   - resolves Python through `PythonCache` (probed once, then cached);
   - `prepare` creates a per-run temp folder (`<tmp>/pyde-<version>-<random>-<pid>/run-<id>/`) and writes unsaved code there. The instance folder is created exclusively, with owner-only permissions on Unix;
   - spawns Python with the embedded runner script. The child gets its own process group (Unix) or a
     hidden console (Windows), so `kill_tree` can stop it and anything it started; it also dies with
     PyDE itself (Windows job object, Linux `PR_SET_PDEATHSIG`). Linux spawns run on one thread that stays alive for the app, so a completed background task cannot kill Python. Stale `pyde-*` folders are
     swept at startup;
   - starts two reader threads (stdout/stderr) feeding a forwarder thread that batches output roughly
     every 16 ms, up to 64 KB per event. Both readers share a 4 MiB text allowance before enqueueing,
     so a slow UI cannot grow an unlimited output queue. After the allowance they keep draining and
     discarding output, so Python never blocks on the UI; queue metadata adds to the text budget;
   - a waiter thread reaps the process, reads `report.json`, deletes the run folder, and sends `Exited`.
4. The UI appends output (`output-buffer.ts` keeps at most ~400k characters and 2,000 line breaks,
   with a visible notice when older output is hidden). Typed input is echoed
   and written to stdin, and <kbd>Ctrl</kbd>+<kbd>D</kbd> closes stdin.
5. On `Exited` with a report, `explainError(report)` picks the first matching rule. The Assistant panel
   shows the explanation, and the editor highlights the error line while the code is unchanged.

## The error report

`pyde_runner.py` compiles the script itself, so syntax errors are reported too, and runs it in a fresh
`__main__` module. On an exception it:

- prints the normal traceback with the runner's own frames removed;
- writes facts as JSON (`ErrorReport` in `src/features/assistant/explain/types.ts`): type, message,
  line/column, source line, frames, values of the variables named on the error line, the innermost
  learner frame's variables, and type-specific `details`: spelling suggestion (`difflib` over names in
  scope / attributes / files), dict keys, the recursing function, a learner file that hides a stdlib
  module (`random.py`), the working directory for missing files, and the line before a syntax error.

Wording is deliberately **not** produced in Python. The TypeScript rules in
`src/features/assistant/explain/rules.ts` turn facts into beginner-friendly text. They're tested against
real reports (`fixtures.json`, generated by `python/tools/make_explainer_fixtures.py`).

## Debugger, Shell and views

- **Debugger.** `--debug nice|fast` uses `sys.monitoring` on Python 3.12+ and `bdb` before. The runner
  opens a localhost socket back to Rust; pauses arrive as `@PYDE…` lines that Rust filters out of the
  output, and step commands (`debug_command`) go back over the same socket. `--trace` records names and
  values per line for the Bird's eye view, then disables callbacks at 500 records. Value previews
  inspect only bounded portions of exact builtins; custom objects and container subclasses are opaque,
  so gathering variables does not invoke their representation, iteration, or length methods.
- **Shell.** The Shell tab is `pyde_runner.py --repl` (`code.InteractiveConsole`) with its own
  `useRunner`, so it is a separate process from Run.
- **Views dock.** `src/features/views/` holds Thonny's views (Files, Outline, Program tree, TODO,
  Notes, Exception, Stack, Variables, Heap, Object inspector, Program arguments, Plotter). Most read
  the last `ErrorReport`, the `--globals` snapshot sent with `Exited`, or the open document text.
- **Editor checks.** The live check and standard-library completions call `pyde_runner.py --tool`
  through `python_tool_request`; code is only parsed, never run.

## Theming

The learner picks Light, Dark or System (follows the OS live). Neutral macOS light/dark
surfaces with a blue accent are the defaults. PyLabs and every Catppuccin flavor remain available, and
saved choices are preserved. Custom surface palettes reuse Latte/Mocha syntax colors; PyLabs also keeps
its brand teal accent. `src/features/theme/themes.ts` maps a flavor + accent onto the shadcn/ui CSS variables
(`--background`, `--primary`, …). It also exposes every palette color as `--ctp-<name>`, available in
Tailwind as `text-ctp-red`, `bg-ctp-green/10`, and so on. `applyTheme` runs before React renders and
on every change, and toggles the `.dark` class for dark flavors. The editor uses
`catppuccin-editor-theme.ts`, which follows the Catppuccin style guide and is reconfigured through a
CodeMirror `Compartment` without recreating the editor.

The editor follows the [Catppuccin code editor guide](https://github.com/catppuccin/catppuccin/blob/main/docs/style-guide.md#code-editors):
Lavender active line numbers, Text at 10% opacity for the current line, and Teal/Red search matches.
Syntax adjusts toward black/white only as needed for 4.5:1 contrast on the editor and current line,
preserving palette hues instead of mixing them toward gray. It uses Blue properties, Yellow annotations and Maroon parameter
declarations. `python-language.ts` adds the missing declaration tags while preserving Python completion,
folding and indentation support. This is syntax-based coloring: bare default names share the parameter
tag, and builtins, parameter references and inferred types are not resolved semantically.

Text accents, muted labels, syntax colors, and Run/Stop labels meet a 4.5:1 contrast floor across all
120 flavor/accent combinations. Palette swatches keep their original colors. Interface size (100–200%)
scales the app chrome through the root font size; the editor and output share a separate text-size setting.
Controls, menus, dialogs, notifications and CodeMirror completion/search UI share surface and type tokens.
Motion uses shared timing tokens: 120 ms for control feedback, 180 ms for popovers and content,
220 ms for dialogs, and 140 ms for exits. Menus, submenus, selects, tooltips, dialogs and save sheets
animate both ways. Closing panels remain mounted and inert until their exit finishes; reopening cancels
the pending removal. Closed file tabs remain inert while fading and collapsing, then leave the strip;
keyboard navigation uses only the open documents. Dialog forms live inside Radix's content lifetime so their state resets after the
exit, rather than remounting the dialog at the start of closing. Outgoing menubar content ignores focus
moving into another menu, which otherwise dismisses the next menu during keyboard navigation.
Output and Shell fade newly mounted text segments and follow output with interruptible smooth scrolling;
merged text updates do not restart animations, and printing/typing never waits for motion. Run/Stop shares
one button so state changes transition without replacing the control. Reduced motion removes movement,
uses short fades, and follows output immediately. Native window and system menu animations remain OS-owned.
Reduced transparency
uses opaque surfaces, and increased contrast strengthens field borders.

Settings uses a vertical section sidebar and compact grouped rows. Its container switches to an icon-only
sidebar and stacked controls at narrow widths or larger interface scales. The macOS appearance preset
resets both palettes and the accent together while preserving the selected mode and other settings.

## Desktop windows and workspace

`MenuBar` owns one command list for the in-window Radix menubar and macOS's system menu.
`src/lib/backend/desktop-menu.ts` builds the native menu, uses system editing actions for the focused
text field, and keeps editor-only typing keys out of app-wide accelerators. macOS uses real traffic
lights and an overlay title bar from `tauri.macos.conf.json`. Other platforms use the themed controls;
the green control and F11 toggle full screen. New windows fit the display's work area, borders and scale.

The macOS window configuration requests native regular Liquid Glass, with interactive behavior on macOS 27
and a sidebar material fallback on older systems. Settings copies the main window's material configuration.
The desktop webview supports native materials on macOS and Windows; Windows requests Mica through its
platform configuration. Shared toolbar surfaces are opaque so the editor gutter, file tabs, Output bar
and status bar match exactly across themes. The editor and output are also opaque. Linux uses opaque
themed window surfaces. The gutter separator uses the same border token as the panel bars.
Mica is a Windows material, not an implementation of Apple Liquid Glass. No Apple fonts or additional
material library are bundled. Host file dialogs and window-manager transitions remain platform-owned.

`desktop.rs` opens one nonmodal Settings window and manages application quitting. The main window's
save guard runs before closing or quitting; Cancel and failed saves keep it open. On macOS, an approved
window close stops Python processes and hides the main window; reopening from the Dock brings it back.
Quit exits only after the guard approves it. Windows/Linux close exits the whole app, including Settings.
Choosing Don't Save restores the saved versions in memory and immediately writes the recovery session.

File-tab closes use that same three-choice save sheet. Close All stops on cancellation or an incomplete
save. Tab and window closure recheck the current text after saving, keeping edits made during a slow
write open. The save sheet returns focus to the editor. Package removal uses a shared nested dialog
and returns focus to the invoking button when dismissed.

Preferences stay in localStorage in each webview. Desktop windows also exchange validated settings and
theme values through `pyde:preference-changed`; storage notifications alone are unreliable across
WebView2 environments. A new Settings window requests the main window's current values. Received values
are persisted without broadcasting them again. The browser preview uses ordinary storage events.

`workspace.ts` validates the saved views, active view, and output visibility. `useDefaultLayout` remembers
panel proportions for each set of panel IDs. Output and Shell stay mounted when switching tabs, preserving
input drafts and history. Tab strips, the view toolbar, and menus support keyboard navigation.

The editor keeps one CodeMirror view and caches each open document's state and viewport, preserving undo
and selection across tabs. Closing or discarding a document releases its old editor identity and state.
The top Run/Stop controls always target the script; Shell has its own Stop control. Menu/keyboard Stop
targets the selected Output or Shell tab. An error report reveals Assistant even after a debug pause.

## Local tutor (optional)

`ai.rs` talks to Ollama on `127.0.0.1:11434` (`PYDE_OLLAMA_URL` may choose another loopback address) using `ureq`, without TLS
because traffic stays local. Proxies and redirects are disabled. Cloud-backed models are excluded, and Rust rechecks the selected model's local metadata before sending a prompt. Calls are made from Rust, so the web view's CSP stays strict and Ollama's
CORS settings don't matter. The prompt (`local-model.ts`) asks for an explanation plus one hint, not a
full solution. Nothing happens until the learner has Ollama installed, picks a model in Settings and presses **Ask**.

## Security notes

- The web view loads only bundled assets. CSP: `default-src 'self'`, scripts from self only. Inline
  styles are allowed because CodeMirror and React style attributes need them.
- Capabilities (`src-tauri/capabilities/default.json`): `core:default`, `dialog:default`, `opener:default` and the few `core:window:*` permissions the custom title bar needs (drag, minimize, maximize, close, show, title).
- Settings, recent files and the restored session live in the web view's `localStorage` for now.
- Rust process tests require Python 3.10 or newer; discovery failures fail the suite instead of skipping coverage.
- Learner code is never evaluated in the app process. It runs as a normal child process with the
  learner's own permissions, like running `python script.py` in a terminal. It is **not sandboxed**.
- Installed file associations open `.py` and `.pyw` files for editing through `open_files.rs`:
  command-line paths on Windows/Linux and `RunEvent::Opened` file URLs on macOS wait until the
  frontend drains `take_open_files`. Later macOS opens notify the same listener. Files use the usual
  read-size limit and reuse existing tabs without discarding unsaved edits; opening never runs code.
- File commands read/write paths chosen in the native dialogs (plus rename and folder listing for the Files view). Reads are limited to 5 MB.
- Saves use an exclusively created, unique sibling file before replacing the destination. Existing file permissions are retained.

## Performance notes

- Python discovery is cached, and a runner is started ahead of time (`--wait`) for the chosen
  interpreter, so Run usually costs no process spawn at all; a cold spawn is the fallback.
- Output batching keeps IPC to about 60 messages per second, even for `while True: print(...)`.
- The JavaScript bundle is about 370 KB gzipped (React DOM and CodeMirror are most of it), loaded from local disk.
- The UI paints output once per animation frame, however many events arrive.
- Release builds can ship a standalone CPython (`src-tauri/tauri.bundle-python.conf.json`).
- `python assets/make-icons.py` writes the flat app mark and all desktop icon sizes. Windows uses
  the same embedded icon for the executable, taskbar, shortcuts, and file associations; NSIS uses it
  for its installer and uninstaller too. The macOS document icon is declared in `src-tauri/Info.plist`.
  Windows startup also sets `ICON_BIG` from the executable resource for the full taskbar footprint;
  `build.rs` tracks the ICO so incremental builds replace the embedded artwork too.
- The editor's live check and `math.` completions run `pyde_runner.py --tool` with `-I`: the code is
  only parsed, never run, and only standard-library modules are imported for completions.
- Debugging uses `sys.monitoring` on Python 3.12+ (no cost while running freely) and `bdb` before.

## Known limitations

- Several files open in tabs, one active at a time. The Shell tab is its own Python process; it
  does not share names with the last Run (Thonny does).
- If a program leaves a background child process holding the output pipes, the UI waits up to 2 s
  for output before reporting the exit.
- The release workflow builds unsigned installers. Windows SmartScreen and macOS Gatekeeper will warn.

## Versions and release packaging

`package.json` supplies the app version through `tauri.conf.json`; `src-tauri/Cargo.toml` and the
`pyde` entry in `src-tauri/Cargo.lock` carry the same version. About reads the desktop app version
through the backend. Release tags use `v<version>`. The release workflow checks these values and loads
the matching `docs/releases/v<version>.md` before building.

The four release targets are Windows x64, Linux x64, macOS Apple silicon and macOS Intel. Each build
fetches standalone CPython 3.13 with `uv`, maps `python-runtime/` into the app's `python/` resources,
and builds with `tauri.bundle-python.conf.json`. Ordinary `pnpm app:build` does not fetch or include
Python. Installers are uploaded to a draft release for checking before publication. See
[the release guide](RELEASING.md) for version changes, validation and publication.
