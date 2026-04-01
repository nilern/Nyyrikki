#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use eframe::egui;

mod model;

use model::{PitchClass, PitchClassSet};

fn main() {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    let pcs = PitchClassSet::new();
    let pc = PitchClass::try_from(5).unwrap();

    eframe::run_ui_native("Nyyrikki", options, move |ui, _frame| {
        ui.label(format!("{:?} in {:?}? {}", pc, pcs, pcs.contains(pc)));
    }).unwrap();
}
