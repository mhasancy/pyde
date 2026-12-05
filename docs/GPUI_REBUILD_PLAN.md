# PyDE on GPUI: rebuild plan

Status: approved 2026-12-04. Phases 0 to 7 are done. Phase 8 is in review: it is done when CI is green.
Phase 1 results: [PARITY.md](PARITY.md) and [GPUI_SPIKE.md](GPUI_SPIKE.md).
Phase 1b result: [DESIGN.md](DESIGN.md), the design every later phase builds to.

## Goal

Rebuild PyDE fully in Rust, with a GPUI interface that feels native on each
system, and match the features of `main` on GitHub (the Tauri and React app).

- macOS looks and behaves like a Mac app. Windows looks and behaves like a
  Windows app. Neither borrows the other's controls.
- There are two themes: one Light and one Dark. A "Same as my computer"
  setting picks between those two.
- The app looks at least as polished as `main` v0.3.3 and stays easy for a
  learner. [DESIGN.md](DESIGN.md) is the reference for every screen.

## What we keep, what we replace

| Part | Decision | Why |
| --- | --- | --- |
| `crates/pyde-core` | **Keep** | It has no interface code. It has the runner, debugger protocol, Python discovery, error explainer, analysis, session, settings and process control, with tests. |
| `crates/pyde-core/python/pyde_agent.py` | **Keep** | It is the only Python, and it already reports the facts the explainer needs. |
| `crates/pyde-core/src/theme.rs` | **Cut down** | Remove the Catppuccin flavours and accents. Keep one Light and one Dark palette, plus the contrast checks. |
| `crates/pyde-core/src/syntax.rs` | **Decide in phase 1** | GPUI Kit has its own tree-sitter highlighter. Keep ours only if the editor needs it for the live check or the outline. |
| `crates/pyde-app` (egui) | **Replace** | It is written in egui. We write a new `pyde-app` in GPUI. |
| `main` on GitHub (Tauri) | **Reference only** | It is the feature list and the behaviour to match. No code is copied from TypeScript. |

## The stack

- **GPUI Kit 0.12** (`gpui-kit` crate). It pins a matching GPUI build
  (`gpui-pre 0.3.15`) and gives us the components below. Pin the exact version:
  it is not at 1.0, and its API still changes between releases.
  - `TitleBar`, `WindowBorder`, `AppMenuBar`, native menus
  - Code editor: tree-sitter highlighting, diagnostics, completion, 200K lines
  - `Dock` with resizable, draggable, saved panel layouts
  - `Tab`, `Table`, `Tree`, `VirtualList`, `Plot`, `Setting`, `Notification`,
    `StatusBar`, `Dialog`, `Kbd`, `Tooltip`
  - AccessKit accessibility, and UI tests in headless windows
- Native file pickers and alerts come from GPUI itself (`prompt_for_paths`,
  `prompt_for_new_path`, `window.prompt`), so they are the system's own.
- Rust 1.100 or newer (GPUI needs it), edition 2024.
- One tree-sitter for the whole app: `pyde-core` uses the same version as
  GPUI Kit (0.26 now), because Cargo allows only one in a program.

## Native on each system

| | macOS | Windows 11 | Linux (best effort) |
| --- | --- | --- | --- |
| Window buttons | Real traffic lights on the left, in a transparent title bar | Minimise, Maximise, Close on the right, with Snap Layouts on hover over Maximise | Close buttons on the right, drawn by the app |
| Menus | The global menu bar at the top of the screen. The app menu holds About, Settings (⌘,), Hide and Quit. | The menu sits in the title bar: File, Edit, View, Run, Tools, Help. Settings is under Tools > Options. | Same as Windows |
| Shortcuts | ⌘ and ⌥, Mac names in menus (⌘S, ⇧⌘S) | Ctrl and Alt, Windows names in menus (Ctrl+S) | Same as Windows |
| Window background | System window colour, optional sidebar vibrancy | Mica backdrop where Windows offers it | Plain |
| Font | The system font (SF Pro) for the interface | The system font (Segoe UI Variable) | The system font |
| Dialogs | Sheets attached to the window, buttons in Mac order (Cancel, then OK on the right) | Centred dialogs, buttons in Windows order (OK, then Cancel) | Windows order |
| Settings | A separate Settings window, changes apply at once | An Options dialog with OK and Cancel | Same as Windows |

