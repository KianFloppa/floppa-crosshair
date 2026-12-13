//! Settings window (egui). Every change is pushed to the overlay instantly and auto-saved.

use crate::config::{self, AppConfig, ArmStyle, Crosshair, Profile};
use crate::overlay::{self, OverlayState, Shared};
use crate::render;
use eframe::egui::{self, Color32, RichText};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

const ACCENT: Color32 = Color32::from_rgb(0, 220, 90);
const BACKGROUNDS: &[(&str, Color32)] = &[
    ("Dark", Color32::from_rgb(25, 25, 28)),
    ("Light", Color32::from_rgb(235, 235, 235)),
    ("Sky", Color32::from_rgb(120, 175, 230)),
    ("Grass", Color32::from_rgb(70, 120, 50)),
    ("Sand", Color32::from_rgb(200, 170, 110)),
    ("Red", Color32::from_rgb(170, 40, 40)),
];

pub struct App {
    cfg: AppConfig,
    shared: Arc<Shared>,
    pushed_visible: bool,
    dirty_since: Option<Instant>,
    preview: Option<(Crosshair, egui::TextureHandle, usize)>,
    zoom: f32,
    bg: usize,
    import_text: String,
    status: Option<(String, Instant)>,
    quitting: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.selection.bg_fill = Color32::from_rgb(0, 120, 50);
        visuals.hyperlink_color = ACCENT;
        cc.egui_ctx.set_visuals(visuals);

