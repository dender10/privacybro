//! Capture the desktop once, before creating the selection window. Only the
//! untouched source DC is used for the final crop. The dimmed view is disposable.
use crate::screen;
use std::{
    cell::Cell,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

type Result<T> = std::result::Result<T, &'static str>;
type Point = (i32, i32);
const CLASS: *const u16 = w!("PrivacyBroRegionPicker");

struct Frame {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
}

impl Frame {
    fn new(reference: HDC, w: i32, h: i32) -> Result<Self> {
        unsafe {
            let dc = CreateCompatibleDC(reference);
            if dc.is_null() {
                return Err("capture");
            }
            let bitmap = CreateCompatibleBitmap(reference, w, h);
            let previous = if bitmap.is_null() {
                null_mut()
            } else {
                SelectObject(dc, bitmap)
            };
            if previous.is_null() {
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
                DeleteDC(dc);
                return Err("capture");
            }
            Ok(Self {
                dc,
                bitmap,
                previous,
            })
        }
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

fn bounds(a: Point, b: Point) -> RECT {
    RECT {
        left: a.0.min(b.0),
        top: a.1.min(b.1),
        right: a.0.max(b.0),
        bottom: a.1.max(b.1),
    }
}

struct Picker {
    original: Frame,
    dimmed: Frame,
    size: Point,
    anchor: Cell<Option<Point>>,
    end: Cell<Point>,
    done: Cell<bool>,
    selected: Cell<Option<RECT>>,
}

impl Picker {
    fn new(reference: HDC, w: i32, h: i32) -> Result<Self> {
        // Bound the two temporary desktop surfaces and signed mouse coordinates.
        if w <= 0 || h <= 0 || w > 32767 || h > 32767 || w.saturating_mul(h) > 64_000_000 {
            return Err("large");
        }
        Ok(Self {
            original: Frame::new(reference, w, h)?,
            dimmed: Frame::new(reference, w, h)?,
            size: (w, h),
            anchor: Cell::new(None),
            end: Cell::new((0, 0)),
            done: Cell::new(false),
            selected: Cell::new(None),
        })
    }

    fn dim(&self) -> Result<()> {
        let (w, h) = self.size;
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 152,
            AlphaFormat: 0,
        };
        unsafe {
            if PatBlt(self.dimmed.dc, 0, 0, w, h, BLACKNESS) == 0
                || GdiAlphaBlend(
                    self.dimmed.dc,
                    0,
                    0,
                    w,
                    h,
                    self.original.dc,
                    0,
                    0,
                    w,
                    h,
                    blend,
                ) == 0
            {
                return Err("capture");
            }
        }
        Ok(())
    }

    fn point(&self, pos: LPARAM) -> Point {
        (
            (pos as i16 as i32).clamp(0, self.size.0),
            ((pos >> 16) as i16 as i32).clamp(0, self.size.1),
        )
    }

    fn move_to(&self, hwnd: HWND, next: Point) {
        let Some(anchor) = self.anchor.get() else {
            return;
        };
        let old = self.end.replace(next);
        // Only the two strips swept by the moving edges can have changed.
        // Windows coalesces these invalidations until the next paint.
        for r in [
            bounds((old.0, anchor.1), next),
            bounds((anchor.0, old.1), (old.0, next.1)),
        ] {
            let dirty = RECT {
                left: r.left - 1,
                top: r.top - 1,
                right: r.right + 1,
                bottom: r.bottom + 1,
            };
            unsafe {
                InvalidateRect(hwnd, &dirty, 0);
            }
        }
    }

    fn draw(&self, dc: HDC, dirty: RECT) {
        unsafe {
            let saved = SaveDC(dc);
            if let Some(start) = self.anchor.get() {
                let r = bounds(start, self.end.get());
                let (width, height) = (r.right - r.left, r.bottom - r.top);
                if width > 0 && height > 0 {
                    BitBlt(
                        dc,
                        r.left,
                        r.top,
                        width,
                        height,
                        self.original.dc,
                        r.left,
                        r.top,
                        SRCCOPY,
                    );
                    let border = RECT {
                        left: r.left - 1,
                        top: r.top - 1,
                        right: r.right + 1,
                        bottom: r.bottom + 1,
                    };
                    FrameRect(dc, &border, GetStockObject(WHITE_BRUSH));
                    ExcludeClipRect(dc, border.left, border.top, border.right, border.bottom);
                }
            }
            BitBlt(
                dc,
                dirty.left,
                dirty.top,
                dirty.right - dirty.left,
                dirty.bottom - dirty.top,
                self.dimmed.dc,
                dirty.left,
                dirty.top,
                SRCCOPY,
            );
            RestoreDC(dc, saved);
        }
    }

    fn release(&self, hwnd: HWND, end: Point) {
        let Some(start) = self.anchor.take() else {
            return;
        };
        let r = bounds(start, end);
        if r.right - r.left >= 3 && r.bottom - r.top >= 3 {
            self.selected.set(Some(r));
            self.done.set(true);
        } else {
            unsafe {
                InvalidateRect(hwnd, null(), 0);
            }
        }
        unsafe {
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
        }
    }

    fn crop(self) -> Result<Option<Vec<u8>>> {
        let Some(r) = self.selected.get() else {
            return Ok(None);
        };
        screen::crop(
            self.original.dc,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
        )
        .map(Some)
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // The window is created, dispatched and destroyed synchronously on this
    // thread. User data is cleared before the stack-owned Picker is dropped.
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Picker;
    let Some(view) = ptr.as_ref() else {
        return DefWindowProcW(hwnd, msg, wp, lp);
    };
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut paint);
            if !dc.is_null() {
                view.draw(dc, paint.rcPaint);
            }
            EndPaint(hwnd, &paint);
        }
        WM_LBUTTONDOWN => {
            let p = view.point(lp);
            view.anchor.set(Some(p));
            view.end.set(p);
            if IsWindowVisible(hwnd) != 0 {
                SetCapture(hwnd);
            }
        }
        WM_MOUSEMOVE => view.move_to(hwnd, view.point(lp)),
        WM_LBUTTONUP => view.release(hwnd, view.point(lp)),
        WM_KEYDOWN if wp == VK_ESCAPE as usize => view.done.set(true),
        WM_ACTIVATE if wp as u16 == WA_INACTIVE as u16 => view.done.set(true),
        WM_CAPTURECHANGED if view.anchor.get().is_some() => view.done.set(true),
        WM_RBUTTONDOWN | WM_CLOSE | WM_DISPLAYCHANGE | WM_CANCELMODE | WM_DESTROY => {
            view.done.set(true)
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    if view.done.get() {
        PostMessageW(hwnd, WM_NULL, 0, 0);
    }
    0
}

fn run(view: Picker, x: i32, y: i32, start: impl FnOnce(HWND)) -> Result<Option<Vec<u8>>> {
    view.dim()?;
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: CLASS,
            lpfnWndProc: Some(procedure),
            hCursor: LoadCursorW(null_mut(), IDC_CROSS),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err("capture");
        }
        let (w, h) = view.size;
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            CLASS,
            null(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            UnregisterClassW(CLASS, instance);
            return Err("capture");
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, &view as *const Picker as isize);
        start(hwnd);
        let mut message = MSG::default();
        while !view.done.get() && GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        DestroyWindow(hwnd);
        UnregisterClassW(CLASS, instance);
    }
    view.crop()
}

