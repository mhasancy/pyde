//! Everything that differs between macOS, Windows and Linux.
//!
//! The rest of the app asks this module, and never checks the system itself,
//! so the per-system rules in `docs/GPUI_REBUILD_PLAN.md` live in one place.

use gpui_kit::component::{TITLE_BAR_HEIGHT, TitleBar};
use gpui_kit::*;

pub mod caption;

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

/// The interface font: the system's own on macOS, and Inter, bundled with the
/// app, on Windows and Linux, as in PyDE 0.3.3. Both keep a label's capitals
/// in the middle of its line.
pub fn ui_font() -> &'static str {
    if IS_MAC {
        // Core Text resolves the user's system font.
        ".SystemUIFont"
    } else {
        UI_FAMILY
    }
}

/// The bundled Inter, by the name each text engine files it under.
/// DirectWrite names each weight of a variable font after its optical size
/// as well, here "Text"; asked for plain "Inter Variable", it finds nothing
/// and falls back to Segoe UI in one weight.
pub const UI_FAMILY: &str = if IS_WINDOWS {
    "Inter Variable Text"
} else {
    "Inter Variable"
};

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
/// Windows gets its own wider buttons (`caption`); Linux keeps GPUI Kit's,
/// which follow the desktop's button layout.
pub fn caption_buttons_width() -> Pixels {
    if IS_MAC {
        px(0.)
    } else if IS_WINDOWS {
        caption::width()
    } else {
        TITLE_BAR_HEIGHT * 3.
    }
}

/// How much higher than asked GPUI opens a window on Windows. GPUI places a
/// window as if its invisible resize border were split evenly above and
/// below it, but PyDE draws its own title band, so the whole border is below.
/// A window asked for at the top of the screen would open with the top of
/// the band off it, and every control in the band would look too high.
/// Opening asks this much lower and saving takes it back off, so the window
/// opens exactly where it was. Elsewhere it is nothing.
pub fn window_top_shift() -> Pixels {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
        use windows_sys::Win32::UI::WindowsAndMessaging::{SM_CXPADDEDBORDER, SM_CYSIZEFRAME};
        // SAFETY: both only read system settings.
        let (dpi, border) = unsafe {
            let dpi = GetDpiForSystem();
            let border = GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi)
                + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
            (dpi.max(1), border)
        };
        // GPUI takes off half the border, in device pixels.
        px((border / 2) as f32 * 96. / dpi as f32)
    }
    #[cfg(not(windows))]
    px(0.)
}

/// `bounds` moved down by `by`, whatever state the window is in.
fn lowered(bounds: WindowBounds, by: Pixels) -> WindowBounds {
    let move_down = |b: Bounds<Pixels>| Bounds::new(point(b.origin.x, b.origin.y + by), b.size);
    match bounds {
        WindowBounds::Windowed(b) => WindowBounds::Windowed(move_down(b)),
        WindowBounds::Maximized(b) => WindowBounds::Maximized(move_down(b)),
        WindowBounds::Fullscreen(b) => WindowBounds::Fullscreen(move_down(b)),
    }
}

/// The options for the main window: the system's own chrome in a title bar
/// the app draws into, and Mica behind the chrome on Windows 11.
pub fn main_window_options(cx: &App) -> WindowOptions {
    let saved = crate::panels::layout(cx).window;
    let screens: Vec<_> = cx
        .displays()
        .iter()
        .map(|display| display.visible_bounds())
        .collect();
    let bounds = saved
        .and_then(|placement| restore_bounds(placement, &screens))
        .unwrap_or_else(|| {
            let preferred = size(px(1282.), px(760.));
            let size = cx
                .primary_display()
                .map_or(preferred, |d| preferred.min(&d.visible_bounds().size));
            WindowBounds::centered(None, size, cx)
        });
    let bounds = lowered(bounds, window_top_shift());
    WindowOptions {
        app_id: Some("io.pyde.PyDE".into()),
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(720.), px(460.))),
        window_background: if IS_WINDOWS {
            WindowBackgroundAppearance::MicaBackdrop
        } else {
            WindowBackgroundAppearance::Opaque
        },
        ..TitleBar::window_options()
    }
}

