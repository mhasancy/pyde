//! The small parts every screen is built from, as `docs/DESIGN.md` sets them
//! out: the Run capsule, quiet icon buttons, the segmented control and chips.
//!
//! Interactive parts are GPUI Kit buttons underneath, so they take keyboard
//! focus, show the focus ring, and answer Enter and Space.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable as _, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::actions::{RunProgram, StopProgram};
use crate::appearance::BASE_SIZE;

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

/// The blue capsule that runs the program: the one primary action on screen.
/// While the program runs, it stops it instead.
pub fn run_button(running: bool) -> Button {
    let button = Button::new("run")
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
pub fn icon_button(id: impl Into<ElementId>, icon: IconName, tooltip: &'static str) -> Button {
    Button::new(id)
        .ghost()
        .small()
        .rounded(ButtonRounded::Size(px(7.)))
        .size(u(HIT))
        .p_0()
        .child(glyph(icon, ICON))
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
) -> Button {
    let theme = cx.theme();
    let button = icon_button(id, icon, tooltip).selected(selected);
    if selected {
        button
            .text_color(theme.primary)
            .bg(theme.primary.opacity(0.12))
    } else {
        button.text_color(theme.muted_foreground)
    }
}

/// Two or more choices in one rounded track, the chosen one raised.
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
            Button::new(SharedString::from(format!("{id}-{index}")))
                .ghost()
                .compact()
                .rounded(ButtonRounded::Size(px(6.)))
                .h(u(26.))
                .px(u(10.))
                .text_size(u(LABEL))
                .font_weight(FontWeight::MEDIUM)
                .accessibility_label(*label)
                .child(div().text_size(u(LABEL)).child(*label))
                .toggled(chosen)
                .when(chosen, |this| {
                    this.bg(theme.background)
                        .shadow_xs()
                        .text_color(theme.foreground)
                })
                .when(!chosen, |this| this.text_color(theme.muted_foreground))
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
}
