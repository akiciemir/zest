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
