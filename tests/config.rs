use zest::config::{BackgroundImageFit, Config, parse_hex_color};

#[test]
fn missing_config_uses_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = zest::config::Config::load(&dir.path().join("missing.json"));
    assert_eq!(cfg.width, 480.0);
    assert_eq!(cfg.height, 480.0);
    assert_eq!(cfg.opacity, 0.95);
    assert_eq!(cfg.shortcut, "win+f");
    assert!(cfg.always_on_top);
    assert!(!cfg.transparent);
    assert_eq!(cfg.background_color, "#1f1f1f");
    assert_eq!(cfg.text_color, "#ffffff");
    assert!(cfg.background_image.is_none());
}

#[test]
fn invalid_config_uses_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, "{not json").unwrap();
    assert_eq!(zest::config::Config::load(&path).width, 480.0);
}

#[test]
fn parses_hex_colors() {
    assert_eq!(
        zest::config::parse_hex_color("#ffffff"),
        Some([255, 255, 255, 255])
    );
    assert_eq!(
        zest::config::parse_hex_color("#00000080"),
        Some([0, 0, 0, 128])
    );
    assert_eq!(
        zest::config::parse_hex_color("#fff"),
        Some([255, 255, 255, 255])
    );
    assert_eq!(zest::config::parse_hex_color("red"), None);
}

#[test]
fn invalid_opacity_is_clamped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, r#"{"opacity": 9.0}"#).unwrap();
    assert_eq!(zest::config::Config::load(&path).opacity, 1.0);
}

#[test]
fn default_values_are_exact() {
    let cfg = Config::default();
    assert_eq!(cfg.shortcut, "win+f");
    assert_eq!(cfg.width, 480.0);
    assert_eq!(cfg.height, 480.0);
    assert!(cfg.always_on_top);
    assert!(!cfg.transparent);
    assert_eq!(cfg.background_color, "#1f1f1f");
    assert_eq!(cfg.text_color, "#ffffff");
    assert_eq!(cfg.opacity, 0.95);
    assert_eq!(cfg.background_image, None);
    assert_eq!(cfg.background_image_fit, BackgroundImageFit::Stretch);
}

#[test]
fn opacity_clamps_below_zero() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, r#"{"opacity": -1.0}"#).unwrap();
    assert_eq!(Config::load(&path).opacity, 0.0);
}

#[test]
fn invalid_opacity_type_falls_back_to_default() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, r#"{"opacity": "nope"}"#).unwrap();
    assert_eq!(Config::load(&path).opacity, 0.95);
}

#[test]
fn non_finite_width_and_height_fall_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, r#"{"width": 1e999, "height": 1e999}"#).unwrap();
    let cfg = Config::load(&path);
    assert_eq!(cfg.width, 480.0);
    assert_eq!(cfg.height, 480.0);
}

#[test]
fn non_square_window_is_normalized() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, r#"{"width": 900, "height": 300}"#).unwrap();
    let cfg = Config::load(&path);
    assert_eq!(cfg.width, 900.0);
    assert_eq!(cfg.height, 900.0);
}

#[test]
fn window_size_is_clamped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, r#"{"width": 5000, "height": 10}"#).unwrap();
    let cfg = Config::load(&path);
    assert_eq!(cfg.width, zest::config::MAX_WINDOW_SIDE);
    assert_eq!(cfg.height, zest::config::MAX_WINDOW_SIDE);
}

#[test]
fn invalid_colors_fall_back_to_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(
        &path,
        r##"{"background_color": "red", "text_color": "#12"}"##,
    )
    .unwrap();
    let cfg = Config::load(&path);
    assert_eq!(cfg.background_color, "#1f1f1f");
    assert_eq!(cfg.text_color, "#ffffff");
}

