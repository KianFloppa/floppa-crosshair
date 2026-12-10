# Floppa Crosshair

A crosshair overlay for FPS games, written in Rust. It's one portable `.exe` with a settings window. Your settings are saved automatically.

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

**Notes**
- The game must run in **borderless / windowed fullscreen**. Exclusive fullscreen draws over every other window, so no external overlay can show there.
- Anti-cheat won't flag it, but some competitive tournaments ban crosshair overlays by their own rules. Check the rules before using it in a tournament.

## Settings file

Settings are saved in `%APPDATA%\FloppaCrosshair\config.json`.

## Build

The exe is cross-compiled from Linux:

```
rustup target add x86_64-pc-windows-gnu
apt install gcc-mingw-w64-x86-64
cargo build --release      # target set in .cargo/config.toml
# -> target/x86_64-pc-windows-gnu/release/floppa-crosshair.exe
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

## Changelog

- **0.1.0** (2026-12-10): First version.
