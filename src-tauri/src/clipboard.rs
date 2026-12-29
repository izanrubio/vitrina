//! Reading and writing the Windows clipboard, and pasting into other apps.

use crate::store::{content_id, ImageInfo, Item, Store};
use arboard::{Clipboard, Error, ImageData};
use std::{
    io::Cursor,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use windows::{
    core::w,
    Win32::{
        Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
        System::{
            DataExchange::{
                CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
                IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
                SetClipboardData,
            },
            Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE},
        },
        UI::{
            Input::KeyboardAndMouse::{
                SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
                KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_V,
            },
            WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow},
        },
    },
};

/// Longer texts are left out: they would slow the history down for little use.
const MAX_TEXT_BYTES: usize = 1_000_000;

const CF_DIB: u32 = 8;
const CF_UNICODETEXT: u32 = 13;

pub enum Content {
    Text(String),
    Image(ImageData<'static>),
}

/// Changes every time anything is copied.
pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// Password managers mark what they copy as not for clipboard histories.
fn is_private() -> Result<bool, Error> {
    let excluded = [
        w!("ExcludeClipboardContentFromMonitorProcessing"),
        w!("Clipboard Viewer Ignore"),
    ]
    .into_iter()
    .any(|name| unsafe { IsClipboardFormatAvailable(RegisterClipboardFormatW(name)).is_ok() });
    if excluded {
        return Ok(true);
    }
    let format = unsafe { RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")) };
    if unsafe { IsClipboardFormatAvailable(format) }.is_err() {
        return Ok(false);
    }
    unsafe { OpenClipboard(None) }.map_err(|_| Error::ClipboardOccupied)?;
    let answer = unsafe { get(format) };
    let _ = unsafe { CloseClipboard() };
    Ok(!says_yes(answer.as_deref()))
}

/// This mark is a number: Windows' own screenshots say 1, password managers 0.
/// Anything unclear counts as a no.
fn says_yes(mark: Option<&[u8]>) -> bool {
    matches!(mark, Some([a, b, c, d, ..]) if [a, b, c, d] != [&0; 4])
}

/// The clipboard must be open.
unsafe fn get(format: u32) -> Option<Vec<u8>> {
    let memory = HGLOBAL(GetClipboardData(format).ok()?.0);
    let source = GlobalLock(memory);
    if source.is_null() {
        return None;
    }
    let bytes = std::slice::from_raw_parts(source.cast::<u8>(), GlobalSize(memory)).to_vec();
    let _ = GlobalUnlock(memory);
    Some(bytes)
}

/// What was just copied, if it belongs in the history. `Err` means another app
/// is holding the clipboard, so it is worth trying again.
pub fn read() -> Result<Option<Content>, Error> {
    if is_private()? {
        return Ok(None);
    }
    let mut clipboard = Clipboard::new()?;
    match clipboard.get_text() {
        Ok(text) if !text.trim().is_empty() => {
            return Ok((text.len() <= MAX_TEXT_BYTES).then_some(Content::Text(text)));
        }
        Err(Error::ClipboardOccupied) => return Err(Error::ClipboardOccupied),
        _ => {}
    }
    match clipboard.get_image() {
        Ok(image) => Ok(Some(Content::Image(image))),
        Err(Error::ClipboardOccupied) => Err(Error::ClipboardOccupied),
        Err(_) => Ok(None),
    }
}

/// Turns copied content into a history item, saving images on the way.
pub fn to_item(content: Content, store: &Store) -> Result<Item, String> {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64);
    let (id, text, image) = match content {
        Content::Text(text) => (content_id(text.as_bytes()), Some(text), None),
        Content::Image(data) => {
            let id = content_id(&data.bytes);
            if !store.has_image(&id) {
                let mut png = Cursor::new(Vec::new());
                image::write_buffer_with_format(
                    &mut png,
                    &data.bytes,
                    data.width as u32,
                    data.height as u32,
                    image::ColorType::Rgba8,
                    image::ImageFormat::Png,
                )
                .map_err(|e| e.to_string())?;
                store
                    .save_image(&id, png.get_ref())
                    .map_err(|e| e.to_string())?;
            }
            let info = ImageInfo {
                width: data.width,
                height: data.height,
            };
            (id, None, Some(info))
        }
    };
    Ok(Item {
        id,
        text,
        image,
        pinned: false,
        at,
        pasted_in: Vec::new(),
    })
}

pub fn write_text(window: isize, text: &str) -> Result<(), String> {
    let bytes = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes);
    write(window, &[(CF_UNICODETEXT, bytes.collect())])
}

