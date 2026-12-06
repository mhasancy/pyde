# Feature parity with `main`

This is the list of everything the app on `main` (Tauri and React, commit
`a272674`) does, and where each feature stands for the GPUI rebuild.

What the columns mean:

- **Core**: whether `pyde-core` already has the logic.
  - **Yes**: the logic is there and tested. Only the interface is left.
  - **Needs work**: part of it is there.
  - **No**: nothing yet.
- **GPUI Kit**: the component the interface will be built from.
- **Phase**: the phase of [the rebuild plan](GPUI_REBUILD_PLAN.md) that builds it.

The `Done` column is filled in as each feature is finished. Every menu item
is in place from phase 3; one that is not built yet is greyed out.

## File menu

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| New File (and New Tab on macOS) | Yes (`session`) | `Tab` | 4 | Yes |
| Open… | Yes (`files::read_text`) | GPUI `prompt_for_paths` (native) | 4 | Yes |
| Recent Files | Yes (`session::load_recents`) | `menu` submenu | 4 | Yes |
| Close File, Close All Files, Close Window | Yes | `Tab` | 4 | Yes |
| Save, Save All Files | Yes (`files::write_text`) | | 4 | Yes |
| Save As…, Save Copy… | Yes | GPUI `prompt_for_new_path` (native) | 4 | Yes |
| Move / Rename… | Yes (`files::rename`) | native save dialog | 4 | Yes |
| Print… | Yes (`print`) | none in GPUI: a coloured HTML page the browser prints | 4 | Yes |
| Quit PyDE (macOS) / Exit (Windows) | Yes | app menu / File menu | 3 | Yes |
| Ask before closing with unsaved changes | Yes | GPUI `window.prompt` (native) | 4 | Yes |
| Reopen last session on start | Yes (`session`) | | 4 | Yes |
| Open a `.py` file named on the command line | Yes | | 4 | Yes |
| Open a `.py` file from Finder or Explorer | Yes (file paths and URLs) | GPUI `on_open_urls` on macOS, command-line paths on Windows | 8 | Implemented. File-manager handoff still needs a native check. |

## Edit menu

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Undo, Redo, Cut, Copy, Paste, Select All | n/a | `Editor` | 4 | Yes |
| Indent, Dedent Selected Lines | n/a | `Editor` (`TabSize`) | 4 | Yes |
| Replace Tabs with Spaces | Yes (`edit`) | `Editor` | 4 | Yes |
| Toggle Comment, Comment Out, Uncomment | Yes (`edit`) | own action on `EditorState` | 4 | Yes |
| Go to Line… | n/a | `Dialog`, `Editor` (`set_cursor_position`) | 4 | Yes |
| Auto-complete | Yes (`complete`, agent `members`) | `CompletionProvider` | 4 | Yes |
| Show Parameter Info | Yes (`complete`, agent `signature`) | `HoverProvider` | 4 | Yes |
| Find & Replace… | Yes (`search`) | our own find bar, matches painted with `RangeDecoration` | 4 | Yes |
| Clear Shell | n/a | | 5 | Yes |
| Underline mistakes while typing (live check) | Yes (`analysis`, `syntax`) | `Diagnostic` on `EditorState` | 4 | Yes |

## View menu

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Views dock, each view shown or hidden | n/a | `Dock` | 6 | Yes |
| Output and Shell panel | Yes | `Dock`, `Tab` | 5 | Yes |
| Resize the panels and restore their sizes | Yes (`layout`) | Draggable, keyboard-focusable dividers | Desktop overhaul | Yes, checked in a native Windows window |
| Output on the right, views at the bottom (swap) | n/a | `Dock` layout | 6 | Yes |
| Increase, Decrease Text Size | Yes (`settings::FONT_SIZES`) | `Theme::font_size` | 3 | Yes |
| Focus Editor, Focus Shell | n/a | GPUI focus handles | 5 | Yes |
| Enter / Exit Full Screen | n/a | GPUI `toggle_fullscreen` | 3 | Yes |
| Minimize | n/a | GPUI `minimize_window` | 3 | Yes |

## Views

