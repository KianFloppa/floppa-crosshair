//! Settings, profiles, presets and share codes. Saved as JSON in %APPDATA%\FloppaCrosshair\config.json

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmStyle {
    Off,
    Plus,
    Diagonal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crosshair {
    pub arms: ArmStyle,
    /// top, right, bottom, left (turn top off for a T shape)
    pub arm_enabled: [bool; 4],
    pub length: i32,
    pub thickness: i32,
    pub gap: i32,
    pub color: [u8; 4],

    pub dot: bool,
    pub dot_size: i32,
    pub dot_round: bool,
    pub dot_color: [u8; 4],

    pub circle: bool,
    pub circle_radius: i32,
    pub circle_thickness: i32,
    pub circle_color: [u8; 4],

    pub outline: bool,
    pub outline_thickness: i32,
    pub outline_color: [u8; 4],

    pub offset_x: i32,
    pub offset_y: i32,
}

impl Default for Crosshair {
    fn default() -> Self {
        Self {
            arms: ArmStyle::Plus,
            arm_enabled: [true; 4],
            length: 6,
            thickness: 2,
            gap: 3,
            color: [0, 255, 0, 255],
            dot: false,
            dot_size: 2,
            dot_round: false,
            dot_color: [0, 255, 0, 255],
            circle: false,
            circle_radius: 10,
            circle_thickness: 1,
            circle_color: [0, 255, 0, 255],
            outline: true,
            outline_thickness: 1,
            outline_color: [0, 0, 0, 255],
            offset_x: 0,
            offset_y: 0,
        }
    }
}

impl Crosshair {
    /// Keeps every value inside safe limits (also used after importing a share code).
    pub fn clamp(&mut self) {
        self.length = self.length.clamp(0, 100);
        self.thickness = self.thickness.clamp(1, 20);
        self.gap = self.gap.clamp(-20, 100);
        self.dot_size = self.dot_size.clamp(1, 30);
        self.circle_radius = self.circle_radius.clamp(1, 150);
        self.circle_thickness = self.circle_thickness.clamp(1, 20);
        self.outline_thickness = self.outline_thickness.clamp(1, 5);
        self.offset_x = self.offset_x.clamp(-500, 500);
        self.offset_y = self.offset_y.clamp(-500, 500);
    }

    pub fn to_code(&self) -> String {
        let json = serde_json::to_vec(self).unwrap_or_default();
        format!("FC1-{}", URL_SAFE_NO_PAD.encode(json))
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let body = code.trim().strip_prefix("FC1-")?;
        let bytes = URL_SAFE_NO_PAD.decode(body).ok()?;
        let mut c: Crosshair = serde_json::from_slice(&bytes).ok()?;
        c.clamp();
        Some(c)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub crosshair: Crosshair,
}

pub fn presets() -> Vec<Profile> {
    let p = |name: &str, c: Crosshair| Profile { name: name.into(), crosshair: c };
    let d = Crosshair::default();
    vec![
        p("Classic green", d.clone()),
        p("Small dot", Crosshair { arms: ArmStyle::Off, dot: true, dot_size: 3, dot_color: [255, 255, 255, 255], ..d.clone() }),
        p("Cyan cross + dot", Crosshair { color: [0, 255, 255, 255], dot: true, dot_color: [0, 255, 255, 255], gap: 4, length: 5, ..d.clone() }),
        p("T shape", Crosshair { arm_enabled: [false, true, true, true], color: [255, 255, 0, 255], ..d.clone() }),
        p("Circle dot", Crosshair { arms: ArmStyle::Off, dot: true, dot_round: true, dot_size: 3, circle: true, circle_radius: 12, dot_color: [255, 0, 80, 255], circle_color: [255, 0, 80, 255], ..d.clone() }),
        p("Diagonal X", Crosshair { arms: ArmStyle::Diagonal, color: [255, 60, 60, 255], gap: 3, length: 7, ..d.clone() }),
        p("Big shotgun ring", Crosshair { arms: ArmStyle::Off, dot: true, dot_size: 2, circle: true, circle_radius: 40, circle_thickness: 2, circle_color: [255, 255, 255, 180], dot_color: [255, 255, 255, 255], ..d }),
    ]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub profiles: Vec<Profile>,
    pub active: usize,
    pub overlay_on: bool,
    /// Windows virtual-key code for the show/hide hotkey (default F8)
    pub hotkey_vk: u32,
    pub monitor: usize,
    pub hide_from_capture: bool,
    pub center_on_window: bool,
    pub keep_running: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            profiles: vec![Profile { name: "My crosshair".into(), crosshair: Crosshair::default() }],
            active: 0,
            overlay_on: true,
            hotkey_vk: 0x77, // F8
            monitor: 0,
            hide_from_capture: false,
            center_on_window: false,
            keep_running: true,
        }
    }
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("FloppaCrosshair").join("config.json")
}

impl AppConfig {
    pub fn load() -> Self {
        let mut c: AppConfig = std::fs::read(config_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        if c.profiles.is_empty() {
            c.profiles = AppConfig::default().profiles;
        }
        for p in &mut c.profiles {
            p.crosshair.clamp();
        }
        c.active = c.active.min(c.profiles.len() - 1);
        c
    }

    pub fn save(&self) {
        let path = config_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec_pretty(self) {
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    pub fn current(&self) -> &Crosshair {
        &self.profiles[self.active].crosshair
    }
}

/// Keys offered for the show/hide hotkey: (name, virtual-key code)
pub const HOTKEYS: &[(&str, u32)] = &[
    ("F6", 0x75), ("F7", 0x76), ("F8", 0x77), ("F9", 0x78), ("F10", 0x79), ("F11", 0x7A), ("F12", 0x7B),
    ("Insert", 0x2D), ("Home", 0x24), ("End", 0x23), ("Page Up", 0x21), ("Page Down", 0x22),
    ("Numpad 0", 0x60), ("Numpad +", 0x6B), ("Numpad -", 0x6D), ("Scroll Lock", 0x91), ("Pause", 0x13),
];

pub fn hotkey_name(vk: u32) -> &'static str {
    HOTKEYS.iter().find(|(_, v)| *v == vk).map(|(n, _)| *n).unwrap_or("F8")
}
