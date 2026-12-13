#![windows_subsystem = "windows"]

use global_hotkey::GlobalHotKeyManager;

use zest::autostart::{BACKGROUND_ARG, register_autostart};
use zest::config::{Config, DEFAULT_SHORTCUT};
use zest::instance;
use zest::keyboard_hook::KeyboardHook;
use zest::logging::append_line;
use zest::paths::AppPaths;
use zest::shortcut_policy::disable_feedback_hotkey;
use zest::ui::{ZestApp, parse_hotkey, resolve_hotkey};

fn main() {
    let background = std::env::args().any(|arg| arg == BACKGROUND_ARG);
    if !instance::claim(background) {
        return;
    }

    let paths = AppPaths::from_env();
    let _ = paths.ensure_dirs();

    let config_missing = !paths.config_file.exists();
    let config = Config::load(&paths.config_file);
    if config_missing {
        let _ = Config::save_default(&paths.config_file);
    }

    if let Ok(exe) = std::env::current_exe() {
        let _ = register_autostart(&exe);
    }

    let log_path = paths.dir.join("zest.log");

    if let Err(err) = disable_feedback_hotkey() {
        log_hotkey_error(
            &log_path,
            &format!("could not disable the Windows Feedback shortcut: {err}"),
        );
    }

    let hotkey_manager = match GlobalHotKeyManager::new() {
        Ok(manager) => Some(manager),
        Err(err) => {
            log_hotkey_error(
                &log_path,
                &format!("hotkey manager initialization failed: {err}"),
            );
            None
        }
    };

    if parse_hotkey(&config.shortcut).is_none() {
        log_hotkey_error(
            &log_path,
            &format!(
                "invalid shortcut {:?} in {}, falling back to {DEFAULT_SHORTCUT}",
                config.shortcut,
                paths.config_file.display()
            ),
        );
    }

    let configured = resolve_hotkey(&config.shortcut);
    let win_f = parse_hotkey(DEFAULT_SHORTCUT);
    let mut win_f_registered = false;

    if let (Some(manager), Some(hotkey)) = (&hotkey_manager, win_f) {
        match manager.register(hotkey) {
            Ok(()) => win_f_registered = true,
            Err(err) => {
                log_hotkey_error(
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
                log_hotkey_error(
                    &log_path,
                    &format!("hotkey registration failed for {hotkey:?}: {err}"),
                );
            }
        }
    }

    let keyboard_hook = if win_f_registered {
        None
    } else {
        match KeyboardHook::install() {
            Ok(hook) => Some(hook),
            Err(err) => {
                log_hotkey_error(&log_path, &format!("Win+F keyboard hook failed: {err}"));
                None
            }
        }
    };

    let native_options = eframe::NativeOptions {
        viewport: viewport_builder(&config),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "zest",
        native_options,
        Box::new(move |cc| Ok(Box::new(ZestApp::new(cc, config, paths, !background)))),
    );

    drop(hotkey_manager);
    drop(keyboard_hook);
}

fn log_hotkey_error(log_path: &std::path::Path, message: &str) {
    eprintln!("zest: {message}");
    let _ = append_line(log_path, message);
}

fn viewport_builder(config: &Config) -> egui::ViewportBuilder {
    let side = config.width.max(config.height);
    let viewport = egui::ViewportBuilder::default()
        .with_visible(false)
        .with_decorations(false)
        .with_transparent(config.transparent)
        .with_app_id("zest")
        .with_inner_size([side, side])
        // eframe shows the window after its first frame; off-screen keeps that frame unseen.
        .with_position([-32000.0, -32000.0]);
    let viewport = match eframe::icon_data::from_png_bytes(include_bytes!("img/zest.png")) {
        Ok(icon) => viewport.with_icon(icon),
        Err(_) => viewport,
    };

    // egui 0.37 replaced with_always_on_top(bool) with with_always_on_top() + with_window_level
    if config.always_on_top {
        viewport.with_always_on_top()
    } else {
        viewport.with_window_level(egui::WindowLevel::Normal)
    }
}
