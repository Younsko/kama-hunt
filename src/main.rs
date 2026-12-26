#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod chrono;
mod clues;
mod storage;
mod updater;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let saved = storage::load_settings();
    let init_w = saved.window_width.clamp(280.0, 900.0);
    let init_h = saved.window_height.clamp(340.0, 1100.0);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KamaHunt — Overlay Chasse & Kamas/h")
            .with_inner_size([init_w, init_h])
            .with_min_inner_size([280.0, 54.0])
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
