use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_F,
    VK_LWIN, VK_RWIN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

// Unassigned virtual key; tapping it while Win is held keeps Start from opening on Win release.
const MASK_KEY: u16 = 0xE8;

static PRESSED: AtomicBool = AtomicBool::new(false);
static WIN_F_HELD: AtomicBool = AtomicBool::new(false);

pub struct KeyboardHook {
    handle: *mut core::ffi::c_void,
}

impl KeyboardHook {
    pub fn install() -> io::Result<KeyboardHook> {
        let module = unsafe { GetModuleHandleW(std::ptr::null()) };
        let handle = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), module, 0) };
        if handle.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(KeyboardHook { handle })
        }
    }
}

impl Drop for KeyboardHook {
    fn drop(&mut self) {
        unsafe {
            UnhookWindowsHookEx(self.handle);
        }
    }
}

pub fn take_pressed() -> bool {
    PRESSED.swap(false, Ordering::Relaxed)
}

unsafe extern "system" fn callback(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let message = wparam as u32;
        let is_down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
        let is_up = message == WM_KEYUP || message == WM_SYSKEYUP;

        if is_down || is_up {
            let key = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
            if key.vkCode == u32::from(VK_F) {
                let win_down = unsafe { key_down(VK_LWIN) || key_down(VK_RWIN) };
                if win_down || WIN_F_HELD.load(Ordering::Relaxed) {
                    if is_down && !WIN_F_HELD.swap(true, Ordering::Relaxed) {
                        PRESSED.store(true, Ordering::Relaxed);
                        send_mask_key();
                    }
                    if is_up {
                        WIN_F_HELD.store(false, Ordering::Relaxed);
                    }
                    return 1;
                }
            }
        }
    }

    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

fn send_mask_key() {
    let input = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: MASK_KEY,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [input(0), input(KEYEVENTF_KEYUP)];
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        );
    }
}

unsafe fn key_down(key: u16) -> bool {
    (unsafe { GetAsyncKeyState(i32::from(key)) } as u16 & 0x8000) != 0
}
