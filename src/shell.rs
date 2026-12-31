use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows_sys::Win32::UI::Shell::Common::ITEMIDLIST;
use windows_sys::Win32::UI::Shell::{
    FOLDERID_AppsFolder, ILCombine, ILFree, SHBindToObject, SHCONTF_NONFOLDERS,
    SHGetKnownFolderIDList, SHGetNameFromIDList, SIGDN, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING,
};
use windows_sys::core::GUID;

use crate::apps::{APPS_FOLDER, AppEntry};

const ISHELLFOLDER: GUID = GUID::from_u128(0x000214e6_0000_0000_c000_000000000046);

// Positions in the method tables of the COM interfaces.
const RELEASE: usize = 2;
const NEXT: usize = 3;
const ENUM_OBJECTS: usize = 4;

type Release = unsafe extern "system" fn(*mut c_void) -> u32;
type Next = unsafe extern "system" fn(*mut c_void, u32, *mut *mut ITEMIDLIST, *mut u32) -> i32;
type EnumObjects =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut *mut c_void) -> i32;

/// Apps that Windows lists in Start without a shortcut file, such as those from the Store.
pub fn packaged_apps() -> Vec<AppEntry> {
    let mut apps = Vec::new();
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let (mut root, mut folder, mut items) = (null_mut(), null_mut(), null_mut());
        SHGetKnownFolderIDList(&FOLDERID_AppsFolder, 0, null_mut(), &mut root);
        SHBindToObject(null_mut(), root, null_mut(), &ISHELLFOLDER, &mut folder);
        if !folder.is_null() {
            let enum_objects: EnumObjects = method(folder, ENUM_OBJECTS);
            enum_objects(folder, null_mut(), SHCONTF_NONFOLDERS as u32, &mut items);
        }
        if !items.is_null() {
            let next: Next = method(items, NEXT);
            let mut item = null_mut();
            while next(items, 1, &mut item, null_mut()) == 0 {
                let full = ILCombine(root, item);
                let id = name(full, SIGDN_PARENTRELATIVEPARSING);
                // Only the ids of packaged apps have this mark; the others have a shortcut.
                if id.contains('!') {
                    apps.push(AppEntry {
                        name: name(full, SIGDN_NORMALDISPLAY),
                        path: [APPS_FOLDER, &id].iter().collect(),
                    });
                }
                ILFree(full);
                ILFree(item);
            }
            release(items);
        }
        if !folder.is_null() {
            release(folder);
        }
        ILFree(root);
        CoUninitialize();
    }
    apps
}

unsafe fn name(item: *const ITEMIDLIST, kind: SIGDN) -> String {
    unsafe {
        let mut text = null_mut();
        if SHGetNameFromIDList(item, kind, &mut text) != 0 {
            return String::new();
        }
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        let name = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        CoTaskMemFree(text.cast());
        name
    }
}

unsafe fn method<F: Copy>(object: *mut c_void, position: usize) -> F {
    unsafe {
        let table = *object.cast::<*const *const c_void>();
        std::mem::transmute_copy(&*table.add(position))
    }
}

/// Releases a COM object. `object` must be a valid interface pointer that is not used again.
pub(crate) unsafe fn release(object: *mut c_void) {
    unsafe { method::<Release>(object, RELEASE)(object) };
}
