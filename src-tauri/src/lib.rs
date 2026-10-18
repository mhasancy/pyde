//! PyDE desktop backend.
//!
//! The React UI (`../src`) calls these Tauri commands to run learner programs,
//! read and save files, and talk to an optional local model. See docs/ARCHITECTURE.md.

mod ai;
mod files;
mod process;
mod python;
mod runner;
mod terminal;
mod utf8;

use tauri::RunEvent;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let runs = runner::Runs::default();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(runs.clone())
        .manage(python::PythonCache::default())
        .setup(|app| {
            runner::sweep_temp_dirs();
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
            terminal::run_in_terminal,
            terminal::open_system_terminal,
            terminal::pip_change,
            python::pip_list,
            files::read_text_file,
            files::write_text_file,
            files::rename_file,
            files::list_files,
            files::reveal_app_folder,
            ai::local_model_status,
            ai::local_model_generate,
        ])
        .build(tauri::generate_context!())
        .expect("error while building PyDE");

    app.run(move |_, event| {
        if let RunEvent::Exit = event {
            // Never leave a learner's program running after the window closes.
            runs.stop_all();
            runner::cleanup();
        }
    });
}
