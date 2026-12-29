#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clipboard;
mod crypt;
mod settings;
mod shortcut;
mod store;
mod target;

use std::{
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Mutex, MutexGuard,
    },
    time::{Duration, Instant},
};
use store::{Habit, Item, Store};
use target::{App, Target};
use tauri::{
    http::{HeaderValue, Response, StatusCode},
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewWindow, WindowEvent, Wry,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::ShortcutState;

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
fn paste(
    settings: State<settings::Current>,
    state: State<Vitrina>,
    window: WebviewWindow,
    id: &str,
    kind: &str,
) -> Result<(), String> {
    state.write(&window, id)?;
    // Focus moves first: Windows only lets the focused app hand it over.
    let target = state.target().clone();
    let pasted = clipboard::paste_into(target.window);
    window.hide().map_err(|e| e.to_string())?;
    let learn = pasted && settings.get().suggestions;
    if let (true, Some(app)) = (learn, target.app) {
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

/// Puts the window on the monitor in use, in its center or by the pointer.
fn place(app: &AppHandle, window: &WebviewWindow) {
    let monitor = app.cursor_position().and_then(|cursor| {
        let monitor = app.monitor_from_point(cursor.x, cursor.y)?;
        Ok(monitor.map(|monitor| (cursor, monitor)))
    });
    let Ok(Some((cursor, monitor))) = monitor else {
        let _ = window.center();
        return;
    };
    // Moving first lets the window take the size it has on that monitor.
    let _ = window.set_position(*monitor.position());
    if !app.state::<settings::Current>().get().at_cursor {
        let _ = window.center();
        return;
    }
    let Ok(size) = window.outer_size() else {
        return;
    };
    let area = monitor.work_area();
    let fit = |pointer: f64, start: i32, room: u32, length: u32| {
        let last = start + room.saturating_sub(length) as i32;
        (pointer as i32).clamp(start, last.max(start))
    };
    let (start, room) = (area.position, area.size);
    let x = fit(cursor.x, start.x, room.width, size.width);
    let y = fit(cursor.y, start.y, room.height, size.height);
    let _ = window.set_position(PhysicalPosition::new(x, y));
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
    if let Err(error) = state.store().prune(store::now()) {
        eprintln!("Could not drop old items: {error}");
    }
    place(app, &window);
    let _ = window.show();
    let _ = window.set_focus();
    let _ = window.emit("opened", opened);
}

/// Watches for copies and adds them to the history.
// ponytail: polls a counter four times a second, which costs next to nothing;
// two copies within 250 ms keep only the last. A clipboard listener would not.
fn watch(app: AppHandle) {
    const PRUNE_EVERY: Duration = Duration::from_secs(600);
    let mut seen = clipboard::sequence();
    let mut pruned = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(250));
        // Items also expire when nothing is being copied.
        if pruned.elapsed() > PRUNE_EVERY {
            pruned = Instant::now();
            if app
                .state::<Vitrina>()
                .store()
                .prune(store::now())
                .is_ok_and(|any| any)
            {
                let _ = app.emit("changed", ());
            }
        }
        let sequence = clipboard::sequence();
        if sequence == seen {
            continue;
        }
        let state = app.state::<Vitrina>();
        if state.paused.load(Relaxed) {
            seen = sequence;
            continue;
        }
        let excluded = app.state::<settings::Current>().get().excluded;
        if target::copied_from(&excluded) {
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

pub struct TrayMenu {
    open: MenuItem<Wry>,
    pause: CheckMenuItem<Wry>,
    autostart: CheckMenuItem<Wry>,
    clear: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

impl TrayMenu {
    fn translate(&self, spanish: bool) {
        let pick = |en: &'static str, es: &'static str| if spanish { es } else { en };
        let _ = self.open.set_text(pick("Open", "Abrir"));
        let _ = self
            .pause
            .set_text(pick("Pause capture", "Pausar la captura"));
        let _ = self
            .autostart
            .set_text(pick("Start with Windows", "Iniciar con Windows"));
        let _ = self.clear.set_text(pick(
            "Clear history (keeps pinned)",
            "Vaciar historial (conserva los fijados)",
        ));
        let _ = self.quit.set_text(pick("Quit", "Salir"));
    }
}

#[tauri::command]
fn autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    let result = if on {
        launcher.enable()
    } else {
        launcher.disable()
    };
    // The tray shows what is true, whether or not that worked.
    let real = launcher.is_enabled().unwrap_or(false);
    let _ = app.state::<TrayMenu>().autostart.set_checked(real);
    result.map_err(|e| e.to_string())
}

/// The texts come later, with the language, from `TrayMenu::translate`.
fn build_tray(app: &AppHandle) -> tauri::Result<TrayMenu> {
    let item = |id: &str| MenuItem::with_id(app, id, "", true, None::<&str>);
    let check = |id: &str, on: bool| CheckMenuItem::with_id(app, id, "", true, on, None::<&str>);
    let entries = TrayMenu {
        open: item("open")?,
        pause: check("pause", false)?,
        autostart: check("autostart", autostart(app.clone()))?,
        clear: item("clear")?,
        quit: item("quit")?,
    };
    let line = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &entries.open,
            &line,
            &entries.pause,
            &entries.autostart,
            &entries.clear,
            &line,
            &entries.quit,
        ],
    )?;

    let mut tray = TrayIconBuilder::new()
        .tooltip("Vitrina")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => toggle(app),
            "pause" => {
                let pause = &app.state::<TrayMenu>().pause;
                let checked = pause.is_checked().unwrap_or(false);
                app.state::<Vitrina>().paused.store(checked, Relaxed);
            }
            "autostart" => {
                let on = !autostart(app.clone());
                if let Err(error) = set_autostart(app.clone(), on) {
                    eprintln!("Could not change autostart: {error}");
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
    Ok(entries)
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
            let tray = build_tray(app.handle())?;
            let open = tray.open.clone();
            app.manage(tray);
            app.manage(settings::load(dir.join("settings.json")));
            settings::apply(app.handle())?;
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
            autostart,
            set_autostart,
            target::open_apps,
            settings::settings,
            settings::save_settings,
            shortcut::shortcut,
            shortcut::suspend_shortcut,
            shortcut::set_shortcut
        ])
        .run(tauri::generate_context!())
        .expect("Vitrina could not start");
}
