//! Every one-line text field, drawn the same way and eased like a button.
//!
//! The kit's field jumps from its resting edge to a hard focus line. Here the
//! edge darkens a little under the pointer, and on focus it turns to the
//! accent while a soft halo grows around it, both over [`FAST`]. The field is
//! a comfortable 32 px with 10 px of room either side of the words, so a
//! dialog's fields line up with its buttons.

use gpui_kit::base::{Transition, transition};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::{LABEL, u};
use crate::motion::{FAST, mix};

/// The field's height at the default interface size: a button's, so a field
/// and its button sit on one line.
pub const HEIGHT: f32 = 32.;
/// The rounding, matching buttons.
pub const RADIUS: f32 = 8.;
/// How far the focus halo reaches outside the edge.
pub const HALO: f32 = 3.;

/// A text field for `state`, named `label` for assistive technology.
pub fn field(id: impl Into<ElementId>, state: &Entity<InputState>, label: &'static str) -> Field {
    Field {
        id: id.into(),
        state: state.clone(),
        label,
        prefix: None,
        suffix: None,
    }
}

#[derive(IntoElement)]
pub struct Field {
    id: ElementId,
    state: Entity<InputState>,
    label: &'static str,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
}

impl Field {
    /// Something before the words, such as a magnifier.
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Something after the words, such as a count or a button.
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Field {
            id,
            state,
            label,
            prefix,
            suffix,
        } = self;
        let hovered = window.use_keyed_state((id.clone(), "hover"), cx, |_, _| false);
        let focused = state.read(cx).focus_handle(cx).contains_focused(window, cx);
        let theme = cx.theme();
        let policy = Transition::new(FAST).easing(theme.motion_tokens().easing_enter.clone());
        let focus = transition(
            (id.clone(), "focus"),
            if focused { 1. } else { 0. },
            policy.clone(),
            window,
            cx,
        );
        let hover = transition(
            (id.clone(), "hover-phase"),
            if *hovered.read(cx) { 1. } else { 0. },
            policy,
            window,
            cx,
        );
        let theme = cx.theme();
        let resting = mix(theme.input, theme.muted_foreground, 0.35 * hover);
        let edge = mix(resting, theme.ring, focus);
        let halo = u(HALO).to_pixels(window.rem_size());
        let radius = u(RADIUS).to_pixels(window.rem_size());
        let input = Input::new(&state)
            .appearance(false)
            .aria_label(label)
            .with_size(gpui_kit::component::Size::Medium)
            .px_0()
            .py_0()
            .text_size(u(LABEL))
            .text_color(theme.foreground);
        // `Input::h` sizes a many-line field; the style's height sizes this one.
        let input = Styled::h(input, relative(1.));

        div()
            .id(id)
            .relative()
            .w_full()
            .h(u(HEIGHT))
            .flex_shrink_0()
            .on_hover(move |on, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *on;
                    cx.notify();
                });
            })
            .when(focus > 0.01, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(-halo)
                        .bottom(-halo)
                        .left(-halo)
                        .right(-halo)
                        .rounded(radius + halo)
                        .bg(theme.ring.opacity(0.18 * focus)),
                )
            })
            .child(
                h_flex()
                    .absolute()
                    .inset_0()
                    .px(u(10.))
                    .gap(u(6.))
                    .items_center()
                    .rounded(radius)
                    .bg(theme.background)
                    .border_1()
                    .border_color(edge)
                    .children(prefix)
                    .child(div().flex_1().min_w_0().h_full().child(input))
                    .children(suffix),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn a_field_lines_up_with_the_button_beside_it() {
        assert_eq!(HEIGHT, crate::components::HIT);
    }

    /// Every one-line field in a dialog or bar is drawn by `field`, so none
    /// keeps the kit's hard focus line.
    #[test]
    fn every_boxed_field_uses_the_shared_one() {
        for (file, source) in [
            ("settings_form.rs", include_str!("settings_form.rs")),
            ("tools.rs", include_str!("tools.rs")),
            ("workspace/editing.rs", include_str!("workspace/editing.rs")),
            ("workspace/find.rs", include_str!("workspace/find.rs")),
            (
                "workspace/views/code.rs",
                include_str!("workspace/views/code.rs"),
            ),
        ] {
            assert!(
                !source.contains("Input::new("),
                "{file} draws its own field"
            );
        }
    }
}
