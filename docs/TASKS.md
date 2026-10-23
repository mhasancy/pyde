# PyDE task list

This is a living checklist. The rule for everyone working on this repo :
before starting work, add the tasks you are about to do here. Tick each one as soon as it is finished,
and add newly discovered tasks as they appear. See `AGENTS.md`.

Legend: `[x]` done · `[ ]` to do · `[~]` started / partial

## Design division completion, October 20, 2026

- [x] Establish the brief and acceptance criteria with visual, copy, and usability reviewers.
- [x] Inspect the current interface and implement the team's concrete findings.
- [~] Verify light/dark themes, keyboard access, scaling, and core learner workflows (browser scaling and editor escape passed; desktop Run/input passed; physical Escape stopped Computer Use before Stop/error/Cancel checks).
- [x] Repeat the team review for the implemented fixes (visual, copy, and scoped usability signed off; remaining full-app acceptance checks recorded in `docs/DESIGN_COMPLETION.md`).
- [x] Run repository quality gates (240 frontend, 71 Python, 55 Rust tests; format/lint/types/build/Clippy passed) and open draft [PR #19](https://github.com/mhasancy/pyde/pull/19) with review evidence.
- [ ] Complete the remaining runtime acceptance checks and take the pull request out of draft.

## Engineering skills setup, October 20, 2026

- [x] Inspect existing tracker conventions, installed triage skill, and domain documentation (GitHub remote, installed triage, existing AGENTS.md, and one application; no prior configuration or domain docs).
- [ ] Confirm the issue tracker and triage labels, then present the configuration draft.
- [ ] Add the agreed agent instructions and configuration files, and create missing tracker labels.
- [ ] Verify the documentation, run required checks, and open a pull request.

## Consistent Mac design across platforms, October 20, 2026

- [x] Create a feature branch and define the implementation scope from the appearance review (`agents/consistent-mac-design`; shared app-owned controls and materials, compact Settings, native Windows material, preserved preferences and accessibility; system file dialogs and OS window animations remain host-owned).
- [x] Refine shared surfaces, typography, controls, menus, sheets, scrolling and motion across all app-owned views.
- [x] Rework Settings hierarchy and provide a complete macOS appearance preset while preserving saved preferences.
- [x] Improve cross-platform window materials and chrome with supported native effects and readable fallbacks.
- [x] Replace native file-tab and package confirmations with the shared app dialogs; test cancellation, failed saves and the explicit package-removal choice.
- [x] Fix review findings: retain edits made during a pending close/save, restore confirmation focus, respect consumed Escape in Settings, and verify Settings at its minimum width/200% (all four fixes scored resolved; confirmation exit text also retained).
- [x] Run required frontend, Python and Rust checks; verify the Windows app in neutral light/dark and Latte/Mocha, including Run, input, Stop, errors and keyboard access (199 frontend, 71 Python, 55 Rust tests; check/build, Rust fmt and Clippy passed).
- [x] Review the complete change and document platform verification limits (review findings resolved; DESIGN.md and its sidecar record the built system; Windows evidence is in MAC_EXPERIENCE.md).
- [x] Open the implementation pull request and confirm every hosted CI job passes ([PR #13](https://github.com/mhasancy/pyde/pull/13); all ten jobs passed across Windows, macOS and Linux).

## Full macOS appearance reassessment, October 20, 2026

- [x] Verify the linked macOS 26.5 open-source distribution and assess whether it supplies reusable Mac UI or Liquid Glass implementation code (release.json confirms macOS 26.5 and 171 component projects; no AppKit/SwiftUI/Liquid Glass implementation project; Chess UI depends on native Mac classes).
- [x] Inspect installed desktop apps through Windows Computer Use for concrete design and interaction references (PyDE workspace/File menu/Look and Editor Settings; Agency Agents workspace/Settings/list scrolling; Antigravity and Notepad main-window appearance).
- [x] Produce a prioritized implementation checklist for preserving the Mac experience across platforms, with verified observations and remaining limits (MAC_APPEARANCE_REASSESSMENT.md; actual Mac behavior and animation timing remain unmeasured).
- [x] Assess the clarified requirement: retain the Mac design, motion, menus, sheets, scrolling, transitions and materials on Windows and Linux as well (current implementation does not meet it; platform gaps recorded in MAC_APPEARANCE_REASSESSMENT.md; native taskbar apps were not exposed by desktop access).
- [x] Review current visual evidence and implementation across typography, controls, themes, motion, and desktop integration against Apple guidance (independent visual/source assessments; detector reported zero findings; browser preview timed out).
- [x] Report whether the complete Mac appearance goal is achieved, separating observed results from macOS device checks (coherent Mac-inspired design; full native fidelity remains unestablished; see MAC_APPEARANCE_REASSESSMENT.md).

## Documentation refresh and first release, October 20, 2026

- [x] Audit completed work, current documentation, screenshots, versions, and hosted CI/release state (PR #10 merged with all ten checks passing; no existing tags or releases; package, Cargo and desktop app already use 0.1.0).
- [x] Update the README and project documentation to match the completed features and verified limits (including learner help, historical review context, dependency scan results and performance limits).
- [x] Refresh screenshots from the current app and document what they show (four Windows Latte/Mocha JPEGs: completed input and real ValueError help; earlier PNG/design captures retained and labelled as historical).
- [x] Prepare matching app/package versions, a changelog, release notes, and a repeatable release workflow (0.1.0; version/tag assertions accept the release and reject a mismatched tag; checksum job added).
- [x] Run all required frontend, Python, and Rust checks and verify the Windows release build (189 frontend, 71 Python, 54 Rust tests; format/lint/types/build and Clippy passed; bundled-Python NSIS installer built, 18.03 MiB).
- [x] Fix release-review findings: keep checksums separate from source assets and reject branch runs or changes to published release assets (new/draft accepted; wrong tag, branch, API failure and published release rejected; checksums verified; follow-up review clear).
- [x] Review and commit the release preparation on a branch, open a pull request, and confirm hosted CI passes ([PR #11](https://github.com/mhasancy/pyde/pull/11), all ten checks passed and merged; v0.1.0 tags the same tested source tree).
- [x] Build the release installers, check the published assets, and publish the verified release ([v0.1.0](https://github.com/mhasancy/pyde/releases/tag/v0.1.0): all four builds and checksum job passed; all nine downloads matched SHA-256 checksums; Mac/Linux runtime architectures and Windows MSI Python payload verified).

## Fix speed and beginner workflow findings, October 20, 2026

- [x] Work on a dedicated fix branch and preserve the review evidence (`agents/speed-review-fixes`).
- [x] Bound output queues without blocking pipe draining or Stop; add a regression test (25 runner tests passed).
- [x] Make value previews safe and bounded, and disable exhausted tracing; add Python regression tests and refresh fixtures if needed (71 Python tests passed; 59 fixtures refreshed).
- [x] Preserve each tab's editor state, undo history, selection, and scroll position; add regression coverage (including closed and discarded tabs; live tab-switch undo passed).
- [x] Separate script and Shell controls and reveal error help after debugging; add regression coverage (live Run with idle Shell, script Stop, Shell loop Stop, and debug crash help passed).
- [x] Profile process-family memory, keep only measured improvements, and record a budget and before/after results (final idle 212.45 MiB; after output/Stop 248.91–249.19 MiB; warm Run median 111.6 ms versus Thonny 240.5 ms; see `SPEED_REVIEW.md` and raw fix samples).
- [x] Limit retained output lines as well as characters, explain hidden output, and repeat the stress memory check (first fix build exceeded the 384 MiB recovery target; 2,000-line retention lowered the measured recovery median from 531.19 to 248.91 MiB).
- [x] Run the required frontend, Python, and Rust checks and exercise the desktop workflows in Latte and Mocha (189 frontend, 71 Python, 54 Rust tests; checks, build, formatting, Clippy; both themes visually checked).
- [x] Rerun the relevant review-team checks and address remaining findings (correctness, performance/reliability, testing, and beginner UX checks are clear).
- [x] Open a pull request for the reviewed fixes ([PR #10](https://github.com/mhasancy/pyde/pull/10)); merged with all ten CI checks passing.

Required handoff gate: every CI job on the pull request must pass.

## Complete review verification, October 20, 2026

- [x] Run the full Python runner suite with working temporary-file and local debugger access (63 passed).
- [x] Run Rust formatting, Clippy, and tests against the current UI build (52 tests passed; no formatting or Clippy errors).
- [x] Check desktop test access and local Thonny availability; measure comparable workflows where possible (isolated PyDE release and Thonny 5.0.0, Python 3.14.6; 20 measured warm Runs per app and three process-family memory snapshots).
- [x] Verify the reported beginner workflow issues in an isolated desktop session where possible (Run/input, ordinary error help, Shell loop Stop, output-loop Stop passed; idle Shell hiding Run, tab-switch undo loss, and hidden error help after debugging reproduced).
- [x] Publish the final review with measured results and any remaining verification limits (`docs/SPEED_REVIEW.md` and `docs/speed-review-2026-10-20.json`; temporary review windows closed).

## Speed and beginner simplicity review, October 20, 2026

- [x] Review the current runner, editor, and startup paths for concrete performance risks.
- [x] Review the beginner workflow and default interface for avoidable complexity.
- [x] Check existing tests and benchmark evidence against the goal of beating Thonny.
- [x] Verify the highest-impact findings and report a prioritized improvement plan (181 frontend, 63 Python, and 52 Rust tests passed; checks, Clippy, UI build, and isolated Windows release checks passed. See `docs/SPEED_REVIEW.md` for the measured comparison and remaining limits).

Follow-up work identified by the review:

- [x] Bound the output reader queue while continuing to drain Python's pipes after the output limit.
- [x] Keep variable previews bounded and avoid calling learner-defined methods when gathering values.
- [x] Preserve undo history and selection for each open editor tab.
- [x] Keep the script's Run and Stop controls usable independently of the selected Shell tab.
- [x] Disable tracing after the 500-record limit instead of continuing to receive callbacks.
- [x] Reveal or clearly signal the Assistant explanation when a program crashes after debugging.
- [x] Set a total-memory budget for student hardware and profile the desktop process family (256 MiB idle / 384 MiB output recovery development targets; reference-machine tests passed; actual student hardware still needs validation).
- [~] Compare release builds with Thonny on the same hardware and Python version: 20 warm Run-key-request-to-program-start samples per app and process-family memory measured; cold/warm application startup, rendered output timing, typing, and Stop latency still need measurements (see `docs/SPEED_REVIEW.md`).
- [ ] Observe beginners completing Run, input, error recovery, loop Stop, and reopening tasks in both apps before claiming easier use.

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
- [x] Rule-based beginner error explainer (TypeScript) with tests (55+ rules, real-Python fixtures)
- [x] Optional local model help via Ollama (off until Ollama is installed and the learner presses Ask)
- [x] Open / Save / Save As for `.py` files
- [x] Tests: Vitest (frontend logic), unittest (Python runner), cargo test (Rust)
- [x] CI workflow: frontend checks, Python 3.10/3.13, and Rust on Linux/Windows/macOS (all ten jobs passed through PR #11).
- [x] Release workflow: four installer targets, bundled Python, matching version/tag checks,
      release notes, published-release protection and checksums. All five jobs passed for v0.1.0 and the release is published.
- [x] Docs: README, AGENTS.md (handoff rules), ARCHITECTURE, ERROR_EXPLAINER
- [x] Docs refresh (Oct 2026): README features/shortcuts/layout, ARCHITECTURE (Shell, debugger, views,
      terminal, limitations)
- [x] Checked end to end in the real window (Linux, Xvfb): run, input, error explanation, stop, themes, About

## Phase 1: MVP polish

- [x] About dialog: drop the "Made by" heading and the job title, link to mahadi.net
- [x] Thonny-style tab strip above the editor showing the open file's name and a close button
- [x] Interactive Python shell (REPL) tab next to Output, sharing the same backend process model
      (runner `--repl` = `code.InteractiveConsole`; its own `useRunner`; Up/Down history; Restart shell)
- [x] Nice fixes from the repo audit: one shared `errorText(error)` helper replaces the nine
      copies (2 local helper dups + 7 inline), the packages dialog fetches `pip list` in one
      place, the `name = value` chip is one shared component (debug bar + bird's-eye trace), and
      the temp-dir sweep also removes very old folder whose pid was reused by a live process.
      Still skipped on purpose — output repaint cap: the buffer already merges each stream into
      one growing text node per event and caps at 400k characters, so each paint touches a
      handful of DOM nodes; add rAF coalescing in `use-runner` only if jank is ever observed.
- [x] Should fixes from the repo audit: Stop tells the UI when the kill itself failed (no more
      silent busy forever) and no longer holds the run-table lock during it; a debugger announce
      split inside the `@PYDE…` prefix can no longer leak to the Shell (bytes held until the
      first newline, unit-tested at every cut); the Files view caps its listing at 500 rows.
- [x] Must fix from the repo audit: give `detect_python`'s probe and `pip list` a hard deadline
      (`bounded_output` in process.rs, stdlib poll + kill) so a broken PATH entry or a hung pip
      can no longer freeze the first Run or the package dialog forever.
- [x] Tools + Help menus (Thonny-parity, checked against thonny/thonny source): Tools — Manage
      packages… (pip list + search filter; Install/Uninstall run pip in its own terminal window,
      package names validated on both sides); Open system shell… (its own console window);
      Open PyDE program folder… (reveal the install folder); Preferences… (theme + font size).
      Help — Help contents (local beginner help dialog, nothing leaves the computer), Version
      history (repository releases page), Report problems (existing bug report dialog), About
      (existing). Skipped honestly like the Pygame items: Manage plug-ins (PyDE has no plug-in
      system) and Open data folder (PyDE settings live in the browser's localStorage for now).
- [x] Run menu, all of it: Configure interpreter… dialog; Run (F5); Debug current script nicer
      (Ctrl+F5, steps into calls) and faster (Shift+F5, module lines only) — stdlib `bdb` in the
      runner, pause events + step commands over a localhost socket, current-line highlight, locals
      in Variables; Bird's eye trace run (records names/values per line, view in the dock);
      Step over/into/out (F6/F7/F8), Resume, Run to cursor (Ctrl+F8); Stop/Interrupt (Ctrl+F2);
      Send EOF (closes stdin); Run in terminal (Ctrl+T, new console). Python Tutor visualizer asks
      for the learner's code over the internet, so it gets a plain-English no-upload notice
      instead: privacy rule. Thonny's Pygame-only items are skipped (no Pygame here).
- [x] Thonny's View views all, in a tabs dock on the right where Assistant used to be: Files
      (folder browser, new `list_files` Rust command), Outline (clickable def/class tree of the open
      file), TODO (TODO/FIXME lines of all open files), Notes (a `<file>.pyde-notes` sidecar),
      Exception (last error's frames, jumpable), Stack (calls on the crash trace), Variables (top
      level values of the last run — runner reports globals at exit, new `--globals` file +
      `exited.variables` event field), Heap (same values, full detail), Object inspector (selected
      variable detail), Program arguments (passed to `sys.argv` through the run request), Plotter
      (sparklines of numeric values across runs). Shell = the Output panel; Help opens the About
      dialog. Run request gains `args?: string[]`.
- [x] View menu: the Thonny View items PyDE can honor — the two panel checkboxes everywhere, plus
      Increase font size (Ctrl++), Decrease font size (Ctrl+-), Focus editor (Alt+E), Focus shell
      (Alt+S). Shell labels the Output panel here.
- [x] Edit menu: undo/redo, clipboard cut/copy/paste, select all, indent/dedent/replace-tabs, comment
      toggles (Ctrl+3, Alt+3/4), Go to line (Ctrl+G), auto-complete + parameter info, Find & Replace
      (Ctrl+F), Clear shell (Ctrl+L). Bound on the editor too, not only from the menu.
- [x] Menu bar (File Edit View Run Tools Help) above the toolbar, matching Thonny's rows. File this
      task: every Thonny File item works — New, Open…, Recent files ▸ (auto-recorded), Close,
      Close all, Save, Save All files, Save as…, Save copy…, Move / rename…, Print…, Exit —
      plus the Ctrl+W / Ctrl+Shift+W / Ctrl+Alt+S / Ctrl+P shortcuts. The other menu labels are
      placeholders until their tasks land.
- [x] View menu: close/reopen the Output ("Shell") and Assistant panels, like Thonny's View items.
      Panels hide/show in place; Output reopens by itself when a program runs.
- [x] Settings dialog (Tools > Settings…): look (light/dark/system, dark flavor, accent), editor
      (font size, tab size 2/4/8, live check on/off), Python path (test and save), local tutor model
- [x] New bug button in the toolbar (bug icon, left of the About/info button): opens a small dialog where
      the learner types the problem, then opens a pre-filled issue on github.com/mhasancy/pyde; the
      learner pastes a screenshot there (GitHub accepts paste). Nothing leaves the app except this text.
- [x] Multiple editor tabs: New file opens another tab, tabs switch and close one by one
- [x] Window title shows the open file's name; the full path appears only in the status bar, and the
      toolbar keeps no copy of it (the tab already shows the name)
- [x] "Unsaved changes" prompt on window close (`onCloseRequested`): Save / Don't save / Cancel
- [x] Clicking anywhere in the Output panel puts the caret back in the running program's answer line
      (clicking used to blur the hidden input, so learners could get stuck without a way to type)
- [x] Keep open files and unsaved code after an unexpected close (session restored on the next start)
- [x] Toolbar: every icon reads the same height (lucide glyphs have different built-in padding)
- [x] Toolbar: theme and About icons sit next to Run instead of the far right
- [x] Window chrome: hide the OS title bar, drag the window from the toolbar, and draw
      minimize / maximize-restore / close at its right end
- [x] Window controls ride the menu-bar row's right end (top-right corner, Windows-style), leaving
      no dead strip between Help and the buttons; the menu row's empty part drags like the toolbar
- [x] Recent files list (File > Recent files, `src/lib/recents.ts`)
- [x] Calmer default look: a new "PyLabs" accent (the py-labs brand teal, #0b6a83 light / #22d3ee dark)
      is the default instead of mauve, with new "PyLabs" light/dark flavors (py-labs slate / near-black
      surfaces and borders on Latte/Mocha code colors) as the default light and dark colors;
      the toolbar keeps only Run/Stop and the theme
      button (New/Open/Save, Report a problem and About stay in the File/Help menus); Assistant panel
      starts narrower with no card border on its status message; Output panel starts shorter.
      Stop's tooltip now shows its real shortcut, Ctrl+F2 (Shift+F5 is the fast debugger)
- [x] macOS look on every platform: one 44px title bar (traffic lights, menus, theme, Run) replaces
      the menu row + toolbar + Windows-style buttons; SF Pro / SF Mono on a Mac (Inter with optical sizing /
      JetBrains Mono elsewhere); 14px traffic lights; 13px body text; frosted menus, selects and tooltips with accent-colored
      highlight; menu shortcuts as ⌘⇧S on a Mac; Safari-style file tabs; segmented Output/Shell
      switch; arrow cursor and non-selectable window chrome
- [x] Per-platform app icon (`python assets/make-icons.py`): full-bleed tile for Windows/Linux,
      Apple-grid squircle with shadow for `icon.icns`; teal tile, white `>_`; .ico has 16–256 px, .icns the full Mac set
- [x] Bundle a standalone CPython (python-build-standalone via `uv`) so no install is needed: the
      release workflow fetches it into `src-tauri/python-runtime` and builds with
      `tauri.bundle-python.conf.json`; discovery tries it right after `PYDE_PYTHON`. All four v0.1.0
      target builds passed. Mac app archives and the Linux Debian package contain the correct Python
      architecture; the Windows MSI includes Python, SSL and its license. Installed Mac/Linux device checks remain open.
- [x] Pre-warm the next Python process while idle, so Run starts instantly (runner `--wait`; one
      warm process per interpreter, started after detection and after each Run)
- [x] Very large output stays smooth: events are painted once per animation frame (`use-runner`),
      on top of the existing 4 MB / 400k-character caps. Full virtualization skipped: the capped
      buffer is a few dozen text nodes.
- [x] Support `\r` (carriage return) progress output in the Output panel (overwrite the line)
- [x] Inline input in the output panel (type where the prompt is, like Thonny) instead of a separate box
- [x] Hide the window until the first paint (`visible: false` + show) so Latte users don't see a dark flash
      (Rust shows it after 4 s if the UI never does)
- [x] VS Code-style theme modes: Light (Latte) / Dark (Frappé, Macchiato or Mocha) / Same as my
      computer (live); the whole UI and the code colors follow. Old saved themes migrate.
- [x] Tab inserts 4 spaces at the cursor instead of indenting the whole line
      (`src/features/editor/tab.ts`; block indenting still happens when lines are selected)
- [x] More error rules: `else if`, keyword as a name, string item assignment, `range(input())`,
      list index not int, `.remove()`/`.index()` not found, math domain, OverflowError,
      IsADirectoryError (more ideas stay in `docs/ERROR_EXPLAINER.md` → "Wanted rules")
- [x] Explain exceptions raised in background threads (`threading.excepthook` in the runner)
- [~] Verify release builds on real Windows, macOS and Linux machines (Windows release/development workflows checked; all target packages built and downloads verified; installed Mac/Linux interactions still need real devices).
- [x] Runner hardening: a second Run in the same tick is ignored instead of leaving an invisible
      orphan process (`use-runner.ts` busy ref)
- [x] Runner hardening: after a hard crash, leftover Python and `pyde-*` temp folders are cleaned up
      (Windows job object, Linux `PR_SET_PDEATHSIG`, sweep at startup)
- [x] Runner: the output buffer tracks its own size and splits long segments, so one event never
      copies the whole tail (`output-buffer.ts`)
- [x] Runner: unsaved code over 5 MB is refused before it is written to disk (`runner.rs` `prepare`)
- [x] Tests: the runner event decisions and the close-guard answer tree moved to pure functions with
      table tests (the ordering paths had none)
- [x] Editor tabs: arrow keys move between tabs, the close button shows only on the selected tab
- [x] Editor tabs: an arrow-key switch keeps focus in the strip; a mouse click still hands it to the
      editor (`code-editor.tsx` no longer steals it)

## Audit, October 2026

- [x] Debugger: Run to cursor crashed the program with `NotImplementedError` (bdb's temporary
      breakpoint needs `do_clear`), never stopped in unsaved code (bdb made the display name
      absolute, so the breakpoint was refused), and Faster mode ran past a target inside a function
- [x] Debugger: tracebacks and the Stack view showed `bdb.py` frames from PyDE's own debugger
- [x] Debugger: a step key pressed while the program runs between pauses no longer queues up and
      skips the next pause
- [x] Linux "Run in terminal" / package install: the terminal flags (`-e`, `--`, `-x`) were never
      passed, so nothing ran; the window now stays open after the command, and shell quoting is
      POSIX-correct (macOS also escapes the AppleScript string)
- [x] Run in terminal, Manage packages: use the detected interpreter instead of a bare `python`
      (missing on most Linux and macOS systems, a Store stub on Windows)
- [x] Output panel: `\r` progress output overwrites the line (the open Phase 1 task)
- [x] Runner: explain exceptions raised in background threads (`threading.excepthook`, the open
      Phase 1 task)

## Phase 2: Learning tools

- [x] Debugger using `sys.monitoring` (Python 3.12+), with `bdb` fallback: step over / into / out;
      Continue switches events off entirely (full speed). The Python tests run both debuggers.
- [x] Variables panel (live while debugging, snapshot after a crash; the data is already in the report)
- [x] Step-through expression evaluation (Thonny-style): each pause shows the line boiling down to
      its value (`10 + price * 2` → `10 + 3 * 2` → `10 + 6` → `16`); calls are never evaluated
- [~] Package manager UI backed by `uv pip` (Tools > Manage packages… works with `pip` today)
- [x] Live check while typing (syntax errors + names never created, from the learner's own Python
      via `pyde_runner.py --tool`, no new dependency) and `math.`-style completions for the
      standard library. CodeMirror already completed keywords, builtins, local names and snippets.
- [x] "Learn more" links from explanations to Python's own documentation (tutorial for syntax,
      exceptions reference for the rest)

## Phase 3: Later

- [ ] Time-travel (rewind) debugging and a memory/heap visualizer
- [ ] Code signing / notarization for Windows and macOS installers
- [ ] Auto-update (`@tauri-apps/plugin-updater`)
- [ ] Translations of explanations (e.g. Bangla)

## Repository knowledge map

- [x] Detect supported files and build the repository knowledge graph.
- [x] Check graph integrity and export the interactive map and report (integrity limits recorded).

## Complete code review, October 19, 2026

- [x] Review tests and implementation across frontend, Rust backend, Python runner, and configuration.
- [x] Run available quality checks and verify actionable findings.
- [x] Report prioritized findings and verification limits.

## Review fixes and verification, October 19, 2026

- [x] Fix Python preview side effects and per-frame trace recording with regression tests.
- [x] Fix blocking stdin, output flush timing, pip errors, and local-only tutor requests with tests.
- [x] Fix document IDs, Save As ownership, Shell Stop, navigation, and note draft retention.
- [x] Run quality gates and dependency vulnerability scans.
- [x] Exercise the Windows desktop and assess Linux/macOS verification availability (Windows smoke and Linux Python passed; full Linux/macOS desktop checks unavailable locally).

## Main branch review team, October 19, 2026

- [x] Verify the remote main revision and prepare an isolated review snapshot (ec6334e).
- [x] Run the eleven focused reviewers against the same main revision.
- [x] Run available checks and reproduce actionable findings (all standard Windows gates passed; focused checks reproduced document, debugger, save-link, tutor-proxy, and Linux process-lifetime failures).
- [x] Deduplicate and report prioritized findings with verification limits (20 findings; report saved separately from the source tree).

## Fix all main review findings, October 19, 2026

- [x] 1. Fix debugger event serialization and test the IPC contract.
- [x] 2. Verify local tutor endpoints, proxy bypass, redirects, and explicit model selection.
- [x] 3. Save through an exclusively created temporary file and test linked-path protection.
- [x] 4. Verify input, EOF, and Stop run outside the UI thread.
- [x] 5. Keep Linux Python children alive until the app exits, including warm runners.
- [x] 6. Verify Shell interruption targets the active process.
- [x] 7. Verify fresh editor identities when the final tab closes.
- [x] 8. Verify note drafts survive file and view navigation.
- [x] 9. Verify debugger previews cannot execute learner-defined methods.
- [x] 10. Keep fallback error reports complete and safe for the UI.
- [x] 11. Verify Save As, Save Copy, and rename destination ownership.
- [x] 12. Fix folder entry serialization and test the IPC contract.
- [x] 13. Use private, uniquely created instance directories on Unix.
- [x] 14. Verify output flushes on a deadline during continuous output.
- [x] 15. Verify trace records use the originating frame.
- [x] 16. Verify document and runtime view navigation.
- [x] 17. Verify readable pip failures, including Unicode text.
- [x] 18. Fail Rust integration tests when Python discovery is broken in CI.
- [x] 19. Honor the macOS modifier for the Debug shortcut.
- [x] 20. Route package confirmation through the backend interface.
- [x] Run all required quality gates and regenerate error-report fixtures.
- [~] Exercise the desktop workflows in Latte and Mocha; record platform limits (current Run/input passed in an isolated profile; remaining manual checks blocked by the desktop helper after recovery failed).
- [x] Rerun relevant focused reviewers and address remaining findings.
- [x] Reject Ollama cloud aliases before sending prompts, prevent metaclass preview side effects, and reap discarded warm processes.
- [x] Commit the completed fixes on the branch and open pull request #4.
- [x] Confirm the hosted Linux, Windows, and macOS checks pass (all 10 CI jobs passed).

## Flat app icon and file associations, October 19, 2026

- [x] Replace the glossy app icon with a flat mark that stays clear at taskbar sizes.
- [x] Regenerate and verify the Windows, macOS, Linux, and in-app icon assets (ICO 16–256 px, full ICNS set, all 15 PNGs, and matching SVG/favicon).
- [x] Connect Python file associations to the same icon and open associated files in the editor (Windows paths, macOS file URLs, preserved unsaved edits, and readable file errors).
- [x] Run the required checks (155 frontend, 63 Python, and 49 Rust tests; format/lint/types, UI build, and Clippy).
- [x] Verify the Windows desktop (file tabs, input, loop Stop, error explanation, Latte and Mocha) and build/check the NSIS installer; macOS/Linux desktop appearance and installed associations were not manually tested.
- [x] Open pull request #5, based on the pending review-fixes branch; all 10 hosted CI checks passed.

## Windows taskbar icon size, October 19, 2026

- [x] Investigate icon sizes and try a larger white mark (reverted below: the user wants the whole tile enlarged, with the original `>_` proportions).
- [x] Verify the experimental build in Latte and Mocha; Run, input, loop Stop, and error explanation passed. The original artwork is restored and rechecked below.
- [x] Run all required checks (155 frontend, 63 Python, 49 Rust tests; format/lint/types, UI build, and Clippy).
- [x] Fix incremental Windows builds reusing an older embedded icon after the ICO changes (`build.rs` now tracks `icons/icon.ico`).
- [x] Verify the resource-tracking fix from fresh executable and installer file paths; the requested artwork restoration and final verification follow below.

## Taskbar footprint correction, October 19, 2026

- [x] Restore the previous white `>_` proportions, as requested.
- [x] Compare the whole running taskbar icon with Claude and WhatsApp: all three tiles fill the same taskbar footprint. Windows startup now sets the previously missing `ICON_BIG` slot from the embedded ICO; a real-window test checks both dimensions against the system icon size.
- [x] Verify the rebuilt Windows executable and NSIS installer from fresh file paths: both have the full 32px tile and the original symbol pixels. All required checks passed (155 frontend, 63 Python, 50 Rust tests, formatting, lint/types, UI build, and Clippy).
- [x] Open follow-up pull request #6 against main; all 10 hosted Windows, macOS, and Linux checks passed. Icon-loading errors are logged without blocking the editor from opening.

## macOS experience audit, October 19, 2026

- [x] Inspect typography, window chrome, controls, motion, accessibility, and desktop integration against macOS guidance (including contrast calculations for all 90 flavor/accent combinations).
- [x] Inspect the running interface in light and dark themes and record runtime verification limits (the initial audit could not access the live app; the implementation pass below verified the Windows window and isolated browser previews).
- [x] Report the current strengths and prioritize the gaps that prevent a convincing Mac app experience (window/menu behavior, shortcuts, motion preferences, contrast, keyboard access, and visual consistency).

## Complete the Mac app experience, October 19, 2026

- [x] Define the implementation scope and work on a dedicated feature branch (`agents/mac-app-experience`).
- [x] Make every theme readable, scale the interface and output, and apply consistent accessible motion and materials (all 90 theme combinations checked; interface scaling 100–200%; frontend checks, 158 tests, and build passed).
- [x] Complete desktop menu and keyboard behavior, replace inconsistent icons, and update learner help.
- [x] Remember the workspace arrangement and finish keyboard navigation for tabs and views.
- [x] Add native macOS menus, window controls, Settings presentation, and window lifecycle behavior while keeping the backend contracts in sync (native macOS device checks remain documented in `docs/MAC_EXPERIENCE.md`).
- [x] Fit new windows to the monitor's work area, including window borders and display scaling (the desktop check found the status bar below the taskbar at the original 800px height; normal minimum sizes now shrink when necessary on scaled displays).
- [x] Honor Don't Save when closing the window so discarded edits do not return from the recovery session.
- [x] Synchronize Settings and themes explicitly across desktop windows (the live WebView check found that storage events alone did not update the main window; theme, interface size, and editor text changes now update both windows).
- [x] Keep keyboard focus in the Output/Shell tab strip when using arrow keys, while preserving unfinished input (verified against a running Python Shell).
- [x] Run all required checks and exercise Run, input, Stop, errors, themes, keyboard access, and reduced motion in the app where available (180 frontend, 63 Python, and 51 Rust tests; Windows desktop plus Latte/Mocha browser checks at 100% and 200%).
- [x] Review the final changes, update documentation, and open pull request #7 with visual and test evidence.
- [x] Preserve automatic system appearance for native window chrome when Same as my computer is selected (clears Tauri's explicit theme override; browser light/dark changes verified).
- [x] Verify the hosted Windows, macOS, and Linux CI checks (all 10 jobs passed on pull request #7).

## Golden Gate design review, October 20, 2026

- [x] Compare the current UI, fonts, controls, materials, and desktop behavior with Apple's macOS 27 guidance (native desktop foundations are present; custom controls, materials, dialogs, and motion remain approximations).
- [x] Inspect the available light/dark screenshots against the current source and record runtime limits (the browser preview timed out; live animations and native macOS interactions could not be verified).
- [x] Report whether the complete design goal is achieved, with concrete remaining gaps (Mac-inspired appearance is established; an exact macOS 27.0.1 match is not established).

## Golden Gate design implementation, October 20, 2026

- [x] Establish shared macOS surface, control, typography, and motion tokens while retaining readable learner text and existing theme choices (181 frontend tests passed; contrast checks now cover all 120 palette/accent combinations).
- [x] Apply the design consistently to buttons, fields, tabs, menus, popovers, tooltips, notifications, and window/workspace surfaces.
- [x] Complete Mac-style dialog, sheet, alert, and Settings presentation across their callers without weakening save protection or keyboard access (live Cancel via Enter preserved both unsaved files; Settings keyboard navigation and field focus verified).
- [x] Integrate supported native macOS materials and preserve accessible fallbacks on other platforms and older macOS versions (native Liquid Glass and older-system fallback configured for main/Settings; actual Mac rendering remains a device check).
- [x] Match the editor's completion popover and search controls, plus secondary view fields, to the shared design.
- [x] Run all required checks and verify light/dark appearance, keyboard access, Run, input, Stop, and errors (181 frontend, 63 Python, 52 Rust tests; all format/lint/type/build checks passed; Windows desktop, Latte/Mocha and 200% Settings verified; OS accessibility toggles and real Mac materials remain device checks).
- [x] Review the final diff, document platform limits, and open pull request #8 (all 10 hosted Windows, macOS, and Linux CI jobs passed).

## Catppuccin editor style guide, October 20, 2026

- [x] Unify all shared toolbar surfaces with the editor gutter, restore the separator using the panel border token, and verify background/border equality while switching all 120 palette/accent combinations (217 frontend, 71 Python and 55 Rust tests; check/build/fmt/Clippy passed; native desktop rendering remains unverified).

- [x] Remove the compositing difference between the Output toolbar and gutter by sharing the solid toolbar surface; verify actual screenshot pixels match in neutral light/dark and Latte/Mocha (frontend checks, 217 frontend tests/build, 71 Python tests, Rust fmt/Clippy and 55 Rust tests passed).

- [x] Match the editor's line-number strip to the shared toolbar surface in light and dark mode (neutral light/dark and Latte/Mocha computed colors and previews verified; frontend checks, 217 tests and build passed); include the follow-up in PR #14.

- [x] Compare the current syntax and editor decorations with the official code editor guide.
- [x] Apply the shared mapping in light and dark modes and add regression coverage (18 tests across all eight palettes plus real Python syntax; preserve syntax hues while meeting editor contrast).
- [x] Run required checks and verify the app in Latte and Mocha (217 frontend, 71 Python, 55 Rust tests; check/build/fmt/Clippy passed; isolated Chrome screenshots and computed syntax/search colors passed in Latte/Mocha; Windows desktop Run/input passed, further native interaction was unreliable, so native dark/Stop/error workflows were not rechecked).
- [x] Review and commit on `agents/catppuccin-editor-guide`; open [PR #14](https://github.com/mhasancy/pyde/pull/14) and confirm all ten Windows/macOS/Linux CI jobs pass (visual checks passed; one detector advisory concerns an unchanged completion-row radius).

## Remove focus rings, October 20, 2026

- [x] Restore the Tools menu and remove focus ring styling across shared controls, views, Settings and editor search controls; keep keyboard navigation visible with a subtle background.
- [x] Formatting, lint/types, 217 frontend tests and UI build passed. Native app and Latte/Mocha visual checks remain unverified; no desktop window is exposed to automation.

## Preserve selected syntax colors, October 20, 2026

- [x] Fix editor selection text styling without changing selection elsewhere in the app.
- [x] Add selection regression coverage for all eight editor palettes: 225 frontend tests, formatting/lint/types and build passed. Browser visual verification timed out; native WebView selection remains unverified.

## Consistent app motion, October 20, 2026

- [x] Audit motion and implement shared entry/exit, hover, press and menu navigation transitions with reduced-motion support. Fix the outgoing menubar dismissing the next keyboard-selected menu.
- [x] Smooth panel, Settings and Output/Shell updates without delaying streaming or losing input state; preserve dialog form resets, save-sheet cancellation and rapid panel reopening. File tabs fade/collapse after closing; Run/Stop shares one transitioning button.
- [x] Add regression coverage for interrupted panel exits, file-tab closes, menubar focus and output-follow behavior. Verify Latte/Mocha menus and submenus by mouse/keyboard, select popups, dialog exits/form resets, Settings tabs, save-sheet Cancel, file tabs, rapid panel reopening, large Output/Shell updates, input history and reduced motion in isolated Chrome. All formatting/lint/type/build checks, 235 frontend tests, 71 Python tests and 55 Rust tests passed. Native window animations and real desktop Run/input/Stop/error interaction were not rechecked.

## Push remaining motion changes, October 20, 2026

- [x] Inspect pending changes and identify the remaining source changes.
- [x] Run required checks for the remaining motion styles (format/lint/types, build, 235 frontend, 71 Python and 55 Rust tests passed; native visual checks were not repeated).
- [x] Commit and push the source changes on `agents/remaining-motion` and open pull request #17.
