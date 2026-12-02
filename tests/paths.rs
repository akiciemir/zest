#[test]
fn uses_userprofile_config_aea_dir() {
    unsafe {
        std::env::set_var("USERPROFILE", r"C:\Users\A");
    }
    let p = zest::paths::AppPaths::from_env();
    let dir = std::path::PathBuf::from(r"C:\Users\A\.config\aea\.zest");
    assert_eq!(p.dir, dir);
    assert_eq!(p.config_file, dir.join("config.json"));
    assert_eq!(p.apps_file, dir.join("apps.json"));
    assert_eq!(p.history_file, dir.join("history.json"));
}

#[test]
fn ensure_dirs_creates_dir() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join(".config").join("aea").join(".zest");
    let p = zest::paths::AppPaths {
        dir: dir.clone(),
        config_file: dir.join("config.json"),
        apps_file: dir.join("apps.json"),
        history_file: dir.join("history.json"),
    };
    p.ensure_dirs().unwrap();
    assert!(dir.is_dir());
}
