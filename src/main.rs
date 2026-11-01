#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use rustilizer::RustilizerApp;

fn main() -> eframe::Result<()> {
    // Load embedded icon
    let icon_bytes = include_bytes!("../assets/icon.png");
    let icon = image::load_from_memory(icon_bytes).ok().and_then(|img| {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        egui::IconData {
            rgba: rgba.into_raw(),
            width: w,
            height: h,
        }
        .into()
    });

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Rustilizer")
        .with_inner_size([1280.0, 720.0])
        .with_min_inner_size([640.0, 400.0])
        .with_decorations(false) // Frameless modern glass window
        .with_transparent(true); // Set at creation so the background option can apply live

    if let Some(ic) = icon {
        viewport = viewport.with_icon(ic);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "Rustilizer",
        native_options,
        Box::new(|cc| Ok(Box::new(RustilizerApp::new(cc)))),
    )
}
