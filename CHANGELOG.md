# Changelog

## [0.4.0] - 2026-12-07

PyDE is rewritten in Rust. It is one native window, with no browser and no
JavaScript inside, and it does the same job: help a beginner write, run and
understand Python.

### Added

- Python 3.14 with Tk and pip inside the installers, so a learner needs only one
  download and `turtle` works. Packages go to PyDE's own folder. Run >
  Configure Interpreter can still choose another Python.
- When a program ends, the Shell keeps its names: type them at the `>>>` prompt
  to see their values, as in Thonny.
- A Debug button beside Run.
- Breakpoints: press F9, or click beside a line number. Continue stops there.
- Run > Record Values on Every Line, and the Bird's Eye Trace view, which steps
  back and forth through the run afterwards (up to 500 lines).
- Every use of the name under the cursor lights up. A function's own names are
  in italics.
- The live check makes the first mistake the clearest one and underlines the
  rest quietly.
- File > New from Example, with six small programs to start from.
- Narrator can read the code, the Shell line by line, the Assistant's
  explanation and the status bar. `tools/check-screen-reader.ps1` checks that
  nothing on screen is left without a name.
- A layer for translations (`pyde_core::i18n`). English is the only language
  for now.

### Changed

- The editor is GPUI Kit's Rust code editor with tree-sitter colouring, in
  place of CodeMirror in a web view.
- Program output and the Shell share one panel.
- The Plotter draws the numbers a program prints while it runs, as in Thonny.
  It used to chart only the final values.
- Fewer views on first start: the Assistant and Variables. View > Views adds
  Files, Outline, Stack, Program Arguments, Plotter and the Bird's Eye Trace;
  More Views has Program Tree, TODO, Exception, Heap and Object Inspector.
- One Light theme and one Dark theme, or "Same as my computer", with a choice
  of accent colour.
- Simpler menus: File, Edit, View, Run, Tools and Help.
- A file opened by a relative path is made absolute, so Run finds it.

### Removed

- Help > Version History. This file lists the changes instead.
- The Notes and Visualize views.

### Known limits

- The installers are unsigned, so Windows and macOS warn on first start.
- On Windows, this version installs beside PyDE 0.3.x, not over it. Uninstall
  0.3.x first if you want only one copy.
- The macOS and Debian packages are built in CI only and have not been tried
  on a real Mac or Linux desktop.
- Most screens are not yet on the translation layer, and the editor's fold
  arrows have no name for a screen reader.
- The learner's programs run with the learner's own permissions. They are not
  sandboxed.

## [0.3.3] - 2026-10-23

### Changed

- Dialogs are the standard centred, rounded dialog again; the title-bar "sheet" style is gone.
- Moving through a dialog with the Tab key keeps each button's colors and shows an accent border
  instead of recoloring the button.
- Print… waits for the File menu to close before the print window opens.

## [0.3.2] - 2026-10-23

### Changed

- Variable names use a medium weight instead of semibold.
- The "Save your changes?" sheet no longer shows an empty strip between two divider lines.

## [0.3.1] - 2026-10-23

### Changed

- Code styling: variable names are semibold; only the quote marks of a string are bold, not the text
  inside; comments are lighter.

## [0.3.0] - 2026-10-23

### Added

- Help → Send Feedback sends a message to the author by email or WhatsApp (or copies it); no account needed.
- Help → Version History shows what changed in each release inside the app.
- View → Output on the Right, Views at the Bottom swaps the two panels and remembers the choice.

### Changed

- Light themes use darker, fully saturated code colors. Calls such as `print`, values (numbers, text,
  True/False) and operators are bold in every theme.
- A run stops when you switch to another file or close its tab; closing the file that was run clears
  Output and Shell.
- `==`, `<=` and `>=` show as typed (no joined ligatures).
- The empty editor has its own background instead of showing the desktop through the window.
- Links to the project's source code and issue tracker were removed from the app.

## [0.2.0] - 2026-10-20

### Added

- Help → Check for Updates… and a silent startup check. Signed releases install in place and restart
  (first release built with the updater; v0.1.0 installs must be updated manually once).
- Smoother motion: docked panels slide in and out, menu rows animate press feedback, dialogs ease.
- New About dialog with help and project groups, contact links with copy buttons and a license badge.
- A welcome state with New file / Open file when no files are open.

### Changed

- Theme menu shows only the active palette, orders accents by hue and supports arrow keys; Settings
  appearance matches it.
- Editor colors follow the Catppuccin guide more closely; dialogs share one layout.

## [0.1.0] - 2026-10-20

First early release for Windows, macOS and Linux. Python 3.13 is included in the installers.

### Added

- Python editor with file tabs, completion, live checks, search, recent files and session recovery.
- Run with inline input, a separate Python Shell, process-tree Stop, and Run in terminal.
- Plain-English help for more than 55 common mistakes, highlighted error lines and variable previews.
- Step debugger, expression steps, a trace of up to 500 line records, and views for files, variables,
  stack frames, notes, program arguments and numeric plots.
- Package management through pip, interpreter selection, and an optional local Ollama tutor that
  waits for an explicit model choice.
- Light, dark and system appearance; macOS, PyLabs and Catppuccin palettes; readable accents;
  interface scaling from 100% to 200%; reduced-motion support.
- Native macOS menus, window controls, Settings and guarded Quit; Python file associations.

### Fixed

- Switching files preserves undo history, selection and scroll position. Discarded tabs release
  their old editor state.
- Script Run/Stop stays available while Shell is selected. Shell has its own Stop control.
- Crashing after debugging reveals Assistant and its explanation.
- Endless output drains without an unlimited queue. Output keeps the newest 400,000 characters
  and 2,000 line breaks and explains when older text is hidden.
- Variable previews avoid learner-defined methods and large-container traversal. Tracing stops
  collecting after its record limit.
- Safer saves, document ownership checks, bounded Python probes, local-only tutor requests,
  cross-window preferences and Windows taskbar icon sizing.

### Known limits

- Installers are unsigned; Windows and macOS may block downloads.
- Real macOS/Linux desktop checks, screen-reader testing and beginner trials remain outstanding.
- Shell does not share variables with the last Run. Learner programs use the current user's
  permissions and are not sandboxed.
- Memory remains higher than Thonny in the measured Windows workload. Other hardware and broader
  startup/output/typing comparisons have not been measured.

See [release notes](https://github.com/mhasancy/pyde/blob/v0.1.0/docs/releases/v0.1.0.md),
[verification](https://github.com/mhasancy/pyde/blob/v0.1.0/docs/REVIEW_VERIFICATION.md), and
[the measured speed review](https://github.com/mhasancy/pyde/blob/v0.1.0/docs/SPEED_REVIEW.md).
