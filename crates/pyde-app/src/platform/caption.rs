//! Minimise, Maximise and Close on Windows, drawn the way Windows 11 draws
//! its own: 46 px wide, the full height of the title band, with the system's
//! own glyphs at 10 px. GPUI Kit's title bar draws them square and heavier.
//!
//! Each button names its part of the window to Windows, so Windows itself
//! handles the click: snap layouts still open when the pointer rests on
//! Maximise, and Close asks about unsaved work the same way as Alt+F4.

use std::sync::OnceLock;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::u;

/// How wide each button is, as Windows 11 draws it.
pub const BUTTON_WIDTH: f32 = 46.;
/// How big each glyph is.
pub const GLYPH_SIZE: f32 = 10.;
/// The red behind Close while the pointer is on it.
pub const CLOSE_HOVER: u32 = 0xc42b1c;

/// One of the three buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caption {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl Caption {
    /// The three buttons, left to right, for a window that is maximised or not.
    pub fn row(maximized: bool) -> [Caption; 3] {
        let middle = if maximized {
            Caption::Restore
        } else {
            Caption::Maximize
        };
        [Caption::Minimize, middle, Caption::Close]
    }

    /// The glyph in the system's icon font: Segoe Fluent Icons on Windows 11
    /// and Segoe MDL2 Assets on Windows 10 put them at the same places.
    pub fn glyph(self) -> char {
        match self {
            Caption::Minimize => '\u{e921}',
            Caption::Maximize => '\u{e922}',
            Caption::Restore => '\u{e923}',
            Caption::Close => '\u{e8bb}',
        }
    }

    /// The app's own drawing of the glyph, for a system without either font.
    fn icon(self) -> IconName {
        match self {
            Caption::Minimize => IconName::WindowMinimize,
            Caption::Maximize => IconName::WindowMaximize,
            Caption::Restore => IconName::WindowRestore,
            Caption::Close => IconName::WindowClose,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Caption::Minimize => "caption-minimize",
            Caption::Maximize => "caption-maximize",
            Caption::Restore => "caption-restore",
            Caption::Close => "caption-close",
        }
    }

    fn area(self) -> WindowControlArea {
        match self {
            Caption::Minimize => WindowControlArea::Min,
            Caption::Maximize | Caption::Restore => WindowControlArea::Max,
            Caption::Close => WindowControlArea::Close,
        }
    }
}

/// The width of all three buttons.
pub fn width() -> Pixels {
    px(BUTTON_WIDTH * 3.)
}

/// The system's icon font, when it has one.
fn glyph_font(cx: &App) -> Option<&'static str> {
    static FONT: OnceLock<Option<&'static str>> = OnceLock::new();
    *FONT.get_or_init(|| {
        let names = cx.text_system().all_font_names();
        ["Segoe Fluent Icons", "Segoe MDL2 Assets"]
            .into_iter()
            .find(|font| names.iter().any(|name| name == font))
    })
}

/// The three buttons, flush with the right edge of the band.
pub fn buttons(window: &Window, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    // Windows lightens or darkens the band behind a button by a fixed step.
    let tint = if theme.is_dark() { white() } else { black() };
    let hover = tint.opacity(0.06);
    let pressed = tint.opacity(0.1);
    let close = rgb(CLOSE_HOVER);
    let ink = if window.is_window_active() {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let font = glyph_font(cx);
    h_flex()
        .h_full()
        .flex_shrink_0()
        .children(Caption::row(window.is_maximized()).map(|caption| {
            let is_close = caption == Caption::Close;
            div()
                .id(caption.id())
                .flex()
                .items_center()
                .justify_center()
                .w(u(BUTTON_WIDTH))
                .h_full()
                .flex_shrink_0()
                .text_color(ink)
                .window_control_area(caption.area())
                .map(|this| {
                    if is_close {
                        this.hover(move |style| style.bg(close).text_color(white()))
                            .active(move |style| style.bg(close.opacity(0.9)).text_color(white()))
                    } else {
                        this.hover(move |style| style.bg(hover))
                            .active(move |style| style.bg(pressed))
                    }
                })
                .map(|this| match font {
                    Some(font) => this.child(
                        div()
                            .font_family(font)
                            .text_size(u(GLYPH_SIZE))
                            .line_height(u(GLYPH_SIZE))
                            .child(caption.glyph().to_string()),
                    ),
                    None => this.child(Icon::new(caption.icon()).size(u(GLYPH_SIZE))),
                })
        }))
}

/// The title band on Windows: `content` on a part of the window Windows lets
/// the learner drag, double-click and snap, then the three buttons.
pub fn title_band(content: impl IntoElement, window: &Window, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    div()
        .id("title-bar")
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .flex_shrink_0()
        .bg(theme.title_bar)
        .border_b_1()
        .border_color(theme.title_bar_border)
        .child(
            h_flex()
                .id("bar")
                .flex_1()
                .h_full()
                .min_w_0()
                // A narrow window cuts the menus short rather than letting
                // them run under the buttons.
                .overflow_hidden()
                .window_control_area(WindowControlArea::Drag)
                .child(content),
        )
        .child(buttons(window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn the_buttons_are_as_wide_as_windows_draws_them() {
        assert_eq!(BUTTON_WIDTH, 46.);
        assert_eq!(GLYPH_SIZE, 10.);
        assert_eq!(width(), px(138.));
    }

    #[test]
    fn maximise_turns_into_restore() {
        assert_eq!(
            Caption::row(false),
            [Caption::Minimize, Caption::Maximize, Caption::Close]
        );
        assert_eq!(
            Caption::row(true),
            [Caption::Minimize, Caption::Restore, Caption::Close]
        );
    }

    #[test]
    fn the_glyphs_are_the_systems_own() {
        assert_eq!(Caption::Minimize.glyph(), '\u{e921}');
        assert_eq!(Caption::Maximize.glyph(), '\u{e922}');
        assert_eq!(Caption::Restore.glyph(), '\u{e923}');
        assert_eq!(Caption::Close.glyph(), '\u{e8bb}');
    }

    /// Windows paints Close this red, with a white glyph, under the pointer.
    #[test]
    fn close_turns_the_windows_red() {
        assert_eq!(CLOSE_HOVER, 0xc42b1c);
    }

    #[test]
    fn each_button_names_its_part_of_the_window() {
        assert!(matches!(Caption::Minimize.area(), WindowControlArea::Min));
        assert!(matches!(Caption::Restore.area(), WindowControlArea::Max));
        assert!(matches!(Caption::Close.area(), WindowControlArea::Close));
    }
}
