//! The small parts every screen is built from, as `docs/DESIGN.md` sets them
//! out: the Run button, quiet icon buttons, the segmented control and chips.
//!
//! Interactive parts are [`Motion`] buttons: GPUI Kit buttons underneath, so
//! they take keyboard focus and answer Enter and Space, that ease and sink
//! as PyDE 0.3.3's did.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{ButtonRounded, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable as _, Sizable as _, h_flex};
use gpui_kit::*;

use crate::actions::{DebugSlowly, RunProgram, StopProgram};
use crate::appearance::BASE_SIZE;
pub use crate::motion::{Motion, Palette, Tone};

/// Body text.
pub const BODY: f32 = 14.;
/// Labels, tabs and buttons.
pub const LABEL: f32 = 13.;
/// Small print, such as the status bar.
pub const SMALL: f32 = 12.;
/// Panel and dialog titles.
pub const TITLE: f32 = 18.;

/// The file strip, the panel headers and the rail share one height: 36 px
/// inside and the 1 px line below. The line is inside an element's height,
/// so a bar of 36 with its line would leave 35 rows, an odd number, and every
/// even-height control in it would sit half a pixel high.
pub const BAR_HEIGHT: f32 = 37.;
/// A control inside a bar: a tab, an icon button, Run, the Output and Shell
/// switch. It leaves 4 px above and below.
pub const BAR_HIT: f32 = 28.;
/// The title band on Windows and Linux: 32 px inside, as tall as Windows 11's
/// own caption, and its line below, for the reason `BAR_HEIGHT` gives. macOS
/// keeps `BAR_HEIGHT`, where the traffic lights are placed.
pub const TITLE_HEIGHT: f32 = 33.;
/// The app's two glyph sizes. Every glyph is drawn at one of them, so no
/// icon looks heavier than its neighbour: `ICON` in buttons, tabs, headers,
/// rails and lists, `SMALL_ICON` inside the 24 px controls (a tab's close, a
/// copy button, a step button) and beside small text. The window buttons in
/// the title band keep the system's 10 px glyphs (`caption::GLYPH_SIZE`).
pub const ICON: f32 = 16.;
pub const SMALL_ICON: f32 = 14.;
pub const HIT: f32 = 32.;

/// Keep the painted glyph independent of the kit's button density.
pub fn glyph(name: IconName, size: f32) -> Icon {
    Icon::new(name).size(u(size)).flex_shrink_0()
}

/// A size from the design, in pixels at 100 %, that grows with the
/// "Interface size" setting.
pub fn u(design_px: f32) -> Rems {
    rems(design_px / BASE_SIZE)
}

/// A button with words on it, as tall as a text field so the two sit on one
/// line. The interface font keeps its capitals in the middle of the line, so
/// the label needs no nudge to sit in the middle.
pub fn label_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Motion {
    Motion::new(id).label(label).h(u(HIT)).px(u(14.))
}

/// The primary action in the editor's toolbar.
/// While the program runs, it stops it instead.
pub fn run_button(running: bool) -> Motion {
    let button = Motion::new("run")
        .rounded(ButtonRounded::Medium)
        .h(u(BAR_HIT))
        .px(u(12.))
        .text_size(u(LABEL))
        .font_weight(FontWeight::SEMIBOLD);
    if running {
        button
            .danger()
            .accessibility_label("Stop")
            .child(glyph(IconName::Square, ICON))
            .child(div().text_size(u(LABEL)).child("Stop"))
            .tooltip_with_action("Stop the program", &StopProgram, None)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(StopProgram), cx))
    } else {
        button
            .primary()
            .accessibility_label("Run")
            .child(glyph(IconName::Play, ICON))
            .child(div().text_size(u(LABEL)).child("Run"))
            .tooltip_with_action("Run the program", &RunProgram, None)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(RunProgram), cx))
    }
}

/// Debug beside Run, as Thonny keeps it in sight: stepping through a program
/// is the best way to see what it does.
pub fn debug_button() -> Motion {
    Motion::new("debug")
        .outline()
        .rounded(ButtonRounded::Medium)
        .h(u(BAR_HIT))
        .px(u(12.))
        .text_size(u(LABEL))
        .accessibility_label("Debug")
        .child(glyph(IconName::Bug, ICON))
        .child(div().text_size(u(LABEL)).child("Debug"))
        .tooltip_with_action("Run one line at a time", &DebugSlowly, None)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(DebugSlowly), cx))
}

