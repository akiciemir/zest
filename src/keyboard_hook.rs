use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_F,
    VK_LWIN, VK_RWIN,
};
use windows_sys::Win32::UI::Input::{RAWINPUTDEVICE, RIDEV_REMOVE, RegisterRawInputDevices};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, MSG, SetWindowsHookExW,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::ui::wake;

// Unassigned virtual key; tapping it while Win is held keeps Start from opening on Win release.
const MASK_KEY: u16 = 0xE8;

static PRESSED: AtomicBool = AtomicBool::new(false);
static WIN_F_HELD: AtomicBool = AtomicBool::new(false);

/// Installs the hook for the life of the process.
// Every key press in the system waits for this hook, and Windows silently removes it when it
// answers too slowly. The UI thread stalls at startup and while painting, so it cannot host it.
pub fn install() -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let handle = SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), module, 0);
        let installed = !handle.is_null();
        let _ = tx.send(if installed {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        });
        let mut message: MSG = std::mem::zeroed();
        while installed && GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {}
    });
    rx.recv().unwrap_or_else(|err| Err(io::Error::other(err)))
}

/// Call once the event loop exists.
// winit registers the keyboard for raw input. Windows then skips this process's own hook while
// its window has the focus, and Win+F opens Feedback Hub instead of closing zest.
pub fn release_raw_keyboard() {
    let keyboard = RAWINPUTDEVICE {
        usUsagePage: 0x01,
        usUsage: 0x06,
        dwFlags: RIDEV_REMOVE,
        hwndTarget: std::ptr::null_mut(),
    };
    unsafe {
        RegisterRawInputDevices(&keyboard, 1, size_of::<RAWINPUTDEVICE>() as u32);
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
                        wake();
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
