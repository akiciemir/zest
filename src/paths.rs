use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub config_file: PathBuf,
    pub apps_file: PathBuf,
    pub history_file: PathBuf,
}

impl AppPaths {
    pub fn from_env() -> AppPaths {
        let local_app_data = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_default();
        let user_profile = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_default();
        let data_dir = local_app_data.join("zest");
        let config_dir = user_profile.join(".zest");
        AppPaths {
            config_file: config_dir.join("config.json"),
            apps_file: data_dir.join("apps.json"),
            history_file: data_dir.join("history.json"),
            data_dir,
            config_dir,
        }
    }

    pub fn ensure_dirs(&self) -> io::Result<()> {
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.config_dir)?;
        Ok(())
    }
}
