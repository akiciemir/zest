use std::sync::mpsc::channel;

use egui::Context;

use zest::ui::ZestApp;

fn app_with(
    history_file: std::path::PathBuf,
    query: &str,
    apps: Vec<zest::apps::AppEntry>,
) -> ZestApp {
    let (_app_tx, app_rx) = channel();
    let (_hotkey_tx, hotkey_rx) = channel();
    ZestApp {
        config: zest::config::Config::default(),
        apps,
        history: Vec::new(),
        query: query.to_string(),
        selected: 0,
        history_file,
        apps_file: std::path::PathBuf::new(),
        background_image: None,
        app_rx,
        visible: std::cell::Cell::new(false),
        hotkey_rx,
        startup_frames: 0,
        close_keys: Vec::new(),
        had_focus: Default::default(),
    }
}

#[test]
fn enter_with_no_match_saves_query_to_history() {
    let dir = tempfile::tempdir().unwrap();
    let history_file = dir.path().join("history.json");
    let ctx = Context::default();
    let mut app = app_with(history_file.clone(), "no-such-app-zzz", Vec::new());

    app.activate_selected(&ctx);

    assert_eq!(app.history, vec!["no-such-app-zzz".to_string()]);
    assert_eq!(
        zest::history::load_history(&history_file),
        vec!["no-such-app-zzz".to_string()]
    );
}

#[test]
fn enter_with_no_match_ignores_empty_query() {
    let dir = tempfile::tempdir().unwrap();
    let history_file = dir.path().join("history.json");
    let ctx = Context::default();
    let mut app = app_with(history_file.clone(), "   ", Vec::new());

    app.activate_selected(&ctx);

    assert!(app.history.is_empty());
    assert!(!history_file.exists());
}

#[test]
fn typing_moves_the_selection_back_to_the_first_match() {
    let entry = |name: &str| zest::apps::AppEntry {
        name: name.to_string(),
        path: format!(r"C:\Apps\{name}.lnk").into(),
    };
    let apps = vec![entry("alpha"), entry("beta"), entry("bravo")];
    let mut app = app_with(Default::default(), "", apps);
    app.visible.set(true);
    let ctx = Context::default();
    let mut frame = |events| {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| zest::ui::render(&mut app, ui));
        output.textures_delta.clear();
        (app.selected, app.query.clone())
    };
    let down = || egui::Event::Key {
        key: egui::Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };

    // Focus asked for in one frame is settled in the next.
    frame(vec![]);
    frame(vec![]);
    frame(vec![down()]);
    assert_eq!(frame(vec![down()]).0, 2);
    // The arrow keys must not take the focus from the search box.
    let typed = frame(vec![egui::Event::Text("b".to_string())]);
    assert_eq!(typed, (0, "b".to_string()));
}

#[test]
fn window_keeps_its_search_box_on_screen() {
    let screen = egui::vec2(1536.0, 864.0);
    assert_eq!(
        zest::ui::window_position(screen, 1200.0),
        egui::pos2(168.0, 0.0)
    );
    assert_eq!(zest::ui::window_position(screen, 480.0).x, 528.0);
}

#[test]
fn oversized_background_image_is_shrunk() {
    let shrink = |w, h| {
        let image = zest::ui::shrink_to_texture(image::DynamicImage::new_rgb8(w, h));
        (image.width(), image.height())
    };
    assert_eq!(shrink(8192, 10), (8192, 10));
    assert_eq!(shrink(16384, 100), (8192, 50));
}
