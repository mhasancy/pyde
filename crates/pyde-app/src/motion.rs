//! How a button answers the pointer and the keyboard, as in PyDE 0.3.3.
//!
//! The colours ease over 120 ms on the desktop curve instead of jumping. A
//! pressed button sinks to 97 % of its size. The focus ring shows only once
//! the keyboard has moved focus, with a clear gap between it and the button,
//! so a click never leaves an outline behind.
//!
//! GPUI Kit's button keeps the work it does well: its size, label, icon,
//! tooltip, accessible name, keyboard and click. [`Motion`] draws everything
//! the learner sees of the button itself on a layer behind it, because GPUI
//! applies hover and pressed colours at once and cannot scale an element.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::base::{Keyframe, Keyframes, Timing, Transition, animate_keyframes, transition};
use gpui_kit::component::button::{
    Button, ButtonCustomVariant, ButtonRounded, ButtonVariant, ButtonVariants,
};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{
    ActiveTheme as _, Disableable, FocusableExt as _, Icon, Selectable, Sizable, Size,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::u;

/// How long a change of colour takes: PyDE 0.3.3's `--motion-fast`.
pub const FAST: Duration = Duration::from_millis(120);
/// How long new content takes to settle: PyDE 0.3.3's `--motion-normal`.
pub const NORMAL: Duration = Duration::from_millis(180);
/// How far new content rises as it fades in.
pub const RISE: f32 = 4.;
/// How small a pressed button gets, as PyDE 0.3.3 scaled it.
pub const PRESS_SCALE: f32 = 0.97;
/// The focus ring's width and the gap between it and the button.
pub const RING_WIDTH: f32 = 2.;
pub const RING_GAP: f32 = 2.;

/// Which of GPUI Kit's looks a button has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The main answer: filled with the accent.
    Primary,
    /// Stop, and answers that lose work.
    Danger,
    /// The kit's default: a light fill with a border.
    Bordered,
    /// A light fill and no border.
    Secondary,
    /// No fill until the pointer is on it.
    Ghost,
    /// A border and no fill.
    Outline,
}

/// The colours a button shows at rest, under the pointer and pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub rest: Hsla,
    pub hover: Hsla,
    pub press: Hsla,
    pub ink: Hsla,
    pub hover_ink: Hsla,
    pub border: Option<Hsla>,
}

impl Tone {
    /// The kit's own colours for this look, so a button eases between the
    /// colours it already had.
    pub fn palette(self, selected: bool, cx: &App) -> Palette {
        let theme = cx.theme();
        let clear = theme.transparent;
        let ghost_hover = if theme.mode.is_dark() {
            theme.accent.opacity(0.5)
        } else {
            theme.accent
        };
        match self {
            Tone::Primary => Palette {
                rest: theme.button_primary,
                hover: theme.button_primary_hover,
                press: theme.button_primary_active,
                ink: theme.button_primary_foreground,
                hover_ink: theme.button_primary_foreground,
                border: None,
            },
            Tone::Danger => Palette {
                rest: theme.button_danger,
                hover: theme.button_danger_hover,
                press: theme.button_danger_active,
                ink: theme.button_danger_foreground,
                hover_ink: theme.button_danger_foreground,
                border: None,
            },
            Tone::Bordered => Palette {
                rest: theme.button,
                hover: theme.button_hover,
                press: theme.button_active,
                ink: theme.button_foreground,
                hover_ink: theme.button_foreground,
                border: Some(theme.input),
            },
            Tone::Secondary => Palette {
                rest: theme.button_secondary,
                hover: theme.button_secondary_hover,
                press: theme.button_secondary_active,
                ink: theme.button_secondary_foreground,
                hover_ink: theme.button_secondary_foreground,
                border: None,
            },
            Tone::Outline => Palette {
                rest: theme.input_background(),
                hover: theme.input.opacity(0.5),
                press: theme.input.opacity(0.7),
                ink: theme.button_foreground,
                hover_ink: theme.button_foreground,
                border: Some(theme.input),
            },
            Tone::Ghost if selected => Palette {
                rest: ghost_hover,
                hover: ghost_hover,
                press: theme.button_active,
                ink: theme.accent_foreground,
                hover_ink: theme.accent_foreground,
                border: None,
            },
            Tone::Ghost => Palette {
                rest: clear,
                hover: ghost_hover,
                press: theme.button_active,
                ink: theme.secondary_foreground,
                hover_ink: theme.accent_foreground,
                border: None,
            },
        }
    }
}

