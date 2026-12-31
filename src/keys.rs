use std::str::FromStr;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

use crate::config::DEFAULT_SHORTCUT;

/// Ctrl, Alt and Shift with a virtual key.
pub type CloseKey = (Modifiers, u16);

pub fn resolve_close_keys(list: &[String]) -> Vec<CloseKey> {
    let mut keys: Vec<CloseKey> = list.iter().filter_map(|s| parse_close_key(s)).collect();
    if keys.is_empty() {
        keys.push((Modifiers::empty(), VK_ESCAPE));
    }
    keys
}

fn parse_close_key(s: &str) -> Option<CloseKey> {
    let (mods, key) = parse_combination(s)?;
    #[allow(deprecated)]
    if mods.contains(Modifiers::SUPER) {
        return None;
    }
    Some((mods, virtual_key(key)?))
}

pub fn resolve_hotkey(shortcut: &str) -> Option<HotKey> {
    parse_hotkey(shortcut).or_else(|| parse_hotkey(DEFAULT_SHORTCUT))
}

pub fn parse_hotkey(s: &str) -> Option<HotKey> {
    let (mods, key) = parse_combination(s)?;
    // Registered globally, a bare typing key could no longer be typed in any program.
    if (mods - Modifiers::SHIFT).is_empty() && is_typing_key(key) {
        return None;
    }
    Some(HotKey::new(Some(mods), key))
}

fn parse_combination(s: &str) -> Option<(Modifiers, Code)> {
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
                key = Some(HotKey::from_str(token).ok()?.key);
            }
        }
    }

    Some((mods, key?))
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

fn virtual_key(key: Code) -> Option<u16> {
    let name = key.to_string();
    if let Some(character) = name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
    {
        return character.bytes().next().map(u16::from);
    }
    if let Some(number) = name.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return Some(VK_F1 + number - 1);
    }
    Some(match key {
        Code::Escape => VK_ESCAPE,
        Code::Enter => VK_RETURN,
        Code::Tab => VK_TAB,
        Code::Space => VK_SPACE,
        Code::Backspace => VK_BACK,
        Code::Delete => VK_DELETE,
        Code::Insert => VK_INSERT,
        Code::Home => VK_HOME,
        Code::End => VK_END,
        Code::PageUp => VK_PRIOR,
        Code::PageDown => VK_NEXT,
        Code::ArrowUp => VK_UP,
        Code::ArrowDown => VK_DOWN,
        Code::ArrowLeft => VK_LEFT,
        Code::ArrowRight => VK_RIGHT,
        Code::Comma => VK_OEM_COMMA,
        Code::Period => VK_OEM_PERIOD,
        Code::Minus => VK_OEM_MINUS,
        Code::Equal => VK_OEM_PLUS,
        Code::Semicolon => VK_OEM_1,
        Code::Slash => VK_OEM_2,
        Code::Backquote => VK_OEM_3,
        Code::BracketLeft => VK_OEM_4,
        Code::Backslash => VK_OEM_5,
        Code::BracketRight => VK_OEM_6,
        Code::Quote => VK_OEM_7,
        _ => return None,
    })
}
