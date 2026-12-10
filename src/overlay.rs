//! The in-game crosshair: a tiny, separate, transparent, click-through, always-on-top window
//! drawn over the screen center. It never touches the game process:
//! no DLL injection, no memory reading/writing, no DirectX/Vulkan hooks, no input hooks.
//! The show/hide key uses RegisterHotKey, the normal Windows API also used by e.g. OBS or Discord.

use crate::config::Crosshair;
use crate::render;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, PartialEq)]
pub struct OverlayState {
    pub crosshair: Crosshair,
    pub visible: bool,
    pub hotkey_vk: u32,
    pub monitor: usize,
    pub hide_from_capture: bool,
}

#[derive(Clone)]
pub struct MonitorInfo {
    pub name: String,
    pub rect: RECT,
    pub primary: bool,
}

pub struct Shared {
    pub state: Mutex<OverlayState>,
    /// bumped by the UI whenever `state` changes
    pub generation: AtomicU64,
    pub monitors: Mutex<Vec<MonitorInfo>>,
    /// false if the hotkey could not be registered (another app already uses it)
    pub hotkey_ok: AtomicBool,
    pub quit: AtomicBool,
}

impl Shared {
    pub fn new(state: OverlayState) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(state),
            generation: AtomicU64::new(1),
            monitors: Mutex::new(Vec::new()),
            hotkey_ok: AtomicBool::new(true),
            quit: AtomicBool::new(false),
        })
    }
    pub fn update(&self, f: impl FnOnce(&mut OverlayState)) {
        let mut s = self.state.lock().unwrap();
        let before = s.clone();
        f(&mut s);
        if *s != before {
            self.generation.fetch_add(1, Ordering::SeqCst);
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCHITTEST {
        return HTTRANSPARENT as LRESULT;
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe extern "system" fn monitor_cb(hmon: HMONITOR, _hdc: HDC, _rc: *mut RECT, data: LPARAM) -> i32 {
    let list = &mut *(data as *mut Vec<MonitorInfo>);
    let mut mi: MONITORINFOEXW = std::mem::zeroed();
    mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut mi as *mut MONITORINFOEXW as *mut MONITORINFO) != 0 {
        let name_len = mi.szDevice.iter().position(|c| *c == 0).unwrap_or(mi.szDevice.len());
        let r = mi.monitorInfo.rcMonitor;
        let raw = String::from_utf16_lossy(&mi.szDevice[..name_len]).replace("\\\\.\\", "");
        list.push(MonitorInfo {
            name: format!("{} ({}x{})", raw, r.right - r.left, r.bottom - r.top),
            rect: r,
            primary: mi.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        });
    }
    1
}

fn enum_monitors() -> Vec<MonitorInfo> {
    let mut list: Vec<MonitorInfo> = Vec::new();
    unsafe {
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(monitor_cb), &mut list as *mut _ as LPARAM);
    }
    // primary monitor first, so index 0 = main screen
    list.sort_by_key(|m| !m.primary);
    list
}

pub fn spawn(shared: Arc<Shared>, repaint: impl Fn() + Send + 'static) {
    std::thread::Builder::new()
        .name("crosshair-overlay".into())
        .spawn(move || unsafe { run(shared, repaint) })
        .expect("overlay thread");
}

unsafe fn run(shared: Arc<Shared>, repaint: impl Fn()) {
    let hinst = GetModuleHandleW(std::ptr::null());
    let class = wide("FloppaCrosshairOverlay");
    let wc = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: std::ptr::null_mut(),
        hCursor: std::ptr::null_mut(),
        hbrBackground: std::ptr::null_mut(),
        lpszMenuName: std::ptr::null(),
        lpszClassName: class.as_ptr(),
    };
    RegisterClassW(&wc);
    let title = wide("Floppa Crosshair Overlay");
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class.as_ptr(),
        title.as_ptr(),
        WS_POPUP,
        0, 0, 1, 1,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        hinst,
        std::ptr::null(),
    );
    if hwnd.is_null() {
        return;
    }

    *shared.monitors.lock().unwrap() = enum_monitors();
    repaint();

    SetTimer(hwnd, 1, 30, None);
    let mut seen_gen = 0u64;
    let mut applied: Option<OverlayState> = None;
    let mut hotkey_vk = 0u32;
    let mut ticks = 0u32;
    let mut msg: MSG = std::mem::zeroed();

    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        match msg.message {
            WM_HOTKEY => {
                shared.update(|s| s.visible = !s.visible);
                repaint();
            }
            WM_TIMER => {
                if shared.quit.load(Ordering::SeqCst) {
                    DestroyWindow(hwnd);
                    break;
                }
                ticks = ticks.wrapping_add(1);
                // monitors can be plugged in / resolution can change
                if ticks % 66 == 0 {
                    let m = enum_monitors();
                    let changed = {
                        let mut cur = shared.monitors.lock().unwrap();
                        let ch = cur.len() != m.len()
                            || cur.iter().zip(&m).any(|(a, b)| {
                                (a.rect.left, a.rect.top, a.rect.right, a.rect.bottom)
                                    != (b.rect.left, b.rect.top, b.rect.right, b.rect.bottom)
                            });
                        *cur = m;
                        ch
                    };
                    if changed {
                        applied = None;
                        repaint();
                    }
                }
                let gen = shared.generation.load(Ordering::SeqCst);
                if gen != seen_gen || applied.is_none() {
                    seen_gen = gen;
                    let st = shared.state.lock().unwrap().clone();
                    if st.hotkey_vk != hotkey_vk {
                        UnregisterHotKey(hwnd, 1);
                        let ok = RegisterHotKey(hwnd, 1, MOD_NOREPEAT, st.hotkey_vk) != 0;
                        shared.hotkey_ok.store(ok, Ordering::SeqCst);
                        hotkey_vk = st.hotkey_vk;
                        repaint();
                    }
                    apply(hwnd, &shared, &st, applied.as_ref());
                    applied = Some(st);
                }
                // games in borderless mode can steal the top spot, so re-assert it twice a second
                if ticks % 16 == 0 {
                    if let Some(st) = &applied {
                        if st.visible {
                            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                        }
                    }
                }
            }
            _ => {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    UnregisterHotKey(hwnd, 1);
}

unsafe fn apply(hwnd: HWND, shared: &Shared, st: &OverlayState, prev: Option<&OverlayState>) {
    let capture_changed = prev.map_or(true, |p| p.hide_from_capture != st.hide_from_capture);
    if capture_changed {
        // WDA_EXCLUDEFROMCAPTURE (Windows 10 2004+): crosshair stays out of OBS / screenshots
        SetWindowDisplayAffinity(hwnd, if st.hide_from_capture { 0x11 } else { 0 });
    }
    if !st.visible {
        ShowWindow(hwnd, SW_HIDE);
        return;
    }

    let monitors = shared.monitors.lock().unwrap().clone();
    let rect = monitors
        .get(st.monitor)
        .or_else(|| monitors.first())
        .map(|m| m.rect)
        .unwrap_or(RECT { left: 0, top: 0, right: GetSystemMetrics(SM_CXSCREEN), bottom: GetSystemMetrics(SM_CYSCREEN) });

    let img = render::render(&st.crosshair);
    let size = img.size as i32;
    // the screen-center pixel (same convention games use: width/2, height/2)
    let cx = rect.left + (rect.right - rect.left) / 2 + st.crosshair.offset_x;
    let cy = rect.top + (rect.bottom - rect.top) / 2 + st.crosshair.offset_y;

    let screen_dc = GetDC(std::ptr::null_mut());
    let mem_dc = CreateCompatibleDC(screen_dc);
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = size;
    bmi.bmiHeader.biHeight = -size; // top-down
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    let mut bits: *mut c_void = std::ptr::null_mut();
    let dib = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
    if !dib.is_null() && !bits.is_null() {
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, img.size * img.size * 4);
        // straight RGBA -> premultiplied BGRA (what UpdateLayeredWindow wants)
        for (d, s) in dst.chunks_exact_mut(4).zip(img.rgba.chunks_exact(4)) {
            let a = s[3] as u32;
            d[0] = ((s[2] as u32 * a + 127) / 255) as u8;
            d[1] = ((s[1] as u32 * a + 127) / 255) as u8;
            d[2] = ((s[0] as u32 * a + 127) / 255) as u8;
            d[3] = s[3];
        }
        let old = SelectObject(mem_dc, dib);
        let pos = POINT { x: cx - img.center, y: cy - img.center };
        let sz = SIZE { cx: size, cy: size };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(hwnd, screen_dc, &pos, &sz, mem_dc, &src, 0, &blend, ULW_ALPHA);
        SelectObject(mem_dc, old);
        DeleteObject(dib);
    }
    DeleteDC(mem_dc);
    ReleaseDC(std::ptr::null_mut(), screen_dc);

    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
}
