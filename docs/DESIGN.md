# PyDE design system (GPUI)

This is the design of `main` v0.3.3 (see its `DESIGN.md`), carried over to
GPUI. Two things change on purpose:

- **One Light and one Dark theme.** No Catppuccin flavours and no accent
  picker.
- **Native window chrome on each system.** Main drew Mac traffic lights on
  every system. Here, Windows gets Windows buttons and macOS gets the real
  traffic lights.

The app itself follows this design from phase 3, with the themes in
`crates/pyde-app/themes/pyde.json`:

| Dark | Light | Options |
| --- | --- | --- |
| ![](screenshots/app-windows-dark.png) | ![](screenshots/app-windows-light.png) | ![](screenshots/app-windows-options-light.png) |

`--theme light` or `--theme dark` starts the app in that theme for one run,
without changing the settings:

```powershell
.\tools\build.ps1 run -p pyde-app -- --theme dark
```

The mock in `spike/gpui/src/mock.rs` was the reference for a finished run
and an explained error. Since phase 5 the app shows both itself (see
`docs/screenshots/app-windows-error-*.png`); the mock stays only to compare
against until the polish pass. Run it with:

```powershell
.\tools\build.ps1 run --manifest-path spike/gpui/Cargo.toml -- --scene error --theme light
```

`--scene` is `finished` or `error`. `--theme` is `light` or `dark`.

| | Finished run | Error |
| --- | --- | --- |
| Dark | ![](screenshots/mock-dark-finished.png) | ![](screenshots/mock-dark-error.png) |
| Light | ![](screenshots/mock-light-finished.png) | ![](screenshots/mock-light-error.png) |

## North star

A calm, Mac-style learning workspace. The code and its result are easy to
read. Controls are compact, surfaces are quiet neutrals, and one clear blue
marks the action, the selection and the focus.

## Colour

Two layers of neutral surface: **content** (editor, output) and **chrome**
(title band, tab strip, panel headers, Assistant, status bar).

| Token | Light | Dark |
| --- | --- | --- |
| Content | `#ffffff` | `#1e1e1e` |
| Chrome | `#f5f5f7` | `#2b2b2b` |
| Menus | `#f5f5f7` | `#323232` |
| Border | `#e5e5ea` | `#353535` |
| Control fill | `#e5e5ea` | `#414141` |
| Text | `#1d1d1f` | `#f5f5f7` |
| Secondary text | `#636366` | `#b5b5ba` |
| Accent (blue) | `#0360c7` | `#6db2fe` |
| Text on accent | `#ffffff` | `#191919` |
| Error | `#c91038` | `#f390ac` |
| Success | `#347227` | `#a6e3a1` |
| Warning | `#885b1e` | `#f9e2af` |

- Blue is used only for the primary action (Run), the selected item, focus
  rings and links. Everything else is neutral.
- All text keeps at least 4.5:1 contrast on the surface it sits on. The
  values above are main's, after its contrast adjustment.
- Dark menus sit a step lighter than the chrome. Their edge is only a faint
  ring, which is lost against a surface of the same colour.

### Code colours

From main's editor theme, which brightens hues in Dark and saturates them in
Light so they stay readable.

| What | Light | Dark | Weight |
| --- | --- | --- | --- |
| Keywords (`for`, `if`, `def`) | `#6f00ff` | `#cba6f7` | bold |
| Calls (`print`, `input`) | `#0063d0` | `#5eabff` | bold |
| Strings | `#167900` | `#a6e3a1` | regular |
| Numbers, `True`, `False`, `None` | `#b24100` | `#fab387` | bold |
| Operators | `#00709c` | `#89dceb` | bold |
| Names | text colour | text colour | medium |
| Comments | `#76767b` | `#86868a` | italic |
| Classes and types | `#965700` | `#f9e2af` | regular |

## Type

- **Interface:** the system's own font. That is Segoe UI Variable on Windows,
  SF Pro on macOS, and the desktop's `system-ui` choice on Linux (resolved
  through fontconfig). Body 14 px, labels 13 px, small print 12 px, titles
  18 px semibold. Prose sits on a 21 px line for easy reading.
