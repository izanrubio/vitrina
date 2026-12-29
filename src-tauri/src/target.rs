//! The app Vitrina was opened from, which is where things get pasted.

use serde::Serialize;
use std::{ffi::c_void, path::Path, ptr::null_mut};
use windows::{
    core::{w, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND},
        Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
        System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
        UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
    },
};

#[derive(Clone, Debug, Serialize)]
pub struct App {
    /// Executable name, lowercase and without extension: `code`, `chrome`.
    pub id: String,
    /// What people call it: `Visual Studio Code`, `Google Chrome`.
    pub name: String,
}

#[derive(Clone, Default)]
pub struct Target {
    pub window: isize,
    pub app: Option<App>,
}

/// These host the desktop or many unrelated apps, so habits would mean nothing.
const NOT_AN_APP: [&str; 2] = ["explorer", "applicationframehost"];

pub fn current() -> Target {
    let window = unsafe { GetForegroundWindow() };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(HWND(window.0), Some(&mut pid)) };
    Target {
        window: window.0 as isize,
        app: executable(pid).and_then(|path| describe(&path)),
    }
}

fn describe(path: &str) -> Option<App> {
    let stem = Path::new(path).file_stem()?.to_str()?;
    let id = stem.to_lowercase();
    if NOT_AN_APP.contains(&id.as_str()) {
        return None;
    }
    let name = file_description(path).unwrap_or_else(|| stem.to_string());
    Some(App { id, name })
}

fn executable(pid: u32) -> Option<String> {
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let path = PWSTR(buffer.as_mut_ptr());
        let result = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, path, &mut length);
        let _ = CloseHandle(process);
        result.ok()?;
    }
    String::from_utf16(&buffer[..length as usize]).ok()
}

/// The program's own name for itself, from its version information.
fn file_description(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut info = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, info.as_mut_ptr().cast()).ok()?;
        let (language, bytes) = query(&info, w!("\\VarFileInfo\\Translation"))?;
        if bytes < 4 {
            return None;
        }
        let [language, codepage] = language.cast::<[u16; 2]>().read_unaligned();
        let key = format!("\\StringFileInfo\\{language:04x}{codepage:04x}\\FileDescription");
        // For strings the length is in characters, ending in a null.
        let (text, length) = query(&info, PCWSTR(HSTRING::from(key).as_ptr()))?;
        let text = std::slice::from_raw_parts(text.cast::<u16>(), length as usize);
        let text = String::from_utf16_lossy(text);
        let text = text.trim_end_matches('\0').trim();
        (!text.is_empty() && text.chars().count() <= 40).then(|| text.to_string())
    }
}

unsafe fn query(info: &[u8], key: PCWSTR) -> Option<(*const c_void, u32)> {
    let mut value = null_mut();
    let mut length = 0;
    let found = VerQueryValueW(info.as_ptr().cast(), key, &mut value, &mut length).as_bool();
    (found && !value.is_null() && length > 0).then_some((value.cast_const(), length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_are_named_after_their_version_information() {
        let own = executable(std::process::id()).unwrap();
        assert!(describe(&own).unwrap().id.starts_with("vitrina"));
        let windows = std::env::var("SystemRoot").unwrap();
        let cmd = describe(&format!("{windows}\\System32\\cmd.exe")).unwrap();
        assert_eq!(cmd.id, "cmd");
        assert_ne!(cmd.name, "cmd");
        assert!(describe(&format!("{windows}\\explorer.exe")).is_none());
    }
}
