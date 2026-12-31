use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn child(window: HWND, class: &str) -> HWND {
    unsafe { FindWindowExW(window, null_mut(), wide(class).as_ptr(), null()) }
}

#[test]
fn typing_filters_the_list_and_selects_the_first_match() {
    let dir = tempfile::tempdir().unwrap();
    let paths = zest::paths::AppPaths {
        dir: dir.path().to_path_buf(),
        config_file: dir.path().join("config.json"),
        apps_file: dir.path().join("apps.json"),
        history_file: dir.path().join("history.json"),
    };
    let apps = ["alpha", "beta", "bravo"].map(|name| zest::apps::AppEntry {
        name: name.to_string(),
        path: format!(r"C:\Apps\{name}.lnk").into(),
    });
    zest::apps::write_app_index(&paths.apps_file, &apps).unwrap();
    zest::history::record_opened(&paths.history_file, &apps[2].path).unwrap();

    let window = zest::ui::create(zest::config::Config::default(), &paths).unwrap();
    let (field, list) = (child(window, "EDIT"), child(window, "LISTBOX"));
    let ask = |message, wparam| unsafe { SendMessageW(list, message, wparam, 0) };
    let first = || {
        let mut text = [0; 64];
        let length = unsafe { SendMessageW(list, LB_GETTEXT, 0, text.as_mut_ptr() as isize) };
        String::from_utf16_lossy(&text[..length as usize])
    };

    assert_eq!(unsafe { IsWindowVisible(window) }, 0);
    assert_eq!((ask(LB_GETCOUNT, 0), first()), (3, "bravo".to_string()));

    ask(LB_SETCURSEL, 2);
    unsafe { SendMessageW(field, WM_CHAR, 'e' as usize, 0) };
    assert_eq!((ask(LB_GETCOUNT, 0), first()), (1, "beta".to_string()));
    assert_eq!(ask(LB_GETCURSEL, 0), 0);
}

#[test]
fn window_keeps_its_search_box_on_screen() {
    assert_eq!(zest::ui::window_position((1536, 864), 1200), (168, 0));
    assert_eq!(zest::ui::window_position((1536, 864), 480), (528, 135));
}
