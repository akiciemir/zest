#[test]
fn uses_localappdata_and_userprofile() {
    unsafe {
        std::env::set_var("LOCALAPPDATA", r"C:\Users\A\AppData\Local");
        std::env::set_var("USERPROFILE", r"C:\Users\A");
    }
    let p = zest::paths::AppPaths::from_env();
    assert_eq!(
        p.data_dir,
        std::path::PathBuf::from(r"C:\Users\A\AppData\Local\zest")
    );
    assert_eq!(p.config_dir, std::path::PathBuf::from(r"C:\Users\A\.zest"));
    assert_eq!(
        p.config_file,
        std::path::PathBuf::from(r"C:\Users\A\.zest\config.json")
    );
    assert_eq!(
        p.apps_file,
        std::path::PathBuf::from(r"C:\Users\A\AppData\Local\zest\apps.json")
    );
    assert_eq!(
        p.history_file,
        std::path::PathBuf::from(r"C:\Users\A\AppData\Local\zest\history.json")
    );
}

#[test]
fn ensure_dirs_creates_data_and_config_dirs() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    let config_dir = dir.path().join("cfg");
    let p = zest::paths::AppPaths {
        data_dir: data_dir.clone(),
        config_dir: config_dir.clone(),
        config_file: config_dir.join("config.json"),
        apps_file: data_dir.join("apps.json"),
        history_file: data_dir.join("history.json"),
    };
    p.ensure_dirs().unwrap();
    assert!(data_dir.is_dir());
    assert!(config_dir.is_dir());
}
