#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod decoder;
mod watcher;

use std::path::PathBuf;

use app::MetinGoruntuleyiciApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let initial_path = std::env::args_os().nth(1).map(PathBuf::from);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Metin Görüntüleyici (Salt Okunur)")
            .with_inner_size([900.0, 640.0])
            .with_min_inner_size([420.0, 300.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "Metin Görüntüleyici",
        options,
        Box::new(move |cc| Ok(Box::new(MetinGoruntuleyiciApp::new(cc, initial_path)))),
    )
}
