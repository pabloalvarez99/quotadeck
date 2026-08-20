// Sin consola en release: es una app de escritorio, no una herramienta de línea
// de comandos. En debug la consola se conserva para ver los logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod mock;
mod model;
mod ui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("QuotaDeck")
            .with_inner_size([1060.0, 660.0])
            .with_min_inner_size([320.0, 220.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "QuotaDeck",
        options,
        Box::new(|cc| {
            ui::theme::install(&cc.egui_ctx);
            Ok(Box::new(app::QuotaDeckApp::new(mock::accounts())))
        }),
    )
}
