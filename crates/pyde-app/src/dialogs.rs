//! About, and Settings or Options, opened the way each system expects.

use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::dialog::{Dialog, DialogEntrance};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::*;

use crate::components::{BODY, LABEL, Motion, SMALL, SMALL_ICON, TITLE, glyph, label_button, u};
use crate::platform::{self, SettingsStyle};
use crate::settings_form::{self, SettingsForm};
use crate::{about, appearance};

/// The app icon, as `tools/make_icon.py` draws it. Windows also shows it on
/// the window and the taskbar; `build.rs` puts it in the program file.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../resources/pyde.png");

/// Every dialog arrives as PyDE 0.3.3's did: it fades in and settles a few
/// pixels into place, instead of sliding down from the top of the window.
pub fn calm(dialog: Dialog) -> Dialog {
    dialog.entrance(DialogEntrance::FadeSlide)
}

/// Grow with the learner's interface size and keep the close button on screen.
pub fn width(window: &Window, preferred: f32) -> Pixels {
    u(preferred)
        .to_pixels(window.rem_size())
        .min((window.viewport_size().width - px(24.)).max(px(1.)))
}

/// A row of dialog buttons in the system's order: OK then Cancel on Windows
/// and Linux, Cancel then OK on macOS. Both sit on the right.
pub fn button_row(ok: Motion, cancel: Option<Motion>) -> impl IntoElement {
    footer(None, vec![ok], cancel)
}

/// Every dialog's buttons, pinned below its content so they never scroll
/// away, under a line across the dialog. A `utility` button that does not answer the dialog, such as Test or
/// Copy, sits alone on the left. The answers sit on the right in the system's
/// order: the main one (the first of `actions`, drawn in the accent) first on
/// Windows and Linux and last on macOS, and Cancel or Close at the far end
/// from it.
pub fn footer(utility: Option<Motion>, actions: Vec<Motion>, cancel: Option<Motion>) -> Div {
    let mut actions: Vec<Motion> = actions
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
    v_flex()
        .w_full()
        .gap(px(DIALOG_PADDING))
        .child(FooterRule)
        .child(
            h_flex()
                .w_full()
                .gap(u(8.))
                .justify_between()
                .child(div().children(utility))
                .child(answers),
        )
}

/// GPUI Kit's dialog padding, which it sets in pixels, not in the interface
/// size.
pub const DIALOG_PADDING: f32 = 16.;

/// The line between a dialog's content and its buttons, from edge to edge as
/// desktop dialogs draw it. It reads the theme when drawn, so `footer` needs
/// none.
#[derive(IntoElement)]
struct FooterRule;

impl RenderOnce for FooterRule {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .h(px(1.))
            .mx(px(-DIALOG_PADDING))
            .bg(cx.theme().border)
    }
}

pub fn app_icon() -> std::sync::Arc<Image> {
    static ICON: std::sync::OnceLock<std::sync::Arc<Image>> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        std::sync::Arc::new(Image::from_bytes(ImageFormat::Png, APP_ICON_PNG.to_vec()))
    })
    .clone()
}

/// Puts `text` on the clipboard and says so.
fn copy(text: String, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    window.push_notification(Notification::success("Copied."), cx);
}

/// A small quiet button that copies `text`.
fn copy_button(id: &'static str, what: &'static str, text: String) -> Motion {
    Motion::new(id)
        .ghost()
        .xsmall()
        .size(u(24.))
        .p_0()
        .child(glyph(IconName::Copy, SMALL_ICON))
        .accessibility_label(what)
        .tooltip(what)
        .on_click(move |_, window, cx| copy(text.clone(), window, cx))
}

/// A line across the dialog between its parts.
fn rule(cx: &App) -> Div {
    div().w_full().h(px(1.)).bg(cx.theme().border)
}

/// One fact in About: its name on the left, the fact on the right.
fn fact(name: &'static str, value: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .w_full()
        .min_h(u(28.))
        .gap(u(16.))
        .items_center()
        .justify_between()
        .text_size(u(LABEL))
        .child(
            div()
                .flex_shrink_0()
                .text_color(cx.theme().muted_foreground)
                .child(name),
        )
        .child(h_flex().min_w_0().gap(u(2.)).items_center().child(value))
}

