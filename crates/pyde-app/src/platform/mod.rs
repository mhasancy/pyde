//! Everything that differs between macOS, Windows and Linux.
//!
//! The rest of the app asks this module, and never checks the system itself,
//! so the per-system rules in `docs/GPUI_REBUILD_PLAN.md` live in one place.

use gpui_kit::component::{TITLE_BAR_HEIGHT, TitleBar};
use gpui_kit::*;

/// Whether this is a Mac build.
pub const IS_MAC: bool = cfg!(target_os = "macos");

/// Whether this is a Windows build.
pub const IS_WINDOWS: bool = cfg!(target_os = "windows");

/// Spells a shortcut with the system's main modifier: `cmd` on macOS and
/// `ctrl` elsewhere. Key bindings keep their text for the life of the app, so
/// this gives a `&'static str` without leaking.
#[macro_export]
macro_rules! primary {
    ($rest:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $rest)
        } else {
            concat!("ctrl-", $rest)
        }
    };
}

/// The menus sit in the title band everywhere except macOS, which has the
/// global menu bar at the top of the screen.
pub fn menus_in_title_bar() -> bool {
    !IS_MAC
}

/// The name of the settings command: "Settings…" on macOS (in the app menu)
/// and "Options…" on Windows and Linux (in the Tools menu).
pub fn settings_label() -> &'static str {
    if IS_MAC { "Settings…" } else { "Options…" }
}

/// The title of the settings window.
pub fn settings_title() -> &'static str {
    if IS_MAC { "Settings" } else { "Options" }
}

/// How settings are changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsStyle {
    /// macOS: every change applies at once, and the window just closes.
    ApplyAtOnce,
    /// Windows and Linux: changes wait for OK, and Cancel drops them.
    OkCancel,
}

/// How this system's settings window behaves.
pub fn settings_style() -> SettingsStyle {
    if IS_MAC {
        SettingsStyle::ApplyAtOnce
    } else {
        SettingsStyle::OkCancel
    }
}

/// Whether the confirming button comes first in a row of dialog buttons.
/// Windows puts OK before Cancel; macOS puts Cancel first and OK on the right.
pub fn confirm_button_first() -> bool {
    !IS_MAC
}

/// The system's own interface font.
pub fn ui_font() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        // GPUI's Linux alias is a fixed family. Fontconfig resolves the
        // desktop's UI alias to a family the text engine can actually load.
        static FAMILY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        FAMILY.get_or_init(|| {
            read_setting("fc-match", &["-f", "%{family[0]}", "system-ui"])
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| ".SystemUIFont".into())
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        // DirectWrite and Core Text resolve the user's system font.
        ".SystemUIFont"
    }
}

/// Whether the learner asked their system for less motion. Moving parts,
/// such as a spinning "running" icon, then stand still.
pub fn reduce_motion() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
        };
        let mut animate: i32 = 1;
        // SAFETY: the call writes one BOOL into `animate`, which outlives it.
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                (&mut animate as *mut i32).cast(),
                0,
            )
        };
        ok != 0 && animate == 0
    }
    #[cfg(target_os = "macos")]
    {
        read_setting(
            "defaults",
            &["read", "com.apple.universalaccess", "reduceMotion"],
        )
        .is_some_and(|value| value == "1")
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        read_setting(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "enable-animations"],
        )
        .is_some_and(|value| value == "false")
    }
}

/// One system setting, read through the system's own command line tool.
#[cfg(unix)]
fn read_setting(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// The code font. It is bundled with the app, so it is the same everywhere.
pub fn mono_font() -> &'static str {
    "JetBrains Mono"
}

/// The space at the left of the title band that the system keeps for its own
/// buttons: the traffic lights on macOS, nothing elsewhere.
pub fn title_bar_leading_inset() -> Pixels {
    if IS_MAC { px(72.) } else { px(0.) }
}

/// The width of the window buttons the app draws at the right of the title
/// band: Minimise, Maximise and Close on Windows and Linux, none on macOS.
pub fn caption_buttons_width() -> Pixels {
    if IS_MAC {
        px(0.)
    } else {
        TITLE_BAR_HEIGHT * 3.
    }
}

/// The options for the main window: the system's own chrome in a title bar
/// the app draws into, and Mica behind the chrome on Windows 11.
pub fn main_window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        app_id: Some("io.pyde.PyDE".into()),
        window_bounds: Some(WindowBounds::centered(None, size(px(1282.), px(760.)), cx)),
        window_min_size: Some(size(px(720.), px(460.))),
        window_background: if IS_WINDOWS {
            WindowBackgroundAppearance::MicaBackdrop
        } else {
            WindowBackgroundAppearance::Opaque
        },
        ..TitleBar::window_options()
    }
}

/// The options for the settings window: small, fixed, and centred.
pub fn settings_window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        app_id: Some("io.pyde.PyDE".into()),
        window_bounds: Some(WindowBounds::centered(None, size(px(560.), px(620.)), cx)),
        window_min_size: Some(size(px(480.), px(420.))),
        is_resizable: false,
        is_minimizable: false,
        ..TitleBar::window_options()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn shortcuts_use_the_system_modifier() {
        let save = primary!("s");
        if IS_MAC {
            assert_eq!(save, "cmd-s");
        } else {
            assert_eq!(save, "ctrl-s");
        }
    }

    #[test]
    fn settings_follow_the_system_convention() {
        if IS_MAC {
            assert_eq!(settings_label(), "Settings…");
            assert_eq!(settings_style(), SettingsStyle::ApplyAtOnce);
            assert!(!confirm_button_first());
            assert!(!menus_in_title_bar());
        } else {
            assert_eq!(settings_label(), "Options…");
            assert_eq!(settings_style(), SettingsStyle::OkCancel);
            assert!(confirm_button_first());
            assert!(menus_in_title_bar());
        }
    }

    #[test]
    fn only_windows_and_linux_draw_window_buttons() {
        assert_eq!(caption_buttons_width() == px(0.), IS_MAC);
        assert_eq!(title_bar_leading_inset() > px(0.), IS_MAC);
    }
}
