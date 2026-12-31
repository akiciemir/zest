use std::collections::HashMap;
use std::path::PathBuf;
use std::ptr::null;

use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::UI::Controls::HIMAGELIST;
use windows_sys::Win32::UI::Shell::{
    SHFILEINFOW, SHGFI_SMALLICON, SHGFI_SYSICONINDEX, SHGetFileInfoW,
};

use super::wide;
use crate::apps::AppEntry;

/// Icons of the shortcuts, as positions in the icon list that Windows shares with the process.
#[derive(Default)]
pub(super) struct Icons {
    pub(super) list: HIMAGELIST,
    pub(super) positions: HashMap<PathBuf, i32>,
}

/// Slow: Windows opens every shortcut and its target. A program without an icon gets the
/// standard one.
pub(super) fn load_icons(apps: &[AppEntry]) -> Icons {
    let mut icons = Icons::default();
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        for app in apps {
            let mut info: SHFILEINFOW = std::mem::zeroed();
            let size = size_of::<SHFILEINFOW>() as u32;
            let path = wide(&app.path.to_string_lossy());
            let flags = SHGFI_SYSICONINDEX | SHGFI_SMALLICON;
            let list = SHGetFileInfoW(path.as_ptr(), 0, &mut info, size, flags);
            if list != 0 {
                icons.list = list as HIMAGELIST;
                icons.positions.insert(app.path.clone(), info.iIcon);
            }
        }
        CoUninitialize();
    }
    icons
}
