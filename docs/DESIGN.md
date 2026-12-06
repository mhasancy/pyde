# PyDE desktop design

PyDE keeps the current file, its result and the Assistant visible together when the window has room. A learner can run the visible file, answer a question and read an explanation without changing windows.

| Light workspace | Dark workspace | Options |
| --- | --- | --- |
| ![Light workspace](screenshots/overhaul/after/light.png) | ![Dark workspace](screenshots/overhaul/after/dark.png) | ![Options in light mode](screenshots/overhaul/after/light-settings.png) |

## Type and geometry

The interface is set in Inter on Windows and Linux, as in PyDE 0.3.3, and in the system font on macOS. Inter ships with the app as one variable file with every weight. Its capitals sit exactly in the middle of the line, so a label sits in the middle of its button; Segoe UI's capitals sit almost a pixel low. DirectWrite files the bundled weights under "Inter Variable Text", and asked for any other name it quietly falls back to Segoe UI in one weight, so the desktop check confirms Inter's own metrics and a real bold. JetBrains Mono ships with the app for code, the shell and program output. Ligatures are disabled so a learner can see each character they typed. Editor text size and interface scale are independent preferences.

| Role | Size at the default scale |
| --- | --- |
| Panel heading | 18 px, semibold |
| Body and instructional text | 14 px with a 21 px prose line |
| File tabs, actions and form labels | 13 px |
| Status and supporting details | 12 px |
| Code and console | 15 and 14 px by default |
| Title band (Windows and Linux) | 32 px inside, as tall as a Windows 11 caption, and a 1 px line |
| Window buttons | 46 by 32 px, the system's 10 px glyphs |
| File strip, panel headers and the rail | 36 px inside and a 1 px line, 40 px rail |
| Controls in a bar (tabs, icon buttons, Run, Output and Shell) | 28 px, 4 px clear above and below |
| Fields and worded buttons | 32 px tall |
| Glyph in a button, tab, header, rail or list | 16 px (`ICON`) |
| Small controls (tab close, copy, step) and glyphs beside small text | 24 px target, 14 px glyph (`SMALL_ICON`) |

Every bar is an even number of pixels inside, with its line added below (`BAR_HEIGHT` is 37, `TITLE_HEIGHT` 33), because GPUI counts a border inside an element's height. An odd inside height would leave every even-height control half a pixel high. A test checks the arithmetic. On Windows, GPUI opens a window with PyDE's own title band 4 px higher than asked (it assumes half the resize border is above the window), so the top of the band was off the screen; `platform::window_top_shift` asks that much lower and takes it back off when saving the placement.

Use the shared button and glyph constructors in `components.rs`. The glyph is a child with an explicit size so a change to the button's density preserves its visual weight. Every glyph takes one of two named sizes, `ICON` or `SMALL_ICON`; the window buttons keep the system's 10 px. A test fails if a glyph is given a number instead, so no icon is drawn heavier than the one beside it. The app icon in the band is a picture, not a glyph, and stays 16 px as Windows draws it. Keep a text label beside the primary action. Give icon-only controls a name, tooltip and visible keyboard focus.

## Colour and feedback

| Token | Light | Dark |
| --- | --- | --- |
| Editor and output | `#ffffff` | `#171d26` |
| Window chrome | `#f2f5f9` | `#202833` |
| Menu | `#f2f5f9` | `#2c3644` |
| Border and secondary control fill | `#dce2eb` | `#343f50` |
| Text | `#202c3a` | `#f2f5f9` |
| Supporting text | `#526173` | `#bdcada` |
| Action and focus | `#285abb` | `#90b6ff` |
| Text on action | `#ffffff` | `#131d2b` |

Run is a rounded blue button, Stop uses the danger colour and a square glyph. Status messages pair a word with a coloured dot. Pressed buttons, selected tabs, focused controls and disabled commands have distinct treatments. Secondary labels and syntax colours are checked against their reading surfaces. Both themes have their own palette and can follow the operating system. The platform's reduced-motion preference governs animation.

## Motion

Motion follows PyDE 0.3.3. Every button is built with `Motion` (`motion.rs`):