pub fn placement(window: &Window) -> pyde_core::layout::WindowPlacement {
    let state = window.window_bounds();
    // GPUI reports the window where it asked for it, not where it is.
    let b = lowered(state, -window_top_shift()).get_bounds();
    pyde_core::layout::WindowPlacement {
        bounds: [b.origin.x, b.origin.y, b.size.width, b.size.height]
            .map(|v| f32::from(v).round() as i32),
        maximized: matches!(state, WindowBounds::Maximized(_)),
        fullscreen: matches!(state, WindowBounds::Fullscreen(_)),
    }
}

fn restore_bounds(
    saved: pyde_core::layout::WindowPlacement,
    screens: &[Bounds<Pixels>],
) -> Option<WindowBounds> {
    let [x, y, w, h] = saved.bounds.map(|v| px(v as f32));
    if w <= px(0.) || h <= px(0.) {
        return None;
    }
    let original = Bounds::new(point(x, y), size(w, h));
    let screen = screens
        .iter()
        .find(|screen| screen.contains(&original.center()))
        .or_else(|| {
            screens
                .iter()
                .find(|screen| screen.contains(&original.origin))
        })?;
    let size = size(w.max(px(720.)), h.max(px(460.))).min(&screen.size);
    let origin = point(
        x.clamp(screen.left(), screen.right() - size.width),
        y.clamp(screen.top(), screen.bottom() - size.height),
    );
    let bounds = Bounds::new(origin, size);
    Some(if saved.fullscreen {
        WindowBounds::Fullscreen(bounds)
    } else if saved.maximized {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    })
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

    /// Opening lowers the window and saving raises it by the same amount,
    /// so a window opened and closed again stays where it was.
    #[test]
    fn a_window_stays_where_it_was() {
        let shift = window_top_shift();
        if IS_WINDOWS {
            // Half of Windows' bottom border: a few pixels, never nothing.
            assert!(shift > px(0.) && shift < px(12.), "{shift:?}");
        } else {
            assert_eq!(shift, px(0.));
        }
        let saved = Bounds::new(point(px(42.), px(0.)), size(px(1240.), px(720.)));
        for state in [
            WindowBounds::Windowed(saved),
            WindowBounds::Maximized(saved),
        ] {
            let opened = lowered(state, shift);
            assert_eq!(opened.get_bounds().origin.y, saved.origin.y + shift);
            assert_eq!(lowered(opened, -shift).get_bounds(), saved);
        }
    }

    #[test]
    fn shortcuts_use_the_system_modifier() {
        let save = primary!("s");
        if IS_MAC {
            assert_eq!(save, "cmd-s");
        } else {
            assert_eq!(save, "ctrl-s");
        }
    }

    /// PyDE 0.3.3 drew Windows and Linux in Inter, and macOS in its own font.
    /// DirectWrite files Inter's weights under "Inter Variable Text"; asked
    /// for the plain family it finds nothing and uses Segoe UI.
    #[test]
    fn the_interface_font_is_the_one_pyde_0_3_3_used() {
        if IS_MAC {
            assert_eq!(ui_font(), ".SystemUIFont");
        } else if IS_WINDOWS {
            assert_eq!(ui_font(), "Inter Variable Text");
        } else {
            assert_eq!(ui_font(), "Inter Variable");
        }
    }

    #[test]
    fn restored_windows_stay_on_an_attached_display() {
        let screen = Bounds::new(point(px(-1200.), px(0.)), size(px(1200.), px(800.)));
        let mut saved = pyde_core::layout::WindowPlacement {
            bounds: [-1250, -10, 1300, 900],
            maximized: true,
            fullscreen: false,
        };
        assert_eq!(
            restore_bounds(saved, &[screen]),
            Some(WindowBounds::Maximized(screen))
        );
        saved.bounds = [5000, 0, 800, 600];
        assert_eq!(restore_bounds(saved, &[screen]), None);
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
        if IS_WINDOWS {
            assert_eq!(caption_buttons_width(), px(138.));
        }
        assert_eq!(title_bar_leading_inset() > px(0.), IS_MAC);
    }
}
