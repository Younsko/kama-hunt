#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod chrono;
mod clues;
mod storage;
mod updater;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KamaHunt — Overlay Chasse & Kamas/h")
            .with_inner_size([356.0, 520.0])
            .with_min_inner_size([300.0, 56.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "KamaHunt",
        options,
        Box::new(|cc| Ok(Box::new(app::KamaHuntApp::new(cc)))),
    )
}
