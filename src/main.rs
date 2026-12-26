#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod catalog;
mod model;
mod runner;
mod theme;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("ADBP — Android Debug Bridge Panel")
            .with_app_id("adbp")
            .with_inner_size([1360.0, 900.0])
            .with_min_inner_size([1080.0, 720.0])
            .with_icon(theme::app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "ADBP",
        options,
        Box::new(|cc| Ok(Box::new(app::AdbpApp::new(cc)))),
    )
}
