//! Starting with Windows: on unless someone turns it off.

use std::{fs, io, path::PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;
use windows::{
    core::{w, HSTRING},
    Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ},
};

/// While this file exists, someone turned it off here and it stays off.
fn off_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_local_data_dir();
    Ok(dir.map_err(|e| e.to_string())?.join("autostart.off"))
}

/// An entry turned off in the Task Manager is still there, so it counts.
fn has_entry(app: &AppHandle) -> bool {
    let name = HSTRING::from(&app.package_info().name);
    let run = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            run,
            &name,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        )
    }
    .is_ok()
}

/// Adds the entry on the first run, or if an update took it away.
pub fn start(app: &AppHandle) -> Result<(), String> {
    if tauri::is_dev() || off_file(app)?.exists() || has_entry(app) {
        return Ok(());
    }
    app.autolaunch().enable().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> {
    let result = change(&app, on);
    // The tray shows what is true, whether or not that worked.
    let menu = app.state::<crate::TrayMenu>();
    let _ = menu.autostart.set_checked(autostart(app.clone()));
    result
}

fn change(app: &AppHandle, on: bool) -> Result<(), String> {
    let off = off_file(app)?;
    let launcher = app.autolaunch();
    if !on {
        fs::write(off, "").map_err(|e| e.to_string())?;
        return launcher.disable().map_err(|e| e.to_string());
    }
    match fs::remove_file(off) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.to_string()),
        _ => launcher.enable().map_err(|e| e.to_string()),
    }
}
