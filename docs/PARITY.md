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
| New File (and New Tab on macOS) | Yes (`session`) | `Tab` | 4 | |
| Open… | Yes (`files::read_text`) | GPUI `prompt_for_paths` (native) | 4 | |
| Recent Files | Yes (`session::load_recents`) | `menu` submenu | 4 | |
| Close File, Close All Files, Close Window | Yes | `Tab` | 4 | |
| Save, Save All Files | Yes (`files::write_text`) | | 4 | |
| Save As…, Save Copy… | Yes | GPUI `prompt_for_new_path` (native) | 4 | |
| Move / Rename… | Yes (`files::rename`) | native save dialog | 4 | |
| Print… | **No** | none in GPUI | 4 | |
| Quit PyDE (macOS) / Exit (Windows) | Yes | app menu / File menu | 3 | Yes |
| Ask before closing with unsaved changes | Yes | GPUI `window.prompt` (native) | 4 | |
| Reopen last session on start | Yes (`session`) | | 4 | |
| Open a `.py` file named on the command line | Yes | | 4 | |
| Open a `.py` file from Finder or Explorer | **No** | GPUI `on_open_urls` | 8 | |

## Edit menu

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Undo, Redo, Cut, Copy, Paste, Select All | n/a | `Editor` | 4 | |
| Indent, Dedent Selected Lines | n/a | `Editor` (`TabSize`) | 4 | |
| Replace Tabs with Spaces | n/a | `Editor` | 4 | |
| Toggle Comment, Comment Out, Uncomment | n/a | own action on `EditorState` | 4 | |
| Go to Line… | n/a | `Editor` (`set_selected_range`) | 4 | |
| Auto-complete | Yes (agent `members`, `runner::ask`) | `CompletionProvider` | 4 | |
| Show Parameter Info | Yes (agent `signature`) | `HoverProvider` or a popover | 4 | |
| Find & Replace… | n/a | `Editor` search, **plus our own** for regex and whole word | 4 | |
| Clear Shell | n/a | | 5 | |
| Underline mistakes while typing (live check) | Yes (`analysis`, `syntax`) | `Diagnostic` on `EditorState` | 4 | |

## View menu

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Views dock, each view shown or hidden | n/a | `Dock` | 6 | |
| Output and Shell panel | Yes | `Dock`, `Tab` | 5 | |
| Output on the right, views at the bottom (swap) | n/a | `Dock` layout | 6 | |
| Increase, Decrease Text Size | Yes (`settings::FONT_SIZES`) | `Theme::font_size` | 3 | Yes |
| Focus Editor, Focus Shell | n/a | GPUI focus handles | 5 | |
| Enter / Exit Full Screen | n/a | GPUI `toggle_fullscreen` | 3 | Yes |
| Minimize | n/a | GPUI `minimize_window` | 3 | Yes |

## Views

| View | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Assistant (error explanation) | Yes (`explain`) | `text` (Markdown) | 5 | |
| Files | Yes (`files::list_dir`) | `Tree` | 6 | |
| Outline | Yes (`syntax::outline`) | `Tree` | 6 | |
| Program tree | Yes (`syntax::parse_tree`) | `Tree` | 6 | |
| TODO | Yes (`syntax::todos`) | `VirtualList` | 6 | |
| Notes | Yes (`notes`: `<program>.pyde-notes`) | `Textarea` | 6 | |
| Exception | Yes (debug events) | | 6 | |
| Stack | Yes (debug events) | `VirtualList` | 6 | |
| Variables | Yes (debug events) | `Table` | 6 | |
| Heap | Yes (debug events) | `Table` | 6 | |
| Object inspector | Yes (debug events) | `Tree` | 6 | |
| Program arguments | Yes (`RunRequest.args`) | `Input` | 6 | |
| Plotter | Yes (`plot`: final values of each run) | `plot` | 6 | |

## Run menu

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Run Current Script (F5) | Yes (`runner`) | | 5 | |
| Typed input, end-of-file, answer history | Yes (`send_input`, `close_input`) | `Input` | 5 | |
| Debug Slowly, Debug Faster | Yes (`DebugMode::Nice`, `Fast`) | | 5 | |
| Step Over, Into, Out, Run to Line, Continue | Yes (`send_debug_command`) | | 5 | |
| Debugger line shown in the editor | n/a | `LineDecorationProvider` (checked in the spike) | 5 | |
| Record Values on Every Line (Bird's eye) | Yes (`DebugMode::Trace`) | `Table` | 6 | |
| Run in a Terminal Window | Yes (`terminal::run_in_terminal`) | | 5 | |
| Stop the Program, Stop Shell | Yes (`stop`, `kill_tree`) | | 5 | |
| Shell (`>>>`) | Yes (warm process) | `Input` | 5 | |
| Visualize Program… (points to Bird's eye and Stack) | n/a | `Dialog` | 6 | |
| Configure Interpreter… | Yes (`python::candidates`, `find_python`) | `Dialog`, `Select` | 6 | |

## Tools and Help menus

| Feature | Core | GPUI Kit | Phase | Done |
| --- | --- | --- | --- | --- |
| Manage Packages… (pip) | Yes (`pip_list`, `pip_change`) | `Dialog`, `Table` | 6 | |
| Open System Shell… | Yes (`terminal::open_system_terminal`) | | 6 | |
| Open PyDE Program Folder… | Yes (`terminal::reveal_path`) | | 6 | |
| Settings (macOS) / Options (Windows) | Yes (`settings`) | `setting` | 3 | Yes |
| Local tutor (Ollama) | Yes (`ai`) | `Select`, `text` | 5 | |
| PyDE Help | n/a | `Dialog`, `text` | 6 | |
| Version History | Yes (`versions`) | `Dialog` | 6 | |
| Check for Updates… | **No**: `main` uses the Tauri updater | `Notification` | 8 | |
| Send Feedback… (pre-filled GitHub issue) | Yes (`report`) | | 6 | |
| About PyDE | n/a | `Dialog` (Windows), app menu (macOS) | 3 | Yes (a dialog on both for now) |

## Settings

| Setting | Core | Phase | Done |
| --- | --- | --- | --- |
| Theme: Light, Dark, Same as my computer | Yes (`theme`) | 2 | Yes |
| Text size | Yes | 3 | Yes |
| Interface size (100 to 200 %) | Yes | 3 | Yes |
| Spaces per indent (2, 4, 8) | Yes | 3 | Saved; new files use it in phase 4 |
| Underline mistakes while I type | Yes | 3 | Saved; the check itself is phase 4 |
| Path to Python, with Test and save | Yes | 3 | Yes |
| Local model for the tutor | Yes | 3 | Saved; the tutor is phase 5 |

## Not carried over

These are on `main`, but the rebuild leaves them out on purpose:

- **Catppuccin flavours and the 14 accent colours.** The rebuild has one Light
  and one Dark theme with one accent colour (decision 1 and 2 of the plan).
- **The browser-only mode** (`pnpm dev`). GPUI has no browser target for this
  app.

## Open questions

- **Print.** GPUI cannot print. The simplest answer is to write the file as
  HTML with highlighting and open it in the browser, which then prints it.
  Decide in phase 4.
- **Check for Updates.** `main` installs signed updates through Tauri. The
  rebuild needs its own way, decided with the installers in phase 8.
