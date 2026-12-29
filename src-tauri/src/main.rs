#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clipboard;
mod crypt;
mod shortcut;
mod store;
mod target;

use std::{
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Mutex, MutexGuard,
    },
    time::Duration,
};
use store::{Habit, Item, Store};
use target::{App, Target};
use tauri::{
    http::{HeaderValue, Response, StatusCode},
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent, Wry,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::ShortcutState;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

struct Vitrina {
    store: Mutex<Store>,
    paused: AtomicBool,
    /// Where to paste: whichever window had focus before ours.
    target: Mutex<Target>,
}

/// Sent to the interface each time it opens, when the target app is known.
#[derive(Clone, serde::Serialize)]
struct Opened {
    #[serde(flatten)]
    app: App,
    habits: Habit,
}

impl Vitrina {
    fn store(&self) -> MutexGuard<'_, Store> {
        self.store
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn target(&self) -> MutexGuard<'_, Target> {
        self.target
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn write(&self, window: &WebviewWindow, id: &str) -> Result<(), String> {
        let item = self.store().get(id).cloned().ok_or("This item is gone")?;
        let window = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
        if let Some(text) = item.text {
            return clipboard::write_text(window, &text);
        }
        let png = self.store().image(id).map_err(|e| e.to_string())?;
        clipboard::write_image(window, png)
    }
}

#[tauri::command]
fn list(state: State<Vitrina>) -> Vec<Item> {
    state.store().items().to_vec()
}

#[tauri::command(async)]
fn copy(state: State<Vitrina>, window: WebviewWindow, id: &str) -> Result<(), String> {
    state.write(&window, id)?;
    window.hide().map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn paste(state: State<Vitrina>, window: WebviewWindow, id: &str, kind: &str) -> Result<(), String> {
    state.write(&window, id)?;
    // Focus moves first: Windows only lets the focused app hand it over.
    let target = state.target().clone();
    let pasted = clipboard::paste_into(target.window);
    window.hide().map_err(|e| e.to_string())?;
    if let (true, Some(app)) = (pasted, target.app) {
        state
            .store()
            .pasted(id, kind, &app.id)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn toggle_pin(state: State<Vitrina>, id: &str) -> Result<(), String> {
    state.store().toggle_pin(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn remove(state: State<Vitrina>, id: &str) -> Result<(), String> {
    state.store().remove(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn hide(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())
}

fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        return;
    }
    let state = app.state::<Vitrina>();
    let target = target::current();
    let opened = target.app.clone().map(|app| Opened {
        habits: state.store().habit(&app.id),
        app,
    });
    *state.target() = target;
    // Open on the monitor being used, not always on the main one.
    if let Ok(Some(monitor)) = app
        .cursor_position()
        .and_then(|cursor| app.monitor_from_point(cursor.x, cursor.y))
    {
        let _ = window.set_position(*monitor.position());
    }
    let _ = window.center();
    let _ = window.show();
    let _ = window.set_focus();
    let _ = window.emit("opened", opened);
}

/// Watches for copies and adds them to the history.
// ponytail: polls a counter four times a second, which costs next to nothing;
// two copies within 250 ms keep only the last. A clipboard listener would not.
fn watch(app: AppHandle) {
    let mut seen = clipboard::sequence();
    loop {
        std::thread::sleep(Duration::from_millis(250));
        let sequence = clipboard::sequence();
        if sequence == seen {
            continue;
        }
        let state = app.state::<Vitrina>();
        if state.paused.load(Relaxed) {
            seen = sequence;
            continue;
        }
        let Ok(content) = clipboard::read() else {
            continue;
        };
        // Changed while reading: this could be a password that arrived after
        // the privacy check, so start over.
        if clipboard::sequence() != sequence {
            continue;
        }
        seen = sequence;
        let Some(content) = content else { continue };
        let mut store = state.store();
        let added = clipboard::to_item(content, &store)
            .and_then(|item| store.add(item).map_err(|e| e.to_string()));
        drop(store);
        match added {
            Ok(()) => drop(app.emit("changed", ())),
            Err(error) => eprintln!("Could not save the copied item: {error}"),
        }
    }
}

/// Returns the "Open" entry, which shows the current shortcut.
fn build_tray(app: &AppHandle) -> tauri::Result<MenuItem<Wry>> {
    const SPANISH: u16 = 0x0a;
    let spanish = unsafe { GetUserDefaultUILanguage() } & 0x3ff == SPANISH;
    let label = |en: &'static str, es: &'static str| if spanish { es } else { en };

    let open = MenuItem::with_id(app, "open", label("Open", "Abrir"), true, None::<&str>)?;
    let paused = label("Pause capture", "Pausar la captura");
    let pause = CheckMenuItem::with_id(app, "pause", paused, true, false, None::<&str>)?;
    let starts = app.autolaunch().is_enabled().unwrap_or(false);
    let start = label("Start with Windows", "Iniciar con Windows");
    let autostart = CheckMenuItem::with_id(app, "autostart", start, true, starts, None::<&str>)?;
    let clear = label(
        "Clear history (keeps pinned)",
        "Vaciar historial (conserva los fijados)",
    );
    let clear = MenuItem::with_id(app, "clear", clear, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", label("Quit", "Salir"), true, None::<&str>)?;
    let line = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[&open, &line, &pause, &autostart, &clear, &line, &quit],
    )?;

    let mut tray = TrayIconBuilder::new()
        .tooltip("Vitrina")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "open" => toggle(app),
            "pause" => {
                let checked = pause.is_checked().unwrap_or(false);
                app.state::<Vitrina>().paused.store(checked, Relaxed);
            }
            "autostart" => {
                let launcher = app.autolaunch();
                let wanted = autostart.is_checked().unwrap_or(false);
                let result = if wanted {
                    launcher.enable()
                } else {
                    launcher.disable()
                };
                if let Err(error) = result {
                    eprintln!("Could not change autostart: {error}");
                    let _ = autostart.set_checked(!wanted);
                }
            }
            "clear" => {
                if let Err(error) = app.state::<Vitrina>().store().clear() {
                    eprintln!("Could not clear the history: {error}");
                }
                let _ = app.emit("changed", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(open)
}

fn main() {
    tauri::Builder::default()
        // Opening Vitrina again shows the one already running.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| toggle(app)))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        // Serves the history's images to the interface, decrypted on the fly.
        .register_asynchronous_uri_scheme_protocol("clip", |context, request, responder| {
            let app = context.app_handle().clone();
            std::thread::spawn(move || {
                let id = request.uri().path().trim_start_matches('/');
                let image = app.state::<Vitrina>().store().image(id);
                let mut response = Response::new(image.as_deref().unwrap_or_default().to_vec());
                if image.is_err() {
                    *response.status_mut() = StatusCode::NOT_FOUND;
                }
                let headers = response.headers_mut();
                headers.insert("Content-Type", HeaderValue::from_static("image/png"));
                // The browser's cache on disk would not be encrypted.
                headers.insert("Cache-Control", HeaderValue::from_static("no-store"));
                responder.respond(response);
            });
        })
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            app.manage(Vitrina {
                store: Mutex::new(Store::open(dir.clone())?),
                paused: AtomicBool::new(false),
                target: Mutex::default(),
            });
            let open = build_tray(app.handle())?;
            shortcut::start(app.handle(), dir.join("shortcut.txt"), open);
            let handle = app.handle().clone();
            std::thread::spawn(move || watch(handle));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(false) = event {
                let _ = window.hide();
                // In case it was left in the middle of choosing a shortcut.
                shortcut::resume(window.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![
            list,
            copy,
            paste,
            toggle_pin,
            remove,
            hide,
            shortcut::shortcut,
            shortcut::suspend_shortcut,
            shortcut::set_shortcut
        ])
        .run(tauri::generate_context!())
        .expect("Vitrina could not start");
}
