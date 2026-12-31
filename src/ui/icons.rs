use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::Duration;

use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize, STGM_CREATE, STGM_READ, STGM_WRITE,
};
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetSystemMetrics, SM_CXSMICON};

use super::wide;
use crate::apps::AppEntry;
use crate::shell::release;

// Windows needs about 30 ms for one app, and this many run side by side.
const THREADS: usize = 4;

// Loading all icons costs about 10 s of CPU time. A changed logo shows up after this long.
const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

#[derive(Default)]
pub(super) struct Icons {
    pub(super) list: HIMAGELIST,
    pub(super) positions: HashMap<PathBuf, i32>,
}

impl Icons {
    /// The icons that `load` saved together with `apps`.
    pub(super) fn read(file: &Path, apps: &[AppEntry]) -> Icons {
        unsafe {
            // ImageList_Read fails on a thread without COM.
            CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
            let mut stream = null_mut();
            let file = wide(&file.to_string_lossy());
            if SHCreateStreamOnFileEx(file.as_ptr(), STGM_READ, 0, 0, null_mut(), &mut stream) != 0
            {
                return Icons::default();
            }
            let list = ImageList_Read(stream);
            release(stream);
            let (mut width, mut height) = (0, 0);
            ImageList_GetIconSize(list, &mut width, &mut height);
            // Saved with another app list or for another display scale.
            if ImageList_GetImageCount(list) as usize != apps.len()
                || width != GetSystemMetrics(SM_CXSMICON)
            {
                ImageList_Destroy(list);
                return Icons::default();
            }
            let positions = apps.iter().map(|app| app.path.clone()).zip(0..).collect();
            Icons { list, positions }
        }
    }

    /// The apps whose saved icons in `file` are recent enough to keep.
    pub(super) fn known(&self, file: &Path) -> HashSet<PathBuf> {
        let saved = std::fs::metadata(file).and_then(|file| file.modified());
        if saved.is_ok_and(|saved| saved.elapsed().is_ok_and(|age| age < MAX_AGE)) {
            self.positions.keys().cloned().collect()
        } else {
            HashSet::new()
        }
    }
}

/// Gives the apps the names and icons that Windows shows for them, and saves the icons.
/// An app without an icon gets the standard one.
pub(super) fn load(apps: &[AppEntry], file: &Path) -> (Vec<AppEntry>, Icons) {
    let mut found: Vec<(AppEntry, HIMAGELIST, i32)> = std::thread::scope(|scope| {
        let parts: Vec<_> = apps
            .chunks(apps.len().div_ceil(THREADS).max(1))
            .map(|part| scope.spawn(|| ask_windows(part)))
            .collect();
        let parts = parts
            .into_iter()
            .map(|part| part.join().unwrap_or_default());
        parts.flatten().collect()
    });
    found.sort_by_cached_key(|(app, ..)| app.sort_key());
    // The same list for every app, but the first calls may return before it is ready.
    let shared = found
        .iter()
        .map(|&(_, list, _)| list)
        .find(|&list| list != 0);

    let mut icons = Icons::default();
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON);
        let count = found.len() as i32;
        icons.list = ImageList_Create(size, size, ILC_COLOR32 | ILC_MASK, count, 0);
        for (app, _, position) in &found {
            let icon = ImageList_GetIcon(shared.unwrap_or(0), *position, ILD_TRANSPARENT);
            let position = ImageList_ReplaceIcon(icons.list, -1, icon);
            if position >= 0 {
                icons.positions.insert(app.path.clone(), position);
            }
            DestroyIcon(icon);
        }
        let mut stream = null_mut();
        let file = wide(&file.to_string_lossy());
        let mode = STGM_CREATE | STGM_WRITE;
        let kind = FILE_ATTRIBUTE_NORMAL;
        if SHCreateStreamOnFileEx(file.as_ptr(), mode, kind, 1, null_mut(), &mut stream) == 0 {
            ImageList_Write(icons.list, stream);
            release(stream);
        }
    }
    (found.into_iter().map(|(app, ..)| app).collect(), icons)
}

/// The name of every app and the place of its icon in the list that Windows shares.
fn ask_windows(apps: &[AppEntry]) -> Vec<(AppEntry, HIMAGELIST, i32)> {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let found = apps
            .iter()
            .map(|app| {
                let mut info: SHFILEINFOW = std::mem::zeroed();
                let mut item = null_mut();
                let path = wide(&app.path.to_string_lossy());
                SHParseDisplayName(path.as_ptr(), null_mut(), &mut item, 0, null_mut());
                let flags = SHGFI_PIDL | SHGFI_SYSICONINDEX | SHGFI_SMALLICON | SHGFI_DISPLAYNAME;
                let size = size_of::<SHFILEINFOW>() as u32;
                let list = SHGetFileInfoW(item.cast(), 0, &mut info, size, flags);
                ILFree(item);

                let name = info.szDisplayName;
                let length = name.iter().position(|&c| c == 0).unwrap_or(0);
                let mut app = app.clone();
                if length > 0 {
                    app.name = String::from_utf16_lossy(&name[..length]);
                }
                (app, list as HIMAGELIST, info.iIcon)
            })
            .collect();
        CoUninitialize();
        found
    }
}
