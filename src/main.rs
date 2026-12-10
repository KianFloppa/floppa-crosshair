#![windows_subsystem = "windows"]
//! Floppa Crosshair - external crosshair overlay for FPS games.
//! See README.md for why this is anti-cheat safe.

mod config;
mod overlay;
mod render;
mod ui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> eframe::Result<()> {
    // physical pixels everywhere, so the crosshair lands on the true center pixel at any Windows scaling
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(format!("Floppa Crosshair v{VERSION}"))
            .with_inner_size([980.0, 640.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Floppa Crosshair",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    )
}
