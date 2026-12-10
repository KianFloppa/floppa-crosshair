# Floppa Crosshair

A crosshair overlay for FPS games, written in Rust. It's one portable `FloppaCrosshair.exe` with a settings window. Your settings are saved automatically.

## Features

- **Lines**: cross (+) or diagonal (X). Each arm can be turned on or off, so you can make a T shape. You can change length, thickness (1-20 px), gap (-20 to 100) and color with opacity.
- **Center dot**: square or round, with its own size and color.
- **Circle**: radius, thickness and color (for shotgun or spread rings).
- **Outline**: 1-5 px in any color, so the crosshair stays visible on any background.
- **Position**: X/Y offset from the exact screen center, and a choice of monitor.
- **Profiles**: as many as you want. You can create, copy, rename and delete them, and 7 presets are built in.
- **Share codes**: `FC1-...` strings to copy or import a crosshair.
- **Hotkey**: shows or hides the crosshair from anywhere, including in game. F8 is the default, and you can pick another key.
- **Hide from capture** (optional): keeps the crosshair out of OBS and screenshots.
- **Pixel-exact preview**: the preview and the overlay use the same renderer. Axis-aligned lines are perfectly sharp, while circles and X arms are anti-aliased.

## Why anti-cheat has nothing to detect

The crosshair is a separate, tiny, transparent, click-through, always-on-top Windows window, drawn over your screen center. It works like the overlays of Discord, OBS, Steam or Crosshair X:

| What cheats do | Floppa Crosshair |
|---|---|
| Inject a DLL into the game | No |
| Read or write game memory | No |
| Hook DirectX, Vulkan or OpenGL | No |
| Hook keyboard or mouse input (low-level hooks) | No. The hotkey uses the normal `RegisterHotKey` API |
| Open a handle to the game process | No. It never even looks for the game |
| Send fake input | No |

### API audit (v0.1.2)

Every Windows function the exe imports was checked. Our own code uses none of the process, memory or input functions cheats rely on. A few show up in the import table because of the UI library (winit) or Rust's standard library:

| Import | From | What it really does |
|---|---|---|
| `GetAsyncKeyState`, `RegisterRawInputDevices` | winit | Keyboard and mouse for the **settings window**, only while it is focused (raw input runs in "when focused" mode, not background capture) |
| `SendInput` | winit | Only used if the app asks to focus its own window, which it never does |
| `CreateToolhelp32Snapshot` | Rust std | Lists the app's **own** modules for crash backtraces |
| `LoadLibrary*` | winit / glutin | Loads OpenGL and system DLLs into **its own** process |

### Task Manager

The app shows as **Floppa Crosshair** (company: KianFloppa) with its own icon and version, from `FloppaCrosshair.exe`. It deliberately doesn't use a disguised or fake system name. Hiding behind a fake name is a classic cheat behavior and would make anti-cheat *more* suspicious, not less. Only one copy can run at a time; starting it again just brings the open window to the front.

**Notes**
- The game must run in **borderless / windowed fullscreen**. Exclusive fullscreen draws over every other window, so no external overlay can show there.
- Anti-cheat won't flag it, but some competitive tournaments ban crosshair overlays by their own rules. Check the rules before using it in a tournament.

## Exact centering

- The center is the point at (width / 2, height / 2), the same point the game aims at. Everything uses physical pixels (per-monitor DPI aware), so Windows scaling (125 %, 150 %, ...) doesn't shift it.
- **Even line thickness (2, 4, 6, ...)**: mathematically exact center, verified by a test for thicknesses 1-10.
- **Odd thickness (1, 3, ...)**: on an even resolution such as 1920x1080, the true center sits *between* two pixels, so an odd line covers the pixel right/below it (0.5 px off, as in most games). No app can do better. The app shows this hint.
- **Windowed games**: turn on "Center on the game window". The overlay then follows the active window's client area. It only asks Windows where the window is; the game process is never opened.
- The Position section shows the exact center pixel and resolution in use.

## Performance

- The crosshair is drawn **once** when you change a setting, then Windows' compositor (DWM) shows it. There is zero per-frame work and no effect on game FPS or input latency.
- The overlay sleeps until you change something, and then wakes instantly. It checks every 500 ms to stay on top and notice monitor changes, or every 16 ms only while "Center on the game window" is on.
- The settings window only redraws when you interact with it.

## Settings file

Settings are saved in `%APPDATA%\FloppaCrosshair\config.json`.

## Build

The exe is cross-compiled from Linux:

```
rustup target add x86_64-pc-windows-gnu
apt install gcc-mingw-w64-x86-64
cargo build --release      # target set in .cargo/config.toml
# -> target/x86_64-pc-windows-gnu/release/FloppaCrosshair.exe
```

To build on Windows instead: `cargo build --release --target x86_64-pc-windows-msvc`

## Code layout

| File | What it does |
|---|---|
| `src/main.rs` | Startup and DPI awareness (physical pixels, so the center is exact at any Windows scaling) |
| `src/config.rs` | Settings, profiles, presets, share codes, save and load |
| `src/render.rs` | Software rasterizer (4x4 supersampling), used by both the preview and the overlay |
| `src/overlay.rs` | Win32 layered overlay window, hotkey, monitors, capture exclusion |
| `src/ui.rs` | Settings window (egui 0.38) |
| `build.rs`, `assets/` | Exe icon and Windows version info |

## Changelog

- **0.1.2** (2026-12-10): Short exe name `FloppaCrosshair.exe`. Task Manager and Explorer show "Floppa Crosshair" by KianFloppa with an icon and version. Only one copy can run at a time. Added the import audit to the README.
- **0.1.1** (2026-12-10): Fixed a 1 px right/down offset with even thickness. Added "Center on the game window" and a center/resolution readout. The overlay is now event-driven instead of polling every 30 ms, and the UI no longer converts the config to text every frame.
- **0.1.0** (2026-12-10): First version.
