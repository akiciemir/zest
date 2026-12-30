use std::cell::Cell;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, OnceLock};

use egui::{Color32, Key, KeyboardShortcut, TextureHandle, Vec2, ViewportCommand};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

use crate::apps::{
    AppEntry, launch_app, read_app_index, recent_first, scan_apps_from_windows, write_app_index,
};
use crate::config::{
    BackgroundImageFit, Config, DEFAULT_CLOSE_KEY, DEFAULT_SHORTCUT, parse_hex_color,
};
use crate::history::{load_history, record_opened};
use crate::instance;
use crate::keyboard_hook::{release_raw_keyboard, take_pressed};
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

// eframe creates its GPU device with this limit; a larger texture aborts the app.
const MAX_TEXTURE_SIDE: u32 = 8192;

static UI: OnceLock<egui::Context> = OnceLock::new();

/// Runs the UI logic once, also while the window is hidden. Callable from any thread.
pub fn wake() {
    if let Some(ctx) = UI.get() {
        ctx.request_repaint();
    }
}

impl ZestApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        paths: AppPaths,
        show_on_start: bool,
    ) -> ZestApp {
        let ctx = &cc.egui_ctx;
        let _ = UI.set(ctx.clone());
        release_raw_keyboard();

        let (app_tx, app_rx) = std::sync::mpsc::channel::<Vec<AppEntry>>();
        std::thread::spawn(move || {
            let _ = app_tx.send(scan_apps_from_windows());
            wake();
        });

        let (hotkey_tx, hotkey_rx) = std::sync::mpsc::channel::<GlobalHotKeyEvent>();
        let hotkey_tx = Arc::new(Mutex::new(hotkey_tx));
        GlobalHotKeyEvent::set_event_handler(Some(move |event| {
            if let Ok(tx) = hotkey_tx.lock() {
                let _ = tx.send(event);
            }
            wake();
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
        let Some(screen) = primary_screen_size(ctx.pixels_per_point()) else {
            return;
        };
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(window_position(
            screen, side,
        )));
    }

    pub fn activate_selected(&mut self, ctx: &egui::Context) {
        let (filtered, _) = recent_first(&self.apps, &self.history, &self.query);
        let Some(app) = filtered
            .get(self.selected.min(filtered.len().saturating_sub(1)))
            .cloned()
        else {
            return;
        };
        if launch_app(&app.path).is_ok()
            && let Ok(history) = record_opened(&self.history_file, &app.path)
        {
            self.history = history;
        }
        self.query.clear();
        self.selected = 0;
        self.hide(ctx);
    }
}

impl eframe::App for ZestApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // eframe makes the window visible after the first frames; undo that unless it was shown on purpose.
        if self.startup_frames < STARTUP_FRAMES {
            self.startup_frames += 1;
            ctx.request_repaint();
            if !self.visible.get() {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            }
        }
        self.handle_hotkey(ctx);
        self.close_if_focus_lost(ctx);

        while let Ok(apps) = self.app_rx.try_recv() {
            self.apps = apps;
            let _ = write_app_index(&self.apps_file, &self.apps);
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
    let mut clicked = false;
    let frame = egui::Frame::central_panel(ui.style()).fill(bg);
    egui::CentralPanel::default().frame(frame).show(ui, |ui| {
        ui.set_opacity(app.config.opacity);

        if let Some(tex) = &app.background_image {
            paint_background(ui, tex, app.config.background_image_fit);
        }

        // Taken before the text field sees them, where they would move its cursor.
        let (down, up) = ctx.input_mut(|i| {
            (
                i.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                i.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowUp),
            )
        });
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.query)
                .hint_text("Search apps")
                .desired_width(f32::INFINITY),
        );
        // A repeated request resets the field's key filter; an arrow key would then take the focus
        // away and the next typed character would be lost.
        if app.visible.get() && !resp.has_focus() {
            resp.request_focus();
        }

        let (filtered, recent) = recent_first(&app.apps, &app.history, &app.query);
        let count = filtered.len();
        if resp.changed() {
            app.selected = 0;
        }
        app.selected = (app.selected + down)
            .saturating_sub(up)
            .min(count.saturating_sub(1));
        let moved = resp.changed() || down + up > 0;

        if count > 0 {
            ui.separator();
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    // Full-width rows, so a click beside the name counts too.
                    let rows = egui::Layout::top_down_justified(egui::Align::LEFT);
                    ui.with_layout(rows, |ui| {
                        for (i, entry) in filtered.iter().enumerate() {
                            if i > 0 && i == recent {
                                ui.separator();
                            }
                            let row = ui.selectable_label(i == app.selected, &entry.name);
                            if row.clicked() {
                                app.selected = i;
                                clicked = true;
                            }
                            if moved && i == app.selected {
                                row.scroll_to_me(None);
                            }
                        }
                    });
                });
        }
    });

    if close {
        app.hide(&ctx);
    } else if clicked || ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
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
    let rgba = shrink_to_texture(image::open(path).ok()?).to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    let image_data = egui::ImageData::Color(Arc::new(color_image));
    Some(ctx.load_texture("zest-background", image_data, egui::TextureOptions::LINEAR))
}

pub fn shrink_to_texture(image: image::DynamicImage) -> image::DynamicImage {
    if image.width().max(image.height()) > MAX_TEXTURE_SIDE {
        image.thumbnail(MAX_TEXTURE_SIDE, MAX_TEXTURE_SIDE)
    } else {
        image
    }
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

    let key = key?;
    // Registered globally, a bare typing key could no longer be typed in any program.
    if (mods - Modifiers::SHIFT).is_empty() && is_typing_key(key) {
        return None;
    }
    Some(HotKey::new(Some(mods), key))
}

fn is_typing_key(key: Code) -> bool {
    let name = key.to_string();
    ["Key", "Digit", "Numpad", "Bracket"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
        || matches!(
            key,
            Code::Space
                | Code::Enter
                | Code::Tab
                | Code::Backspace
                | Code::Comma
                | Code::Period
                | Code::Slash
                | Code::Backslash
                | Code::Semicolon
                | Code::Quote
                | Code::Backquote
                | Code::Minus
                | Code::Equal
        )
}

fn parse_key(token: &str) -> Option<Code> {
    HotKey::from_str(token).ok().map(|h| h.key)
}

// A window taller than the screen must keep its top edge, where the search box is, on screen.
pub fn window_position(screen: Vec2, side: f32) -> egui::Pos2 {
    let x = (screen.x - side) / 2.0;
    let y = (screen.y - side) / 2.0 - side * 0.12;
    egui::pos2(x.max(0.0), y.max(0.0))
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
