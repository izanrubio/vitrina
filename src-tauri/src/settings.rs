//! What people can adjust. Only the interface knows what some of these mean;
//! here they are kept, and applied where the window or the history needs them.

use crate::{target::App, Vitrina};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, State, Theme};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub glow: String,
    /// None follows what is selected.
    pub glow_color: Option<String>,
    pub size: String,
    pub language: String,
    pub at_cursor: bool,
    pub single_click: bool,
    pub suggestions: bool,
    pub max_items: usize,
    /// Zero keeps items until the limit pushes them out.
    pub keep_days: u64,
    /// Nothing copied in these apps is recorded.
    pub excluded: Vec<App>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "auto".into(),
            glow: "vivid".into(),
            glow_color: None,
            size: "normal".into(),
            language: "auto".into(),
            at_cursor: false,
            single_click: false,
            suggestions: true,
            max_items: 500,
            keep_days: 0,
            excluded: Vec::new(),
        }
    }
}

impl Settings {
    pub fn spanish(&self) -> bool {
        const SPANISH: u16 = 0x0a;
        match self.language.as_str() {
            "es" => true,
            "en" => false,
            _ => unsafe { GetUserDefaultUILanguage() & 0x3ff == SPANISH },
        }
    }
}

pub struct Current {
    settings: Mutex<Settings>,
    file: PathBuf,
}

/// Damaged or missing settings fall back to the defaults.
pub fn load(file: PathBuf) -> Current {
    let settings = fs::read(&file)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    Current {
        settings: Mutex::new(settings),
        file,
    }
}

impl Current {
    pub fn get(&self) -> Settings {
        self.settings
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

/// Puts the settings into effect on the window, the tray and the history.
pub fn apply(app: &AppHandle) -> Result<(), String> {
    let settings = app.state::<Current>().get();
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(match settings.theme.as_str() {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            _ => None,
        });
        let scale = match settings.size.as_str() {
            "small" => 0.88,
            "large" => 1.2,
            _ => 1.0,
        };
        let _ = window.set_size(LogicalSize::new(820.0 * scale, 520.0 * scale));
        let _ = window.set_zoom(scale);
    }
    app.state::<crate::TrayMenu>().translate(settings.spanish());
    app.state::<Vitrina>()
        .store()
        .set_limits(settings.max_items, settings.keep_days)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn settings(current: State<Current>) -> Settings {
    current.get()
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    current: State<Current>,
    settings: Settings,
) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(&settings).map_err(|e| e.to_string())?;
    fs::write(&current.file, json).map_err(|e| e.to_string())?;
    let resized = current.get().size != settings.size;
    *current
        .settings
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = settings;
    apply(&app)?;
    if let (true, Some(window)) = (resized, app.get_webview_window("main")) {
        let _ = window.center();
    }
    app.emit("changed", ()).map_err(|e| e.to_string())
}
