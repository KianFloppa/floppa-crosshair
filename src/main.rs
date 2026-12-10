#![windows_subsystem = "windows"]
//! Floppa Crosshair - external crosshair overlay for FPS games.
//! See README.md for why this is anti-cheat safe.

mod clip;
mod config;
mod overlay;
mod render;
mod ui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> eframe::Result<()> {
    // only one copy at a time (two overlays + a fighting hotkey would be a mess)
    unsafe {
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name: Vec<u16> = "Local\\FloppaCrosshairSingleInstance\0".encode_utf16().collect();
        let _m = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW};
            let title: Vec<u16> = format!("Floppa Crosshair v{VERSION}\0").encode_utf16().collect();
            let w = FindWindowW(std::ptr::null(), title.as_ptr());
            if !w.is_null() {
                ShowWindow(w, SW_SHOW);
                ShowWindow(w, SW_RESTORE);
                SetForegroundWindow(w);
            }
            return Ok(());
        }
        // the mutex handle is intentionally kept open for the life of the process
    }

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
            .with_min_inner_size([760.0, 480.0])
            .with_icon(load_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Floppa Crosshair",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    )
}

fn load_icon() -> eframe::egui::IconData {
    // 256px window/taskbar icon, generated from the same artwork as the exe icon
    let png = include_bytes!("../assets/icon256.rgba");
    eframe::egui::IconData { rgba: png.to_vec(), width: 256, height: 256 }
}
