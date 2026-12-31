use std::collections::HashSet;
use std::ffi::OsString;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Holds the apps that have no shortcut file.
pub const APPS_FOLDER: &str = "shell:AppsFolder";

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppEntry {
    pub name: String,
    pub path: PathBuf,
}

impl AppEntry {
    pub fn sort_key(&self) -> (String, PathBuf) {
        (fold(&self.name), self.path.clone())
    }
}

/// Lower case without Turkish letters, so that "calistir" and "ÇALIŞTIR" find "Çalıştır".
fn fold(text: &str) -> String {
    let lower = text.to_lowercase();
    // Lower case of "İ" is "i" and a combining dot.
    let letters = lower.chars().filter(|&c| c != '\u{307}');
    letters
        .map(|c| match c {
            'ı' => 'i',
            'ç' => 'c',
            'ğ' => 'g',
            'ö' => 'o',
            'ş' => 's',
            'ü' => 'u',
            c => c,
        })
        .collect()
}

pub fn scan_apps(roots: &[PathBuf]) -> Vec<AppEntry> {
    let mut apps = Vec::new();
    let mut visited = HashSet::new();
    for root in roots {
        visited.extend(root.canonicalize());
        scan_dir(root, &mut visited, &mut apps);
    }
    apps.sort_by_cached_key(AppEntry::sort_key);
    apps
}

fn scan_dir(dir: &Path, visited: &mut HashSet<PathBuf>, apps: &mut Vec<AppEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // The kind comes with the listing; asking the disk again for every file takes seconds.
        // Junctions can point back at a parent folder, so each target is read only once.
        let is_dir = entry.file_type().is_ok_and(|kind| {
            kind.is_dir()
                || kind.is_symlink()
                    && path
                        .canonicalize()
                        .is_ok_and(|real| real.is_dir() && visited.insert(real))
        });
        if is_dir {
            scan_dir(&path, visited, apps);
        } else if is_shortcut(&path)
            && let Some(name) = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        {
            apps.push(AppEntry { name, path });
        }
    }
}

fn is_shortcut(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        let ext = ext.to_string_lossy();
        ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("url")
    })
}

pub fn scan_apps_from_windows() -> Vec<AppEntry> {
    scan_apps(&default_start_menu_roots())
}

pub fn default_start_menu_roots() -> Vec<PathBuf> {
    let program_data = env_path("PROGRAMDATA");
    let app_data = env_path("APPDATA");
    let local_app_data = env_path("LOCALAPPDATA");
    vec![
        program_data.join(r"Microsoft\Windows\Start Menu\Programs"),
        app_data.join(r"Microsoft\Windows\Start Menu\Programs"),
        local_app_data.join("Programs"),
    ]
}

fn env_path(var: &str) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).unwrap_or_default()
}

// Matches the name, the name of the shortcut file (Windows shows a translated one) and its
// Start Menu folder; the full path would match nearly every app
// ("C:\ProgramData\Microsoft\Windows\Start Menu\Programs\...").
pub fn filter_apps<'a>(apps: &'a [AppEntry], query: &str) -> Vec<&'a AppEntry> {
    let query = fold(query.trim());
    if query.is_empty() {
        return apps.iter().collect();
    }
    apps.iter()
        .filter(|app| {
            let file = app.path.file_stem();
            let folder = app.path.parent().and_then(Path::file_name);
            let folder = folder.filter(|folder| !folder.eq_ignore_ascii_case("programs"));
            fold(&app.name).contains(&query)
                || !app.path.starts_with(APPS_FOLDER)
                    && [file, folder]
                        .into_iter()
                        .flatten()
                        .any(|text| fold(&text.to_string_lossy()).contains(&query))
        })
        .collect()
}

/// Apps matching `query`, the recently opened ones first and the newest of them on top.
/// The number is how many of them are recent.
pub fn recent_first<'a>(
    apps: &'a [AppEntry],
    history: &[String],
    query: &str,
) -> (Vec<&'a AppEntry>, usize) {
    let age = |app: &AppEntry| history.iter().position(|path| app.path == Path::new(path));
    let mut found = filter_apps(apps, query);
    found.sort_by_key(|app| age(app).unwrap_or(usize::MAX));
    let recent = found.iter().filter(|app| age(app).is_some()).count();
    (found, recent)
}

pub fn launch_app(path: &Path) -> io::Result<()> {
    launch_command(path).spawn().map(|_| ())
}

pub fn launch_command(path: &Path) -> Command {
    let mut command = Command::new("explorer.exe");
    // Always quoted: explorer.exe splits an unquoted path at commas, and arg() quotes only spaces.
    let mut quoted = OsString::from("\"");
    quoted.push(path);
    quoted.push("\"");
    command.raw_arg(quoted);
    command
}

pub fn write_app_index(path: &Path, apps: &[AppEntry]) -> io::Result<()> {
    let json =
        serde_json::to_string(apps).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, json)
}

pub fn read_app_index(path: &Path) -> Vec<AppEntry> {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}
