#![windows_subsystem = "windows"]

use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use zest::autostart::{BACKGROUND_ARG, register_autostart};
use zest::config::{Config, DEFAULT_SHORTCUT};
use zest::instance;
use zest::keyboard_hook;
use zest::keys::{parse_hotkey, resolve_hotkey};
use zest::logging::append_line;
use zest::paths::AppPaths;
use zest::shortcut_policy::disable_feedback_hotkey;
use zest::ui;

fn main() {
    let background = std::env::args().any(|arg| arg == BACKGROUND_ARG);
    let Some(show_event) = instance::claim(background) else {
        return;
    };

    let paths = AppPaths::from_env();
    let _ = paths.ensure_dirs();

    let log_path = paths.dir.join("zest.log");

    let panic_log = log_path.clone();
    std::panic::set_hook(Box::new(move |info| {
        log_error(&panic_log, &info.to_string());
    }));

    let config = Config::try_load(&paths.config_file).unwrap_or_else(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            let _ = Config::save_default(&paths.config_file);
        } else {
            log_error(
                &log_path,
                &format!(
                    "ignoring {}, using defaults: {err}",
                    paths.config_file.display()
                ),
            );
        }
        Config::default()
    });

    if let Ok(exe) = std::env::current_exe() {
        let _ = register_autostart(&exe);
    }

    let shortcut = config.shortcut.clone();
    if let Err(err) = ui::create(config, &paths) {
        log_error(&log_path, &format!("window could not be created: {err}"));
        return;
    }
    show_event.listen();
    if !background {
        ui::post(ui::WM_SHOW);
    }

    if let Err(err) = disable_feedback_hotkey() {
        log_error(
            &log_path,
            &format!("could not disable the Windows Feedback shortcut: {err}"),
        );
    }

    let hotkey_manager = match GlobalHotKeyManager::new() {
        Ok(manager) => Some(manager),
        Err(err) => {
            log_error(
                &log_path,
                &format!("hotkey manager initialization failed: {err}"),
            );
            None
        }
    };

    GlobalHotKeyEvent::set_event_handler(Some(|event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            ui::post(ui::WM_TOGGLE);
        }
    }));

    if parse_hotkey(&shortcut).is_none() {
        log_error(
            &log_path,
            &format!(
                "invalid shortcut {shortcut:?} in {}, falling back to {DEFAULT_SHORTCUT}",
                paths.config_file.display()
            ),
        );
    }

    let configured = resolve_hotkey(&shortcut);
    let win_f = parse_hotkey(DEFAULT_SHORTCUT);
    let mut win_f_registered = false;

    if let (Some(manager), Some(hotkey)) = (&hotkey_manager, win_f) {
        match manager.register(hotkey) {
            Ok(()) => win_f_registered = true,
            Err(err) => {
                log_error(
                    &log_path,
                    &format!("hotkey registration failed for {hotkey:?}: {err}"),
                );
            }
        }
    }

    if let (Some(manager), Some(hotkey)) = (&hotkey_manager, configured)
        && Some(hotkey) != win_f
    {
        match manager.register(hotkey) {
            Ok(()) => {}
            Err(err) => {
                log_error(
                    &log_path,
                    &format!("hotkey registration failed for {hotkey:?}: {err}"),
                );
            }
        }
    }

    if !win_f_registered && let Err(err) = keyboard_hook::install() {
        log_error(&log_path, &format!("Win+F keyboard hook failed: {err}"));
    }

    ui::run();
    drop(hotkey_manager);
}

fn log_error(log_path: &std::path::Path, message: &str) {
    eprintln!("zest: {message}");
    let _ = append_line(log_path, message);
}
