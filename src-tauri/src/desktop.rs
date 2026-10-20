use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "macos")]
use tauri::Emitter;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

#[derive(Default)]
pub struct Lifecycle {
    pub quitting: AtomicBool,
}

fn fitted_dimension(requested: f64, work: u32, frame: u32, scale: f64) -> f64 {
    requested.min((f64::from(work.saturating_sub(frame)) / scale - 16.0).max(1.0))
}

pub fn fit_window(window: &tauri::WebviewWindow, minimum: (f64, f64)) -> tauri::Result<()> {
    if let Some(monitor) = window.current_monitor()? {
        let scale = monitor.scale_factor();
        let inner = window.inner_size()?;
        let outer = window.outer_size()?;
        let work = monitor.work_area();
        // The normal minimum can itself exceed a small or heavily scaled display.
        window.set_min_size(Some(tauri::LogicalSize::new(
            fitted_dimension(
                minimum.0,
                work.size.width,
                outer.width.saturating_sub(inner.width),
                scale,
            ),
            fitted_dimension(
                minimum.1,
                work.size.height,
                outer.height.saturating_sub(inner.height),
                scale,
            ),
        )))?;
        window.set_size(tauri::LogicalSize::new(
            fitted_dimension(
                f64::from(inner.width) / scale,
                work.size.width,
                outer.width.saturating_sub(inner.width),
                scale,
            ),
            fitted_dimension(
                f64::from(inner.height) / scale,
                work.size.height,
                outer.height.saturating_sub(inner.height),
                scale,
            ),
        ))?;
        let outer = window.outer_size()?;
        window.set_position(tauri::PhysicalPosition::new(
            work.position.x + (work.size.width.saturating_sub(outer.width) / 2) as i32,
            work.position.y + (work.size.height.saturating_sub(outer.height) / 2) as i32,
        ))?;
    }
    Ok(())
}

#[tauri::command]
pub async fn open_settings(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("settings") {
        window
            .show()
            .and_then(|()| window.set_focus())
            .map_err(|_| "Settings could not open. Try again.".to_string())?;
        return Ok(());
    }
    let mut builder = WebviewWindowBuilder::new(
        &app,
        "settings",
        WebviewUrl::App("index.html?window=settings".into()),
    )
    .title("PyDE Settings")
    .inner_size(780.0, 620.0)
    .min_inner_size(420.0, 400.0)
    .minimizable(false)
    .maximizable(false)
    .decorations(cfg!(target_os = "macos"))
    .visible(false)
    .center();
    if let Some(directory) = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .and_then(|window| window.data_directory.clone())
    {
        builder = builder.data_directory(directory);
    }
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        builder = builder
            .transparent(true)
            .background_color(tauri::window::Color(0, 0, 0, 0));
        // Settings and the editor must use the same platform material.
        if let Some(effects) = app
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == "main")
            .and_then(|window| window.window_effects.clone())
        {
            builder = builder.effects(effects);
        }
    }
    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true)
            .traffic_light_position(tauri::LogicalPosition::new(16.0, 22.0));
    }
    #[cfg(target_os = "windows")]
    {
        builder = builder.no_redirection_bitmap(true);
    }
    let window = builder
        .build()
        .map_err(|_| "Settings could not open. Try again.".to_string())?;
    if let Err(error) = fit_window(&window, (420.0, 400.0)) {
        log::warn!("Could not fit Settings to the display: {error}");
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(4));
        if !window.is_visible().unwrap_or(true) {
            let _ = window.show();
        }
    });
    Ok(())
}

#[tauri::command]
pub fn request_app_quit(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn finish_app_quit(app: AppHandle, lifecycle: State<'_, Lifecycle>) {
    lifecycle.quitting.store(true, Ordering::SeqCst);
    app.exit(0);
}

#[tauri::command]
pub async fn hide_main_window(
    app: AppHandle,
    runs: State<'_, crate::runner::Runs>,
) -> Result<(), String> {
    let runs = runs.inner().clone();
    tauri::async_runtime::spawn_blocking(move || runs.stop_all())
        .await
        .map_err(|_| "The program could not stop. Press Stop and try closing again.".to_string())?;
    app.get_webview_window("main")
        .ok_or("The window could not close. Try again.")?
        .hide()
        .map_err(|_| "The window could not close. Try again.".to_string())
}

#[cfg(target_os = "macos")]
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(target_os = "macos")]
pub fn request_close_check(app: &AppHandle) {
    show_main(app);
    if let Err(error) = app.emit_to("main", "pyde:quit-requested", ()) {
        log::warn!("Could not ask to save before quitting: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::fitted_dimension;

    #[test]
    fn windows_material_uses_a_transparent_webview_without_a_startup_flash() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.windows.conf.json"))
                .expect("Windows config");
        let window: tauri::utils::config::WindowConfig =
            serde_json::from_value(config["app"]["windows"][0].clone()).expect("main window");
        assert!(window.transparent);
        assert!(window.no_redirection_bitmap);
        assert!(!window.visible);
        let effects = window.window_effects.as_ref().expect("native material");
        assert_eq!(
            serde_json::to_value(&effects.effects).expect("effect names"),
            serde_json::json!(["mica"])
        );
    }

    #[test]
    fn macos_material_has_an_older_system_fallback() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.macos.conf.json")).expect("macOS config");
        let window: tauri::utils::config::WindowConfig =
            serde_json::from_value(config["app"]["windows"][0].clone()).expect("main window");
        assert!(window.transparent);
        let effects = window.window_effects.as_ref().expect("native material");
        assert_eq!(
            serde_json::to_value(&effects.effects).expect("effect names"),
            serde_json::json!(["liquidGlassRegular", "sidebar"])
        );
        assert!(effects.interactive);
    }

    #[test]
    fn keeps_windows_inside_the_work_area_including_borders_and_scaling() {
        assert_eq!(fitted_dimension(800.0, 728, 2, 1.0), 710.0);
        assert_eq!(fitted_dimension(800.0, 1440, 40, 2.0), 684.0);
        assert_eq!(fitted_dimension(620.0, 1920, 2, 1.0), 620.0);
        assert_eq!(fitted_dimension(760.0, 1366, 2, 2.0), 666.0);
    }
}
