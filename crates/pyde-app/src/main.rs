// A release build is a window app, so Windows opens no console beside it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    pyde_app::run();
}
