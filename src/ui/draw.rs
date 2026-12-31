use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{COLORREF, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::{
    DRAWITEMSTRUCT, ILD_TRANSPARENT, ImageList_Draw, ODS_SELECTED,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GetSystemMetrics, SM_CXSMICON};

use super::window::{FIELD_HEIGHT, MARGIN};
use super::{Ui, wide};

pub(super) const FIELD: COLORREF = rgb([10, 10, 10]);
const FIELD_BORDER: COLORREF = rgb([192, 222, 255]);
const SELECTION: COLORREF = rgb([0, 92, 128]);
const SEPARATOR: COLORREF = rgb([60, 60, 60]);

impl Ui {
    pub(super) fn align_background(&self, dc: HDC) {
        let top = 2 * self.px(MARGIN) + self.px(FIELD_HEIGHT);
        unsafe { SetBrushOrgEx(dc, -self.px(MARGIN), -top, null_mut()) };
    }

    pub(super) fn draw_window(&self, dc: HDC) {
        unsafe {
            let mut area: RECT = std::mem::zeroed();
            GetClientRect(self.window, &mut area);
            FillRect(dc, &area, self.background_brush.get());
            let margin = self.px(MARGIN);
            let bottom = margin + self.px(FIELD_HEIGHT);
            let border = CreatePen(PS_SOLID, 1, FIELD_BORDER);
            let old = (SelectObject(dc, border), SelectObject(dc, self.field_brush));
            let round = self.px(6.0);
            RoundRect(
                dc,
                margin,
                margin,
                area.right - margin,
                bottom,
                round,
                round,
            );
            SelectObject(dc, old.0);
            SelectObject(dc, old.1);
            DeleteObject(border);
        }
    }

    pub(super) fn draw_row(&self, row: &DRAWITEMSTRUCT) {
        let index = row.itemID as usize;
        let shown = self.shown.borrow();
        let Some(app) = shown.get(index) else { return };
        let mut area = row.rcItem;
        unsafe {
            self.align_background(row.hDC);
            FillRect(row.hDC, &area, self.background_brush.get());
            if index > 0 && index == self.recent.get() {
                let line = RECT {
                    bottom: area.top + 1,
                    ..area
                };
                fill(row.hDC, &line, SEPARATOR);
            }
            let mut color = self.text;
            if row.itemState & ODS_SELECTED != 0 {
                let bar = RECT {
                    top: area.top + 1,
                    ..area
                };
                fill(row.hDC, &bar, SELECTION);
                color = FIELD_BORDER;
            }
            area.left += self.px(MARGIN);
            let size = GetSystemMetrics(SM_CXSMICON);
            let icons = self.icons.borrow();
            if let Some(&position) = icons.positions.get(&app.path) {
                let y = (area.top + area.bottom - size) / 2;
                ImageList_Draw(icons.list, position, row.hDC, area.left, y, ILD_TRANSPARENT);
            }
            area.left += size + self.px(MARGIN);
            SetBkMode(row.hDC, TRANSPARENT as i32);
            SetTextColor(row.hDC, color);
            let name = wide(&app.name);
            let format = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX;
            DrawTextW(row.hDC, name.as_ptr(), -1, &mut area, format);
        }
    }
}

pub(super) unsafe fn fill(dc: HDC, area: &RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(dc, area, brush);
        DeleteObject(brush);
    }
}

pub(super) fn blend(top: [u8; 3], bottom: [u8; 3], alpha: f32) -> [u8; 3] {
    std::array::from_fn(|i| {
        (f32::from(top[i]) * alpha + f32::from(bottom[i]) * (1.0 - alpha)).round() as u8
    })
}

pub(super) const fn rgb([r, g, b]: [u8; 3]) -> COLORREF {
    u32::from_le_bytes([r, g, b, 0])
}
