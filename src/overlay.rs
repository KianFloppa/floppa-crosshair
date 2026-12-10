//! The in-game crosshair: a tiny, separate, transparent, click-through, always-on-top window
//! drawn over the screen center. It never touches the game process:
//! no DLL injection, no memory reading/writing, no DirectX/Vulkan hooks, no input hooks.
//! The show/hide key uses RegisterHotKey, the normal Windows API also used by e.g. OBS or Discord.

use crate::config::Crosshair;
use crate::render;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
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
    /// center on the active (game) window's client area instead of the whole monitor
    pub center_on_window: bool,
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
    /// overlay window handle, so the UI can wake it instantly (no polling)
    pub hwnd: AtomicIsize,
    /// e.g. "960, 540 on 1920 x 1080 monitor" - shown in the UI
    pub center_info: Mutex<String>,
}

const WM_APP_UPDATE: u32 = WM_APP + 1;

impl Shared {
    pub fn new(state: OverlayState) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(state),
            generation: AtomicU64::new(1),
            monitors: Mutex::new(Vec::new()),
            hotkey_ok: AtomicBool::new(true),
            quit: AtomicBool::new(false),
            hwnd: AtomicIsize::new(0),
            center_info: Mutex::new(String::new()),
        })
    }
    pub fn wake(&self) {
        let h = self.hwnd.load(Ordering::SeqCst);
        if h != 0 {
            unsafe { PostMessageW(h as HWND, WM_APP_UPDATE, 0, 0) };
        }
    }
    pub fn update(&self, f: impl FnOnce(&mut OverlayState)) {
        let mut s = self.state.lock().unwrap();
        let before = s.clone();
        f(&mut s);
        if *s != before {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.wake();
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

    shared.hwnd.store(hwnd as isize, Ordering::SeqCst);
    *shared.monitors.lock().unwrap() = enum_monitors();
    repaint();

    // Slow housekeeping timer only. Settings changes arrive instantly via WM_APP_UPDATE.
    // 500 ms normally; 16 ms only while "center on game window" is on (to follow window moves).
    let mut timer_ms = 500u32;
    SetTimer(hwnd, 1, timer_ms, None);
    let mut seen_gen = 0u64;
    let mut st: OverlayState = shared.state.lock().unwrap().clone();
    let mut prev_capture: Option<bool> = None;
    let mut hotkey_vk = 0u32;
    let mut img_center = 0i32;
    let mut placed: Option<(i32, i32)> = None;
    let mut last_target: Option<RECT> = None;
    let mut ticks = 0u32;
    let mut msg: MSG = std::mem::zeroed();
    let own_pid = std::process::id();
    let mut ignored: Vec<isize> = Vec::new();
    let mut last_cover: Option<isize> = None;

    // first frame
    PostMessageW(hwnd, WM_APP_UPDATE, 0, 0);

    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        match msg.message {
            WM_HOTKEY => {
                shared.update(|s| s.visible = !s.visible);
                repaint();
            }
            WM_APP_UPDATE | WM_TIMER => {
                if shared.quit.load(Ordering::SeqCst) {
                    DestroyWindow(hwnd);
                    break;
                }
                let mut force_place = false;
                if msg.message == WM_TIMER {
                    ticks = ticks.wrapping_add(1);
                    let every = if timer_ms < 100 { 125 } else { 4 };
                    if ticks % every == 0 {
                        // monitor plugged in / resolution changed
                        let m = enum_monitors();
                        let mut cur = shared.monitors.lock().unwrap();
                        if cur.len() != m.len() || cur.iter().zip(&m).any(|(a, b)| !rect_eq(&a.rect, &b.rect)) {
                            force_place = true;
                        }
                        *cur = m;
                    }
                }
                let gen = shared.generation.load(Ordering::SeqCst);
                let changed = gen != seen_gen;
                if changed {
                    seen_gen = gen;
                    let new = shared.state.lock().unwrap().clone();
                    if new.hotkey_vk != hotkey_vk {
                        UnregisterHotKey(hwnd, 1);
                        let ok = RegisterHotKey(hwnd, 1, MOD_NOREPEAT, new.hotkey_vk) != 0;
                        shared.hotkey_ok.store(ok, Ordering::SeqCst);
                        hotkey_vk = new.hotkey_vk;
                        repaint();
                    }
                    if prev_capture != Some(new.hide_from_capture) {
                        // WDA_EXCLUDEFROMCAPTURE (Windows 10 2004+): crosshair stays out of OBS / screenshots
                        SetWindowDisplayAffinity(hwnd, if new.hide_from_capture { 0x11 } else { 0 });
                        prev_capture = Some(new.hide_from_capture);
                    }
                    let want_ms = if new.center_on_window && new.visible { 33 } else { 500 };
                    if want_ms != timer_ms {
                        timer_ms = want_ms;
                        SetTimer(hwnd, 1, timer_ms, None);
                    }
                    let redraw = new.crosshair != st.crosshair || placed.is_none();
                    st = new;
                    if !st.visible {
                        ShowWindow(hwnd, SW_HIDE);
                        placed = None;
                        continue;
                    }
                    if redraw {
                        img_center = draw(hwnd, &st.crosshair);
                    }
                    force_place = true;
                }
                if !st.visible {
                    continue;
                }

                // where is the center right now?
                let monitors = shared.monitors.lock().unwrap().clone();
                let mon = monitors
                    .get(st.monitor)
                    .or_else(|| monitors.first())
                    .map(|m| m.rect)
                    .unwrap_or(RECT { left: 0, top: 0, right: GetSystemMetrics(SM_CXSCREEN), bottom: GetSystemMetrics(SM_CYSCREEN) });
                let mut target = mon;
                let mut what = "monitor";
                if st.center_on_window {
                    let fg = GetForegroundWindow();
                    let mut pid = 0u32;
                    if !fg.is_null() {
                        GetWindowThreadProcessId(fg, &mut pid);
                    }
                    if !fg.is_null() && pid != own_pid {
                        // only the window's position on screen; the game process is never opened
                        let mut rc: RECT = std::mem::zeroed();
                        let mut tl = POINT { x: 0, y: 0 };
                        if GetClientRect(fg, &mut rc) != 0 && ClientToScreen(fg, &mut tl) != 0 && rc.right > 100 && rc.bottom > 100 {
                            target = RECT { left: tl.x, top: tl.y, right: tl.x + rc.right, bottom: tl.y + rc.bottom };
                            last_target = Some(target);
                        }
                    } else if let Some(t) = last_target {
                        // our own settings window is focused: stay where the game was
                        target = t;
                    }
                    what = "game window";
                }
                let w = target.right - target.left;
                let h = target.bottom - target.top;
                // center point = pixel corner (w/2, h/2), exactly like the game's own center
                let cx = target.left + w / 2 + st.crosshair.offset_x;
                let cy = target.top + h / 2 + st.crosshair.offset_y;
                let pos = (cx - img_center, cy - img_center);
                if force_place || placed != Some(pos) {
                    SetWindowPos(hwnd, HWND_TOPMOST, pos.0, pos.1, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
                    placed = Some(pos);
                    let info = format!(
                        "Center: {}, {} ({} {} x {}){}",
                        w / 2, h / 2, what, w, h,
                        if w % 2 == 1 || h % 2 == 1 { " - odd size, center rounded" } else { "" }
                    );
                    let mut ci = shared.center_info.lock().unwrap();
                    if *ci != info {
                        *ci = info;
                        repaint();
                    }
                } else if msg.message == WM_TIMER && ticks % if timer_ms < 100 { 15 } else { 1 } == 0 {
                    // Only fix the z-order when something really covers the crosshair.
                    // Calling SetWindowPos "just in case" makes Windows re-check the window stack,
                    // which can knock a borderless game out of its fast flip mode (= FPS drops/stutter).
                    if let Some(cover) = covering_window(hwnd, &ignored) {
                        if Some(cover) == last_cover {
                            // it came back on top right after we fixed it: it fights for the top spot too
                            // (e.g. another overlay). Stop fighting, or both would flicker forever.
                            ignored.push(cover);
                            last_cover = None;
                        } else {
                            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
                            last_cover = Some(cover);
                        }
                    } else {
                        last_cover = None;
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

/// Returns a visible window that sits above the crosshair in the z-order and overlaps it.
unsafe fn covering_window(hwnd: HWND, ignored: &[isize]) -> Option<isize> {
    let mut me: RECT = std::mem::zeroed();
    if GetWindowRect(hwnd, &mut me) == 0 {
        return None;
    }
    let mut w = GetWindow(hwnd, GW_HWNDPREV);
    let mut n = 0;
    while !w.is_null() && n < 256 {
        n += 1;
        if IsWindowVisible(w) != 0 && !ignored.contains(&(w as isize)) {
            let mut r: RECT = std::mem::zeroed();
            if GetWindowRect(w, &mut r) != 0
                && r.left < me.right && r.right > me.left && r.top < me.bottom && r.bottom > me.top
            {
                return Some(w as isize);
            }
        }
        w = GetWindow(w, GW_HWNDPREV);
    }
    None
}

fn rect_eq(a: &RECT, b: &RECT) -> bool {
    (a.left, a.top, a.right, a.bottom) == (b.left, b.top, b.right, b.bottom)
}

/// Renders the crosshair into the layered window (size only; position is set separately).
/// Returns the pixel index of the crosshair center inside the window.
unsafe fn draw(hwnd: HWND, c: &Crosshair) -> i32 {
    let img = render::render(c);
    let size = img.size as i32;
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
        let sz = SIZE { cx: size, cy: size };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(hwnd, screen_dc, std::ptr::null(), &sz, mem_dc, &src, 0, &blend, ULW_ALPHA);
        SelectObject(mem_dc, old);
        DeleteObject(dib);
    }
    DeleteDC(mem_dc);
    ReleaseDC(std::ptr::null_mut(), screen_dc);
    img.center
}
