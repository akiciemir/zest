use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppEntry {
    pub name: String,
    pub path: PathBuf,
}

pub fn scan_apps(roots: &[PathBuf]) -> Vec<AppEntry> {
    let mut apps = Vec::new();
    for root in roots {
        scan_dir(root, &mut apps);
    }
    apps.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    apps
}

fn scan_dir(dir: &Path, apps: &mut Vec<AppEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dir(&path, apps);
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

// Matches the name and its Start Menu folder; the full path would match nearly every app
// ("C:\ProgramData\Microsoft\Windows\Start Menu\Programs\...").
pub fn filter_apps<'a>(apps: &'a [AppEntry], query: &str) -> Vec<&'a AppEntry> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return apps.iter().collect();
    }
    apps.iter()
        .filter(|app| {
            app.name.to_lowercase().contains(&query)
                || app
                    .path
                    .parent()
                    .and_then(Path::file_name)
                    .map(|folder| folder.to_string_lossy().to_lowercase())
                    .is_some_and(|folder| folder != "programs" && folder.contains(&query))
        })
        .collect()
}

pub fn launch_app(path: &Path) -> io::Result<()> {
    launch_command(path).spawn().map(|_| ())
}

pub fn launch_command(path: &Path) -> Command {
    let mut command = Command::new("explorer.exe");
    command.arg(path);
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
