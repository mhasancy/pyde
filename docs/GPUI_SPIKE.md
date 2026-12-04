# Phase 1 spike: what GPUI Kit can do for PyDE

Written 2026-12-04, after building `spike/gpui` with GPUI Kit 0.12.0 on
Windows 11. The spike is a throwaway window. It is kept only as a reference
for phase 3, and is deleted when the real app exists.

Run it with:

```powershell
.\tools\build.ps1 run --manifest-path spike/gpui/Cargo.toml -- --theme dark
```

`--theme` takes `light` or `dark`. Without it, the window follows the system.

| Light | Dark |
| --- | --- |
| ![The spike in Light](screenshots/spike-windows-light.png) | ![The spike in Dark](screenshots/spike-windows-dark.png) |

## What was seen working on Windows

- **Title bar.** The Minimise, Maximise and Close buttons are on the right and
  look like Windows' own. There are no traffic lights.
- **The menu in the title bar.** File, View, Run, Tools and Help, read from the
  same menu list that macOS shows in its global menu bar.
- **Python colours** in the editor, from tree-sitter.
- **The live check underline.** A red squiggle under `nme`, from a
  `Diagnostic`.
- **The debugger line.** A band across line 5 with an arrow in the gutter,
  from a `LineDecorationProvider`.
- **Light and Dark.** Both themes switch the whole window, editor included.
  At start the window takes the system setting.

## Wired, but not checked by hand

The tools in this session cannot click a window that is not an installed
app, so these were checked by reading the code, not by using them. Check
them by hand in phase 3.

- **Snap Layouts.** The Maximise button reports itself to Windows as the
  maximise button (`WindowControlArea::Max`), which is what Windows needs to
  show Snap Layouts on hover.
- **Opening the menus**, moving through them with the arrow keys, and
  shortcuts such as F5 and Ctrl+S.
- **Following the system live**, when the Windows setting changes while the
  app is open (`observe_window_appearance`).

## Not checked at all: macOS

There is no Mac here. The code takes these paths on macOS, and they need a
Mac check before release:

- The real traffic lights, placed by `TitleBar::title_bar_options()`.
- The global menu bar, with an app menu holding About, Settings… (⌘,) and
  Quit PyDE (⌘Q).
- No menu bar drawn inside the window.

## Things that caught the spike out

Each of these needs to be handled in the real app.

1. **Rust 1.100 or newer.** GPUI 0.3.15 uses `str::trim_prefix`, which 1.99
   does not have. The MSVC stable toolchain on this PC was updated to 1.100.1.
   The workspace `rust-version` goes to 1.100 when the app joins it in phase 3.
2. **Register the icons.** Without
   `application().with_assets(gpui_kit::assets::Assets)`, every icon is blank,
   the window buttons included. The buttons still take up space, which makes
   the fault easy to miss.
3. **`secondary-` key names panic.** `KeyBinding::new("secondary-s", …)` fails
   unless GPUI is told the system. The real app gets a small helper that picks
   `cmd` on macOS and `ctrl` elsewhere.
4. **One tree-sitter for the whole app.** GPUI Kit uses tree-sitter 0.26.
   `pyde-core` used 0.27. Both declare `links = "tree-sitter"`, and Cargo does
   not allow two of those in one program. `pyde-core` now uses tree-sitter
   0.26 and tree-sitter-python 0.23, the same as GPUI Kit, and all 128 tests
   still pass. Every GPUI Kit upgrade must check this again.
5. **The drawn menu bar needs the menus copied over.** After `cx.set_menus`,
   copy `cx.get_menus()` into `GlobalState::set_app_menus`, or the Windows
   menu bar is empty.
6. **Mica does not show.** The window asks for the Mica backdrop, but the
   theme paints an opaque background over it. That is fine for an editor.
   Phase 7 kept it opaque: the chrome colours are checked for contrast
   against solid surfaces, and Mica would change them with the wallpaper.
7. **The default accent is near black.** The debugger band uses the theme's
   `primary` colour, which is neutral in the default theme. Our own Light and
   Dark themes set PyDE teal there.

## The editor, need by need

| What PyDE needs | GPUI Kit | Result |
| --- | --- | --- |
| Python colours | `EditorState::language("python")`, feature `tree-sitter-python` | Seen working |
| Live check underline | `Diagnostic` in the editor's `DiagnosticSet` | Seen working |
| Debugger line, error line | `LineDecorationProvider`: a band and a gutter icon | Seen working |
| Find and replace | `searchable(true)`: plain text, with or without case | **Gap.** No regular expressions and no whole word. We add our own search bar that finds matches with the `regex` crate and marks them with `TextDecoration`. |
| Auto-complete | `CompletionProvider` trait | In the API. It is fed from the agent's `members` answer. |
| Parameter info | No signature help | **Gap.** Show it through `HoverProvider` or our own popover, fed from the agent's `signature` answer. |
| Go to line | `set_selected_range` | In the API. Check that it scrolls the line into view. |
| Toggle comment, indent, tabs to spaces | Indent is built in. The others are not. | Our own actions, which edit the text. Phase 4 checks that they keep undo working. |
| Folding, indent guides, bracket pairs, smart indent | Built in | Nothing to do |
| Screen readers | AccessKit, `aria_label` | In the API |
| Read-only ranges | Only the whole editor can be read-only | Not needed: Output and Shell are separate panels. |
| A click in the gutter | No public handler | Not needed: `main` has no breakpoints. |

No gap blocks the plan. Two need our own code: the regular-expression search
and parameter info.

## What happens to `syntax.rs`

`pyde-core/src/syntax.rs` stays, without its highlighting.

- **Kept:** `syntax_diagnostics` and `name_diagnostics` (the live check),
  `outline`, `parse_tree` and `program_tree` (views), and `todos`.
- **Removed in phase 3:** `Parsed::spans` and its helpers. GPUI Kit colours the
  code itself, and the egui app is the only caller. (Removed in phase 3.)

The core and GPUI Kit share one tree-sitter (point 4 above), so parsing the
file twice costs time but never causes a conflict.
