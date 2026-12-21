#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod chat;
mod editor;
mod explorer;
mod find;
mod highlight;
mod icons;
mod json_icon;
mod launch;
mod platform;
mod recents;
mod references;
mod runner;
mod sln_icon;
mod solution;
mod tabs;
mod theme;
mod updater;

use std::path::PathBuf;

use app::App;

/// Application icon (256x256 PNG with transparency), embedded at compile time.
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
/// Launch window header logo (VCS wordmark, light tint for the dark theme).
const LAUNCH_LOGO_PNG: &[u8] = include_bytes!("../assets/launch_logo.png");

fn main() -> eframe::Result {
    // Optional CLI argument: a folder, solution, project or .cs file to open at startup.
    let initial_path = std::env::args_os().nth(1).map(PathBuf::from);
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Visual Code Sharp")
        .with_decorations(false)
        .with_inner_size(app::LAUNCH_WINDOW_SIZE)
        .with_min_inner_size([1024.0, 640.0])
        .with_app_id("VisualCodeSharp");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Visual Code Sharp",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, initial_path)))),
    )
}
