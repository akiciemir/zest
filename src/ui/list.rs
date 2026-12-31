use std::ptr::null;

use global_hotkey::hotkey::Modifiers;
use windows_sys::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{InvalidateRect, PtInRect};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{Ui, wide};
use crate::apps::{launch_app, recent_first};
use crate::history::record_opened;

impl Ui {
    /// Fills the list with the apps that match the typed text and selects the first one.
    pub(super) fn refresh(&self) {
        let query = self.query();
        let (shown, recent) = {
            let (apps, history) = (self.apps.borrow(), self.history.borrow());
            let (found, recent) = recent_first(&apps, &history, &query);
            (found.into_iter().cloned().collect::<Vec<_>>(), recent)
        };
        let names: Vec<_> = shown.iter().map(|app| wide(&app.name)).collect();
        self.recent.set(recent);
        self.shown.replace(shown);
        unsafe {
            SendMessageW(self.list, WM_SETREDRAW, 0, 0);
            SendMessageW(self.list, LB_RESETCONTENT, 0, 0);
            for name in &names {
                SendMessageW(self.list, LB_ADDSTRING, 0, name.as_ptr() as LPARAM);
            }
            SendMessageW(self.list, LB_SETCURSEL, 0, 0);
            SendMessageW(self.list, WM_SETREDRAW, 1, 0);
            InvalidateRect(self.list, null(), 1);
        }
    }

    pub(super) fn query(&self) -> String {
        unsafe {
            let mut text = vec![0; GetWindowTextLengthW(self.field) as usize + 1];
            let length = GetWindowTextW(self.field, text.as_mut_ptr(), text.len() as i32);
            String::from_utf16_lossy(&text[..length as usize])
        }
    }

    pub(super) fn open_selected(&self) {
        let selected = unsafe { SendMessageW(self.list, LB_GETCURSEL, 0, 0) };
        let Some(path) = usize::try_from(selected)
            .ok()
            .and_then(|i| self.shown.borrow().get(i).map(|app| app.path.clone()))
        else {
            return;
        };
        if launch_app(&path).is_ok()
            && let Ok(history) = record_opened(&self.history_file, &path)
        {
            self.history.replace(history);
        }
        self.hide();
        self.clear();
    }

    pub(super) fn clear(&self) {
        unsafe { SetWindowTextW(self.field, wide("").as_ptr()) };
        self.refresh();
    }

    /// Handles the keys that do not belong to the text field.
    pub(super) fn key_down(&self, message: &MSG) -> bool {
        if !matches!(message.message, WM_KEYDOWN | WM_SYSKEYDOWN) {
            return false;
        }
        let key = message.wParam as u16;
        let mut mods = Modifiers::empty();
        for (modifier, key) in [
            (Modifiers::CONTROL, VK_CONTROL),
            (Modifiers::ALT, VK_MENU),
            (Modifiers::SHIFT, VK_SHIFT),
        ] {
            mods.set(modifier, unsafe { GetKeyState(key.into()) } < 0);
        }
        if self.close_keys.contains(&(mods, key)) {
            self.hide();
            return true;
        }
        match key {
            VK_RETURN => self.open_selected(),
            VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT => unsafe {
                SendMessageW(self.list, WM_KEYDOWN, message.wParam, message.lParam);
            },
            // The text field would type a control character.
            VK_BACK if mods == Modifiers::CONTROL => self.clear(),
            _ => return false,
        }
        true
    }

    pub(super) fn clicked(&self, position: LPARAM) {
        unsafe {
            SetFocus(self.field);
            let selected = SendMessageW(self.list, LB_GETCURSEL, 0, 0);
            let mut row: RECT = std::mem::zeroed();
            SendMessageW(
                self.list,
                LB_GETITEMRECT,
                selected as WPARAM,
                &raw mut row as LPARAM,
            );
            let point = POINT {
                x: i32::from(position as i16),
                y: i32::from((position >> 16) as i16),
            };
            if PtInRect(&row, point) != 0 {
                self.open_selected();
            }
        }
    }
}