- **Code:** JetBrains Mono, 15 px in the editor and 14 px in the output.
  Bundle it with the app, because most learners' computers do not have it.
- **No ligatures.** `!=`, `<=` and `==` appear exactly as typed.

## Shape

| Element | Radius |
| --- | --- |
| Run and other primary actions | capsule |
| Chips (error name, line number) | capsule |
| Icon buttons, file tabs, segmented controls | 7 to 8 px |
| Inputs and selects | 10 px |
| Settings groups | 14 px |
| Menus and popovers | 16 px |
| Dialogs | 24 px |

Controls get a shallow shadow. Menus get a soft floating shadow. Dialogs get a
wide shadow over a dimmed window.

## Motion

Little moves. The one loop is the Assistant's spinner while a program runs,
so the window never looks stuck. When the system asks for less motion
(Windows animation effects off, macOS Reduce motion, GNOME animations off),
it stands still.

## Layout

The title band, the file tab strip, the Output header and the view headers
share one height (42 px at 100 %), so every horizontal edge lines up.

From top to bottom:

1. **Title band** (chrome). Windows: the menus on the left and the window
   buttons at the far right. macOS: the traffic lights and the file name on
   the left; the menus live in the system menu bar. On both, the theme button
   and Run end where the editor column ends, over the code they act on. The
   band above the side panel holds nothing else.
2. **File tab strip** (chrome). Each file is a raised rounded tab, with its
   icon, its name, a dot when unsaved, and a close button. The strip scrolls
   when the files do not fit; Ctrl+Tab and Ctrl+Shift+Tab move between files
   and bring the chosen tab into view.
3. **Editor** (content), with Output and Shell below it. The Output header is
   chrome, holding a segmented Output/Shell switch and a clear button. Under
   the lines sits the answer box: a rounded, bordered composer with a round
   send button, like the message box in a chat app. While a program waits for
   `input()`, the composer is outlined in the accent.
4. **On the right:** a narrow icon rail for the views, then the open view
   (Assistant by default) on chrome. The side takes at most 42 % of the
   window, so the code always keeps the larger share.
5. **Status bar** (chrome). On the left, a coloured dot with the run state and
   the Python version. On the right, the cursor position, spaces, encoding and
   the text size with − and +.

The window never scrolls as a whole. Each panel scrolls on its own.

## Dialogs and menus

- **Dialog title:** 18 px semibold, with 6 px under it (`dialogs::title`).
- **Dialog buttons** sit in a footer pinned under the body, in the system's
  order (`dialogs::footer`). The first action is the primary one. A helper
  action, such as Copy, Test or Reload list, sits alone at the far left.
- **Waiting** shows a small spinner on the button or line that started it.
- **The keyboard follows the command.** Find, Go to Line and every dialog
  take the typing when they open, from a shortcut or from the menu bar
  (`focus.rs`).
- **Menus:** a command that cannot act now is greyed out, never hidden. No
  menu holds more than 20 entries, separators included (`menus::MENU_ROOM`):
  the drawn menu bar scrolls a longer menu and squeezes its rows.

## Writing

- Plain words, short sentences, no exclamation marks. A finished run says
  "Your program finished", not a cheer.
- The Assistant always says what to do next, as numbered steps.

## Platform rules

| | Windows | macOS |
| --- | --- | --- |
| Window buttons | Right: Minimise, Maximise, Close, with Snap Layouts | Left: traffic lights |
| Menus | In the title band | System menu bar |
| Settings | Tools > Options… | PyDE > Settings… (⌘,) |
| Backdrop | Mica allowed on chrome only | Vibrancy allowed on chrome only |
| Dialog buttons | OK then Cancel | Cancel then OK |
| App icon | In the program file (`build.rs`): window, taskbar, Alt+Tab, Explorer | From the app bundle, once packaging is built |

Content surfaces stay opaque on every system.

The app icon is a white "P" with a yellow dot on a tile in the Run blue. It
is drawn from plain shapes by `tools/make_icon.py`, so it can be redrawn the
same way on any machine; About shows it too.
