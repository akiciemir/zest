mod draw;
mod icons;
mod image;
mod list;
mod window;

use std::cell::{Cell, OnceCell, RefCell};
use std::ffi::c_void;
use std::io;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::mpsc::{Receiver, channel};

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ImageList_Destroy};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_MOUSE, SendInput, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::apps::{AppEntry, read_app_index, scan_apps_from_windows, write_app_index};
use crate::config::{Config, parse_hex_color};
use crate::history::load_history;
use crate::keys::{CloseKey, resolve_close_keys};
use crate::paths::AppPaths;
use crate::shell::packaged_apps;
use draw::{FIELD, blend, rgb};
use icons::{Icons, load};
use window::create_windows;

pub use window::window_position;

/// Messages for `post`.
pub const WM_TOGGLE: u32 = WM_APP;
pub const WM_SHOW: u32 = WM_APP + 1;
const WM_SCANNED: u32 = WM_APP + 2;

static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

thread_local! {
    static UI: OnceCell<Ui> = const { OnceCell::new() };
}

// Every field is shared or in a cell: Windows calls `window_proc` again from inside most calls.
// No RefCell borrow may be held while a message is sent.
struct Ui {
    config: Config,
    close_keys: Vec<CloseKey>,
    background: COLORREF,
    text: COLORREF,
    window: HWND,
    field: HWND,
    list: HWND,
    dpi: Cell<u32>,
    font: Cell<HFONT>,
    background_brush: Cell<HBRUSH>,
    field_brush: HBRUSH,
    apps: RefCell<Vec<AppEntry>>,
    icons: RefCell<Icons>,
    scanned: Receiver<(Vec<AppEntry>, Icons)>,
    history: RefCell<Vec<String>>,
    shown: RefCell<Vec<AppEntry>>,
    recent: Cell<usize>,
    history_file: PathBuf,
}

/// Sends a message to the window. Callable from any thread.
pub fn post(message: u32) {
    let window = WINDOW.load(Ordering::Acquire);
    if !window.is_null() {
        unsafe { PostMessageW(window, message, 0, 0) };
    }
}

/// Creates the hidden window on this thread and starts the app scan.
pub fn create(config: Config, paths: &AppPaths) -> io::Result<HWND> {
    let [r, g, b, _] = parse_hex_color(&config.background_color).unwrap_or([31, 31, 31, 255]);
    let background = [r, g, b];
    let [r, g, b, alpha] = parse_hex_color(&config.text_color).unwrap_or([255; 4]);
    // A transparent window gets its opacity as a whole; otherwise the text is blended.
    let alpha = f32::from(alpha) / 255.0
        * if config.transparent {
            1.0
        } else {
            config.opacity
        };
    let text = blend([r, g, b], background, alpha);

    let (window, field, list) = unsafe { create_windows(&config, rgb(background))? };

    // Before the scan starts, or its message could be lost.
    WINDOW.store(window, Ordering::Release);

    let apps_file = paths.apps_file.clone();
    let icons_file = apps_file.with_file_name("icons.bin");
    let apps = read_app_index(&apps_file);
    let icons = Icons::read(&icons_file, &apps);

    let (scan_tx, scanned) = channel();
    let first_run = apps.is_empty();
    let known = icons.known(&icons_file);
    std::thread::spawn(move || {
        let mut apps = scan_apps_from_windows();
        apps.extend(packaged_apps());
        if apps.len() == known.len() && apps.iter().all(|app| known.contains(&app.path)) {
            return;
        }
        if first_run {
            // Nothing to show yet, so the names do not wait for the icons.
            apps.sort_by_cached_key(AppEntry::sort_key);
            let _ = scan_tx.send((apps.clone(), Icons::default()));
            post(WM_SCANNED);
        }
        let (apps, icons) = load(&apps, &icons_file);
        let _ = write_app_index(&apps_file, &apps);
        let _ = scan_tx.send((apps, icons));
        post(WM_SCANNED);
    });

    let ui = Ui {
        close_keys: resolve_close_keys(&config.close_keys),
        config,
        background: rgb(background),
        text: rgb(text),
        window,
        field,
        list,
        dpi: Cell::new(0),
        font: Cell::new(null_mut()),
        background_brush: Cell::new(null_mut()),
        field_brush: unsafe { CreateSolidBrush(FIELD) },
        apps: RefCell::new(apps),
        icons: RefCell::new(icons),
        scanned,
        history: RefCell::new(load_history(&paths.history_file)),
        shown: RefCell::default(),
        recent: Cell::new(0),
        history_file: paths.history_file.clone(),
    };
    UI.with(|cell| {
        let ui = cell.get_or_init(|| ui);
        ui.place();
        ui.refresh();
    });
    Ok(window)
}

