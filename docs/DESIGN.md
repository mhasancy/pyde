# PyDE desktop design

PyDE keeps the current file, its result and the Assistant visible together when the window has room. A learner can run the visible file, answer a question and read an explanation without changing windows.

| Light workspace | Dark workspace | Options |
| --- | --- | --- |
| ![Light workspace](screenshots/overhaul/after/light.png) | ![Dark workspace](screenshots/overhaul/after/dark.png) | ![Options in light mode](screenshots/overhaul/after/light-settings.png) |

## Type and geometry

The interface uses the platform UI family through DirectWrite or Core Text. On Linux, fontconfig resolves the desktop's system UI family. JetBrains Mono ships with the app for code, the shell and program output. Ligatures are disabled so a learner can see each character they typed. Editor text size and interface scale are independent preferences.

| Role | Size at the default scale |
| --- | --- |
| Panel heading | 18 px, semibold |
| Body and instructional text | 14 px with a 21 px prose line |
| File tabs, actions and form labels | 13 px |
| Status and supporting details | 12 px |
| Code and console | 15 and 14 px by default |
| File strip and panel headers | 44 px |
| Toolbar control and painted glyph | 32 px target, 18 px standalone glyph, 16 px inline glyph |
| Status controls and tab close | 24 px target, 14 px glyph |

Use the shared button and glyph constructors in `components.rs`. The glyph is a child with an explicit size so a change to the button's density preserves its visual weight. Keep a text label beside the primary action. Give icon-only controls a name, tooltip and visible keyboard focus.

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

The full surface, syntax and interaction tokens are in [the native theme](../crates/pyde-app/themes/pyde.json). The [Rust palette](../crates/pyde-core/src/theme.rs) supplies the matching program colours and contrast tests.

## Workspace

The native title band contains application menus on Windows and Linux. macOS uses the system menu bar and traffic lights. The theme picker stays beside the window controls. Run and Stop sit on the file strip over the editor. File tabs scroll, indicate unsaved work and expose their name and close action to assistive technology.

Output and Shell share a panel. Their input appears where the learner needs to type. Clear becomes available when the selected console has text. The dock shows the active view's name and icon. One open view needs only its header. Multiple views and collapsed views use an icon rail. Each long surface scrolls independently.

Drag a panel edge to resize it, or focus the edge and use its arrow keys. PyDE saves the preferred dimensions and window placement. When a monitor disappears, the window opens on an available display. Below 800 logical interface pixels, Code, Console and Views each get the available width, with a selector below the title band. Enlarging the window restores the split layout.

## Dialogs and writing

Use a plain title that the platform accessibility tree can announce. Keep the dialog within the viewport and leave its footer visible above scrolling content. Put helper actions beside the field they affect or at the opposite end of the footer from confirmation. macOS settings apply immediately in a separate window. Windows and Linux stage changes until OK.

Use plain English, sentence case for descriptions, and a specific next action when a learner encounters a problem. Find, Go to Line, input requests and dialogs take keyboard focus when opened. Escape closes a dialog. Menus use the platform's shortcuts and disable commands that cannot currently act.

The architecture decision, native gallery, test results and limits of the platform evidence are recorded in [the overhaul report](DESKTOP_OVERHAUL.md).
