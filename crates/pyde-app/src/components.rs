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

use crate::actions::{RunProgram, StopProgram};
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

/// Tabs and panel headers share a baseline across the workspace.
pub const BAR_HEIGHT: f32 = 44.;
pub const ICON: f32 = 18.;
pub const INLINE_ICON: f32 = 16.;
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

/// A button with words on it. The interface font keeps its capitals in the
/// middle of the line, so the label needs no nudge to sit in the middle.
pub fn label_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Motion {
    Motion::new(id).label(label)
}

/// The primary action in the editor's toolbar.
/// While the program runs, it stops it instead.
pub fn run_button(running: bool) -> Motion {
    let button = Motion::new("run")
        .rounded(ButtonRounded::Medium)
        .h(u(HIT))
        .px(u(14.))
        .text_size(u(LABEL))
        .font_weight(FontWeight::SEMIBOLD);
    if running {
        button
            .danger()
            .accessibility_label("Stop")
            .child(glyph(IconName::Square, INLINE_ICON))
            .child(div().text_size(u(LABEL)).child("Stop"))
            .tooltip_with_action("Stop the program", &StopProgram, None)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(StopProgram), cx))
    } else {
        button
            .primary()
            .accessibility_label("Run")
            .child(glyph(IconName::Play, INLINE_ICON))
            .child(div().text_size(u(LABEL)).child("Run"))
            .tooltip_with_action("Run the program", &RunProgram, None)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(RunProgram), cx))
    }
}

/// A quiet square icon button. `selected` tints it with the accent.
pub fn icon_button(id: impl Into<ElementId>, icon: IconName, tooltip: &'static str) -> Motion {
    icon_button_with(id, icon, ICON, tooltip)
}

/// A quiet square icon button whose glyph matches inline glyphs beside it,
/// such as the one in a panel header.
pub fn header_icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    tooltip: &'static str,
) -> Motion {
    icon_button_with(id, icon, INLINE_ICON, tooltip)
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
        .size(u(HIT))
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
/// switch is `HIT` tall, on the same line as the buttons beside it.
pub const SEGMENT_HEIGHT: f32 = HIT - 4.;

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
                div()
                    .text_size(u(TITLE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(
                div()
                    .text_size(u(BODY))
                    .line_height(u(21.))
                    .text_color(theme.muted_foreground)
                    .child(hint),
            ),
    )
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
        assert_eq!(SEGMENT_HEIGHT + 2. * 2., HIT);
    }
}
