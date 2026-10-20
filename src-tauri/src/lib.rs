//! PyDE desktop backend.
//!
//! The React UI (`../src`) calls these Tauri commands to run learner programs,
//! read and save files, and talk to an optional local model. See docs/ARCHITECTURE.md.

mod ai;
mod desktop;
mod files;
mod open_files;
mod process;
mod python;
mod runner;
mod terminal;
mod utf8;
#[cfg(windows)]
mod windows_icon;

use tauri::RunEvent;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let runs = runner::Runs::default();
    let open_files = open_files::OpenFiles::default();
    open_files.add(std::env::args_os().skip(1).map(std::path::PathBuf::from));
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(runs.clone())
        .manage(open_files)
        .manage(python::PythonCache::default())
        .manage(desktop::Lifecycle::default())
        .setup(|app| {
            runner::sweep_temp_dirs();
            if let Ok(dir) = tauri::Manager::path(app).resource_dir() {
                python::set_bundled_dir(dir);
            }
            // The UI shows the window after its first paint; never leave it hidden if that fails.
            if let Some(window) = tauri::Manager::get_webview_window(app, "main") {
                if let Err(error) = desktop::fit_window(&window, (760.0, 480.0)) {
                    log::warn!("Could not fit the editor to the display: {error}");
                }
                #[cfg(windows)]
                if let Err(error) = unsafe { windows_icon::set_taskbar_icon(window.hwnd()?.0) } {
                    log::warn!("Could not set the Windows taskbar icon: {error}");
                }
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    if !window.is_visible().unwrap_or(true) {
                        let _ = window.show();
                    }
                });
            }
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            python::detect_python,
            runner::run_program,
            runner::send_input,
            runner::close_input,
            runner::stop_program,
            runner::debug_command,
            runner::python_tool_request,
            terminal::run_in_terminal,
            terminal::open_system_terminal,
            terminal::pip_change,
            python::pip_list,
            files::read_text_file,
            files::write_text_file,
            files::rename_file,
            files::list_files,
            files::reveal_app_folder,
            open_files::take_open_files,
            ai::local_model_status,
            ai::local_model_generate,
            desktop::open_settings,
            desktop::request_app_quit,
            desktop::finish_app_quit,
            desktop::hide_main_window,
        ])
        .build(tauri::generate_context!())
        .expect("error while building PyDE");

    app.run(move |_app, event| {
        #[cfg(target_os = "macos")]
        match &event {
            RunEvent::ExitRequested { api, .. } => {
                use std::sync::atomic::Ordering;
                use tauri::Manager;
                if !_app
                    .state::<desktop::Lifecycle>()
                    .quitting
                    .load(Ordering::SeqCst)
                {
                    api.prevent_exit();
                    desktop::request_close_check(_app);
                }
            }
            RunEvent::Reopen { .. } => desktop::show_main(_app),
            _ => {}
        }
        #[cfg(target_os = "macos")]
        if let RunEvent::Opened { urls } = &event {
            use tauri::{Emitter, Manager};
            _app.state::<open_files::OpenFiles>()
                .add(urls.iter().filter_map(|url| url.to_file_path().ok()));
            let _ = _app.emit("pyde:open-files", ());
            if let Some(window) = _app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        if let RunEvent::Exit = event {
            // Never leave a learner's program running after the window closes.
            runs.stop_all();
            runner::cleanup();
        }
    });
}
