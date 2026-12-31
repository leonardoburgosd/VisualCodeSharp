#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod app;
mod chat;
mod debugger;
mod desktop;
mod editor;
mod explorer;
mod find;
mod highlight;
mod icons;
mod json_icon;
mod launch;
mod platform;
mod properties;
mod recents;
mod references;
mod run;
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
/// Launch window header logo (app icon, cropped to the white rounded square).
const LAUNCH_LOGO_PNG: &[u8] = include_bytes!("../assets/launch_logo.png");
/// Icono del estado vacío del editor: cuadro negro con cintas grises (tema oscuro).
const EMPTY_LOGO_PNG: &[u8] = include_bytes!("../assets/empty_logo.png");

fn main() -> eframe::Result {
    // En Linux, crea el lanzador y el icono del usuario para que la ventana se
    // asocie a su icono en la barra de tareas aunque no se haya ejecutado install.sh.
    #[cfg(target_os = "linux")]
    desktop::ensure_integration(APP_ICON_PNG);

    // Optional CLI argument: a folder, solution, project or .cs file to open at startup.
    let initial_path = std::env::args_os().nth(1).map(PathBuf::from);
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Visual Code Sharp")
        .with_decorations(false)
        .with_inner_size(app::LAUNCH_WINDOW_SIZE)
        .with_min_inner_size([1024.0, 640.0])
        .with_app_id(desktop::APP_ID);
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