#[cfg(not(test))]
pub fn select() -> Result<Option<Vec<u8>>> {
    let (x, y, w, h) = screen::desktop();
    unsafe {
        // The main editor may just have been hidden by the shortcut.
        if windows_sys::Win32::Graphics::Dwm::DwmFlush() < 0 {
            return Err("capture");
        }
        let source = GetDC(null_mut());
        if source.is_null() {
            return Err("capture");
        }
        let snapshot = Picker::new(source, w, h).and_then(|view| {
            if BitBlt(
                view.original.dc,
                0,
                0,
                w,
                h,
                source,
                x,
                y,
                SRCCOPY | CAPTUREBLT,
            ) == 0
            {
                Err("capture")
            } else {
                Ok(view)
            }
        });
        ReleaseDC(null_mut(), source);
        run(snapshot?, x, y, |hwnd| {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            UpdateWindow(hwnd);
        })
    }
}

#[cfg(test)]
fn synthetic() -> Picker {
    // A display-compatible bitmap, filled only with synthetic pixels.
    unsafe {
        let reference = GetDC(null_mut());
        let view = Picker::new(reference, 280, 160);
        ReleaseDC(null_mut(), reference);
        let view = view.unwrap();
        assert_ne!(PatBlt(view.original.dc, 0, 0, 280, 160, WHITENESS), 0);
        view
    }
}

