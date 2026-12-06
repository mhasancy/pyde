# UI polish: findings and plan

This document covers the polish pass requested from three screenshots: the About dialog, the title bar and the Output panel with its answer line. It lists what is wrong, where it comes from, how each problem will be fixed, in what order, and how each fix will be checked. No source file changes until this plan is agreed.

The design system stays as it is (see [DESIGN.md](DESIGN.md)): the `#f2f5f9` blue-grey chrome, white work surfaces, PyDE blue `#285abb` for the one primary action and for focus, the platform UI font and bundled JetBrains Mono. The pass fixes alignment, sizing and missing content. It does not restyle anything.

## Findings

Priority: P1 is visible in every session or is missing information. P2 is a visible inconsistency. P3 is a small refinement.

| # | Pri | Where | What the learner sees | Cause |
| --- | --- | --- | --- | --- |
| 1 | P1 | `gpui-component-0.12.0/src/title_bar.rs:20, :263, :297`, used from `crates/pyde-app/src/workspace/mod.rs:782` | Minimise, Maximise and Close are narrower than in other Windows apps, and their glyphs look heavy and small-boxed. | The kit draws each caption button as `TITLE_BAR_HEIGHT` (34px) wide, with the kit's `small` icon. PyDE's band is 44px tall, so each button is 34 wide by 44 tall. Windows 11 uses 46px-wide buttons with 10px glyphs. |
| 2 | P1 | `title_bar.rs:208-231` | Close turns PyDE's danger red (`#c91038`) on hover, not the Windows close red. Minimise and Maximise use the secondary control fill. | The kit takes caption hover colours from the theme's `danger` and `secondary_hover`. |
| 3 | P1 | `crates/pyde-app/src/platform/mod.rs:154-160` | Nothing yet, but layout and drag areas use the wrong reserved width. | `caption_buttons_width()` returns `TITLE_BAR_HEIGHT * 3` (102px). It should be 3 x 46 = 138px. |
| 4 | P1 | `crates/pyde-app/src/dialogs.rs:69-108` | About shows only the icon, name, version and tagline. | The Rust rebuild never ported the rest of the original About (`origin/main:src/features/about/about-dialog.tsx`, `src/config/about.ts`). Missing: a Copy version info button, the four contact buttons (WhatsApp, Email, Website, LinkedIn) with tooltips, the email address and WhatsApp number as copyable text, the copyright line with the author's name, and "Released under the MIT License". |
| 5 | P1 | `components.rs:46-70` (Run), `components.rs:108-147` (segmented), `dialogs.rs:25-58` (footer buttons), `workspace/mod.rs:1020-1030` (End input) | Button labels (OK, Run, Output and Shell, End input) look off-centre, mostly a pixel low or high. | The kit centres the text box (`button.rs:700-702`) with a line height of 1.25 (`button.rs:786`), and several of PyDE's buttons put the label in a child `div` with its own text size. The text box is centred, but the ink is not, because Segoe UI's ascent and descent are unequal at these sizes. This will be measured in step 1 before any fix is applied. |
| 6 | P1 | Every caller of `Button::new` (23 dialog and footer uses in `dialogs.rs`, `tools.rs` and `workspace/editing.rs`, plus the workspace) | Buttons of the same role differ in height and padding. Dialog buttons are 32px with kit padding, End input is 20px, segments are 26px, and Run is 32px with its own padding. | There is no single PyDE button builder. Each call site sets its own size, and `icon_button` uses the kit's `.small()` density and then overrides the size again (`components.rs:73-85`). |
| 7 | P2 | `gpui-component-0.12.0/src/styled.rs:250-262` | The focused OK button in About has a blue border with a pale blue band pressed against it, which reads as a doubled outline. | `focus_style` recolours the border to `ring` and paints a 50% ring flush outside it (`FOCUS_RING_OPACITY = 0.5`), with no gap. |
| 8 | P2 | `workspace/mod.rs:1103-1128` | In the Output header the left terminal glyph (14px) looks smaller than the Clear glyph (18px). | The terminal icon is sized at 14 (`:1123`). Clear uses `icon_button`, which draws `ICON` (18). |
| 9 | P2 | `workspace/mod.rs:1110`, `:990` with `:986`, `:1140` | The header glyph, the answer line's glyph and the output text start at three different left edges (8px, 18px and 12px). | The header uses `px(8)`, the answer line `mx(10)` plus `px(8)`, and the log `px(12)`. |
| 10 | P2 | `components.rs:120-147` | The Output and Shell switch is 30px tall with 26px segments, so it sits slightly off the 32px control line. The selected segment has a shadow. | The track uses `p(2)` with `h(26)` segments, and the chosen segment uses `shadow_xs()`. DESIGN.md says nothing casts a shadow at rest. |
| 11 | P2 | `workspace/mod.rs:982-1047` | The answer line's blue border and tint show the whole time the program waits, whether or not the field has focus. Its left inset (8px plus the glyph) is larger than the gap to Send at the right. End input has almost no hover area. | `.when(asks, …)` sets the border to `primary` and the fill to 6% primary (`:996-1000`), independent of focus. Send is a 32px `icon_button` inside a row with `py(4)`. End input is `.xsmall()` (20px). |
| 12 | P3 | `dialogs.rs:101-106`, kit dialog footer | The OK button crowds the bottom edge of About compared with the space above the content. | The footer's bottom inset is the kit default, not matched to the dialog's top inset. |
| 13 | P3 | `workspace/mod.rs:776` | The app icon in the title bar is 20px, where Windows title bars use 16px. | Fixed size of 20. |
| 14 | P3 | `workspace/mod.rs:1008-1015` | The learner's typed answer is in the interface font, while the program's question above it is in JetBrains Mono. | The input uses the kit's default font. |
| 15 | P3 | `workspace/mod.rs:992` | The answer line has a 12px radius, while the brand uses 7px for controls and 12px for dialogs. | Fixed `rounded(12)`. |

