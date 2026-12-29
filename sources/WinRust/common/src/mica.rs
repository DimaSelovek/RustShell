//! Native Windows 11 Mica for the two GDI tools hosted by RustShell.
//! Only flat background pixels reveal the material. Text, icons and controls stay opaque.
use std::cell::Cell;
use std::mem::size_of;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::{Dwm::*, Gdi::*},
    UI::Controls::MARGINS,
};

static STRENGTH: AtomicU8 = AtomicU8::new(0);
thread_local! {
    static FRAME: Cell<Option<(HWND, i32, i32)>> = const { Cell::new(None) };
}

/// Each tool runs in its own process. Standalone WinRust keeps its own theme.
pub fn configure(percent: u8) {
    STRENGTH.store(percent.min(100), Relaxed);
}

/// # Safety
/// The owner must call this on its UI thread with a valid top-level window.
/// Explorer extends only into its custom title and navigation areas, leaving the
/// native file list alone. Task Manager owns the entire client area (-1).
pub unsafe fn frame(hwnd: HWND, left: i32, top: i32) {
    if hwnd.is_null() || STRENGTH.load(Relaxed) == 0 { return; }
    let key = (hwnd, left, top);
    let enabled = crate::style::shell_dark().is_some();
    if enabled && FRAME.get() == Some(key) { return; }
    let set = |attr: i32, value: i32| unsafe {
        DwmSetWindowAttribute(hwnd, attr as u32, std::ptr::from_ref(&value).cast(), 4)
    };
    if !enabled {
        if FRAME.take().is_some() {
            unsafe { DwmExtendFrameIntoClientArea(hwnd, &MARGINS::default()); }
            set(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_NONE);
        }
        return;
    }
    if set(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW) < 0 { return; }
    let margins = MARGINS { cxLeftWidth: left, cyTopHeight: top, ..Default::default() };
    if unsafe { DwmExtendFrameIntoClientArea(hwnd, &margins) } >= 0 {
        set(DWMWA_CAPTION_COLOR, -1);
        FRAME.set(Some(key));
    } else {
        set(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_NONE);
        FRAME.set(None);
    }
}

/// # Safety
/// Same ownership and dimensions as CreateCompatibleBitmap. Caller deletes the result.
pub unsafe fn bitmap(dc: HDC, w: i32, h: i32) -> HBITMAP {
    if STRENGTH.load(Relaxed) != 0 && w > 0 && h > 0 {
        let header = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB,
            ..Default::default()
        };
        let info = BITMAPINFO { bmiHeader: header, ..Default::default() };
        let mut bits = null_mut();
        let dib = unsafe { CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0) };
        if !dib.is_null() { return dib; }
    }
    unsafe { CreateCompatibleBitmap(dc, w, h) }
}

fn background(colorref: u32, strength: u8) -> (u32, u32) {
    let a = 255 - (u32::from(strength.min(100)) * 235 / 100);
    let rgb = colorref.swap_bytes() >> 8;
    let channel = |shift: u32| (((rgb >> shift) & 255) * a + 127) / 255;
    (rgb, (a << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0))
}

/// # Safety
/// The selected, fully painted bitmap must come from bitmap() above. No other thread
/// or graphics operation may access its pixels until this returns.
pub unsafe fn prepare(dc: HDC, width: i32, height: i32, bg: u32) {
    if FRAME.get().is_none() || width <= 0 || height <= 0 { return; }
    let mut b = BITMAP::default();
    let n = size_of::<BITMAP>() as i32;
    if unsafe { GetObjectW(GetCurrentObject(dc, OBJ_BITMAP as u32), n, std::ptr::from_mut(&mut b).cast()) } != n
        || b.bmBits.is_null() || b.bmBitsPixel != 32 || b.bmWidthBytes / 4 < width || b.bmHeight < height {
        return;
    }
    let (base, tint) = background(bg, STRENGTH.load(Relaxed));
    unsafe { GdiFlush(); }
    let stride = b.bmWidthBytes as usize / 4;
    for y in 0..height as usize {
        let row = unsafe { std::slice::from_raw_parts_mut(b.bmBits.cast::<u32>().add(y * stride), width as usize) };
        for pixel in row {
            *pixel = if *pixel & 0x00ff_ffff == base { tint } else { *pixel | 0xff00_0000 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tint_converts_colorref_and_preserves_premultiplied_alpha() {
        assert_eq!(background(0x563412, 0), (0x123456, 0xff123456));
        let opacity = |strength| background(0xffffff, strength).1 >> 24;
        assert!(opacity(0) > opacity(50) && opacity(50) > opacity(100));
        assert_eq!(background(0xffffff, 100).1, 0x14141414);
    }
}