- Under the pointer its colours ease over 120 ms on the curve `cubic-bezier(0.16, 1, 0.3, 1)`, and back the same way.
- A pressed button darkens and shrinks to 97 %. GPUI cannot scale an element, so the fill is drawn on a layer behind the kit's button and inset by a share of its own size.
- The focus ring appears only after the keyboard moved focus, never after a click. It is 2 px wide with a 2 px clear gap around the button, and it fades in.
- File tabs ease between resting, hovered and selected over the same 120 ms.
- Text fields are drawn by `field` (`field.rs`): 32 px tall like a button, 8 px corners, 10 px of room either side of the words. Under the pointer the edge darkens a little. On focus the edge eases to the accent and a soft 3 px halo grows around the field. A test fails if a dialog or bar draws a field of its own.
- New content fades in and rises 4 px over 180 ms (`motion::reveal`): another view, Output or Shell, a page of the compact layout, the Find bar, and each new state of the Assistant.
- Dialogs fade in and settle 8 px into place, instead of sliding down from the top of the window. `dialogs::calm` gives every dialog this entrance, and a test fails if one opens without it.

With reduced motion, changes happen at once. The menu bar, its menus and the kit's dialog close button still change at once; they are drawn inside GPUI Kit. The button lab (`examples/button_lab.rs`) drives a real window with the pointer and the keyboard and reports each state.

Code colours follow PyDE 0.3.3. Keywords are bold violet, calls bold blue, strings green with bold quote marks, escapes such as `\n` pink, and numbers bold orange. Operators are bold, and names are a semibold version of the text colour. Comments stay faded and italic, as in 0.3.3. They are the one syntax colour below 4.5:1 (about 2.6:1 in the light theme and 3.3:1 in the dark one). The tests check that a comment stays at 2.5:1 or more and fainter than a name.

The full surface, syntax and interaction tokens are in [the native theme](../crates/pyde-app/themes/pyde.json). The [Rust palette](../crates/pyde-core/src/theme.rs) supplies the matching program colours and contrast tests.

## Workspace

The native title band contains application menus on Windows and Linux. macOS uses the system menu bar and traffic lights. On Windows, Minimise, Maximise and Close are drawn as Windows 11 draws them: 46 px wide, the full height of the band, with the system's own 10 px glyphs. Close turns red under the pointer. Each button names its part of the window to Windows, so snap layouts still open on Maximise. On Windows and Linux, Theme is the last menu, after Help, with Light, Dark and Same as my computer; on macOS it sits under View, so Help stays last. The band holds only the app icon, the menus and the window buttons. Run and Stop sit on the file strip over the editor. File tabs scroll, indicate unsaved work and expose their name and close action to assistive technology.

Output and Shell share a panel. As in PyDE 0.3.3, the learner types an answer right after the program's question, on the same line, with no box around it. The answer is drawn green and semibold, and stays that way in the log. The Shell takes commands the same way after its `>>>` prompt. Enter sends, and Up and Down bring back earlier answers. Clear becomes available when the selected console has text. The dock shows the active view's name and icon. One open view needs only its header. Multiple views and collapsed views use an icon rail. Each long surface scrolls independently.

Drag a panel edge to resize it, or focus the edge and use its arrow keys. PyDE saves the preferred dimensions and window placement. When a monitor disappears, the window opens on an available display. Below 800 logical interface pixels, Code, Console and Views each get the available width, with a selector below the title band. Enlarging the window restores the split layout.

## Dialogs and writing

Use a plain title that the platform accessibility tree can announce. Keep the dialog within the viewport and leave its footer visible above scrolling content. A line runs across the dialog above its buttons; `dialogs::footer` draws it, and a test fails if a dialog builds its own footer. Anything that can be taller than its box (Help, Features, the package list, a view, Options on macOS) shows its scroll bar all the time, so a learner sees there is more. Put helper actions beside the field they affect or at the opposite end of the footer from confirmation. macOS settings apply immediately in a separate window. Windows and Linux stage changes until OK. Labelled buttons are built with `label_button` and need no nudge: in Inter the words sit within half a pixel of the middle, and the desktop check fails if a dialog's OK, Cancel, Close, Go, Save or Not now drifts more than a pixel.

About is laid out as desktop apps lay it out: the icon, the name and "Python IDE for beginners", then Version, Python, System and Contact. Contact is the author's email only, which opens the mail app, with a button to copy it. The copyright and licence close it. Copy details, at the left of the footer, copies the version, system and Python for a bug report.

Help > PyDE Features lists what PyDE can do, in five groups. It replaces Version History; release notes belong on the download page.

Use plain English, sentence case for descriptions, and a specific next action when a learner encounters a problem. Find, Go to Line, input requests and dialogs take keyboard focus when opened. Escape closes a dialog. Menus use the platform's shortcuts and disable commands that cannot currently act.

The architecture decision, native gallery, test results and limits of the platform evidence are recorded in [the overhaul report](DESKTOP_OVERHAUL.md).
