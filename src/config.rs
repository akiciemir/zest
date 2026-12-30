use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_SHORTCUT: &str = "win+f";
pub const DEFAULT_WIDTH: f32 = 480.0;
pub const DEFAULT_HEIGHT: f32 = 480.0;
pub const MIN_WINDOW_SIDE: f32 = 240.0;
pub const MAX_WINDOW_SIDE: f32 = 1200.0;
pub const DEFAULT_OPACITY: f32 = 0.95;
pub const DEFAULT_BACKGROUND_COLOR: &str = "#1f1f1f";
pub const DEFAULT_TEXT_COLOR: &str = "#ffffff";
pub const DEFAULT_CLOSE_KEY: &str = "escape";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundImageFit {
    #[default]
    Stretch,
    Fit,
    Fill,
    Center,
}

impl BackgroundImageFit {
    pub fn from_str_lenient(s: &str) -> BackgroundImageFit {
        match s.trim().to_ascii_lowercase().as_str() {
            "fit" => BackgroundImageFit::Fit,
            "fill" => BackgroundImageFit::Fill,
            "center" => BackgroundImageFit::Center,
            _ => BackgroundImageFit::Stretch,
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Config {
    pub shortcut: String,
    pub close_keys: Vec<String>,
    pub close_on_focus_loss: bool,
    pub width: f32,
    pub height: f32,
    pub always_on_top: bool,
    pub transparent: bool,
    pub background_color: String,
    pub text_color: String,
    pub opacity: f32,
    pub background_image: Option<PathBuf>,
    pub background_image_fit: BackgroundImageFit,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            shortcut: DEFAULT_SHORTCUT.to_string(),
            close_keys: vec![DEFAULT_CLOSE_KEY.to_string()],
            close_on_focus_loss: true,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            always_on_top: true,
            transparent: false,
            background_color: DEFAULT_BACKGROUND_COLOR.to_string(),
            text_color: DEFAULT_TEXT_COLOR.to_string(),
            opacity: DEFAULT_OPACITY,
            background_image: None,
            background_image_fit: BackgroundImageFit::Stretch,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Config {
        Config::try_load(path).unwrap_or_default()
    }

    pub fn try_load(path: &Path) -> io::Result<Config> {
        let mut cfg = Config::default();
        let text = std::fs::read_to_string(path)?;
        // Windows PowerShell and older Notepad versions save UTF-8 with a BOM.
        let value: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
        let Some(obj) = value.as_object() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not a JSON object",
            ));
        };

        if let Some(s) = obj.get("shortcut").and_then(|v| v.as_str()) {
            cfg.shortcut = s.to_string();
        }
        if let Some(list) = obj.get("close_keys").and_then(|v| v.as_array()) {
            let keys: Vec<String> = list
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            if !keys.is_empty() {
                cfg.close_keys = keys;
            }
        }
        if let Some(b) = obj.get("close_on_focus_loss").and_then(|v| v.as_bool()) {
            cfg.close_on_focus_loss = b;
        }
        cfg.width = sanitized_f32(obj, "width", DEFAULT_WIDTH);
        cfg.height = sanitized_f32(obj, "height", DEFAULT_HEIGHT);
        let side = cfg
            .width
            .max(cfg.height)
            .clamp(MIN_WINDOW_SIDE, MAX_WINDOW_SIDE);
        cfg.width = side;
        cfg.height = side;
        if let Some(b) = obj.get("always_on_top").and_then(|v| v.as_bool()) {
            cfg.always_on_top = b;
        }
        if let Some(b) = obj.get("transparent").and_then(|v| v.as_bool()) {
            cfg.transparent = b;
        }
        cfg.background_color = sanitized_color(obj, "background_color", DEFAULT_BACKGROUND_COLOR);
        cfg.text_color = sanitized_color(obj, "text_color", DEFAULT_TEXT_COLOR);
        cfg.opacity = sanitized_opacity(obj);
        cfg.background_image = match obj.get("background_image") {
            Some(serde_json::Value::String(s)) if !s.trim().is_empty() => Some(PathBuf::from(s)),
            _ => None,
        };
        cfg.background_image_fit = obj
            .get("background_image_fit")
            .and_then(|v| v.as_str())
            .map(BackgroundImageFit::from_str_lenient)
            .unwrap_or_default();

        Ok(cfg)
    }

    pub fn save_default(path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(&Config::default())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, json)
    }
}

fn sanitized_f32(obj: &serde_json::Map<String, serde_json::Value>, key: &str, default: f32) -> f32 {
    match obj.get(key).and_then(|v| v.as_f64()) {
        Some(n) if n.is_finite() => {
            let f = n as f32;
            if f.is_finite() { f } else { default }
        }
        _ => default,
    }
}

fn sanitized_color(
    obj: &serde_json::Map<String, serde_json::Value>,
    key: &str,
    default: &str,
) -> String {
    match obj.get(key).and_then(|v| v.as_str()) {
        Some(s) if parse_hex_color(s).is_some() => s.trim().to_string(),
        _ => default.to_string(),
    }
}

fn sanitized_opacity(obj: &serde_json::Map<String, serde_json::Value>) -> f32 {
    match obj.get("opacity").and_then(|v| v.as_f64()) {
        Some(n) if n.is_finite() => {
            let f = n as f32;
            if f.is_finite() {
                f.clamp(0.0, 1.0)
            } else {
                DEFAULT_OPACITY
            }
        }
        _ => DEFAULT_OPACITY,
    }
}

pub fn parse_hex_color(s: &str) -> Option<[u8; 4]> {
    let hex = s.trim().strip_prefix('#')?;
    if !hex.is_ascii() {
        return None;
    }
    let b = hex.as_bytes();
    match b.len() {
        3 => {
            let r = nibble(b[0])?;
            let g = nibble(b[1])?;
            let bl = nibble(b[2])?;
            Some([r * 17, g * 17, bl * 17, 255])
        }
        6 => Some([hex_pair(b, 0)?, hex_pair(b, 2)?, hex_pair(b, 4)?, 255]),
        8 => Some([
            hex_pair(b, 0)?,
            hex_pair(b, 2)?,
            hex_pair(b, 4)?,
            hex_pair(b, 6)?,
        ]),
        _ => None,
    }
}

fn nibble(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|d| d as u8)
}

fn hex_pair(b: &[u8], i: usize) -> Option<u8> {
    let hi = nibble(b[i])?;
    let lo = nibble(b[i + 1])?;
    Some(hi * 16 + lo)
}
