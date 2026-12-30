#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod clipboard;
mod crypt;
#[cfg(feature = "demo")]
mod demo;
mod i18n;
mod items;
mod look;
mod panel;
mod settings;
mod shortcut;
mod store;
mod suggest;
mod target;
mod tray;
mod ui;
mod view;
mod window;

use rune::{App, AppHandle, AppSpec, WindowBackdrop, WindowOptions};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};
use store::Store;
use ui::Ui;

/// Building with `VITRINA_TEST=1` makes a copy that can run next to the real
/// one, with its own history.
const TEST: bool = option_env!("VITRINA_TEST").is_some();
/// What Windows' list of startup apps calls it.
const NAME: &str = if TEST { "Vitrina Prueba" } else { "Vitrina" };
/// Names the data folder, so it has to stay the same between versions.
const ID: &str =
    if TEST { "io.github.izanrubio.vitrina.prueba" } else { "io.github.izanrubio.vitrina" };

/// What the interface and the clipboard watcher both use.
pub struct Shared {
    store: Mutex<Store>,
    excluded: Mutex<Vec<target::App>>,
    paused: AtomicBool,
    /// Our window's handle, which the clipboard is opened in the name of.
    window: AtomicIsize,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Shared {
    pub fn store(&self) -> MutexGuard<'_, Store> {
        lock(&self.store)
    }
}

/// Watches for copies and adds them to the history.
// ponytail: polls a counter four times a second, which costs next to nothing;
// two copies within 250 ms keep only the last. A clipboard listener would not.
fn watch(shared: &Shared, app: &AppHandle<Ui>) {
    const PRUNE_EVERY: Duration = Duration::from_secs(600);
    let mut seen = clipboard::sequence();
    let mut pruned = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(250));
        // Items also expire when nothing is being copied.
        if pruned.elapsed() > PRUNE_EVERY {
            pruned = Instant::now();
            if shared.store().prune(store::now()).is_ok_and(|any| any) {
                app.update(|ui, _| ui.refresh());
            }
        }
        let sequence = clipboard::sequence();
        if sequence == seen {
            continue;
        }
        if shared.paused.load(Relaxed) || target::copied_from(&lock(&shared.excluded)) {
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
        let mut store = shared.store();
        let added = clipboard::to_item(content, &store)
            .and_then(|item| store.add(item).map_err(|e| e.to_string()));
        drop(store);
        match added {
            Ok(()) => app.update(|ui, _| ui.refresh()),
            Err(error) => eprintln!("Could not save the copied item: {error}"),
        }
    }
}

fn data_dir() -> PathBuf {
    #[cfg(feature = "demo")]
    if demo::wanted() {
        return demo::fill_dir();
    }
    let local = std::env::var_os("LOCALAPPDATA").expect("Windows sets LOCALAPPDATA");
    PathBuf::from(local).join(ID)
}

fn main() {
    let demo = cfg!(feature = "demo") && std::env::args().any(|arg| arg == "--demo");
    // Opening Vitrina again shows the one already running.
    if !demo && !rune::single_instance(ID) {
        return;
    }
    let dir = data_dir();
    let store = Store::open(dir.clone()).expect("The history could not be opened");
    let shared = Arc::new(Shared {
        store: Mutex::new(store),
        excluded: Mutex::default(),
        paused: AtomicBool::new(false),
        window: AtomicIsize::new(0),
    });

    let mut spec = AppSpec::without_init("Vitrina", window::SIZE, view::view);
    spec.families = ("Segoe UI Variable Text", "Cascadia Code");
    let options = WindowOptions::default()
        .borderless(true)
        .transparent(true)
        .resizable(false)
        .always_on_top(true)
        .visible(demo)
        .min_size((0.0, 0.0))
        .windows(|w| w.undecorated_shadow(true).skip_taskbar(true));
    let app = App::new(spec)
        .keep_running()
        .window_options(options)
        .window_backdrop(WindowBackdrop::Acrylic)
        .on_key_capture(Ui::on_key)
        .on_focus(Ui::on_focus)
        .on_reopen(|ui, _, tx| {
            ui.open(tx);
            true
        });
    let handle = app.handle();
    let (state, own) = (shared.clone(), handle.clone());
    let app = app.init(move || Ui::new(state, own, dir));
    if demo {
        #[cfg(feature = "demo")]
        handle.update(demo::start);
        #[cfg(feature = "demo")]
        let app = app.settle_ready(Duration::from_secs(5), |ui| ui.images_ready());
        return app.run();
    }
    handle.update(|ui, _| ui.start());
    let watched = shared.clone();
    std::thread::spawn(move || watch(&watched, &handle));
    app.on_window(move |window| {
        if let Some(window) = window::prepare(window) {
            shared.window.store(window, Relaxed);
        }
    })
    .run();
}
