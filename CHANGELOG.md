# Changelog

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

See [release notes](docs/releases/v0.1.0.md), [verification](docs/REVIEW_VERIFICATION.md), and
[the measured speed review](docs/SPEED_REVIEW.md).