All of this goes in one module, `pyde-app/src/platform/`, so the rest of the
app never asks "which system is this?" itself.

## Themes

- **Light** and **Dark**, one each, plus **Same as my computer**, which follows
  the system setting and switches live.
- One accent colour, PyDE blue, as in `main`: `#0360c7` in Light and
  `#6db2fe` in Dark. It is checked for contrast in both themes.
- Every colour comes from one set of named tokens: background, surface,
  border, text, muted text, accent, error, warning, success. The editor's
  syntax colours are part of the same set, so the code and the window always
  match.
- Contrast: at least 4.5:1 for text and 3:1 for borders and focus rings. The
  test that checks this exists already in `theme.rs`.

## Features to match (from `main`)

- **Editor:** tabs, Python highlighting, live check (underline mistakes before
  running), find and replace (with regular expressions and whole word), go to
  line, comment toggle, indent, completion, unsaved-changes guard, reopen last
  session.
- **Run:** Run (F5), Output panel with typed input, end-of-file (Ctrl+D) and
  answer history, Shell tab (`>>>`), Run in terminal, program arguments.
- **Debugger:** Debug (Ctrl+F5 / Shift+F5), step over, into, out (F6, F7, F8),
  run to line, continue, stop, the current line highlighted in the editor.
- **Assistant:** the plain-English error explanation, with the values involved,
  and the optional local tutor (Ollama).
- **Views dock:** Assistant, Files, Outline, Program tree, TODO, Notes,
  Exception, Stack, Variables, Heap, Object inspector, Program arguments,
  Plotter.
- **Menus:** File, Edit, View, Run, Tools, Help. Tools has Manage packages
  (pip), Configure interpreter and Run in terminal. Help has help, version
  history, bug report (pre-filled GitHub issue), About and the update check.
- **Files:** open, save, save as, save all, recent files, print, open a file
  named on the command line, `.py` file association.

Phase 1 writes the exact list into `docs/PARITY.md`, one line per feature,
each marked "in core", "core needs work" or "missing".

## Phases

Each phase ends with `cargo fmt`, `cargo clippy` and `cargo test --workspace`
passing, a `code-review` pass, and a commit on the `gpui-rebuild` branch.

### Phase 0: put the code under git

- Clone `mhasancy/pyde`, check out `rust-rewrite`, and make the
  `gpui-rebuild` branch from it. Move this working copy's files over it, so
  `V:\projects\pyde-rust` becomes a real git checkout.
- Done when: `git status` is clean and the core tests pass.

### Phase 1: audit and spike

- Write `docs/PARITY.md` from `main`.
- Build a throwaway window with GPUI Kit on Windows: our title bar, menu, Mica,
  Snap Layouts, light and dark switching, one editor with Python highlighting.
- Check the editor can do what we need: gutter markers for the live check and
  the debugger line, a highlighted current line, read-only ranges, find and
  replace, completion hooks. List each gap with a workaround.
- Decide what happens to `syntax.rs`.
- Done when: the spike runs, and `PARITY.md` and the editor gap list are written.

### Phase 1b: design foundation (done)

Added after the first spike looked plain next to `main`. Design moved from the
end of the plan to the start.

- `spike/gpui/themes/pyde.json` (now `crates/pyde-app/themes/pyde.json`):
  PyDE Light and PyDE Dark, with `main`'s
  colours, code colours and radii.
- `spike/gpui/src/mock.rs`: a still picture of the whole workspace, built to
  `main`'s layout, captured next to `main`'s own screenshots.
- [DESIGN.md](DESIGN.md): the design system that phases 3 to 7 follow.

### Phase 2: core clean-up (done)

- Cut `theme.rs` down to Light and Dark, with the token names above.
- Read old settings files and move users to the new theme setting.
- Add what the audit found missing in the core.
- Done when: the core has tests for each change and no knowledge of egui.

### Phase 3: app shell (done)

- Replace `pyde-app` with the GPUI app: window, the `platform` module, title bar,
  menus, shortcuts, status bar, theme switching, Settings or Options.
- Start from the mock: its themes, its layout and its small parts (Run
  capsule, icon buttons, segmented control, chips) become shared components.