#[test]
fn valid_colors_and_other_fields_are_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(
        &path,
        r##"{"shortcut": "win+space", "width": 800, "height": 100, "always_on_top": false,
            "transparent": true, "background_color": "#00000080", "text_color": "#fff",
            "opacity": 0.5, "background_image": "C:\\img\\bg.png", "background_image_fit": "fill"}"##,
    )
    .unwrap();
    let cfg = Config::load(&path);
    assert_eq!(cfg.shortcut, "win+space");
    assert_eq!(cfg.width, 800.0);
    assert_eq!(cfg.height, 800.0);
    assert!(!cfg.always_on_top);
    assert!(cfg.transparent);
    assert_eq!(cfg.background_color, "#00000080");
    assert_eq!(cfg.text_color, "#fff");
    assert_eq!(cfg.opacity, 0.5);
    assert_eq!(
        cfg.background_image.as_deref().unwrap(),
        std::path::Path::new(r"C:\img\bg.png")
    );
    assert_eq!(cfg.background_image_fit, BackgroundImageFit::Fill);
}

#[test]
fn invalid_background_image_fit_falls_back_to_stretch() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, r#"{"background_image_fit": "nope"}"#).unwrap();
    assert_eq!(
        Config::load(&path).background_image_fit,
        BackgroundImageFit::Stretch
    );
}

#[test]
fn background_image_fit_values_parse() {
    assert_eq!(
        BackgroundImageFit::from_str_lenient("stretch"),
        BackgroundImageFit::Stretch
    );
    assert_eq!(
        BackgroundImageFit::from_str_lenient("fit"),
        BackgroundImageFit::Fit
    );
    assert_eq!(
        BackgroundImageFit::from_str_lenient("fill"),
        BackgroundImageFit::Fill
    );
    assert_eq!(
        BackgroundImageFit::from_str_lenient("center"),
        BackgroundImageFit::Center
    );
    assert_eq!(
        BackgroundImageFit::from_str_lenient("bogus"),
        BackgroundImageFit::Stretch
    );
}

#[test]
fn hex_color_parsing_edge_cases() {
    assert_eq!(parse_hex_color("#FFF"), Some([255, 255, 255, 255]));
    assert_eq!(parse_hex_color("#AbC"), Some([170, 187, 204, 255]));
    assert_eq!(parse_hex_color("#1f1f1f"), Some([31, 31, 31, 255]));
    assert_eq!(parse_hex_color("#FFFFFFFF"), Some([255, 255, 255, 255]));
    assert_eq!(parse_hex_color(""), None);
    assert_eq!(parse_hex_color("#"), None);
    assert_eq!(parse_hex_color("#ffff"), None);
    assert_eq!(parse_hex_color("#fffffff"), None);
    assert_eq!(parse_hex_color("#gggggg"), None);
    assert_eq!(parse_hex_color("ffffff"), None);
}

#[test]
fn save_default_writes_json_that_loads_back_to_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    Config::save_default(&path).unwrap();
    assert!(path.is_file());
    assert_eq!(Config::load(&path), Config::default());
}

#[test]
fn dismiss_settings_default_and_load() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");

    let cfg = Config::load(&path);
    assert_eq!(cfg.close_keys, ["escape"]);
    assert!(cfg.close_on_focus_loss);

    std::fs::write(
        &path,
        r#"{"close_keys": ["f12", "ctrl+w"], "close_on_focus_loss": false}"#,
    )
    .unwrap();
    let cfg = Config::load(&path);
    assert_eq!(cfg.close_keys, ["f12", "ctrl+w"]);
    assert!(!cfg.close_on_focus_loss);

    std::fs::write(&path, r#"{"close_keys": []}"#).unwrap();
    assert_eq!(Config::load(&path).close_keys, ["escape"]);
}

#[test]
fn config_with_utf8_bom_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.json");
    std::fs::write(&file, "\u{feff}{\"shortcut\": \"ctrl+alt+z\"}").unwrap();
    assert_eq!(zest::config::Config::load(&file).shortcut, "ctrl+alt+z");
}
