//! The global shortcut that opens Vitrina, and remembering the chosen one.

use serde::Serialize;
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::{menu::MenuItem, AppHandle, Manager, State, Wry};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

const DEFAULT: &str = "Alt+KeyV";

pub struct Chosen {
    keys: Mutex<String>,
    file: PathBuf,
    /// The tray's "Open", which shows the shortcut next to it.
    menu: MenuItem<Wry>,
}

#[derive(Serialize)]
pub struct Status {
    keys: String,
    /// False when another app got hold of the shortcut first.
    active: bool,
}

impl Chosen {
    fn keys(&self) -> String {
        self.keys
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

pub fn start(app: &AppHandle, file: PathBuf, menu: MenuItem<Wry>) {
    let keys = fs::read_to_string(&file)
        .map(|keys| keys.trim().to_string())
        .unwrap_or_else(|_| DEFAULT.into());
    let _ = menu.set_accelerator(Some(&keys));
    app.manage(Chosen {
        keys: Mutex::new(keys),
        file,
        menu,
    });
    resume(app);
}

/// Takes the chosen shortcut again after `suspend_shortcut`. If another app
/// owns it, the tray icon still opens Vitrina.
pub fn resume(app: &AppHandle) {
    let keys = app.state::<Chosen>().keys();
    if !app.global_shortcut().is_registered(keys.as_str()) {
        if let Err(error) = app.global_shortcut().register(keys.as_str()) {
            eprintln!("{keys} is not available: {error}");
        }
    }
}

#[tauri::command]
pub fn shortcut(app: AppHandle, chosen: State<Chosen>) -> Status {
    let keys = chosen.keys();
    let active = app.global_shortcut().is_registered(keys.as_str());
    Status { keys, active }
}

/// Lets go of the shortcut while a new one is being pressed, so that pressing
/// the current one doesn't close the window.
#[tauri::command]
pub fn suspend_shortcut(app: AppHandle) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    shortcuts.unregister_all().map_err(|e| e.to_string())
}

/// Switches to `keys`, or keeps the current shortcut if they aren't given or
/// can't be used.
#[tauri::command]
pub fn set_shortcut(
    app: AppHandle,
    chosen: State<Chosen>,
    keys: Option<String>,
) -> Result<(), String> {
    let Some(keys) = keys else {
        resume(&app);
        return Ok(());
    };
    let shortcuts = app.global_shortcut();
    shortcuts.unregister_all().map_err(|e| e.to_string())?;
    let result = shortcuts
        .register(keys.as_str())
        .map_err(|e| e.to_string())
        .and_then(|()| fs::write(&chosen.file, &keys).map_err(|e| e.to_string()));
    if result.is_err() {
        let _ = shortcuts.unregister_all();
        resume(&app);
        return result;
    }
    let _ = chosen.menu.set_accelerator(Some(&keys));
    *chosen
        .keys
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = keys;
    Ok(())
}