- Bundle JetBrains Mono, and turn ligatures off in the editor too.
- Done when: the empty app opens on Windows with a native look, matches the
  mock's screenshots, every menu item is present (disabled if not built yet),
  and keyboard focus is always visible.
- Result: `crates/pyde-app` is the GPUI app and the egui app is gone.
  Screenshots: `docs/screenshots/app-windows-*.png`. Headless window tests in
  `crates/pyde-app/tests/shell.rs` cover the themes, text size, the
  Assistant toggle, About and Options. Not yet checked: a Mac, and the Snap
  Layouts flyout over Maximise.

### Phase 4: editor and files (done)

- Editor tabs, live check, find and replace, go to line, edit commands,
  completion, session restore, unsaved-changes guard, recent files, print.
- Done when: a learner can open, edit, check and save files, and close the app
  without losing work.
- Result: the File and Edit menus work, except Clear Shell (phase 5). New
  core modules: `complete` (names and signatures), `edit` (comment and tab
  line commands), `search` (find with whole words and regular expressions)
  and `print` (the program as a coloured HTML page that the browser prints).
  Headless tests in `crates/pyde-app/tests/files.rs` cover opening, saving,
  Save As, closing with unsaved changes, the live check, comments, Go to Line,
  find and Replace All. Screenshots: `docs/screenshots/app-windows-editor-*.png`.
  Not yet checked: Print on a Mac, and the completion list against a real
  Python helper in the running app.

### Phase 5: run, debug, assistant (done)

- Output panel with input, Shell, Run in terminal, program arguments, the debug
  bar, the current-line marker, and the Assistant panel with the explainer and
  the local tutor.
- Done when: every example in `examples/` runs, debugs and explains the same
  way as on `main`.
- Result: the Run menu works, except Record Values, Visualize and Configure
  Interpreter (phase 6). The Output panel takes typed answers, Ctrl+D for
  end of input, and Up and Down for earlier answers. The Shell is its own
  `>>>` process, started when it is first shown. The debug bar matches
  `main`: where the program waits, the values the line uses, and how Python
  works the line out. Main's shortcuts are kept (Ctrl+F8 Run to Line,
  Ctrl+F12 Continue, Ctrl+T Run in a Terminal Window off the Mac). One
  addition: Step Over or Step Into with nothing running starts Debug
  Slowly. The runner already passes program arguments; the view to type them
  is phase 6 with the other views. Headless tests in
  `crates/pyde-app/tests/run.rs` run both examples, answer `input()`, stop a
  program, use the Shell, and step through the debugger with a real Python.
  Screenshots: `docs/screenshots/app-windows-{error,debug}-*.png`. Not yet
  checked: the local tutor against a running Ollama, and a Mac.

### Phase 6: views and tools (done)

- The views dock and its 13 views. Manage packages, Configure interpreter,
  help, version history, bug report, About, update check.
- Done when: every line of `PARITY.md` is marked done.
- Result: every line marked phase 6 is done. The views sit on a rail beside
  the editor, or below it when swapped with Output. Record Values, Visualize,
  Configure Interpreter, Manage Packages, the system shell, the program
  folder, Help, Version History and Send Feedback work. Check for Updates and
  opening files from Explorer stay in phase 8. Headless tests are in
  `crates/pyde-app/tests/views.rs`. Screenshots:
  `docs/screenshots/app-windows-views-*.png`. Not yet checked: installing a
  package, the email and WhatsApp links, opening the system shell and the
  program folder, and a Mac. Panels cannot be resized by dragging yet.

### Phase 7: polish pass (done)

The design itself is set in phase 1b, and every phase builds to it. This
phase checks the finished app against it.

- Run the `impeccable` skill as a design critique of screenshots, against this
  plan's platform table. GPUI Kit is not its home ground, so we use it for
  judgement, not for code.
- Spacing, type scale, empty states, motion that respects "reduce motion",
  screen reader names, keyboard order.
