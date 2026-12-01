use std::io;

use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const ADVANCED_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const DISABLED_HOTKEYS: &str = "DisabledHotkeys";
const FEEDBACK_KEY: char = 'F';

pub fn disable_feedback_hotkey() -> io::Result<()> {
    set_feedback_hotkey(false)
}

pub fn restore_feedback_hotkey() -> io::Result<()> {
    set_feedback_hotkey(true)
}

fn set_feedback_hotkey(enable: bool) -> io::Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(ADVANCED_KEY)?;
    let current: String = key.get_value(DISABLED_HOTKEYS).unwrap_or_default();
    let updated = if enable {
        remove_hotkey(&current, FEEDBACK_KEY)
    } else {
        add_hotkey(&current, FEEDBACK_KEY)
    };

    if updated.is_empty() {
        match key.delete_value(DISABLED_HOTKEYS) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        }
    } else {
        key.set_value(DISABLED_HOTKEYS, &updated)
    }
}

pub fn add_hotkey(current: &str, key: char) -> String {
    let mut keys: Vec<char> = current
        .chars()
        .filter(|c| !c.eq_ignore_ascii_case(&key))
        .collect();
    keys.push(key.to_ascii_uppercase());
    keys.into_iter().collect()
}

pub fn remove_hotkey(current: &str, key: char) -> String {
    current
        .chars()
        .filter(|c| !c.eq_ignore_ascii_case(&key))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{add_hotkey, remove_hotkey};

    #[test]
    fn adds_hotkey_without_duplicates() {
        assert_eq!(add_hotkey("", 'F'), "F");
        assert_eq!(add_hotkey("X", 'F'), "XF");
        assert_eq!(add_hotkey("FXf", 'F'), "XF");
    }

    #[test]
    fn removes_only_requested_hotkey() {
        assert_eq!(remove_hotkey("XFY", 'F'), "XY");
        assert_eq!(remove_hotkey("xyz", 'F'), "xyz");
    }
}
