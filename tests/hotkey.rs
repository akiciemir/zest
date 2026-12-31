#![allow(deprecated)]

use global_hotkey::hotkey::{Code, HotKey, Modifiers};

#[test]
fn parses_win_f() {
    assert_eq!(
        zest::keys::parse_hotkey("win+f"),
        Some(HotKey::new(Some(Modifiers::SUPER), Code::KeyF))
    );
}

#[test]
fn rejects_unsupported_shortcut() {
    assert_eq!(zest::keys::parse_hotkey("win+notakey"), None);
    assert_eq!(zest::keys::parse_hotkey(""), None);
}

#[test]
fn invalid_shortcut_falls_back_to_default() {
    #![allow(deprecated)]
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    let default = Some(HotKey::new(Some(Modifiers::SUPER), Code::KeyF));
    assert_eq!(zest::config::DEFAULT_SHORTCUT, "win+f");
    assert_eq!(
        zest::keys::parse_hotkey(zest::config::DEFAULT_SHORTCUT),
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
            zest::keys::resolve_hotkey(bad),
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
        zest::keys::resolve_hotkey("ctrl+alt+space"),
        Some(HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::ALT),
            Code::Space
        ))
    );
}

#[test]
fn parses_close_keys_and_falls_back_to_escape() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F12, VK_UP, VK_W};
    let keys = |list: &[&str]| {
        let list: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        zest::keys::resolve_close_keys(&list)
    };
    let none = Modifiers::empty();

    assert_eq!(keys(&["Escape"]), [(none, VK_ESCAPE)]);
    assert_eq!(keys(&["esc"]), [(none, VK_ESCAPE)]);
    assert_eq!(
        keys(&["f12", "ctrl+w", "w", "up"]),
        [
            (none, VK_F12),
            (Modifiers::CONTROL, VK_W),
            (none, VK_W),
            (none, VK_UP),
        ]
    );
    assert_eq!(keys(&["nope", "ctrl+", "win+q"]), [(none, VK_ESCAPE)]);
}

#[test]
fn bare_typing_key_is_rejected_as_global_hotkey() {
    for bad in ["f", "5", "space", "shift+a", ",", "enter"] {
        assert_eq!(zest::keys::parse_hotkey(bad), None, "{bad:?}");
    }
    for good in ["f12", "ctrl+f", "alt+space", "pause"] {
        assert!(zest::keys::parse_hotkey(good).is_some(), "{good:?}");
    }
}
