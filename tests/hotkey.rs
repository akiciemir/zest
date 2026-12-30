#![allow(deprecated)]

use global_hotkey::hotkey::{Code, HotKey, Modifiers};

#[test]
fn parses_win_f() {
    assert_eq!(
        zest::ui::parse_hotkey("win+f"),
        Some(HotKey::new(Some(Modifiers::SUPER), Code::KeyF))
    );
}

#[test]
fn rejects_unsupported_shortcut() {
    assert_eq!(zest::ui::parse_hotkey("win+notakey"), None);
    assert_eq!(zest::ui::parse_hotkey(""), None);
}

#[test]
fn invalid_shortcut_falls_back_to_default() {
    #![allow(deprecated)]
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    let default = Some(HotKey::new(Some(Modifiers::SUPER), Code::KeyF));
    assert_eq!(zest::config::DEFAULT_SHORTCUT, "win+f");
    assert_eq!(
        zest::ui::parse_hotkey(zest::config::DEFAULT_SHORTCUT),
        default
    );
    for bad in [
        "",
        "   ",
        "win+notakey",
        "win+",
        "+f",
        "win+f+f",
        "not a key",
    ] {
        assert_eq!(
            zest::ui::resolve_hotkey(bad),
            default,
            "bad shortcut: {bad:?}"
        );
    }
}

#[test]
fn valid_shortcut_is_kept() {
    #![allow(deprecated)]
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    assert_eq!(
        zest::ui::resolve_hotkey("ctrl+alt+space"),
        Some(HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::ALT),
            Code::Space
        ))
    );
}

#[test]
fn parses_close_keys_and_falls_back_to_escape() {
    use egui::{Key, KeyboardShortcut, Modifiers};
    let keys = |list: &[&str]| {
        let list: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        zest::ui::resolve_close_keys(&list)
    };
    let escape = KeyboardShortcut::new(Modifiers::NONE, Key::Escape);

    assert_eq!(keys(&["Escape"]), [escape]);
    assert_eq!(keys(&["esc"]), [escape]);
    assert_eq!(
        keys(&["f12", "ctrl+w"]),
        [
            KeyboardShortcut::new(Modifiers::NONE, Key::F12),
            KeyboardShortcut::new(Modifiers::CTRL, Key::W),
        ]
    );
    assert_eq!(keys(&["nope", "ctrl+", "win+q"]), [escape]);
}

#[test]
fn bare_typing_key_is_rejected_as_global_hotkey() {
    for bad in ["f", "5", "space", "shift+a", ",", "enter"] {
        assert_eq!(zest::ui::parse_hotkey(bad), None, "{bad:?}");
    }
    for good in ["f12", "ctrl+f", "alt+space", "pause"] {
        assert!(zest::ui::parse_hotkey(good).is_some(), "{good:?}");
    }
}