### What is not a problem

- The colours, contrast and both themes pass `crates/pyde-core/src/theme.rs` tests today and do not change.
- Caption buttons already keep Windows hit testing through `window_control_area` (`title_bar.rs:275`), so snap layouts on Maximise hover work and must keep working.
- macOS draws no caption buttons (`caption_buttons_width()` is 0) and keeps the traffic lights.

## The fixes

### 1. One button builder (fixes 5, 6, 7)

Add `action_button(id, kind, size)` to `components.rs`.

- Kinds: `Primary` (PyDE blue), `Secondary` (`#dce2eb`), `Quiet` (no fill until hover) and `Danger` (Stop).
- Sizes: `Regular` is 32px tall with 14px side padding, a minimum width of 80px in dialog footers, and a 13px label. `Small` is 28px tall with 8px side padding. `Tiny` is 24px, for status controls and tab close.
- The label is set on the button itself, never in a child `div` with its own size. Its line height is set to a whole number of pixels, and the vertical offset found in step 1 is applied once here.
- Icon and label sit in one centred group with an 8px gap.
- Focus: switch the kit's ring off for these buttons (`focus_ring(false)`) and draw PyDE's own 2px ring in the accent with a 2px gap outside the border. Wrapping the button in a `div` and padding that `div` puts the gap outside the control, so the border never changes colour on focus.
- `run_button`, `icon_button`, `rail_button`, `segmented`, `footer()`, End input, Send and every dialog button go through it.

### 2. Windows caption buttons (fixes 1, 2, 3)

Add a `caption_buttons` element in `crates/pyde-app/src/platform/` and stop using the kit's caption controls on Windows and Linux.

- Each button is 46 logical px wide and the full band height (44), flush to the right edge.
- Glyphs are 10px. On Windows they come from the system's own `Segoe Fluent Icons` (Windows 11) or `Segoe MDL2 Assets` (Windows 10): Minimise `E921`, Maximise `E922`, Restore `E923`, Close `E8BB`. This is what native apps draw. If neither font is present, the kit's window icons are drawn at 10px instead.
- Hover is black at 6% (light) or white at 6% (dark), and pressed is 10%. Close hover is `#C42B1C` with a white glyph, and pressed is `#C42B1C` at 90%.
- When the window is inactive, glyphs use the supporting text colour.
- Each keeps `window_control_area` (`Min`, `Max`, `Close`) so Windows handles the clicks and snap layouts. Linux keeps the `on_close_window` route through `CloseWindow`, so unsaved work is still checked.
- `caption_buttons_width()` returns 138 on Windows and Linux and 0 on macOS.

