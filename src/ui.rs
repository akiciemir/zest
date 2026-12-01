use std::cell::Cell;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{Color32, Key, KeyboardShortcut, TextureHandle, Vec2, ViewportCommand};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

use crate::apps::{
    AppEntry, filter_apps, launch_app, read_app_index, scan_apps_from_windows, write_app_index,
};
use crate::config::{
    BackgroundImageFit, Config, DEFAULT_CLOSE_KEY, DEFAULT_SHORTCUT, parse_hex_color,
};
use crate::history::{load_history, record_search, visible_history};
use crate::instance;
use crate::keyboard_hook::take_pressed;
use crate::paths::AppPaths;

pub struct ZestApp {
    pub config: Config,
    pub apps: Vec<AppEntry>,
    pub history: Vec<String>,
    pub query: String,
    pub selected: usize,
    pub history_file: PathBuf,
    pub apps_file: PathBuf,
    pub background_image: Option<TextureHandle>,
    pub app_rx: Receiver<Vec<AppEntry>>,
    pub visible: Cell<bool>,
    pub hotkey_rx: Receiver<GlobalHotKeyEvent>,
    pub startup_frames: u8,
    pub close_keys: Vec<KeyboardShortcut>,
    pub had_focus: Cell<bool>,
}

const STARTUP_FRAMES: u8 = 3;

impl ZestApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        paths: AppPaths,
        show_on_start: bool,
    ) -> ZestApp {
        let ctx = &cc.egui_ctx;

        let (app_tx, app_rx) = std::sync::mpsc::channel::<Vec<AppEntry>>();
        std::thread::spawn(move || {
            let _ = app_tx.send(scan_apps_from_windows());
        });

        let (hotkey_tx, hotkey_rx) = std::sync::mpsc::channel::<GlobalHotKeyEvent>();
        let hotkey_tx = Arc::new(Mutex::new(hotkey_tx));
        let hotkey_ctx = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |event| {
            if let Ok(tx) = hotkey_tx.lock() {
                let _ = tx.send(event);
            }
            hotkey_ctx.request_repaint();
        }));

        let background_image = load_background_image(ctx, &config);
        let history = load_history(&paths.history_file);

        if show_on_start {
            instance::request_show();
        }

        let close_keys = resolve_close_keys(&config.close_keys);

        let app = ZestApp {
            config,
            apps: read_app_index(&paths.apps_file),
            history,
            query: String::new(),
            selected: 0,
            history_file: paths.history_file.clone(),
            apps_file: paths.apps_file.clone(),
            background_image,
            app_rx,
            visible: Cell::new(false),
            hotkey_rx,
            startup_frames: 0,
            close_keys,
            had_focus: Cell::new(false),
        };
        apply_visuals(ctx, &app.config);
        app
    }

    pub fn handle_hotkey(&mut self, ctx: &egui::Context) {
        let mut fired = take_pressed();
        while let Ok(event) = self.hotkey_rx.try_recv() {
            if event.state == HotKeyState::Pressed {
                fired = true;
            }
        }
        if instance::take_show_request() {
            self.show(ctx);
            return;
        }
        if !fired {
            return;
        }
        if self.visible.get() {
            self.hide(ctx);
        } else {
            self.show(ctx);
        }
    }

    pub fn hide(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        self.visible.set(false);
        self.had_focus.set(false);
    }

    pub fn show(&self, ctx: &egui::Context) {
        self.place_above_center(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
        self.visible.set(true);
        self.had_focus.set(false);
    }

    // Only a window that had focus can lose it; right after show() focus has not arrived yet.
    fn close_if_focus_lost(&self, ctx: &egui::Context) {
        if !self.config.close_on_focus_loss || !self.visible.get() {
            return;
        }
        match ctx.input(|i| i.viewport().focused) {
            Some(true) => self.had_focus.set(true),
            Some(false) if self.had_focus.get() => self.hide(ctx),
            _ => {}
        }
    }

    fn place_above_center(&self, ctx: &egui::Context) {
        let side = self.config.width.max(self.config.height);
        let screen = ctx
            .input(|i| i.viewport().monitor_size)
            .or_else(|| primary_screen_size(ctx.pixels_per_point()));
        let Some(screen) = screen else {
            return;
        };
        let x = (screen.x - side) / 2.0;
        let y = (screen.y - side) / 2.0 - side * 0.12;
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(x, y)));
    }

    pub fn activate_selected(&mut self, ctx: &egui::Context) {
        if let Ok(history) = record_search(&self.history_file, &self.query) {
            self.history = history;
        }
        let filtered = filter_apps(&self.apps, &self.query);
        let Some(app) = filtered
            .get(self.selected.min(filtered.len().saturating_sub(1)))
            .cloned()
        else {
            return;
        };
        let _ = launch_app(&app.path);
        self.query.clear();
        self.selected = 0;
        self.hide(ctx);
    }
}