/// A quiet square icon button. `selected` tints it with the accent.
pub fn icon_button(id: impl Into<ElementId>, icon: IconName, tooltip: &'static str) -> Motion {
    icon_button_with(id, icon, ICON, tooltip)
}

fn icon_button_with(
    id: impl Into<ElementId>,
    icon: IconName,
    glyph_size: f32,
    tooltip: &'static str,
) -> Motion {
    Motion::new(id)
        .ghost()
        .small()
        .rounded(ButtonRounded::Size(px(7.)))
        .size(u(BAR_HIT))
        .p_0()
        .child(glyph(icon, glyph_size))
        // With no words on it, the button is named by its tooltip, so a
        // screen reader says what it does, not only "button".
        .accessibility_label(tooltip)
        .tooltip(tooltip)
}

/// An icon button for a view on the rail; the open view is tinted blue, the
/// one colour that marks a selection everywhere in the app.
pub fn rail_button(
    id: impl Into<ElementId>,
    icon: IconName,
    tooltip: &'static str,
    selected: bool,
    cx: &App,
) -> Motion {
    let theme = cx.theme();
    let palette = if selected {
        Palette {
            rest: theme.primary.opacity(0.12),
            hover: theme.primary.opacity(0.18),
            press: theme.primary.opacity(0.24),
            ink: theme.primary,
            hover_ink: theme.primary,
            border: None,
        }
    } else {
        Palette {
            ink: theme.muted_foreground,
            hover_ink: theme.foreground,
            ..Tone::Ghost.palette(false, cx)
        }
    };
    icon_button(id, icon, tooltip)
        .selected(selected)
        .palette(palette)
}

/// How tall a segment is. With the track's 2 px inset on each side the
/// switch is `BAR_HIT` tall, on the same line as the buttons beside it.
pub const SEGMENT_HEIGHT: f32 = BAR_HIT - 4.;