### 3. About, restored (fix 4, and 12)

- Move the author details into one `about` module (`crates/pyde-app/src/about.rs`) with the same fields as the original `about.ts`: app name, tagline, licence, copyright year, author name, website, email, LinkedIn and WhatsApp.
- The body, top to bottom: 64px icon, PyDE, the version line with a Copy details button, the tagline, and a new line for the Python in use ("Python 3.12.4", or "Python not found yet. Choose one in Options."). Then a rule, the four contact buttons with tooltips and accessible names, and the email and number as small copyable text. Then a rule, the copyright line, and "Released under the MIT License" as a neutral chip.
- Copy details copies the PyDE version, the Windows version and the Python version and path, which is what a bug report needs. A "Copied" tooltip confirms it.
- The footer's bottom inset matches the top (24px), and OK goes through the new button builder.
- The tagline stays "A calm place to learn Python." The original said "A fast, friendly Python IDE for beginners and students." Swap it if you prefer the original.

### 4. Output header and answer line (fixes 8, 9, 10, 11, 14, 15)

- Header: 12px side inset, both glyphs at 16px in fixed slots, the switch's track 32px tall with 28px segments and no shadow on the chosen segment.
- One left edge at 12px for the header glyph, the answer line's glyph and the output text.
- Answer line: 40px tall, 12px side insets inside a 12px outer margin, radius 8. The border is the control grey at rest and turns blue only while the field has focus. The 6% blue tint goes. Send is a 28px circle, inset 6px on top, right and bottom. End input is a `Quiet`, `Small` button with a real hover fill.
- The learner's typed answer uses JetBrains Mono, like the question above it. The placeholder stays in the interface font.

### 5. Small items (fix 13)

- Title bar icon at 16px in its slot.
- Menu bar items get 28px hover pills, centred in the 44px band, if the measurement in step 1 shows they are not already.

## Execution order

Each step is one commit, each comes with its tests, and `cargo fmt --all`, `cargo clippy --workspace --all-targets` and `cargo test --workspace` pass through `tools/build.ps1` before the next step starts.

1. **Measure.** Capture the current Workspace (Output with the answer line open), About and Options at 100% and 150%, in Light and Dark, with the `check_desktop` example, and save them under `docs/screenshots/polish/before/`. Measure each label's ink centre against its button's centre to confirm finding 5 and size the correction.
2. **Button builder.** Add `action_button` and move every caller to it. Tests pin each size's height, padding and line height, and that `focus_ring` is off with PyDE's ring in its place.
3. **Caption buttons.** Add the PyDE caption control. Tests: `caption_buttons_width()` is 138 on Windows and Linux and 0 on macOS, each button is 46 wide, the glyph is 10, and the Close hover colour is `#C42B1C`.
4. **About.** Add the `about` module and the new layout. Tests: every line and action is present, the Copy details text contains the PyDE version and the Python line, and a missing Python gives the plain sentence.
5. **Output header and answer line.** Tests: the header and answer line sizes and insets, and that the answer line's border is blue only while it has focus.
6. **Dialog sweep.** Options, Manage Packages, Find and Go to Line footers, through the builder, with matching insets.
7. **Record.** Update DESIGN.md with the caption, button and About specs, capture the after set under `docs/screenshots/polish/after/`, and run `graphify update .`.

## How each fix is checked

| Check | Workspace | About | Options |
| --- | --- | --- | --- |
| Light, 100% | yes | yes | yes |
| Light, 150% | yes | yes | yes |
| Dark, 100% | yes | yes | yes |
| Dark, 150% | yes | yes | yes |

In every capture:

- Each button label's ink centre is within 0.5 logical px of its button's centre on both axes: OK, Cancel, Run, Stop, Output, Shell, End input, Send and the menu items.
- Caption buttons measure 46 by 44, and hovering Close shows `#C42B1C` with a white glyph. Hovering Maximise still opens snap layouts.
- A focused button shows one ring with a visible gap, not a doubled border.
- The Output header's two glyphs are the same size and share one centre line. The header glyph, answer line glyph and output text start on one left edge.
- About shows every restored line, and its footer insets match.
- Every text colour still meets 4.5:1 on its surface (`theme.rs` tests).
- Keyboard: Tab reaches every control with a visible ring, Escape closes About and returns focus, and Enter sends the answer.
- The learner's `settings.json` is byte-identical after the capture run.