impl eframe::App for ZestApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(50));
        // eframe makes the window visible after the first frames; undo that unless it was shown on purpose.
        if self.startup_frames < STARTUP_FRAMES {
            self.startup_frames += 1;
            if !self.visible.get() {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            }
        }
        self.handle_hotkey(ctx);
        self.close_if_focus_lost(ctx);

        let mut changed = false;
        while let Ok(apps) = self.app_rx.try_recv() {
            self.apps = apps;
            let _ = write_app_index(&self.apps_file, &self.apps);
            changed = true;
        }
        if changed {
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        render(self, ui);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.config.transparent {
            return [0.0, 0.0, 0.0, 0.0];
        }
        background_color32(&self.config).to_normalized_gamma_f32()
    }
}

pub fn render(app: &mut ZestApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();

    let close = ctx.input_mut(|i| {
        app.close_keys
            .iter()
            .any(|shortcut| i.consume_shortcut(shortcut))
    });

    let bg = if app.config.transparent {
        Color32::TRANSPARENT
    } else {
        background_color32(&app.config)
    };
    let frame = egui::Frame::central_panel(ui.style()).fill(bg);
    egui::CentralPanel::default().frame(frame).show(ui, |ui| {
        ui.set_opacity(app.config.opacity);

        if let Some(tex) = &app.background_image {
            paint_background(ui, tex, app.config.background_image_fit);
        }

        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.query)
                .hint_text("Search apps")
                .desired_width(f32::INFINITY),
        );
        if app.visible.get() {
            resp.request_focus();
        }

        let history = visible_history(&app.history, &app.query);
        if !history.is_empty() {
            ui.separator();
            for item in history {
                ui.label(item.as_str());
            }
        }

        let filtered = filter_apps(&app.apps, &app.query);
        let count = filtered.len();
        let moved = if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            app.selected = (app.selected + 1).min(count.saturating_sub(1));
            true
        } else if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            app.selected = app.selected.saturating_sub(1);
            true
        } else {
            false
        };
        app.selected = app.selected.min(count.saturating_sub(1));

        if count > 0 {
            ui.separator();
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    for (i, entry) in filtered.iter().enumerate() {
                        let row = ui.selectable_label(i == app.selected, &entry.name);
                        if row.clicked() {
                            app.selected = i;
                        }
                        if moved && i == app.selected {
                            row.scroll_to_me(None);
                        }
                    }
                });
        }
    });

    if close {
        app.hide(&ctx);
    } else if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        app.activate_selected(&ctx);
    }
}

fn paint_background(ui: &mut egui::Ui, tex: &TextureHandle, fit: BackgroundImageFit) {
    let container = ui.available_rect_before_wrap();
    let target = fit_rect(container, tex.size_vec2(), fit);
    egui::Image::new(egui::load::SizedTexture::from_handle(tex)).paint_at(ui, target);
}

