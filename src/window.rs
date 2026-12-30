//! Where the window goes.

use rune::{WindowHandle, raw_window_handle::RawWindowHandle};
use std::ffi::c_void;
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::{
        Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute},
        Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint},
    },
    UI::{
        HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
        WindowsAndMessaging::GetCursorPos,
    },
};

/// How big it is at normal size, in points.
pub const SIZE: (f32, f32) = (820.0, 520.0);

/// Rounds the corners, which Windows doesn't do on its own for a window
/// without a frame, and returns the window's handle.
pub fn prepare(window: &WindowHandle) -> Option<isize> {
    let handle = window.with_raw_handle(|handle| match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    });
    let handle = handle.ok().flatten()?;
    let round = DWMWCP_ROUND;
    let _ = unsafe {
        DwmSetWindowAttribute(
            HWND(handle as *mut c_void),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const round).cast(),
            size_of_val(&round) as u32,
        )
    };
    Some(handle)
}

/// The corner that puts the window on the monitor in use, in its center or by
/// the pointer.
pub fn place(at_cursor: bool, scale: f32) -> Option<(i32, i32)> {
    let mut cursor = POINT::default();
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi, mut dpi_y) = (96, 96);
    unsafe {
        GetCursorPos(&mut cursor).ok()?;
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, &mut info).ok().ok()?;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y).ok()?;
    }
    let pixels = |points: f32| (points * scale * dpi as f32 / 96.0).round() as i32;
    let size = (pixels(SIZE.0), pixels(SIZE.1));
    Some(if at_cursor {
        by_pointer(cursor, info.rcWork, size)
    } else {
        let RECT { left, top, right, bottom } = info.rcMonitor;
        ((left + right - size.0) / 2, (top + bottom - size.1) / 2)
    })
}

/// With its corner at the pointer, but never over the edge.
fn by_pointer(cursor: POINT, area: RECT, size: (i32, i32)) -> (i32, i32) {
    let fit = |at: i32, start: i32, end: i32, length: i32| at.min(end - length).max(start);
    (fit(cursor.x, area.left, area.right, size.0), fit(cursor.y, area.top, area.bottom, size.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_the_pointer_it_never_leaves_the_monitor() {
        let area = RECT { left: -1920, top: 0, right: 0, bottom: 1040 };
        let at = |x, y| by_pointer(POINT { x, y }, area, (820, 520));
        assert_eq!(at(-1500, 100), (-1500, 100));
        assert_eq!(at(-10, 1030), (-820, 520));
    }
}