pub fn write_image(window: isize, png: Vec<u8>) -> Result<(), String> {
    let pixels = image::load_from_memory(&png).map_err(|e| e.to_string())?;
    let bitmap = to_dib(&pixels.into_rgba8());
    let png_format = unsafe { RegisterClipboardFormatW(w!("PNG")) };
    // Apps take the first format they know, and PNG keeps transparency.
    write(window, &[(png_format, png), (CF_DIB, bitmap)])
}

/// Replaces the clipboard's content in one go. Opening it in the name of a
/// window matters: without one, Windows lets other programs, and our own
/// watcher, open it too and close it halfway through.
fn write(window: isize, formats: &[(u32, Vec<u8>)]) -> Result<(), String> {
    let window = HWND(window as *mut _);
    let mut opened = unsafe { OpenClipboard(Some(window)) };
    for _ in 0..50 {
        if opened.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        opened = unsafe { OpenClipboard(Some(window)) };
    }
    opened.map_err(|e| e.to_string())?;
    let result = unsafe { EmptyClipboard() }
        .and_then(|()| formats.iter().try_for_each(|(id, bytes)| put(*id, bytes)));
    let _ = unsafe { CloseClipboard() };
    result.map_err(|e| e.to_string())
}

fn put(format: u32, bytes: &[u8]) -> windows::core::Result<()> {
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
        let target = GlobalLock(memory);
        if target.is_null() {
            let error = windows::core::Error::from_thread();
            let _ = GlobalFree(Some(memory));
            return Err(error);
        }
        target
            .cast::<u8>()
            .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        let _ = GlobalUnlock(memory);
        // Once accepted, the memory belongs to Windows.
        if let Err(error) = SetClipboardData(format, Some(HANDLE(memory.0))) {
            let _ = GlobalFree(Some(memory));
            return Err(error);
        }
    }
    Ok(())
}

/// A Windows bitmap: a 40-byte header, then BGRA rows from the bottom up.
fn to_dib(pixels: &image::RgbaImage) -> Vec<u8> {
    let (width, height) = pixels.dimensions();
    let mut dib = Vec::with_capacity(40 + pixels.len());
    // Size, width, height, then one plane of 32 bits per pixel.
    for field in [40, width, height, 1 | 32 << 16, 0, pixels.len() as u32] {
        dib.extend(field.to_le_bytes());
    }
    dib.resize(40, 0);
    for row in pixels.rows().rev() {
        for image::Rgba([r, g, b, a]) in row {
            dib.extend([b, g, r, a]);
        }
    }
    dib
}

/// Gives focus back to `window` and presses Ctrl+V there. If Windows refuses
/// the switch nothing is typed and this returns false; the content is still on
/// the clipboard.
pub fn paste_into(window: isize) -> bool {
    let window = HWND(window as *mut _);
    unsafe {
        let _ = SetForegroundWindow(window);
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(15));
            if GetForegroundWindow() == window {
                // The app's own controls take a moment to get focus back.
                std::thread::sleep(Duration::from_millis(40));
                let up = KEYEVENTF_KEYUP;
                let down = KEYBD_EVENT_FLAGS(0);
                let inputs = [
                    (VK_CONTROL, down),
                    (VK_V, down),
                    (VK_V, up),
                    (VK_CONTROL, up),
                ]
                .map(key);
                SendInput(&inputs, size_of::<INPUT>() as i32);
                return true;
            }
        }
    }
    false
}

fn key((key, flags): (VIRTUAL_KEY, KEYBD_EVENT_FLAGS)) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clear_yes_lets_marked_content_in() {
        assert!(says_yes(Some(&[1, 0, 0, 0])));
        assert!(!says_yes(Some(&[0, 0, 0, 0])));
        assert!(!says_yes(Some(&[1])));
        assert!(!says_yes(None));
    }

    #[test]
    fn bitmaps_are_upside_down_and_bgra() {
        let pixels = image::RgbaImage::from_raw(1, 2, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        let dib = to_dib(&pixels);
        assert_eq!(
            dib[..16],
            [40, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 32, 0]
        );
        assert_eq!(dib[40..], [7, 6, 5, 8, 3, 2, 1, 4]);
    }
}
