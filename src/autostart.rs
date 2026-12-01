use std::io;
use std::path::Path;

pub const AUTOSTART_VALUE_NAME: &str = "zest";
pub const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const BACKGROUND_ARG: &str = "--background";

pub fn autostart_command(exe_path: &Path) -> String {
    format!("\"{}\" {BACKGROUND_ARG}", exe_path.display())
}

pub fn register_autostart(exe_path: &Path) -> io::Result<()> {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(RUN_KEY_PATH)?;
    key.set_value(AUTOSTART_VALUE_NAME, &autostart_command(exe_path))
}
