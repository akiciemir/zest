use std::path::PathBuf;

fn entry(name: &str, path: &str) -> zest::apps::AppEntry {
    zest::apps::AppEntry {
        name: name.to_string(),
        path: PathBuf::from(path),
    }
}

#[test]
fn scans_only_lnk_and_url_recursively_sorted() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir(root.join("nested")).unwrap();
    std::fs::write(root.join("Z App.lnk"), b"").unwrap();
    std::fs::write(root.join("nested").join("A App.url"), b"").unwrap();
    std::fs::write(root.join("nested").join("ignore.txt"), b"").unwrap();
    std::fs::write(root.join("ignore.exe"), b"").unwrap();

    let apps = zest::apps::scan_apps(&[root.to_path_buf()]);
    assert_eq!(apps.len(), 2);
    assert_eq!(apps[0].name, "A App");
    assert_eq!(apps[1].name, "Z App");
}

#[test]
fn missing_root_is_empty() {
    let apps = zest::apps::scan_apps(&[PathBuf::from(r"C:\definitely\missing\zest")]);
    assert!(apps.is_empty());
}

#[test]
fn filter_is_case_insensitive_substring() {
    let apps = vec![
        entry("Visual Studio Code", r"C:\vscode.lnk"),
        entry("Calculator", r"C:\calc.lnk"),
    ];
    let filtered = zest::apps::filter_apps(&apps, "code");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].name, "Visual Studio Code");
    assert_eq!(zest::apps::filter_apps(&apps, "").len(), 2);
}

#[test]
fn launch_command_uses_explorer_and_shortcut_path() {
    let cmd = zest::apps::launch_command(&PathBuf::from(r"C:\Apps\My App.lnk"));
    assert_eq!(cmd.get_program(), "explorer.exe");
    let args: Vec<_> = cmd.get_args().collect();
    assert_eq!(args, vec![std::ffi::OsStr::new(r#""C:\Apps\My App.lnk""#)]);
}

#[test]
fn scan_includes_lnk_and_url_case_insensitive_extensions() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("Upper.LNK"), b"").unwrap();
    std::fs::write(root.join("Upper.URL"), b"").unwrap();
    std::fs::write(root.join("lower.lnk"), b"").unwrap();
    std::fs::write(root.join("lower.url"), b"").unwrap();

    let apps = zest::apps::scan_apps(&[root.to_path_buf()]);
    assert_eq!(apps.len(), 4);
}

#[test]
fn scan_sorts_by_lowercase_name_then_path() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("beta.lnk"), b"").unwrap();
    std::fs::write(root.join("Alpha.lnk"), b"").unwrap();

    let apps = zest::apps::scan_apps(&[root.to_path_buf()]);
    let names: Vec<&str> = apps.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, vec!["Alpha", "beta"]);

    // equal lowercase names fall back to path ordering
    std::fs::write(root.join("ALPHA.url"), b"").unwrap();
    let apps = zest::apps::scan_apps(&[root.to_path_buf()]);
    let mut sorted = apps.clone();
    sorted.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.path.cmp(&b.path))
    });
    assert_eq!(apps, sorted);
}

#[test]
fn filter_is_case_insensitive_substring_on_name_and_path() {
    let apps = vec![
        entry("Calculator", r"C:\Tools\calc.lnk"),
        entry("Notepad", r"C:\Windows\notepad.exe.lnk"),
    ];
    assert_eq!(zest::apps::filter_apps(&apps, "CALC").len(), 1);
    assert_eq!(zest::apps::filter_apps(&apps, "tools").len(), 1);
    assert_eq!(zest::apps::filter_apps(&apps, "WINDOWS").len(), 1);
    assert_eq!(zest::apps::filter_apps(&apps, "zzz").len(), 0);
}

#[test]
fn filter_ignores_start_menu_root_path() {
    let root = r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs";
    let apps = vec![
        entry("Calculator", &format!(r"{root}\Calculator.lnk")),
        entry("Paint", &format!(r"{root}\Accessories\Paint.lnk")),
    ];
    assert_eq!(zest::apps::filter_apps(&apps, "micro").len(), 0);
    assert_eq!(zest::apps::filter_apps(&apps, "prog").len(), 0);
    assert_eq!(zest::apps::filter_apps(&apps, "access").len(), 1);
}

