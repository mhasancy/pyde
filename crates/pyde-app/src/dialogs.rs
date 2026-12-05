//! About, and Settings or Options, opened the way each system expects.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::*;

use crate::appearance;
use crate::components::{BODY, LABEL, TITLE, u};
use crate::platform::{self, SettingsStyle};
use crate::settings_form::{self, SettingsForm};

/// The app icon, as `tools/make_icon.py` draws it. Windows also shows it on
/// the window and the taskbar; `build.rs` puts it in the program file.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../resources/pyde.png");

/// Grow with the learner's interface size and keep the close button on screen.
pub fn width(window: &Window, preferred: f32) -> Pixels {
    u(preferred)
        .to_pixels(window.rem_size())
        .min((window.viewport_size().width - px(24.)).max(px(1.)))
}

/// A row of dialog buttons in the system's order: OK then Cancel on Windows
/// and Linux, Cancel then OK on macOS. Both sit on the right.
pub fn button_row(ok: Button, cancel: Option<Button>) -> impl IntoElement {
    footer(None, vec![ok], cancel)
}

/// Every dialog's buttons, pinned below its content so they never scroll
/// away. A `utility` button that does not answer the dialog, such as Test or
/// Copy, sits alone on the left. The answers sit on the right in the system's
/// order: the main one (the first of `actions`, drawn in the accent) first on
/// Windows and Linux and last on macOS, and Cancel or Close at the far end
/// from it.
pub fn footer(utility: Option<Button>, actions: Vec<Button>, cancel: Option<Button>) -> Div {
    let mut actions: Vec<Button> = actions
        .into_iter()
        .enumerate()
        .map(|(index, button)| {
            let button = button.min_w(u(80.));
            if index == 0 { button.primary() } else { button }
        })
        .collect();
    let cancel = cancel.map(|button| button.min_w(u(80.)));
    let answers = h_flex().gap(u(8.)).flex_shrink_0();
    let answers = if platform::confirm_button_first() {
        answers.children(actions).children(cancel)
    } else {
        actions.reverse();
        answers.children(cancel).children(actions)
    };
    h_flex()
        .w_full()
        .gap(u(8.))
        .justify_between()
        .child(div().children(utility))
        .child(answers)
}

pub fn app_icon() -> std::sync::Arc<Image> {
    static ICON: std::sync::OnceLock<std::sync::Arc<Image>> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        std::sync::Arc::new(Image::from_bytes(ImageFormat::Png, APP_ICON_PNG.to_vec()))
    })
    .clone()
}

/// About PyDE.
pub fn about(window: &mut Window, cx: &mut App) {
    let icon = app_icon();
    window.open_dialog(cx, move |dialog, window, cx| {
        let theme = cx.theme();
        dialog
            .title("About PyDE")
            .w(width(window, 380.))
            .child(
                v_flex()
                    .gap(u(6.))
                    .items_center()
                    .py(u(8.))
                    .child(img(icon.clone()).size(u(64.)).mb(u(4.)))
                    .child(
                        div()
                            .text_size(u(TITLE + 6.))
                            .font_weight(FontWeight::BOLD)
                            .child("PyDE"),
                    )
                    .child(
                        div()
                            .text_size(u(LABEL))
                            .text_color(theme.muted_foreground)
                            .child(format!("Version {}", env!("CARGO_PKG_VERSION"))),
                    )
                    .child(
                        div()
                            .pt(u(6.))
                            .text_size(u(BODY))
                            .child("A calm place to learn Python."),
                    ),
            )
            .footer(button_row(
                Button::new("about-ok")
                    .label("OK")
                    .on_click(|_, window, cx| window.close_dialog(cx)),
                None,
            ))
    });
}

/// Settings (macOS) or Options (Windows and Linux).
pub fn settings(window: &mut Window, cx: &mut App) {
    match platform::settings_style() {
        // macOS: its own window, and each change applies at once.
        SettingsStyle::ApplyAtOnce => settings_form::open_window(cx),
        // Windows and Linux: a dialog, and changes wait for OK.
        SettingsStyle::OkCancel => {
            let draft = appearance::settings(cx).clone();
            let form = cx.new(|cx| SettingsForm::new(draft, false, window, cx));
            window.open_dialog(cx, move |dialog, window, _| {
                let on_ok = form.clone();
                dialog
                    .title(platform::settings_title())
                    .w(width(window, 560.))
                    // Room under the title, so it does not crowd the first
                    // group's name.
                    .child(div().pt(u(4.)).child(form.clone()))
                    .footer(button_row(
                        Button::new("settings-ok")
                            .label("OK")
                            .on_click(move |_, window, cx| {
                                let settings = on_ok.read(cx).draft().clone();
                                appearance::replace(settings, cx);
                                window.close_dialog(cx);
                            }),
                        Some(
                            Button::new("settings-cancel")
                                .label("Cancel")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        ),
                    ))
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    /// A PNG's width and height, from its header.
    fn png_size(bytes: &[u8]) -> (u32, u32) {
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&bytes[12..16], b"IHDR");
        let word = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        (word(16), word(20))
    }

    #[test]
    fn the_about_icon_stays_sharp_at_the_largest_interface_size() {
        // 64 px in About, at 200 % on a display that doubles every pixel.
        assert_eq!(png_size(APP_ICON_PNG), (256, 256));
    }

    #[test]
    fn the_windows_icon_has_each_size_the_system_asks_for() {
        let ico: &[u8] = include_bytes!("../resources/pyde.ico");
        let le16 = |at: usize| u16::from_le_bytes([ico[at], ico[at + 1]]) as usize;
        let le32 = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
        let mut sizes = Vec::new();
        for entry in (0..le16(4)).map(|index| 6 + 16 * index) {
            let side = if ico[entry] == 0 {
                256
            } else {
                ico[entry] as u32
            };
            let image = &ico[le32(entry + 12)..][..le32(entry + 8)];
            assert_eq!(png_size(image), (side, side));
            sizes.push(side);
        }
        for size in [16, 20, 24, 32, 40, 48, 64, 256] {
            assert!(sizes.contains(&size), "no {size} px icon");
        }
    }
}