/// About PyDE, laid out as desktop apps lay it out: the icon, the name and
/// what it is, then its version, the Python it found, the system, and how to
/// write to the author, then the copyright and licence. `python` is the
/// version found, if one was.
pub fn about(python: Option<String>, window: &mut Window, cx: &mut App) {
    let icon = app_icon();
    window.open_dialog(cx, move |dialog, window, cx| {
        let dialog = calm(dialog);
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let details = about::details(python.as_deref());
        let header = v_flex()
            .gap(u(4.))
            .items_center()
            .child(img(icon.clone()).size(u(64.)).mb(u(6.)))
            .child(
                div()
                    .text_size(u(TITLE + 4.))
                    .font_weight(FontWeight::BOLD)
                    .child(about::NAME),
            )
            .child(
                div()
                    .text_size(u(BODY))
                    .text_color(muted)
                    .child(about::TAGLINE),
            );
        let email = Motion::new("about-email")
            .ghost()
            .xsmall()
            .h(u(24.))
            .px(u(6.))
            .child(
                h_flex()
                    .gap(u(6.))
                    .items_center()
                    .text_size(u(LABEL))
                    .text_color(theme.link)
                    .child(glyph(IconName::Mail, SMALL_ICON))
                    .child(about::EMAIL),
            )
            .accessibility_label("Write an email to the author")
            .tooltip("Write an email")
            .on_click(|_, _, cx| cx.open_url(&about::email_link()));
        let facts = v_flex()
            .gap(u(2.))
            .child(fact("Version", div().child(about::version()), cx))
            .child(fact("Released", div().child(about::RELEASE_DATE), cx))
            .child(fact(
                "Python",
                div()
                    .truncate()
                    .child(about::python_line(python.as_deref())),
                cx,
            ))
            .child(fact("System", div().child(about::system()), cx))
            .child(fact(
                "Contact",
                h_flex()
                    .gap(u(2.))
                    .items_center()
                    .child(email)
                    .child(copy_button(
                        "about-copy-email",
                        "Copy email address",
                        about::EMAIL.to_string(),
                    )),
                cx,
            ));
        let licence = div()
            .w_full()
            .text_center()
            .text_size(u(SMALL))
            .text_color(muted)
            .child(format!(
                "{}. Released under the {} License.",
                about::copyright(),
                about::LICENSE
            ));
        let copy_details = label_button("about-copy-details", "Copy details")
            .on_click(move |_, window, cx| copy(details.clone(), window, cx));
        dialog
            .title("About PyDE")
            .w(width(window, 400.))
            .child(
                v_flex()
                    .gap(u(16.))
                    .pt(u(8.))
                    .pb(u(4.))
                    .child(header)
                    .child(rule(cx))
                    .child(facts)
                    .child(rule(cx))
                    .child(licence),
            )
            .footer(footer(
                Some(copy_details),
                vec![
                    label_button("about-ok", "OK")
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                ],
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
                let dialog = calm(dialog);
                let on_ok = form.clone();
                dialog
                    .title(platform::settings_title())
                    .w(width(window, 560.))
                    // Room under the title, so it does not crowd the first
                    // group's name.
                    .child(div().pt(u(4.)).child(form.clone()))
                    .footer(button_row(
                        label_button("settings-ok", "OK").on_click(move |_, window, cx| {
                            let settings = on_ok.read(cx).draft().clone();
                            appearance::replace(settings, cx);
                            window.close_dialog(cx);
                        }),
                        Some(
                            label_button("settings-cancel", "Cancel")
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

    /// Every dialog fades in and settles as PyDE 0.3.3's did, a new one too.
    #[test]
    fn every_dialog_fades_in_and_settles() {
        for (file, source) in [
            ("dialogs.rs", include_str!("dialogs.rs")),
            ("tools.rs", include_str!("tools.rs")),
            ("workspace/editing.rs", include_str!("workspace/editing.rs")),
        ] {
            assert_eq!(
                source.matches("open_dialog(").count(),
                source.matches("calm(dialog)").count(),
                "a dialog in {file} opens without `calm`"
            );
        }
    }

    /// Every dialog's buttons sit under the line `footer` draws.
    #[test]
    fn every_dialog_footer_has_its_line() {
        for (file, source) in [
            ("dialogs.rs", include_str!("dialogs.rs")),
            ("tools.rs", include_str!("tools.rs")),
            ("workspace/editing.rs", include_str!("workspace/editing.rs")),
        ] {
            for (at, _) in source.match_indices(".footer(") {
                // This test's own text names the call in quotes.
                if source[..at].ends_with('"') {
                    continue;
                }
                let next = source[at + ".footer(".len()..].trim_start();
                assert!(
                    next.starts_with("footer(")
                        || next.starts_with("button_row(")
                        || next.starts_with("dialogs::button_row("),
                    "a dialog in {file} draws its own footer"
                );
            }
        }
    }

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
