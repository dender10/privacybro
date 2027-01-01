//! Windows only. The shortcut thread receives WM_HOTKEY, never raw keystrokes.
use std::{ptr::null_mut, sync::mpsc};
use windows_sys::Win32::{
    Graphics::Gdi::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub fn register(trigger: impl Fn() + Send + 'static) -> Option<&'static str> {
    let (send, recv) = mpsc::channel();
    std::thread::Builder::new()
        .name("capture-shortcut".into())
        .spawn(move || {
            // The registration and message pump must live on the same thread.
            unsafe {
                let key = [(0, "Ctrl+Shift+S"), (MOD_ALT, "Ctrl+Alt+Shift+S")]
                    .into_iter()
                    .find(|(extra, _)| {
                        RegisterHotKey(
                            null_mut(),
                            1,
                            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT | extra,
                            b'S' as u32,
                        ) != 0
                    });
                let _ = send.send(key.map(|(_, name)| name));
                if key.is_none() {
                    return;
                }
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    if msg.message == WM_HOTKEY && msg.wParam == 1 {
                        trigger();
                    }
                }
                UnregisterHotKey(null_mut(), 1);
            }
        })
        .ok()?;
    recv.recv().ok().flatten()
}

#[cfg(not(test))]
pub fn desktop() -> (i32, i32, i32, i32) {
    unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    }
}

pub(super) fn crop(
    dc: HDC,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<Vec<u8>, &'static str> {
    use image::{
        codecs::png::{CompressionType, FilterType, PngEncoder},
        ExtendedColorType, ImageEncoder,
    };
    if width <= 0
        || height <= 0
        || width.max(height) > 16384
        || width.saturating_mul(height) > 24_000_000
    {
        return Err("large");
    }
    let mut pixels = read_dc(dc, x, y, width, height)?;
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
        pixel[3] = 255;
    }
    let mut out = Vec::new();
    PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Sub)
        .write_image(
            &pixels,
            width as u32,
            height as u32,
            ExtendedColorType::Rgba8,
        )
        .map_err(|_| "image")?;
    Ok(out)
}

// The caller owns the source DC and validates the dimensions before allocation.
fn read_dc(screen: HDC, x: i32, y: i32, width: i32, height: i32) -> Result<Vec<u8>, &'static str> {
    unsafe {
        let memory = CreateCompatibleDC(screen);
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let mut copy = None;
        if !memory.is_null() && !bitmap.is_null() && !bits.is_null() {
            let old = SelectObject(memory, bitmap);
            if !old.is_null() {
                if BitBlt(memory, 0, 0, width, height, screen, x, y, SRCCOPY) != 0
                    && GdiFlush() != 0
                {
                    // The top-down DIB owns exactly width * height four-byte pixels.
                    copy = Some(
                        std::slice::from_raw_parts(
                            bits.cast::<u8>(),
                            (width * height * 4) as usize,
                        )
                        .to_vec(),
                    );
                }
                SelectObject(memory, old);
            }
        }
        if !bitmap.is_null() {
            DeleteObject(bitmap);
        }
        if !memory.is_null() {
            DeleteDC(memory);
        }
        copy.ok_or("capture")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gdi_reads_only_the_selected_rectangle_in_top_down_order() {
        unsafe {
            // Synthetic memory surface, never the user's desktop.
            let dc = CreateCompatibleDC(null_mut());
            let bitmap = CreateBitmap(7, 4, 1, 32, null_mut());
            let old = SelectObject(dc, bitmap);
            assert!(!old.is_null());
            SetPixel(dc, 3, 1, 0x0000ff);
            SetPixel(dc, 4, 2, 0xff0000);
            let pixels = read_dc(dc, 3, 1, 2, 2);
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
            let pixels = pixels.unwrap();
            assert_eq!(pixels.len(), 16);
            assert_eq!(&pixels[..3], &[0, 0, 255]);
            assert_eq!(&pixels[12..15], &[255, 0, 0]);
        }
    }
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow() as isize }
}

// Do not steal focus if the user already switched to another app.
pub fn return_focus(overlay: isize, previous: isize) {
    unsafe {
        if previous != 0 && foreground() == overlay && IsWindowVisible(previous as _) != 0 {
            SetForegroundWindow(previous as _);
        }
    }
}