- Done when: the critique's material findings are fixed, in both themes.
- Result: the critique scored the app 29 of 40 and found 11 problems; all
  are fixed. Choosing Shell or Output moves the keys there, so typing never
  lands in the program by mistake. Output and Shell lines are drawn in the
  code font, so a traceback's `^^^` sits under the right characters. Every
  icon-only button has a name a screen reader can say. While a program waits
  for `input()`, the answer box is outlined in the accent, the status bar
  says "Waiting for your answer", and the Assistant says what to do. Its
  spinner stands still when the system asks for less motion (read from
  Windows, macOS and GNOME at start-up). Error titles show code as code, the
  "Learn more" link wraps, the Options title has room, sizes read "15 px"
  everywhere, the run note says "Stopped with an error" instead of an exit
  code, the starter program has no exclamation marks, and dark menus sit a
  step lighter than the chrome. Screenshots:
  `docs/screenshots/app-windows-{error,input,shell,menu,options}-*.png`.
- File tabs expose their names, selection and unsaved changes. From the
  editor, Ctrl+Tab and Ctrl+Shift+Tab switch files. With a tab focused,
  the arrow keys move between tabs and Enter opens the file for editing.
  Windows UI Automation found three named file tabs, read the selection and
  selected another file in both Light and Dark. A full screen-reader
  walkthrough and a Mac check are still open.
- A second pass gave the app the feel of a current professional app (the
  request: "like WhatsApp, Claude, ChatGPT"). The type scale grew one step
  (body 14, labels 13, small 12, titles 18) on a 21 px prose line; the title
  band, tab strip, Output header and view headers share one 42 px height;
  icon buttons grew to 32 px. The answer box became a rounded composer with
  a round send button, outlined in the accent while a program waits. The
  side panel takes at most 42 % of the window. Empty states lead with a
  tinted icon and a calm title ("Run your program", "Your program
  finished"). The interface font is the system's own on all three systems:
  DirectWrite and Core Text resolve `.SystemUIFont`, and Linux resolves the
  desktop's `system-ui` through fontconfig. The live check now accepts every
  built-in name, including the exceptions and `__name__`-style names, so it
  no longer underlines correct code. `examples/check_desktop.rs` opens a
  real window, checks both themes and the file tabs, and saves screenshots;
  CI can run it on each system's own renderer. DESIGN.md and the two
  reference screenshots (`app-windows-{light,dark}.png`) show the new look.

### Phase 8: packaging and release

- Windows installer with the `.py` file association and the app icon.
- macOS `.app` and `.dmg`, built in GitHub Actions on a Mac runner.
- A CI matrix: Windows, macOS, Linux build and test.
- Done when: CI is green on all three and the Windows installer works here.

## Which model and effort to use

Switch with `/model` in the message box and the effort control in the app.

| Phase | Model | Effort | Why |
| --- | --- | --- | --- |
| 0. Git setup | Sonnet 5.5 | low | Mechanical |
| 1. Audit and spike | Opus 5.5 | xhigh | Decisions here shape everything after |
| 2. Core clean-up | Sonnet 5.5 | high | Well-defined changes with tests |
| 3. App shell | Opus 5.5 | high | Platform details, new framework |
| 4. Editor and files | Opus 5.5 | xhigh | The hardest and most-used part |
| 5. Run, debug, assistant | Opus 5.5 | high | Concurrency and process control |
| 6. Views and tools | Sonnet 5.5 | high | Many similar screens on a settled pattern |
| 7. Polish pass | Opus 5.5 | high | Judgement and taste |
| 8. Packaging and CI | Sonnet 5.5 | medium | Configuration |
| Reviews after each phase | Sonnet 5.5 | medium | `code-review` skill; use Opus 5.5 high for phases 4 and 5 |

## Risks

- **macOS cannot be checked from this Windows PC.** CI can prove it builds, but
  only a Mac shows whether it looks right. Plan for a Mac check before release.
- **GPUI Kit changes often.** Pin the version, and upgrade on purpose, one
  release at a time.
- **Editor gaps.** If the editor lacks gutter markers or read-only ranges, we
  add them through `gpui-base`, which is costlier. Phase 1 finds this out early.
- **Learner code is not sandboxed.** This is unchanged from today, and is out of
  scope for this plan.

## Decisions (confirmed 2026-12-04)

1. Keep "Same as my computer" as a third choice, next to Light and Dark.
2. One fixed accent colour, PyDE blue, as in `main`. There is no accent
   picker. (Changed from teal on 2026-12-04, to keep `main`'s look.)
3. Linux stays "best effort": built and tested in CI, not polished.
4. The old egui app is deleted in phase 3, not kept alongside.
