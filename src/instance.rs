use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, SetEvent, WaitForSingleObject,
};

use crate::ui::{WM_SHOW, post};

const SHOW_EVENT: &str = "Local\\zest-show";

/// Set by a second zest that asks this one to show its window.
pub struct ShowEvent(HANDLE);

/// Returns None when zest is already running. Unless `background` is set,
/// the running instance is asked to show its window.
pub fn claim(background: bool) -> Option<ShowEvent> {
    let name: Vec<u16> = SHOW_EVENT.encode_utf16().chain(Some(0)).collect();
    let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
    if !event.is_null() && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            if !background {
                SetEvent(event);
            }
            CloseHandle(event);
        }
        return None;
    }
    Some(ShowEvent(event))
}

impl ShowEvent {
    /// Call once the window exists. The handle stays open for the life of the process.
    pub fn listen(self) {
        let event = self.0 as usize;
        std::thread::spawn(move || {
            while unsafe { WaitForSingleObject(event as _, INFINITE) } == WAIT_OBJECT_0 {
                post(WM_SHOW);
            }
        });
    }
}
