use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub dir: PathBuf,
    pub config_file: PathBuf,
    pub apps_file: PathBuf,
    pub history_file: PathBuf,
}

impl AppPaths {
    pub fn from_env() -> AppPaths {
        let user_profile = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_default();
        let dir = user_profile.join(".config").join("aea").join(".zest");
        AppPaths {
            config_file: dir.join("config.json"),
            apps_file: dir.join("apps.json"),
            history_file: dir.join("history.json"),
            dir,
        }
    }

    pub fn ensure_dirs(&self) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)
    }
}