/// Runs the message loop of the window.
pub fn run() {
    let mut message: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {
        UI.with(|ui| {
            let Some(ui) = ui.get() else { return };
            if ui.key_down(&message) {
                return;
            }
            if message.message == WM_MOUSEWHEEL && message.hwnd == ui.field {
                message.hwnd = ui.list;
            }
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            if message.message == WM_LBUTTONUP && message.hwnd == ui.list {
                ui.clicked(message.lParam);
            }
        });
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    UI.with(|ui| ui.get().and_then(|ui| ui.handle(message, wparam, lparam)))
        .unwrap_or_else(|| unsafe { DefWindowProcW(window, message, wparam, lparam) })
}

impl Ui {
    fn handle(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        match message {
            WM_TOGGLE if self.visible() => self.hide(),
            WM_TOGGLE | WM_SHOW => self.show(),
            // Alt+F4 hides the window; Win+F has to keep working.
            WM_CLOSE => self.hide(),
            WM_SCANNED => {
                if let Ok((apps, icons)) = self.scanned.try_recv() {
                    let old = self.icons.replace(icons);
                    unsafe {
                        ImageList_Destroy(old.list);
                        InvalidateRect(self.list, null(), 1);
                    }
                    // Filling the list again would move the selection.
                    if self.apps.replace(apps.clone()) != apps {
                        self.refresh();
                    }
                }
            }
            WM_ACTIVATE
                if wparam as u32 & 0xffff == WA_INACTIVE
                    && self.config.close_on_focus_loss
                    && self.visible() =>
            {
                self.hide()
            }
            WM_SETFOCUS => unsafe {
                SetFocus(self.field);
            },
            WM_COMMAND if lparam == self.field as LPARAM && (wparam >> 16) as u32 == EN_CHANGE => {
                self.refresh()
            }
            WM_ERASEBKGND => {
                self.draw_window(wparam as HDC);
                return Some(1);
            }
            WM_CTLCOLOREDIT => unsafe {
                SetTextColor(wparam as HDC, self.text);
                SetBkColor(wparam as HDC, FIELD);
                return Some(self.field_brush as LRESULT);
            },
            WM_CTLCOLORLISTBOX => {
                self.align_background(wparam as HDC);
                return Some(self.background_brush.get() as LRESULT);
            }
            WM_DRAWITEM => {
                self.draw_row(unsafe { &*(lparam as *const DRAWITEMSTRUCT) });
                return Some(1);
            }
            _ => return None,
        }
        Some(0)
    }

    fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.window) != 0 }
    }

    fn hide(&self) {
        unsafe { ShowWindow(self.window, SW_HIDE) };
    }

    fn show(&self) {
        self.place();
        unsafe {
            ShowWindow(self.window, SW_SHOW);
            // Windows lets the process that sent the last input take the focus; an empty mouse
            // move counts as input and changes nothing.
            let mut input: INPUT = std::mem::zeroed();
            input.r#type = INPUT_MOUSE;
            SendInput(1, &input, size_of::<INPUT>() as i32);
            SetForegroundWindow(self.window);
            SetFocus(self.field);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
