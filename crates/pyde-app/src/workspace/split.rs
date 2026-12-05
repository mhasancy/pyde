use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::resizable::{HandleEdge, resize_handle};
use gpui_kit::*;

use super::{Workspace, panels, platform};
use crate::appearance::BASE_SIZE;
use crate::components::u;

#[derive(Clone, Copy)]
pub(super) struct Divider(pub Axis);

impl Workspace {
    pub(super) fn divider(
        &self,
        axis: Axis,
        default: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let side = axis == Axis::Horizontal;
        let id = if side {
            "side-divider"
        } else {
            "bottom-divider"
        };
        let focus = if side {
            &self.side_focus
        } else {
            &self.bottom_focus
        };
        let ring = cx.theme().ring;
        let click_focus = focus.clone();
        resize_handle(id, axis)
            .inside(HandleEdge::Leading)
            .role(Role::Splitter)
            .aria_label(if side {
                "Side panel width"
            } else {
                "Bottom panel height"
            })
            .aria_description("Use the arrow keys to resize this panel.")
            .track_focus(focus)
            .on_click(move |_, window, cx| click_focus.focus(window, cx))
            .focus_visible(move |style| style.bg(ring))
            .on_drag(Divider(axis), |_, _, _, cx| cx.new(|_| EmptyView))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                let delta = match (axis, event.keystroke.key.as_str()) {
                    (Axis::Horizontal, "left") | (Axis::Vertical, "up") => 24.,
                    (Axis::Horizontal, "right") | (Axis::Vertical, "down") => -24.,
                    _ => return,
                };
                let saved = if side {
                    this.side_width_override
                } else {
                    this.bottom_height_override
                };
                let size = saved.map(f32::from).unwrap_or(default);
                let (_, max) = limits(axis, window);
                this.resize_panel(axis, size.min(max) + delta, window, cx);
                cx.stop_propagation();
            }))
    }

    pub(super) fn drag_divider(
        &mut self,
        event: &DragMoveEvent<Divider>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let axis = event.drag(cx).0;
        let pointer = event.event.position;
        let viewport = window.viewport_size();
        let extent = match axis {
            Axis::Horizontal => viewport.width - pointer.x,
            Axis::Vertical => viewport.height - pointer.y - u(30.).to_pixels(window.rem_size()),
        };
        self.resize_panel(axis, extent / window.rem_size() * BASE_SIZE, window, cx);
    }

    fn resize_panel(
        &mut self,
        axis: Axis,
        requested: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let (min, max) = limits(axis, window);
        let size = Some(requested.clamp(min, max).round() as u16);
        let value = if axis == Axis::Horizontal {
            &mut self.side_width_override
        } else {
            &mut self.bottom_height_override
        };
        if *value != size {
            *value = size;
            cx.notify();
        }
    }

    pub(super) fn remember_window(&self, window: &Window, cx: &mut Context<Self>) {
        panels::change(cx, |layout| {
            layout.window = Some(platform::placement(window));
            layout.side_width = self.side_width_override;
            layout.bottom_height = self.bottom_height_override;
        });
    }
}

fn limits(axis: Axis, window: &Window) -> (f32, f32) {
    let viewport = window.viewport_size();
    let (minimum, available) = match axis {
        Axis::Horizontal => (180_f32, viewport.width * 0.55),
        Axis::Vertical => (
            100_f32,
            (viewport.height - u(74.).to_pixels(window.rem_size())) * 0.52,
        ),
    };
    let max = (available / window.rem_size() * BASE_SIZE).max(1.);
    (minimum.min(max), max)
}
