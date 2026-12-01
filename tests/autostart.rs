#[test]
fn autostart_command_quotes_exe_path() {
    let cmd =
        zest::autostart::autostart_command(std::path::Path::new(r"C:\Program Files\zest\zest.exe"));
    assert_eq!(cmd, r#""C:\Program Files\zest\zest.exe" --background"#);
}
