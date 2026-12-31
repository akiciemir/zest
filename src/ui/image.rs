use std::ptr::null_mut;

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::{
    GdipCreateBitmapFromFile, GdipCreateFromHDC, GdipCreateSolidFill, GdipDeleteBrush,
    GdipDeleteGraphics, GdipDisposeImage, GdipDrawImageRectI, GdipFillRectangleI,
    GdipGetImageHeight, GdipGetImageWidth, GdipSetInterpolationMode, GdiplusShutdown,
    GdiplusStartup, GdiplusStartupInput, GpBitmap, GpGraphics, GpSolidFill,
    InterpolationModeHighQualityBicubic, Ok as GDIP_OK,
};

use super::draw::fill;
use super::{Ui, wide};
use crate::config::BackgroundImageFit;

impl Ui {
    /// The background image, scaled to the window, as a brush.
    pub(super) unsafe fn image_brush(&self, side: i32) -> Option<HBRUSH> {
        let path = wide(&self.config.background_image.as_ref()?.to_string_lossy());
        unsafe {
            let mut token = 0;
            let mut input: GdiplusStartupInput = std::mem::zeroed();
            input.GdiplusVersion = 1;
            if GdiplusStartup(&mut token, &input, null_mut()) != GDIP_OK {
                return None;
            }
            let mut image: *mut GpBitmap = null_mut();
            let mut brush = None;
            if GdipCreateBitmapFromFile(path.as_ptr(), &mut image) == GDIP_OK {
                let (mut width, mut height) = (0, 0);
                GdipGetImageWidth(image.cast(), &mut width);
                GdipGetImageHeight(image.cast(), &mut height);

                let screen = GetDC(null_mut());
                let dc = CreateCompatibleDC(screen);
                let bitmap = CreateCompatibleBitmap(screen, side, side);
                ReleaseDC(null_mut(), screen);
                let old = SelectObject(dc, bitmap);
                let all = RECT {
                    left: 0,
                    top: 0,
                    right: side,
                    bottom: side,
                };
                fill(dc, &all, self.background);

                let mut graphics: *mut GpGraphics = null_mut();
                GdipCreateFromHDC(dc, &mut graphics);
                GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
                let size = (width as f32, height as f32);
                let scale = self.dpi.get() as f32 / 96.0;
                let fit = self.config.background_image_fit;
                let (x, y, w, h) = fit_image(side as f32, size, scale, fit);
                GdipDrawImageRectI(graphics, image.cast(), x, y, w, h);
                if !self.config.transparent {
                    // The image shows through with the configured opacity.
                    let veil = ((1.0 - self.config.opacity) * 255.0).round() as u32;
                    let argb = veil << 24 | self.background.swap_bytes() >> 8;
                    let mut cover: *mut GpSolidFill = null_mut();
                    GdipCreateSolidFill(argb, &mut cover);
                    GdipFillRectangleI(graphics, cover.cast(), 0, 0, side, side);
                    GdipDeleteBrush(cover.cast());
                }
                GdipDeleteGraphics(graphics);
                GdipDisposeImage(image.cast());

                SelectObject(dc, old);
                DeleteDC(dc);
                brush = Some(CreatePatternBrush(bitmap)).filter(|brush| !brush.is_null());
                DeleteObject(bitmap);
            }
            GdiplusShutdown(token);
            brush
        }
    }
}

fn fit_image(
    side: f32,
    (width, height): (f32, f32),
    scale: f32,
    fit: BackgroundImageFit,
) -> (i32, i32, i32, i32) {
    let factor = match fit {
        BackgroundImageFit::Stretch => return (0, 0, side as i32, side as i32),
        BackgroundImageFit::Center => scale,
        BackgroundImageFit::Fit => side / width.max(height),
        BackgroundImageFit::Fill => side / width.min(height),
    };
    let (width, height) = (width * factor, height * factor);
    let at = |size: f32| ((side - size) / 2.0).round() as i32;
    (
        at(width),
        at(height),
        width.round() as i32,
        height.round() as i32,
    )
}