        let cfg = AppConfig::load();
        let shared = Shared::new(Self::state_of(&cfg));
        let ctx = cc.egui_ctx.clone();
        overlay::spawn(shared.clone(), move || ctx.request_repaint());
        Self {
            pushed_visible: cfg.overlay_on,
            cfg,
            shared,
            dirty_since: None,
            preview: None,
            zoom: 6.0,
            bg: 0,
            import_text: String::new(),
            status: None,
            quitting: false,
        }
    }

    fn state_of(cfg: &AppConfig) -> OverlayState {
        OverlayState {
            crosshair: cfg.current().clone(),
            visible: cfg.overlay_on,
            hotkey_vk: cfg.hotkey_vk,
            monitor: cfg.monitor,
            hide_from_capture: cfg.hide_from_capture,
            center_on_window: cfg.center_on_window,
        }
    }

    fn say(&mut self, s: impl Into<String>) {
        self.status = Some((s.into(), Instant::now()));
    }

    fn cur(&mut self) -> &mut Crosshair {
        let i = self.cfg.active;
        &mut self.cfg.profiles[i].crosshair
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("FLOPPA CROSSHAIR").strong().size(20.0).color(ACCENT));
            ui.label(RichText::new(format!("v{}", crate::VERSION)).weak());
            ui.add_space(16.0);
            let (txt, col) = if self.cfg.overlay_on {
                ("Crosshair: ON", Color32::from_rgb(0, 140, 60))
            } else {
                ("Crosshair: OFF", Color32::from_rgb(120, 40, 40))
            };
            if ui
                .add(egui::Button::new(RichText::new(txt).strong().size(16.0).color(Color32::WHITE)).fill(col).min_size(egui::vec2(150.0, 30.0)))
                .clicked()
            {
                self.cfg.overlay_on = !self.cfg.overlay_on;
            }
            ui.add_space(8.0);
            if ui.button("Quit app").clicked() {
                self.quitting = true;
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ui.add_space(8.0);
            let hk = config::hotkey_name(self.cfg.hotkey_vk);
            if self.shared.hotkey_ok.load(Ordering::SeqCst) {
                ui.label(format!("Press {hk} anywhere (also in game) to show / hide"));
            } else {
                ui.colored_label(Color32::from_rgb(255, 120, 80), format!("{hk} is already used by another app - pick another hotkey"));
            }
        });
    }

    fn profiles_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Profiles");
        egui::ScrollArea::vertical().id_salt("profiles").max_height(200.0).show(ui, |ui| {
            for i in 0..self.cfg.profiles.len() {
                let name = self.cfg.profiles[i].name.clone();
                if ui.selectable_label(self.cfg.active == i, name).clicked() {
                    self.cfg.active = i;
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.button("New").clicked() {
                self.cfg.profiles.push(Profile { name: format!("Crosshair {}", self.cfg.profiles.len() + 1), crosshair: Crosshair::default() });
                self.cfg.active = self.cfg.profiles.len() - 1;
            }
            if ui.button("Copy").clicked() {
                let mut p = self.cfg.profiles[self.cfg.active].clone();
                p.name.push_str(" copy");
                self.cfg.profiles.push(p);
                self.cfg.active = self.cfg.profiles.len() - 1;
            }
            let can_delete = self.cfg.profiles.len() > 1;
            if ui.add_enabled(can_delete, egui::Button::new("Delete")).clicked() {
                self.cfg.profiles.remove(self.cfg.active);
                self.cfg.active = self.cfg.active.min(self.cfg.profiles.len() - 1);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Name");
            let i = self.cfg.active;
            ui.text_edit_singleline(&mut self.cfg.profiles[i].name);
        });

        ui.separator();
        ui.heading("Presets");
        ui.label(RichText::new("Adds the preset as a new profile").weak());
        for p in config::presets() {
            if ui.button(&p.name).clicked() {
                self.cfg.profiles.push(p);
                self.cfg.active = self.cfg.profiles.len() - 1;
            }
        }

        ui.separator();
        ui.heading("Share code");
        if ui.button("Copy code of this crosshair").clicked() {
            let code = self.cfg.current().to_code();
            ui.ctx().copy_text(code);
            self.say("Share code copied to clipboard");
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.import_text).hint_text("Paste FC1-... code").desired_width(150.0));
            if ui.button("Paste").clicked() {
                if let Some(t) = crate::clip::get_text() {
                    self.import_text = t.trim().to_string();
                }
            }
        });
        if ui.button("Import as new profile").clicked() {
            match Crosshair::from_code(&self.import_text) {
                Some(c) => {
                    self.cfg.profiles.push(Profile { name: "Imported".into(), crosshair: c });
                    self.cfg.active = self.cfg.profiles.len() - 1;
                    self.import_text.clear();
                    self.say("Crosshair imported");
                }
                None => self.say("That is not a valid Floppa Crosshair code"),
            }
        }
    }

    fn settings_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("settings").show(ui, |ui| {
            let center_info = self.shared.center_info.lock().unwrap().clone();
            let c = self.cur();
            section(ui, "Lines", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Style");
                    ui.selectable_value(&mut c.arms, ArmStyle::Plus, "Cross +");
                    ui.selectable_value(&mut c.arms, ArmStyle::Diagonal, "Diagonal X");
                    ui.selectable_value(&mut c.arms, ArmStyle::Off, "Off");
                });
                if c.arms != ArmStyle::Off {
                    ui.horizontal(|ui| {
                        ui.label("Show");
                        ui.checkbox(&mut c.arm_enabled[0], "Top");
                        ui.checkbox(&mut c.arm_enabled[1], "Right");
                        ui.checkbox(&mut c.arm_enabled[2], "Bottom");
                        ui.checkbox(&mut c.arm_enabled[3], "Left");
                    });
                    slider(ui, "Length", &mut c.length, 0..=100);
                    slider(ui, "Thickness", &mut c.thickness, 1..=20);
                    if c.thickness % 2 == 1 {
                        ui.label(RichText::new("Odd thickness: 0.5 px right/down of the true center (no app can split a pixel). Use 2, 4, 6... for a mathematically exact center.").weak().small());
                    }
                    slider(ui, "Gap", &mut c.gap, -20..=100);
                    color(ui, "Color", &mut c.color);
                }
            });
            section(ui, "Center dot", |ui| {
                ui.checkbox(&mut c.dot, "Show center dot");
                if c.dot {
                    slider(ui, "Size", &mut c.dot_size, 1..=30);
                    ui.horizontal(|ui| {
                        ui.label("Shape");
                        ui.selectable_value(&mut c.dot_round, false, "Square");
                        ui.selectable_value(&mut c.dot_round, true, "Round");
                    });
                    color(ui, "Color", &mut c.dot_color);
                    if ui.small_button("Same color as lines").clicked() {
                        c.dot_color = c.color;
                    }
                }
            });
            section(ui, "Circle", |ui| {
                ui.checkbox(&mut c.circle, "Show circle");
                if c.circle {
                    slider(ui, "Radius", &mut c.circle_radius, 1..=150);
                    slider(ui, "Thickness", &mut c.circle_thickness, 1..=20);
                    color(ui, "Color", &mut c.circle_color);
                    if ui.small_button("Same color as lines").clicked() {
                        c.circle_color = c.color;
                    }
                }
            });
            section(ui, "Outline", |ui| {
                ui.checkbox(&mut c.outline, "Outline (easier to see on any background)");
                if c.outline {
                    slider(ui, "Thickness", &mut c.outline_thickness, 1..=5);
                    color(ui, "Color", &mut c.outline_color);
                }
            });
            section(ui, "Position", |ui| {
                ui.label(RichText::new(center_info).monospace());
                slider(ui, "Offset X", &mut c.offset_x, -500..=500);
                slider(ui, "Offset Y", &mut c.offset_y, -500..=500);
                if ui.button("Back to exact center").clicked() {
                    c.offset_x = 0;
                    c.offset_y = 0;
                }
            });
            let monitors = self.shared.monitors.lock().unwrap().clone();
            section(ui, "App settings", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Show / hide hotkey");
                    egui::ComboBox::from_id_salt("hotkey")
                        .selected_text(config::hotkey_name(self.cfg.hotkey_vk))
                        .show_ui(ui, |ui| {
                            for (name, vk) in config::HOTKEYS {
                                ui.selectable_value(&mut self.cfg.hotkey_vk, *vk, *name);
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("Monitor");
                    let cur = monitors.get(self.cfg.monitor).map(|m| m.name.clone()).unwrap_or_else(|| "Main screen".into());
                    egui::ComboBox::from_id_salt("monitor").selected_text(cur).show_ui(ui, |ui| {
                        for (i, m) in monitors.iter().enumerate() {
                            let label = if m.primary { format!("{} - main", m.name) } else { m.name.clone() };
                            ui.selectable_value(&mut self.cfg.monitor, i, label);
                        }
                    });
                });
                ui.checkbox(&mut self.cfg.keep_running, "Closing this window keeps the crosshair running (start FloppaCrosshair.exe again to reopen settings)");
                ui.checkbox(&mut self.cfg.center_on_window, "Center on the game window instead of the monitor (for windowed games)");
                ui.checkbox(&mut self.cfg.hide_from_capture, "Hide crosshair from recordings and screenshots (OBS, Snipping Tool)");
                ui.add_space(6.0);
                ui.label(RichText::new("Some games, leagues and tournaments don't allow crosshair overlays in their rules, even though the overlay never touches the game. Check a game's rules before you use it there.").weak());
            });
        });
    }

    fn preview_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Preview");
        ui.label(RichText::new("Exact pixels the overlay draws").weak());
        ui.add(egui::Slider::new(&mut self.zoom, 1.0..=12.0).step_by(1.0).text("Zoom"));
        ui.horizontal_wrapped(|ui| {
            for (i, (name, _)) in BACKGROUNDS.iter().enumerate() {
                ui.selectable_value(&mut self.bg, i, *name);
            }
        });

        let c = self.cfg.current().clone();
        if self.preview.as_ref().map_or(true, |(pc, _, _)| *pc != c) {
            let img = render::render(&c);
            let ci = egui::ColorImage::from_rgba_unmultiplied([img.size, img.size], &img.rgba);
            let tex = ui.ctx().load_texture("crosshair-preview", ci, egui::TextureOptions::NEAREST);
            self.preview = Some((c, tex, img.size));
        }
        let (_, tex, size) = self.preview.as_ref().unwrap();
        let avail = ui.available_size();
        let side = avail.x.min(avail.y).max(120.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 6.0, BACKGROUNDS[self.bg].1);
        let ppp = ui.ctx().pixels_per_point();
        // one crosshair pixel = `zoom` physical screen pixels
        let img_side = *size as f32 * self.zoom / ppp;
        let img_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(img_side, img_side));
        p.image(tex.id(), img_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).strong().color(ACCENT));
        add(ui);
    });
    ui.add_space(4.0);
}