impl Palette {
    /// The fill and the ink at `phase`: 0 at rest, 1 under the pointer and
    /// 2 pressed, and anywhere between while the button eases.
    pub fn at(&self, phase: f32) -> (Hsla, Hsla) {
        let hover = phase.clamp(0., 1.);
        let press = (phase - 1.).clamp(0., 1.);
        let fill = mix(mix(self.rest, self.hover, hover), self.press, press);
        (fill, mix(self.ink, self.hover_ink, hover))
    }
}

/// Mixes two colours as light mixes, so a fade from nothing to a colour
/// passes through that colour, fainter, and not through grey.
pub fn mix(from: Hsla, to: Hsla, amount: f32) -> Hsla {
    let amount = amount.clamp(0., 1.);
    let (a, b) = (Rgba::from(from), Rgba::from(to));
    let alpha = a.a + (b.a - a.a) * amount;
    if alpha <= f32::EPSILON {
        return Hsla::transparent_black();
    }
    let channel = |x: f32, y: f32| (x * a.a + (y * b.a - x * a.a) * amount) / alpha;
    Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha,
    }
    .into()
}

/// Where the pointer is, for one button.
#[derive(Clone, Copy, Debug, Default)]
struct Pointer {
    hovered: bool,
    pressed: bool,
}

/// A button, built the way GPUI Kit's [`Button`] is, that eases between its
/// colours, sinks when pressed, and shows its focus ring for the keyboard
/// only. Every button in PyDE is one, so they all move alike.
#[derive(IntoElement)]
pub struct Motion {
    id: ElementId,
    button: Button,
    tone: Tone,
    outline: bool,
    rounded: ButtonRounded,
    selected: bool,
    disabled: bool,
    palette: Option<Palette>,
    grow: bool,
}

impl Motion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            button: Button::new(id.clone()),
            id,
            tone: Tone::Bordered,
            outline: false,
            rounded: ButtonRounded::Medium,
            selected: false,
            disabled: false,
            palette: None,
            grow: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.button = self.button.icon(icon.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.accessibility_label(label);
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip(tooltip);
        self
    }

    pub fn tooltip_with_action(
        mut self,
        tooltip: impl Into<SharedString>,
        action: &dyn Action,
        context: Option<&str>,
    ) -> Self {
        self.button = self.button.tooltip_with_action(tooltip, action, context);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }

    /// Shows a spinner and stops answering while work runs.
    pub fn loading(mut self, loading: bool) -> Self {
        self.button = self.button.loading(loading);
        self
    }

    /// Tells a screen reader the button is on or off.
    pub fn toggled(mut self, toggled: bool) -> Self {
        self.button = self.button.toggled(toggled);
        self
    }

    pub fn compact(mut self) -> Self {
        self.button = self.button.compact();
        self
    }

    pub fn rounded(mut self, rounded: impl Into<ButtonRounded>) -> Self {
        let rounded = rounded.into();
        self.rounded = rounded;
        self.button = self.button.rounded(rounded);
        self
    }

    /// A border and no fill.
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// Colours of its own, for a button that is not one of the kit's looks.
    pub fn palette(mut self, palette: Palette) -> Self {
        self.palette = Some(palette);
        self
    }

    /// Lets the button take the width its row gives it.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self.button = self.button.w_full();
        self
    }
}

impl ButtonVariants for Motion {
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.tone = match variant {
            ButtonVariant::Primary => Tone::Primary,
            ButtonVariant::Danger => Tone::Danger,
            ButtonVariant::Ghost | ButtonVariant::Link | ButtonVariant::Text => Tone::Ghost,
            ButtonVariant::Secondary => Tone::Secondary,
            _ => Tone::Bordered,
        };
        self
    }
}