#[test]
fn app_index_json_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("apps.json");
    let apps = vec![entry("A App", r"C:\a.lnk"), entry("B App", r"C:\b.url")];

    zest::apps::write_app_index(&file, &apps).unwrap();

    let raw = std::fs::read_to_string(&file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(json[0]["name"], "A App");
    assert_eq!(json[0]["path"], r"C:\a.lnk");
    assert_eq!(zest::apps::read_app_index(&file), apps);
}

#[test]
fn write_app_index_creates_missing_parent_dirs() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("nested").join("deeper").join("apps.json");
    let apps = vec![entry("A App", r"C:\a.lnk")];

    zest::apps::write_app_index(&file, &apps).unwrap();

    assert_eq!(zest::apps::read_app_index(&file), apps);
}

#[test]
fn read_app_index_missing_file_is_empty() {
    let apps = zest::apps::read_app_index(&PathBuf::from(r"C:\definitely\missing\zest\apps.json"));
    assert!(apps.is_empty());
}

#[test]
fn read_app_index_corrupt_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("apps.json");
    std::fs::write(&file, b"not json").unwrap();
    assert!(zest::apps::read_app_index(&file).is_empty());
}

#[test]
fn default_start_menu_roots_has_three_roots() {
    let roots = zest::apps::default_start_menu_roots();
    assert_eq!(roots.len(), 3);
    assert!(roots[0].ends_with(r"Microsoft\Windows\Start Menu\Programs"));
    assert!(roots[1].ends_with(r"Microsoft\Windows\Start Menu\Programs"));
    assert!(roots[2].ends_with("Programs"));
}

#[test]
fn scan_apps_from_windows_returns_sorted_shortcuts_only() {
    let apps = zest::apps::scan_apps_from_windows();
    for app in &apps {
        let ext = app
            .path
            .extension()
            .unwrap()
            .to_string_lossy()
            .to_lowercase();
        assert!(ext == "lnk" || ext == "url");
    }
    let mut sorted = apps.clone();
    sorted.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.path.cmp(&b.path))
    });
    assert_eq!(apps, sorted);
}

#[test]
fn scan_reads_a_junction_loop_only_once() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("App.lnk"), "").unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(root.join("loop"))
        .arg(&root)
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");

    assert_eq!(zest::apps::scan_apps(&[root]).len(), 1);
}

#[test]
fn recently_opened_apps_come_first_newest_on_top() {
    let apps = vec![
        entry("Alpha", r"C:\Menu\Alpha.lnk"),
        entry("Beta", r"C:\Menu\Beta.lnk"),
        entry("Bravo", r"C:\Menu\Bravo.lnk"),
        entry("Delta", r"C:\Menu\Delta.lnk"),
    ];
    // Search texts saved by older versions and removed apps are skipped.
    let history = [
        r"C:\Menu\Delta.lnk",
        "beta",
        r"C:\Menu\Gone.lnk",
        r"C:\Menu\Bravo.lnk",
    ]
    .map(String::from);
    let names = |query| {
        let (found, recent) = zest::apps::recent_first(&apps, &history, query);
        let names: Vec<_> = found.iter().map(|app| app.name.as_str()).collect();
        (names, recent)
    };

    assert_eq!(names(""), (vec!["Delta", "Bravo", "Alpha", "Beta"], 2));
    assert_eq!(names("b"), (vec!["Bravo", "Beta"], 1));
    assert_eq!(names("alpha"), (vec!["Alpha"], 0));
}

#[test]
fn filter_knows_translated_names_and_turkish_letters() {
    let apps = vec![
        entry("Denetim Masası", r"C:\Menu\Programs\Control Panel.lnk"),
        entry("İletişim", r"C:\Menu\Programs\Contacts.lnk"),
        entry("Claude", r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude"),
    ];
    let names = |query| -> Vec<_> {
        let found = zest::apps::filter_apps(&apps, query);
        found.into_iter().map(|app| app.name.as_str()).collect()
    };

    for query in ["masası", "MASASI", "masasi", "control"] {
        assert_eq!(names(query), ["Denetim Masası"], "{query:?}");
    }
    assert_eq!(names("iletişim"), ["İletişim"]);
    assert_eq!(names("claude"), ["Claude"]);
    // The id of a packaged app and its folder are not names.
    assert!(names("appsfolder").is_empty());
    assert!(names("pzs8").is_empty());
}