fn slider(ui: &mut egui::Ui, label: &str, v: &mut i32, range: std::ops::RangeInclusive<i32>) {
    ui.add(egui::Slider::new(v, range).text(label));
}

fn color(ui: &mut egui::Ui, label: &str, c: &mut [u8; 4]) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.color_edit_button_srgba_unmultiplied(c);
        let mut a = c[3] as i32;
        if ui.add(egui::Slider::new(&mut a, 0..=255).text("Opacity")).changed() {
            c[3] = a as u8;
        }
    });
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        // hotkey pressed in game -> reflect it here
        let ext_visible = self.shared.state.lock().unwrap().visible;
        if ext_visible != self.pushed_visible {
            self.cfg.overlay_on = ext_visible;
            self.pushed_visible = ext_visible;
            self.dirty_since.get_or_insert_with(Instant::now);
        }

        let before = self.cfg.clone();

        egui::Panel::top("top").show(root, |ui| {
            ui.add_space(4.0);
            self.top_bar(ui);
            ui.add_space(4.0);
        });
        egui::Panel::bottom("status").show(root, |ui| {
            let msg = match &self.status {
                Some((s, t)) if t.elapsed() < Duration::from_secs(4) => s.clone(),
                _ => "External overlay: no injection, no game memory access. Use borderless / windowed fullscreen in game.".into(),
            };
            ui.label(RichText::new(msg).weak());
        });
        egui::Panel::left("profiles").resizable(false).exact_size(230.0).show(root, |ui| {
            egui::ScrollArea::vertical().id_salt("left").show(ui, |ui| self.profiles_panel(ui));
        });
        egui::Panel::right("preview").resizable(true).default_size(320.0).show(root, |ui| self.preview_panel(ui));
        egui::CentralPanel::default().show(root, |ui| self.settings_panel(ui));

        for p in &mut self.cfg.profiles {
            p.crosshair.clamp();
        }
        if self.cfg != before {
            self.dirty_since.get_or_insert_with(Instant::now);
        }

        let st = Self::state_of(&self.cfg);
        self.pushed_visible = st.visible;
        self.shared.update(|s| *s = st);

        if let Some(t) = self.dirty_since {
            if t.elapsed() > Duration::from_millis(600) {
                self.cfg.save();
                self.dirty_since = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(650));
            }
        }
        // status text: one repaint when it expires, then the window is fully idle again
        if let Some((_, t)) = &self.status {
            let left = Duration::from_secs(4).saturating_sub(t.elapsed());
            if left.is_zero() {
                self.status = None;
            } else {
                ctx.request_repaint_after(left);
            }
        }

        // Closing the window keeps only the tiny crosshair running: no UI, no GPU rendering at all.
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting && self.cfg.keep_running {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.cfg.save();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.cfg.save();
        self.shared.quit.store(true, Ordering::SeqCst);
    }
}