| View | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Assistant (error explanation) | Yes (`explain`) | `text` (Markdown) | 5 | Yes |
| Files | Yes (`files::list_dir`) | `Tree` | 6 | Yes |
| Outline | Yes (`syntax::outline`) | `Tree` | 6 | Yes |
| Program tree | Yes (`syntax::parse_tree`) | `Tree` | 6 | Yes |
| TODO | Yes (`syntax::todos`) | `VirtualList` | 6 | Yes |
| Notes | Yes (`notes`: `<program>.pyde-notes`) | `Textarea` | 6 | Yes |
| Exception | Yes (debug events) | | 6 | Yes |
| Stack | Yes (debug events) | `VirtualList` | 6 | Yes |
| Variables | Yes (debug events) | `Table` | 6 | Yes |
| Heap | Yes (debug events) | `Table` | 6 | Yes |
| Object inspector | Yes (debug events) | `Tree` | 6 | Yes |
| Program arguments | Yes (`RunRequest.args`) | `Input` | 6 | Yes |
| Plotter | Yes (`plot`: final values of each run) | `plot` | 6 | Yes |

## Run menu

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Run Current Script (F5) | Yes (`runner`) | | 5 | Yes |
| Typed input, end-of-file, answer history | Yes (`send_input`, `close_input`) | `Input` | 5 | Yes |
| Debug Slowly, Debug Faster | Yes (`DebugMode::Nice`, `Fast`) | | 5 | Yes |
| Step Over, Into, Out, Run to Line, Continue | Yes (`send_debug_command`) | | 5 | Yes |
| Debugger line shown in the editor | n/a | `LineDecorationProvider` (checked in the spike) | 5 | Yes |
| Record Values on Every Line (Bird's eye) | Yes (`DebugMode::Trace`) | `Table` | 6 | Yes |
| Run in a Terminal Window | Yes (`terminal::run_in_terminal`) | | 5 | Yes |
| Stop the Program, Stop Shell | Yes (`stop`, `kill_tree`) | | 5 | Yes |
| Shell (`>>>`) | Yes (warm process) | `Input` | 5 | Yes |
| Visualize Program… (points to Bird's eye and Stack) | n/a | `Dialog` | 6 | Yes |
| Configure Interpreter… | Yes (`python::candidates`, `find_python`) | `Dialog`, `Select` | 6 | Yes |

## Tools and Help menus

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Manage Packages… (pip) | Yes (`pip_list`, `pip_change`) | `Dialog`, `Table` | 6 | Yes |
| Open System Shell… | Yes (`terminal::open_system_terminal`) | | 6 | Yes |
| Open PyDE Program Folder… | Yes (`terminal::reveal_path`) | | 6 | Yes |
| Settings (macOS) / Options (Windows) | Yes (`settings`) | `setting` | 3 | Yes |
| Local tutor (Ollama) | Yes (`ai`) | `Select`, `text` | 5 | Yes |
| PyDE Help | n/a | `Dialog`, `text` | 6 | Yes |
| Version History | Yes (`versions`) | `Dialog` | 6 | Yes |
| Check for Updates… | Yes (signed, see RELEASING.md) | `Notification` | 8 | Implemented. A signed live update remains a release check. |
| Send Feedback… (email or WhatsApp, as `main` does) | Yes (`feedback`) | | 6 | Yes |
| About PyDE | n/a | `Dialog` (Windows), app menu (macOS) | 3 | Yes (a dialog on both for now) |

## Settings

| Setting | Core | Phase | Done |
| --- | --- | --- | --- |
| Theme: Light, Dark, Same as my computer | Yes (`theme`) | 2 | Yes |
| Text size | Yes | 3 | Yes |
| Interface size (100 to 200 %) | Yes | 3 | Yes |
| Spaces per indent (2, 4, 8) | Yes | 3 | Yes |
| Underline mistakes while I type | Yes | 3 | Yes |
| Path to Python, with Test and save | Yes | 3 | Yes |
| Local model for the tutor | Yes | 3 | Yes |

## Not carried over

These are on `main`, but the rebuild leaves them out on purpose:

- **Catppuccin flavours and the 14 accent colours.** The rebuild has one Light
  and one Dark theme with one accent colour (decision 1 and 2 of the plan).
- **The browser-only mode** (`pnpm dev`). GPUI has no browser target for this
  app.

## Open questions

- **Updates off Windows.** The app installs updates itself on Windows only.