fn fit_rect(container: egui::Rect, image_size: Vec2, fit: BackgroundImageFit) -> egui::Rect {
    match fit {
        BackgroundImageFit::Stretch => container,
        BackgroundImageFit::Center => egui::Rect::from_center_size(container.center(), image_size),
        BackgroundImageFit::Fit | BackgroundImageFit::Fill => {
            if image_size.x <= 0.0 || image_size.y <= 0.0 {
                return container;
            }
            let sx = container.width() / image_size.x;
            let sy = container.height() / image_size.y;
            let scale = if matches!(fit, BackgroundImageFit::Fit) {
                sx.min(sy)
            } else {
                sx.max(sy)
            };
            egui::Rect::from_center_size(container.center(), image_size * scale)
        }
    }
}

fn load_background_image(ctx: &egui::Context, config: &Config) -> Option<TextureHandle> {
    let path = config.background_image.as_ref()?;
    if !path.exists() {
        return None;
    }
    let rgba = image::open(path).ok()?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    let image_data = egui::ImageData::Color(Arc::new(color_image));
    Some(ctx.load_texture("zest-background", image_data, egui::TextureOptions::LINEAR))
}

fn apply_visuals(ctx: &egui::Context, config: &Config) {
    let mut visuals = egui::Visuals::dark();
    let bg = if config.transparent {
        Color32::TRANSPARENT
    } else {
        background_color32(config)
    };
    visuals.panel_fill = bg;
    visuals.window_fill = bg;
    visuals.faint_bg_color = bg;
    visuals.override_text_color = Some(text_color32(config));
    ctx.set_visuals(visuals);
}

fn background_color32(config: &Config) -> Color32 {
    let [r, g, b, a] = parse_hex_color(&config.background_color).unwrap_or([31, 31, 31, 255]);
    let a = ((a as f32) * config.opacity.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn text_color32(config: &Config) -> Color32 {
    let [r, g, b, a] = parse_hex_color(&config.text_color).unwrap_or([255, 255, 255, 255]);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub fn resolve_close_keys(list: &[String]) -> Vec<KeyboardShortcut> {
    let mut keys: Vec<KeyboardShortcut> = list.iter().filter_map(|s| parse_close_key(s)).collect();
    if keys.is_empty() {
        keys.push(KeyboardShortcut::new(egui::Modifiers::NONE, Key::Escape));
    }
    keys
}

fn parse_close_key(s: &str) -> Option<KeyboardShortcut> {
    let mut parts = s.split('+').map(str::trim);
    let name = parts.next_back()?;
    let name = if name.eq_ignore_ascii_case("esc") {
        DEFAULT_CLOSE_KEY
    } else {
        name
    };
    let key = Key::ALL
        .iter()
        .copied()
        .find(|k| k.name().eq_ignore_ascii_case(name))?;
    let mut mods = egui::Modifiers::NONE;
    for part in parts {
        mods = mods.plus(match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => egui::Modifiers::CTRL,
            "alt" => egui::Modifiers::ALT,
            "shift" => egui::Modifiers::SHIFT,
            _ => return None,
        });
    }
    Some(KeyboardShortcut::new(mods, key))
}

pub fn resolve_hotkey(shortcut: &str) -> Option<HotKey> {
    parse_hotkey(shortcut).or_else(|| parse_hotkey(DEFAULT_SHORTCUT))
}

pub fn parse_hotkey(s: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut key: Option<Code> = None;

    for raw in s.split('+') {
        let token = raw.trim();
        if token.is_empty() {
            return None;
        }
        match token.to_ascii_lowercase().as_str() {
            "win" | "windows" | "super" | "meta" | "cmd" | "command" => {
                #[allow(deprecated)]
                {
                    mods |= Modifiers::SUPER;
                }
            }
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "alt" | "option" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Some(parse_key(token)?);
            }
        }
    }

    key.map(|k| HotKey::new(Some(mods), k))
}

fn parse_key(token: &str) -> Option<Code> {
    HotKey::from_str(token).ok().map(|h| h.key)
}

fn primary_screen_size(pixels_per_point: f32) -> Option<Vec2> {
    let width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let height = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    if width <= 0 || height <= 0 {
        return None;
    }
    let scale = pixels_per_point.max(0.1);
    Some(Vec2::new(width as f32 / scale, height as f32 / scale))
}