#[cfg(test)]
pub fn select() -> Result<Option<Vec<u8>>> {
    run(synthetic(), -100, 0, |hwnd| unsafe {
        // Exercise the same native message loop, with a hidden test window.
        PostMessageW(hwnd, WM_LBUTTONDOWN, 0, (140 << 16) | 260);
        PostMessageW(hwnd, WM_MOUSEMOVE, 0, (25 << 16) | 25);
        PostMessageW(hwnd, WM_LBUTTONUP, 0, (20 << 16) | 20);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_never_changes_the_crop() {
        let view = synthetic();
        unsafe {
            SetPixel(view.original.dc, 20, 20, 0x0000ff);
            SetPixel(view.original.dc, 259, 139, 0xff0000);
        }
        view.dim().unwrap();
        let display = synthetic();
        view.anchor.set(Some((260, 140)));
        view.end.set((20, 20));
        view.draw(
            display.original.dc,
            RECT {
                left: 0,
                top: 0,
                right: 280,
                bottom: 160,
            },
        );
        unsafe {
            assert_ne!(GetPixel(display.original.dc, 0, 0), 0xffffff);
            assert_eq!(GetPixel(display.original.dc, 19, 20), 0xffffff);
            assert_eq!(GetPixel(display.original.dc, 20, 20), 0x0000ff);
        }
        view.selected.set(Some(bounds((260, 140), (20, 20))));
        let bytes = view.crop().unwrap().unwrap();
        let image = image::load_from_memory(&bytes).unwrap().into_rgba8();
        assert_eq!(image.dimensions(), (240, 120));
        for (x, y, pixel) in image.enumerate_pixels() {
            let expected = match (x, y) {
                (0, 0) => [255, 0, 0, 255],
                (239, 119) => [0, 0, 255, 255],
                _ => [255; 4],
            };
            assert_eq!(pixel.0, expected);
        }
    }

    #[test]
    fn clips_coordinates_and_handles_all_drag_directions() {
        let view = synthetic();
        assert_eq!(view.point((180 << 16) | 0xffff), (0, 160));
        for (a, b) in [
            ((10, 20), (40, 60)),
            ((40, 20), (10, 60)),
            ((40, 60), (10, 20)),
            ((10, 60), (40, 20)),
        ] {
            let r = bounds(a, b);
            assert_eq!((r.left, r.top, r.right, r.bottom), (10, 20, 40, 60));
        }
        assert!(screen::crop(view.original.dc, 0, 0, 10000, 10000).is_err());
        assert!(screen::crop(view.original.dc, 0, 0, 0, 2).is_err());
    }

    #[test]
    fn escape_and_right_click_discard_selection() {
        for (msg, key) in [(WM_KEYDOWN, VK_ESCAPE as usize), (WM_RBUTTONDOWN, 0)] {
            let result = run(synthetic(), 0, 0, |hwnd| unsafe {
                PostMessageW(hwnd, WM_LBUTTONDOWN, 0, 0);
                PostMessageW(hwnd, WM_LBUTTONUP, 0, 1);
                PostMessageW(hwnd, msg, key, 0);
            })
            .unwrap();
            assert!(result.is_none());
        }
    }
}