impl Selectable for Motion {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.button = self.button.selected(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Disableable for Motion {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.button = self.button.disabled(disabled);
        self
    }
}

impl Sizable for Motion {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.button = self.button.with_size(size);
        self
    }
}

impl Styled for Motion {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl ParentElement for Motion {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.button.extend(elements);
    }
}

impl InteractiveElement for Motion {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.button.interactivity()
    }
}

impl DropdownMenu for Motion {}

impl RenderOnce for Motion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let channel =
            |name: &'static str| ElementId::NamedChild(Arc::new(self.id.clone()), name.into());
        let pointer = window.use_keyed_state(channel("pointer"), cx, |_, _| Pointer::default());
        let grow = self.grow;
        let hover = pointer.clone();
        let down = pointer.clone();
        let up = pointer.clone();
        let out = pointer.clone();
        // The kit's button keeps its one hover listener for its tooltip, so
        // the pointer is watched from around it.
        div()
            .id(channel("hit"))
            .flex()
            .flex_shrink_0()
            .when(grow, |this| this.w_full().min_w_0())
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |pointer, cx| {
                    pointer.hovered = *hovered;
                    cx.notify();
                });
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down.update(cx, |pointer, cx| {
                    pointer.pressed = true;
                    cx.notify();
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up.update(cx, |pointer, cx| {
                    pointer.pressed = false;
                    cx.notify();
                });
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                out.update(cx, |pointer, cx| {
                    pointer.pressed = false;
                    cx.notify();
                });
            })
            .child(Face {
                motion: self,
                pointer,
            })
    }
}

/// What the learner sees of a [`Motion`] button: the eased fill, the ring
/// and the kit's button on top, inside the element that watches the pointer.
#[derive(IntoElement)]
struct Face {
    motion: Motion,
    pointer: Entity<Pointer>,
}

impl RenderOnce for Face {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Face { motion, pointer } = self;
        let Motion {
            id,
            button,
            tone,
            outline,
            rounded,
            selected,
            disabled,
            palette,
            grow,
        } = motion;
        let tone = if outline && tone == Tone::Bordered {
            Tone::Outline
        } else {
            tone
        };
        // The ring needs to know when the button has focus, so the button
        // is given a focus handle kept here rather than making its own.
        let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
        let focus_handle = focus.read(cx).clone();
        let now = *pointer.read(cx);
        let target = match (disabled, now.pressed && now.hovered, now.hovered) {
            (true, ..) => 0.,
            (_, true, _) => 2.,
            (_, _, true) => 1.,
            _ => 0.,
        };
        let theme = cx.theme();
        let policy = Transition::new(FAST).easing(theme.motion_tokens().easing_enter.clone());
        let ring_color = theme.ring;
        let radius = match rounded {
            ButtonRounded::None => px(0.),
            ButtonRounded::Small => theme.radius * 0.5,
            ButtonRounded::Medium => theme.radius,
            ButtonRounded::Large => theme.radius * 2.,
            ButtonRounded::Size(radius) => radius,
        };
        let palette = palette.unwrap_or_else(|| tone.palette(selected, cx));
        let phase = transition((id.clone(), "phase"), target, policy.clone(), window, cx);
        let keyboard = focus_handle.is_focused(window) && window.last_input_was_keyboard();
        let ring = transition(
            (id.clone(), "ring"),
            if keyboard { 1. } else { 0. },
            policy,
            window,
            cx,
        );

        let (fill, ink) = palette.at(phase);
        let (fill, border) = if disabled {
            let fade = if matches!(tone, Tone::Primary | Tone::Danger) {
                0.35
            } else {
                0.5
            };
            (
                fill.opacity(fade),
                palette.border.map(|border| border.opacity(0.5)),
            )
        } else {
            (fill, palette.border)
        };
        // A percentage inset shrinks the layer by the same share of its
        // width and of its height, as CSS's `scale` does.
        let inset = relative((1. - PRESS_SCALE) / 2. * (phase - 1.).clamp(0., 1.));
        let layer = div()
            .absolute()
            .top(inset)
            .bottom(inset)
            .left(inset)
            .right(inset)
            .rounded(radius)
            .bg(fill)
            .when_some(border, |layer, border| {
                layer.border_1().border_color(border)
            });
        let outside = u(RING_GAP + RING_WIDTH).to_pixels(window.rem_size());
        let ring = (ring > 0.01).then(|| {
            div()
                .absolute()
                .top(-outside)
                .bottom(-outside)
                .left(-outside)
                .right(-outside)
                .rounded(radius + outside)
                .border(u(RING_WIDTH))
                .border_color(ring_color.opacity(ring))
        });

