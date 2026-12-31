use std::io;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{EM_SETCUEBANNER, SetWindowTheme};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{Ui, wide, window_proc};
use crate::config::Config;

pub(super) const MARGIN: f32 = 8.0;
pub(super) const FIELD_HEIGHT: f32 = 24.0;
const ROW_HEIGHT: f32 = 24.0;

pub(super) unsafe fn create_windows(
    config: &Config,
    background: COLORREF,
) -> io::Result<(HWND, HWND, HWND)> {
    unsafe {
        let module = GetModuleHandleW(null());
        let class = wide("zest");
        let mut info: WNDCLASSW = std::mem::zeroed();
        info.lpfnWndProc = Some(window_proc);
        info.hInstance = module;
        info.hIcon = LoadIconW(module, 1 as _);
        info.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        info.lpszClassName = class.as_ptr();
        RegisterClassW(&info);

        let mut ex_style = 0;
        if config.always_on_top {
            ex_style |= WS_EX_TOPMOST;
        }
        if config.transparent {
            ex_style |= WS_EX_LAYERED;
        }
        let child = |parent, class: &str, style| {
            let (class, none) = (wide(class), null_mut());
            let style = WS_CHILD | WS_VISIBLE | style;
            CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                style,
                0,
                0,
                0,
                0,
                parent,
                none,
                module,
                null(),
            )
        };
        let window = CreateWindowExW(
            ex_style,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        let field = child(window, "EDIT", ES_AUTOHSCROLL as u32);
        let list_style = LBS_NOTIFY | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOINTEGRALHEIGHT;
        let list = child(window, "LISTBOX", WS_VSCROLL | list_style as u32);
        if field.is_null() || list.is_null() {
            return Err(io::Error::last_os_error());
        }

        if config.transparent {
            let alpha = (config.opacity * 255.0).round() as u8;
            SetLayeredWindowAttributes(window, background, alpha, LWA_COLORKEY | LWA_ALPHA);
        }
        let round = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            window,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&raw const round).cast(),
            size_of_val(&round) as u32,
        );
        SendMessageW(
            field,
            EM_SETCUEBANNER,
            1,
            wide("Search apps").as_ptr() as LPARAM,
        );
        SetWindowTheme(list, wide("DarkMode_Explorer").as_ptr(), null());
        if config.background_image.is_some() {
            SetWindowSubclass(list, Some(list_over_image), 0, 0);
        }
        Ok((window, field, list))
    }
}

// Scrolling copies the old pixels, and with them the background image, so all is drawn again.
unsafe extern "system" fn list_over_image(
    list: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    unsafe {
        let result = DefSubclassProc(list, message, wparam, lparam);
        if matches!(message, WM_VSCROLL | WM_MOUSEWHEEL | WM_KEYDOWN) {
            InvalidateRect(list, null(), 1);
        }
        result
    }
}

impl Ui {
    pub(super) fn px(&self, points: f32) -> i32 {
        (points * self.dpi.get() as f32 / 96.0).round() as i32
    }

    pub(super) fn place(&self) {
        unsafe {
            let dpi = GetDpiForWindow(self.window);
            let new_dpi = self.dpi.replace(dpi) != dpi;
            let side = self.px(self.config.width.max(self.config.height));
            let screen = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            let (x, y) = window_position(screen, side);
            let keep = SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(self.window, null_mut(), x, y, side, side, keep);
            if !new_dpi {
                return;
            }

            let (margin, inset) = (self.px(MARGIN), self.px(4.0));
            let field_height = self.px(FIELD_HEIGHT);
            let width = side - 2 * margin;
            SetWindowPos(
                self.field,
                null_mut(),
                margin + 2 * inset,
                margin + inset,
                width - 4 * inset,
                field_height - 2 * inset + 1,
                keep,
            );
            let top = 2 * margin + field_height;
            SetWindowPos(
                self.list,
                null_mut(),
                margin,
                top,
                width,
                side - top - margin,
                keep,
            );

            let face = wide("Segoe UI");
            let font = CreateFontW(
                -self.px(13.0),
                0,
                0,
                0,
                FW_NORMAL as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                face.as_ptr(),
            );
            SendMessageW(self.field, WM_SETFONT, font as WPARAM, 1);
            SendMessageW(self.list, WM_SETFONT, font as WPARAM, 1);
            DeleteObject(self.font.replace(font));
            SendMessageW(
                self.list,
                LB_SETITEMHEIGHT,
                0,
                self.px(ROW_HEIGHT) as LPARAM,
            );

            let brush = self
                .image_brush(side)
                .unwrap_or_else(|| CreateSolidBrush(self.background));
            DeleteObject(self.background_brush.replace(brush));
        }
    }
}

// A window taller than the screen must keep its top edge, where the search box is, on screen.
pub fn window_position((width, height): (i32, i32), side: i32) -> (i32, i32) {
    let x = (width - side) / 2;
    let y = (height - side) / 2 - side * 12 / 100;
    (x.max(0), y.max(0))
}
