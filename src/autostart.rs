//! Starting with Windows: on unless someone turns it off.

use crate::NAME;
use std::{fs, io, path::Path};
use windows::{
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{
            HKEY_CURRENT_USER, REG_SZ, REG_VALUE_TYPE, RRF_RT_ANY, RegDeleteKeyValueW,
            RegGetValueW, RegSetKeyValueW,
        },
    },
    core::{HSTRING, PCWSTR, Result, w},
};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Where the Task Manager writes down what someone turned off there.
const APPROVED: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
/// While this file exists, someone turned it off here and it stays off.
const OFF: &str = "autostart.off";

/// The first bytes of a value of ours, if it is there.
fn read(key: PCWSTR) -> Option<[u8; 1024]> {
    let mut value = [0; 1024];
    let mut size = value.len() as u32;
    let mut kind = REG_VALUE_TYPE(0);
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            &HSTRING::from(NAME),
            RRF_RT_ANY,
            Some(&mut kind),
            Some(value.as_mut_ptr().cast()),
            Some(&mut size),
        )
    }
    .is_ok()
    .then_some(value)
}

fn delete(key: PCWSTR) -> Result<()> {
    let result = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key, &HSTRING::from(NAME)) };
    if result == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    result.ok()
}

fn enable() -> io::Result<()> {
    let command = format!("\"{}\"", std::env::current_exe()?.display());
    let command: Vec<u16> = command.encode_utf16().chain([0]).collect();
    let bytes = size_of_val(&command[..]) as u32;
    unsafe {
        let value = Some(command.as_ptr().cast());
        let name = HSTRING::from(NAME);
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN, &name, REG_SZ.0, value, bytes).ok()?;
    }
    Ok(())
}

/// Adds the entry on the first run, or if an update took it away. One turned
/// off in the Task Manager is still there, so it is left alone.
pub fn start(dir: &Path) -> io::Result<()> {
    if cfg!(debug_assertions) || dir.join(OFF).exists() || read(RUN).is_some() {
        return Ok(());
    }
    enable()
}

pub fn is_on() -> bool {
    // An odd first byte is how the Task Manager says no.
    read(RUN).is_some() && read(APPROVED).is_none_or(|value| value[0] % 2 == 0)
}

pub fn set(dir: &Path, on: bool) -> io::Result<()> {
    if !on {
        fs::write(dir.join(OFF), "")?;
        return Ok(delete(RUN)?);
    }
    match fs::remove_file(dir.join(OFF)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    delete(APPROVED)?;
    enable()
}