        let clear = cx.theme().transparent;
        let colours = ButtonCustomVariant::new(cx)
            .color(clear)
            .hover(clear)
            .active(clear)
            .foreground(ink)
            .hover_foreground(ink);
        let button = button
            .with_variant(ButtonVariant::Custom(colours))
            .track_focus(&focus_handle)
            .focus_ring(false);

        div()
            .relative()
            .flex()
            .flex_shrink_0()
            .when(grow, |this| this.w_full().min_w_0())
            .children(ring)
            .child(layer)
            .child(button)
    }
}

/// Content that fades in and rises [`RISE`] px into place over [`NORMAL`]
/// whenever `key` is new: a different view, the other console, a bar that
/// has just opened. The same key drawn again stays still. With reduced
/// motion the content is simply there.
pub fn reveal(key: impl Into<ElementId>, content: impl IntoElement) -> Reveal {
    Reveal {
        key: key.into(),
        content: content.into_any_element(),
        fill: false,
    }
}

#[derive(IntoElement)]
pub struct Reveal {
    key: ElementId,
    content: AnyElement,
    fill: bool,
}

impl Reveal {
    /// Take the room left in a column, as a panel's body does.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
}

impl RenderOnce for Reveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frames = Keyframes::try_new([Keyframe::new(0., 0f32), Keyframe::new(1., 1f32)])
            .expect("two frames, in order");
        let easing = cx.theme().motion_tokens().easing_enter.clone();
        let shown = animate_keyframes(
            (self.key, "reveal"),
            &frames,
            Timing::new(NORMAL).ease(easing),
            window,
            cx,
        )
        .value;
        div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .when(self.fill, |this| this.flex_1().min_h_0().size_full())
            .top(u(RISE * (1. - shown)))
            .opacity(shown)
            .child(self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    fn close(a: Hsla, b: Hsla) -> bool {
        let (a, b) = (Rgba::from(a), Rgba::from(b));
        [a.r - b.r, a.g - b.g, a.b - b.b, a.a - b.a]
            .iter()
            .all(|d| d.abs() < 0.01)
    }

    #[test]
    fn a_fade_from_nothing_keeps_its_colour() {
        let blue = Hsla::from(rgb(0x285abb));
        let half = mix(Hsla::transparent_black(), blue, 0.5);
        assert!(close(half, blue.opacity(0.5)), "{half:?}");
    }

    #[test]
    fn mixing_lands_on_both_ends() {
        let blue = Hsla::from(rgb(0x285abb));
        let red = Hsla::from(rgb(0xc42b1c));
        assert!(close(mix(blue, red, 0.), blue));
        assert!(close(mix(blue, red, 1.), red));
    }

    #[test]
    fn the_phase_walks_rest_hover_and_press() {
        let palette = Palette {
            rest: rgb(0x000000).into(),
            hover: rgb(0x808080).into(),
            press: rgb(0xffffff).into(),
            ink: rgb(0x111111).into(),
            hover_ink: rgb(0x222222).into(),
            border: None,
        };
        assert!(close(palette.at(0.).0, palette.rest));
        assert!(close(palette.at(1.).0, palette.hover));
        assert!(close(palette.at(2.).0, palette.press));
        assert!(close(palette.at(1.).1, palette.hover_ink));
    }

    #[test]
    fn a_press_matches_pyde_0_3_3() {
        assert_eq!(FAST, Duration::from_millis(120));
        assert_eq!(PRESS_SCALE, 0.97);
    }
}
