#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod debugger;
mod models;
mod net;
mod settings_backup;
mod state;
mod ui;
mod verify;

use state::AppState;
use std::sync::{Arc, Mutex};
use ui::TShareApp;

fn main() -> eframe::Result<()> {
    let shared_state = Arc::new(Mutex::new(AppState::new()));

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("TShare — Pure Native P2P File Sharing & LAN Server")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([880.0, 580.0]),
        ..Default::default()
    };

    eframe::run_native(
        "TShare",
        native_options,
        Box::new(move |_cc| Ok(Box::new(TShareApp::new(shared_state)))),
    )
}
