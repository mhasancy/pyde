//! About, and Settings or Options, opened the way each system expects.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::*;

use crate::appearance;
use crate::components::{BODY, LABEL, TITLE, u};
use crate::platform::{self, SettingsStyle};
use crate::settings_form::{self, SettingsForm};

/// A row of dialog buttons in the system's order: OK then Cancel on Windows
/// and Linux, Cancel then OK on macOS. Both sit on the right.
pub fn button_row(ok: Button, cancel: Option<Button>) -> impl IntoElement {
    let ok = ok.primary().min_w(u(80.));
    let cancel = cancel.map(|button| button.min_w(u(80.)));
    let row = h_flex().w_full().justify_end().gap(u(8.));
    if platform::confirm_button_first() {
        row.child(ok).children(cancel)
    } else {
        row.children(cancel).child(ok)
    }
}

/// About PyDE.
pub fn about(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, cx| {
        let theme = cx.theme();
        dialog
            .w(px(380.))
            .child(
                v_flex()
                    .gap(u(6.))
                    .items_center()
                    .py(u(8.))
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
            window.open_dialog(cx, move |dialog, _, _| {
                let on_ok = form.clone();
                dialog
                    .title(platform::settings_title())
                    .w(px(560.))
                    // Room under the title, so it does not crowd the first
                    // group's name.
                    .child(div().pt(u(10.)).child(form.clone()))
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
