//! Reading and writing the Windows clipboard, and pasting into other apps.

use crate::store::{content_id, ImageInfo, Item, Store};
use arboard::{Clipboard, Error, ImageData};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::{
    core::w,
    Win32::{
        Foundation::HWND,
        System::DataExchange::{
            GetClipboardSequenceNumber, IsClipboardFormatAvailable, RegisterClipboardFormatW,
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

pub enum Content {
    Text(String),
    Image(ImageData<'static>),
}

/// Changes every time anything is copied.
pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// Password managers mark what they copy with these formats.
// ponytail: CanIncludeInClipboardHistory could also say "yes"; its presence
// alone counts as "no", which errs on the private side.
fn is_private() -> bool {
    [
        w!("ExcludeClipboardContentFromMonitorProcessing"),
        w!("CanIncludeInClipboardHistory"),
        w!("Clipboard Viewer Ignore"),
    ]
    .into_iter()
    .any(|name| unsafe { IsClipboardFormatAvailable(RegisterClipboardFormatW(name)).is_ok() })
}

/// What was just copied, if it belongs in the history. `Err` means another app
/// is holding the clipboard, so it is worth trying again.
pub fn read() -> Result<Option<Content>, Error> {
    if is_private() {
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

/// Turns copied content into a history item, saving images as PNG files.
pub fn to_item(content: Content, store: &Store) -> Result<Item, String> {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64);
    let (id, text, image) = match content {
        Content::Text(text) => (content_id(text.as_bytes()), Some(text), None),
        Content::Image(data) => {
            let id = content_id(&data.bytes);
            let path = store.image_path(&id);
            if !path.exists() {
                image::save_buffer(
                    &path,
                    &data.bytes,
                    data.width as u32,
                    data.height as u32,
                    image::ColorType::Rgba8,
                )
                .map_err(|e| e.to_string())?;
            }
            let info = ImageInfo {
                width: data.width,
                height: data.height,
                path,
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
    })
}

pub fn write(item: &Item) -> Result<(), String> {
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    if let Some(text) = &item.text {
        return clipboard.set_text(text).map_err(|e| e.to_string());
    }
    let info = item.image.as_ref().ok_or("This item is empty")?;
    let pixels = image::open(&info.path)
        .map_err(|e| e.to_string())?
        .into_rgba8();
    clipboard
        .set_image(ImageData {
            width: pixels.width() as usize,
            height: pixels.height() as usize,
            bytes: pixels.into_raw().into(),
        })
        .map_err(|e| e.to_string())
}

pub fn foreground_window() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// Gives focus back to `window` and presses Ctrl+V there. If Windows refuses
/// the switch nothing is typed; the content is still on the clipboard.
pub fn paste_into(window: isize) {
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
                return;
            }
        }
    }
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