## Before you approve

- The About contact details (email, WhatsApp number, website and LinkedIn) are copied from `origin/main:src/config/about.ts`. Confirm they are still the ones you want shown in the app.
- Choose the tagline: keep "A calm place to learn Python." or bring back the original.
- The Windows caption glyphs come from the system icon font, which matches native apps exactly. If you would rather keep every glyph inside the app's own icon set, the kit's icons at 10px are the fallback.

## Status

Carried out on 6 December 2026. Nothing is committed yet. `cargo fmt`, `cargo clippy --workspace --all-targets` and `cargo test --workspace` all pass.

Done:

- **Caption buttons (fixes 1, 2, 3).** `platform/caption.rs` draws Minimise, Maximise and Close at 46 px with the system's glyphs, and Windows still handles each click. A compact window hides the theme button, and the menus clip before the buttons instead of running under them.
- **Label centring (fix 5).** Solved at the root by bringing back PyDE 0.3.3's interface font. v0.3.3 named Inter after two Apple-only fonts, so on Windows its whole interface was Inter. Inter centres its capitals in the line; Segoe UI's sit 0.83 px low at 13 px, and baseline snapping can add half a pixel more. The interim 3 px lift is gone. In the button lab, labels sit within 0.5 px at 100, 125, 150, 175 and 200 %. The desktop check measures every button, tab and menu item in every gallery frame, and fails if a words-only dialog button drifts more than a pixel.
- **About (fixes 4 and 12).** About shows the 0.3.3 content, with the contact details from `about.ts`. It also has a Copy details button and the Python line. The tagline stays "A calm place to learn Python."
- **Output header (fixes 8, 9, 10).** The header glyph and the log text start at the same 12 px edge. The header glyph and the Clear button's glyph are the same size.
- **Answer line (fixes 11, 14, 15).** These went further than the plan. At the learner's request, the separate answer box, Send and End input are gone. The learner types right after the program's question, as in PyDE 0.3.3. That removes the box's border, radius and insets entirely.
- **Title bar icon (fix 13).** The icon is 16 px.
- **Segments.** The Output and Shell switch is as tall as a button and has no shadow.
- **Code colours (added by the learner's request).** The light and dark syntax colours are back to the PyDE 0.3.3 ones. They add bold quote marks and pink escapes, using a small addition to the Python highlight query in `appearance.rs`.
- **One button builder (fix 6).** Every PyDE button is a `Motion` (`motion.rs`), built the way the kit's `Button` is. The one exception is the assistant's link-styled suggestion, which keeps the kit's underlined link.
- **The focus ring (fix 7).** The ring is drawn by PyDE: 2 px wide, with a 2 px clear gap, and only after the keyboard moved focus. A click, or a dialog opened with the mouse, leaves no ring.
- **Motion (added by the learner's request).** Buttons ease, darken and shrink to 97 % when pressed, as in PyDE 0.3.3. Dialogs fade in and settle 8 px instead of sliding down from the top of the window. The button lab measured the fade, the 2.4 px narrower fill when pressed, and the ring after a key press but not after a click.

Not done:

- **Other things that still change at once.** File tabs, the menu bar's titles, menu rows and the kit's own dialog close button still change colour instantly. They are drawn by the kit or by plain elements, not by `Motion`.
- **Linux caption buttons.** These are still the kit's.
- **Linux font check.** Inter's family name on Linux ("Inter Variable") follows the text engine's rules, but has not been run on a Linux desktop.
- **Hover and pressed states of the caption buttons.** Checked in code and tests only, not by eye in a live window.

Known trade-off: the restored 0.3.3 comment colours are below 4.5:1 (about 2.6:1 light, 3.3:1 dark). The tests keep them at 2.5:1 or more and fainter than a name.

Known flake: one gallery run of `check_desktop` failed at "history closes" (`check_desktop.rs:118`), and the next run passed.
