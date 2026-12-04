//! The PyDE desktop application.
//!
//! The library holds everything: the interface, the code editor and the views.
//! The binary is a thin shell around it.

pub mod app;
pub mod clipboard;
pub mod dialogs;
pub mod editor;
pub mod menus;
pub mod output;
pub mod style;
pub mod views;
pub mod window;

/// The name of the app.
pub const NAME: &str = "PyDE";

impl eframe::App for app::PyDeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