/// Two or more choices in one rounded track, the chosen one on the page
/// colour. Nothing casts a shadow at rest (`docs/DESIGN.md`).
pub fn segmented<F>(
    id: &'static str,
    labels: &[&'static str],
    selected: usize,
    on_select: F,
    cx: &App,
) -> impl IntoElement + use<F>
where
    F: Fn(usize, &mut Window, &mut App) + 'static,
{
    let theme = cx.theme();
    let on_select = Rc::new(on_select);
    h_flex()
        .p(u(2.))
        .flex_wrap()
        .gap(u(2.))
        .rounded(u(8.))
        .bg(theme.tab_bar_segmented)
        .children(labels.iter().enumerate().map(|(index, label)| {
            let chosen = index == selected;
            let on_select = on_select.clone();
            // The chosen segment sits on the page colour; the others take a
            // little of it under the pointer.
            let palette = if chosen {
                Palette {
                    rest: theme.background,
                    hover: theme.background,
                    press: crate::motion::mix(theme.background, theme.tab_bar_segmented, 0.4),
                    ink: theme.foreground,
                    hover_ink: theme.foreground,
                    border: None,
                }
            } else {
                Palette {
                    rest: theme.transparent,
                    hover: theme.background.opacity(0.55),
                    press: theme.background.opacity(0.8),
                    ink: theme.muted_foreground,
                    hover_ink: theme.foreground,
                    border: None,
                }
            };
            Motion::new(SharedString::from(format!("{id}-{index}")))
                .ghost()
                .compact()
                .rounded(ButtonRounded::Size(px(6.)))
                .h(u(SEGMENT_HEIGHT))
                .px(u(10.))
                .text_size(u(LABEL))
                .font_weight(FontWeight::MEDIUM)
                .accessibility_label(*label)
                .child(div().text_size(u(LABEL)).child(*label))
                .toggled(chosen)
                .palette(palette)
                .on_click(move |_, window, cx| on_select(index, window, cx))
        }))
}

/// A small capsule label, such as the name of an error.
pub fn chip(text: impl Into<SharedString>, background: Hsla, foreground: Hsla) -> Div {
    div()
        .h(u(20.))
        .px(u(8.))
        .flex()
        .items_center()
        .rounded_full()
        .bg(background)
        .text_color(foreground)
        .text_size(u(SMALL))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// A short heading and next step under the view's existing icon and label.
pub fn empty_state(title: &'static str, hint: &'static str, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    div().flex().flex_col().gap(u(12.)).items_start().child(
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(u(6.))
            .child(
                readable("empty-title", title)
                    .text_size(u(TITLE))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                readable("empty-hint", hint)
                    .text_size(u(BODY))
                    .line_height(u(21.))
                    .text_color(theme.muted_foreground),
            ),
    )
}

/// Words a screen reader can find and read. Plain text has no place in the
/// accessibility tree of its own; it needs an element with an id and a role.
pub fn readable(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div()
        .id(id)
        .role(Role::Label)
        // Windows reads a label's words from its value.
        .aria_label(text.clone())
        .aria_value(text.clone())
        .child(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn design_sizes_scale_from_the_base() {
        assert_eq!(u(BASE_SIZE), rems(1.));
        assert_eq!(u(28.), rems(2.));
    }

    /// The Output and Shell switch sits on the 32 px control line.
    #[test]
    fn the_switch_is_as_tall_as_a_button() {
        assert_eq!(SEGMENT_HEIGHT + 2. * 2., BAR_HIT);
    }
}

#[cfg(test)]
mod title_tests {
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn the_title_band_is_as_tall_as_a_windows_11_caption() {
        let (title, bar) = (super::TITLE_HEIGHT, super::BAR_HEIGHT);
        // 32 px inside, and the line.
        assert_eq!(title - 1., 32.);
        assert!(title < bar);
    }

    /// A bar's inside and its controls are both even, so each control has
    /// as much room above it as below it.
    #[test]
    fn bar_controls_sit_in_the_middle() {
        let (bar, hit) = (super::BAR_HEIGHT, super::BAR_HIT);
        let room = (bar - 1.) - hit;
        assert!(room > 0. && room % 2. == 0., "{room}");
        let (title, glyph) = (super::TITLE_HEIGHT, crate::platform::caption::GLYPH_SIZE);
        assert_eq!(((title - 1.) - glyph) % 2., 0.);
    }
}

#[cfg(test)]
mod icon_tests {
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    const SOURCES: [(&str, &str); 9] = [
        ("assistant.rs", include_str!("assistant.rs")),
        ("components.rs", include_str!("components.rs")),
        ("dialogs.rs", include_str!("dialogs.rs")),
        ("settings_form.rs", include_str!("settings_form.rs")),
        ("platform/caption.rs", include_str!("platform/caption.rs")),
        ("workspace/mod.rs", include_str!("workspace/mod.rs")),
        ("workspace/find.rs", include_str!("workspace/find.rs")),
        (
            "workspace/views/mod.rs",
            include_str!("workspace/views/mod.rs"),
        ),
        (
            "workspace/views/code.rs",
            include_str!("workspace/views/code.rs"),
        ),
    ];
    /// The sizes a glyph may take, by name. A number in their place is a
    /// glyph that does not match its neighbours.
    const NAMED: [&str; 4] = ["ICON", "SMALL_ICON", "GLYPH_SIZE", "glyph_size"];

    fn named(size: &str) -> bool {
        NAMED.iter().any(|name| size.trim() == *name)
    }

    #[test]
    fn every_glyph_takes_a_size_from_the_scale() {
        for (file, source) in SOURCES {
            for (at, _) in source.match_indices("glyph(") {
                let call = &source[at..];
                // Skip the definition, other names ending in `glyph` and
                // this test's own text.
                if source[..at].ends_with("fn ") || source[..at].ends_with('_') {
                    continue;
                }
                let args = &call["glyph(".len()..call.find(')').unwrap()];
                let Some((_, size)) = args.split_once(',') else {
                    continue;
                };
                assert!(named(size), "{file}: glyph({args}) is not on the scale");
            }
            for (at, _) in source.match_indices("Icon::new(") {
                let near = &source[at..(at + 90).min(source.len())];
                if let Some(size) = near.split(".size(u(").nth(1) {
                    let size = &size[..size.find(')').unwrap()];
                    // `glyph` itself passes on the size it was given.
                    if file == "components.rs" && size == "size" {
                        continue;
                    }
                    assert!(
                        named(size),
                        "{file}: an icon is {size} px, not on the scale"
                    );
                }
            }
        }
    }
}
