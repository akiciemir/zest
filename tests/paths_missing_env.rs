#[test]
fn missing_env_vars_do_not_panic() {
    unsafe {
        std::env::remove_var("LOCALAPPDATA");
        std::env::remove_var("USERPROFILE");
    }
    let p = zest::paths::AppPaths::from_env();
    assert!(p.data_dir.ends_with("zest"));
    assert!(p.config_dir.ends_with(".zest"));
    assert_eq!(p.config_file.file_name().unwrap(), "config.json");
    assert_eq!(p.apps_file.file_name().unwrap(), "apps.json");
    assert_eq!(p.history_file.file_name().unwrap(), "history.json");
}
