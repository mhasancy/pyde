//! The PyDE desktop application.

fn main() -> eframe::Result<()> {
    pyde_core::agent::sweep_temp_dirs();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 640.0])
            .with_min_inner_size([720.0, 460.0])
            .with_title(pyde_app::NAME),
        ..Default::default()
    };
    eframe::run_native(
        pyde_app::NAME,
        options,
        Box::new(move |_cc| {
            let mut app = pyde_app::app::PyDeApp::new();
            app.open_arguments(&arguments);
            Ok(Box::new(app))
        }),
    )
}
