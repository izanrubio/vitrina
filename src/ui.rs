//! What the window is showing, and what happens when it is used.

use crate::{
    Shared, autostart, clipboard,
    i18n::{ENGLISH, SPANISH, Texts},
    items::{self, FILTERS, Filter, Kind},
    lock,
    settings::Settings,
    shortcut::{self, Chosen},
    store::{Habit, Item, now},
    suggest::suggest,
    target::{self, App, Target},
    tray, window,
};
use rune::{
    AppHandle, ColorScheme, Image, ImageCache, ImageError, Key, KeyEvent, PhysicalInput, TextEdit,
    Tray, Tx,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, atomic::Ordering::Relaxed},
};

/// A row of the list.
pub enum Row {
    Title(String),
    Item(usize),
}

pub struct Ui {
    pub shared: Arc<Shared>,
    app: AppHandle<Ui>,
    dir: PathBuf,
    tray: Option<Tray>,
    pub shortcut: Chosen,
    pub settings: Settings,

    pub items: Vec<(Item, Kind)>,
    /// Where the items to show are, in order.
    pub results: Vec<usize>,
    /// The results, with titles between them.
    pub rows: Vec<Row>,
    pub selected: usize,
    pub query: TextEdit,
    pub filter: Filter,
    target: Target,
    habits: Habit,

    pub panel: Option<Panel>,
    images: ImageCache,
    /// Kept while the window is open, so pictures don't blink.
    shown: RefCell<HashMap<(String, u32), Image>>,
}

/// The settings panel, while it is open.
#[derive(Default)]
pub struct Panel {
    pub open_apps: Vec<App>,
    pub autostart: bool,
    pub recording: bool,
    pub shortcut_failed: bool,
    pub save_failed: bool,
    /// Limits waiting for a yes, because they delete something.
    pub pending: Option<(Settings, usize)>,
}

impl Ui {
    pub fn new(shared: Arc<Shared>, app: AppHandle<Self>, dir: PathBuf) -> Self {
        let settings = Settings::load(&dir.join("settings.json"));
        let waker = app.clone();
        let mut ui = Self {
            shortcut: Chosen::load(dir.join("shortcut.txt"), app.clone()),
            shared,
            app,
            dir,
            tray: None,
            settings,
            items: Vec::new(),
            results: Vec::new(),
            rows: Vec::new(),
            selected: 0,
            query: TextEdit::new(""),
            filter: Filter::All,
            target: Target::default(),
            habits: Habit::new(),
            panel: None,
            images: ImageCache::new(Arc::new(move || waker.wake())),
            shown: RefCell::default(),
        };
        ui.refresh();
        ui
    }

    /// Everything outside the window: tray, shortcut and startup.
    pub fn start(&mut self) {
        if let Err(error) = autostart::start(&self.dir) {
            eprintln!("Could not start with Windows: {error}");
        }
        self.shortcut.resume();
        self.tray = tray::build(self.app.clone(), self.tray_menu());
        self.apply();
    }

    pub fn texts(&self) -> &'static Texts {
        if self.settings.spanish() { &SPANISH } else { &ENGLISH }
    }

    fn tray_menu(&self) -> Vec<rune::TrayItem> {
        let paused = self.shared.paused.load(Relaxed);
        tray::menu(self.texts(), &self.shortcut.keys, paused)
    }

    fn update_tray(&self) {
        if let Some(tray) = &self.tray {
            tray.set_menu(self.tray_menu());
        }
    }

    /// Puts the settings into effect.
    pub fn apply(&mut self) {
        self.app.set_color_scheme(match self.settings.theme.as_str() {
            "light" => ColorScheme::Light,
            "dark" => ColorScheme::Dark,
            _ => ColorScheme::System,
        });
        *lock(&self.shared.excluded) = self.settings.excluded.clone();
        let (max, days) = (self.settings.max_items, self.settings.keep_days);
        if let Err(error) = self.shared.store().set_limits(max, days) {
            eprintln!("Could not drop old items: {error}");
        }
        self.update_tray();
        self.refresh();
    }

    fn resize(&self, tx: &mut Tx) {
        let scale = self.settings.scale();
        tx.resize_window_instant((window::SIZE.0 * scale, window::SIZE.1 * scale));
    }

    // What to show

    /// Reads the history again.
    pub fn refresh(&mut self) {
        let mut known: HashMap<String, Kind> =
            self.items.drain(..).map(|(item, kind)| (item.id, kind)).collect();
        let items = self.shared.store().items().to_vec();
        self.items = items
            .into_iter()
            .map(|item| {
                let kind = known.remove(&item.id);
                let kind = kind.unwrap_or_else(|| items::kind_of(&item));
                (item, kind)
            })
            .collect();
        self.search();
    }

    pub fn search(&mut self) {
        let texts = self.texts();
        // Searching or filtering already says what is wanted: no guessing.
        let asked = !self.query.text.is_empty() || self.filter != Filter::All;
        let app = self.target.app.as_ref();
        let app = app.filter(|_| self.settings.suggestions && !asked);
        let (results, suggested) = match app {
            Some(app) => suggest(&self.items, &app.id, &self.habits),
            None => (items::filter(&self.items, &self.query.text, self.filter), 0),
        };
        self.rows.clear();
        for (i, item) in results.iter().enumerate() {
            if let (1, Some(app), 1..) = (i, app, suggested) {
                self.rows.push(Row::Title(texts.for_app(&app.name)));
            } else if suggested > 0 && i == suggested + 1 {
                self.rows.push(Row::Title(texts.recent.into()));
            }
            self.rows.push(Row::Item(*item));
        }
        self.selected = self.selected.min(results.len().saturating_sub(1));
        self.results = results;
    }

    fn search_from_top(&mut self, tx: &mut Tx) {
        self.selected = 0;
        self.search();
        self.show_selected(tx);
    }

    pub fn current(&self) -> Option<&(Item, Kind)> {
        self.results.get(self.selected).map(|i| &self.items[*i])
    }

    fn show_selected(&self, tx: &mut Tx) {
        if let Some((item, _)) = self.current() {
            tx.scroll_into_view_in("list", row_key(&item.id));
        }
    }

    /// The picture of an item, as big as `points`. It is decrypted on another
    /// thread, and only ever in memory.
    pub fn image(&self, id: &str, points: f32, scale: f32) -> Image {
        let mut shown = self.shown.borrow_mut();
        let load = || {
            let mut key = [0; 32];
            key[..id.len().min(32)].copy_from_slice(&id.as_bytes()[..id.len().min(32)]);
            let (shared, id) = (self.shared.clone(), id.to_string());
            let fetch = move |_| {
                let png = shared.store().image(&id);
                png.map(Into::into).map_err(|error| ImageError(error.to_string()))
            };
            self.images.fetch_keyed_scaled(key, points, scale, fetch)
        };
        let key = (id.to_string(), points as u32);
        shown.entry(key).or_insert_with(load).clone()
    }

    #[cfg(feature = "demo")]
    pub fn images_ready(&self) -> bool {
        self.shown.borrow().values().all(Image::is_ready)
    }

    // Opening and closing

    pub fn toggle(&mut self, tx: &mut Tx) {
        if self.app.is_visible() {
            self.hide();
        } else {
            self.open(tx);
        }
    }

    pub fn open(&mut self, tx: &mut Tx) {
        let target = target::current();
        self.show_for(target, tx);
        self.resize(tx);
        if let Some(corner) = window::place(self.settings.at_cursor, self.settings.scale()) {
            self.app.set_position(corner);
        }
        self.app.open();
    }

    /// Starts afresh, with what suits the app in front.
    pub fn show_for(&mut self, target: Target, tx: &mut Tx) {
        let app = target.app.as_ref();
        self.habits = app.map(|app| self.shared.store().habit(&app.id)).unwrap_or_default();
        self.target = target;
        if let Err(error) = self.shared.store().prune(now()) {
            eprintln!("Could not drop old items: {error}");
        }
        self.close_panel();
        self.query.clear();
        self.filter = Filter::All;
        self.selected = 0;
        self.refresh();
        tx.instant();
        tx.scroll_to_instant("list", 0.0, 0.0);
        tx.focus("search", false);
    }

    pub fn hide(&mut self) {
        self.close_panel();
        self.shown.borrow_mut().clear();
        self.app.hide();
    }

    pub fn on_focus(&mut self, focused: bool, _: &mut Tx) {
        if !focused && self.tray.is_some() {
            self.hide();
        }
    }

    pub fn on_tray(&mut self, id: &str, tx: &mut Tx) {
        match id {
            "open" => self.toggle(tx),
            "pause" => drop(self.shared.paused.fetch_xor(true, Relaxed)),
            "autostart" => self.set_autostart(!autostart::is_on()),
            "clear" => {
                if let Err(error) = self.shared.store().clear() {
                    eprintln!("Could not clear the history: {error}");
                }
                self.refresh();
            }
            "quit" => tx.quit(),
            _ => {}
        }
        self.update_tray();
    }

    // Using an item

    pub fn paste(&mut self, position: usize) {
        self.write(position, true);
    }

    pub fn copy(&mut self) {
        self.write(self.selected, false);
    }

    /// Puts an item on the clipboard and, to paste it, back where they were
    /// typing. On another thread, as it waits for the other app.
    fn write(&mut self, position: usize, paste: bool) {
        let Some(i) = self.results.get(position) else {
            return;
        };
        let (item, kind) = self.items[*i].clone();
        let (shared, app) = (self.shared.clone(), self.app.clone());
        let (target, learn) = (self.target.clone(), self.settings.suggestions);
        std::thread::spawn(move || {
            let window = shared.window.load(Relaxed);
            let written = match &item.text {
                Some(text) => clipboard::write_text(window, text),
                None => {
                    let png = shared.store().image(&item.id);
                    png.map_err(|e| e.to_string())
                        .and_then(|png| clipboard::write_image(window, png))
                }
            };
            if let Err(error) = written {
                return eprintln!("Could not copy: {error}");
            }
            // Focus moves first: Windows only lets the focused app hand it over.
            let pasted = paste && clipboard::paste_into(target.window);
            app.update(|ui, _| ui.hide());
            if let (true, Some(app)) = (pasted && learn, target.app) {
                let learned = shared.store().pasted(&item.id, kind.id(), &app.id);
                if let Err(error) = learned {
                    eprintln!("Could not remember where it was pasted: {error}");
                }
            }
        });
    }

    pub fn toggle_pin(&mut self) {
        if let Some((item, _)) = self.current() {
            if let Err(error) = self.shared.store().toggle_pin(&item.id) {
                eprintln!("Could not pin: {error}");
            }
            self.refresh();
        }
    }

    pub fn remove(&mut self) {
        if let Some((item, _)) = self.current() {
            if let Err(error) = self.shared.store().remove(&item.id) {
                eprintln!("Could not delete: {error}");
            }
            self.refresh();
        }
    }

    pub fn select(&mut self, position: usize, tx: &mut Tx) {
        self.selected = position.min(self.results.len().saturating_sub(1));
        self.show_selected(tx);
    }

    pub fn set_filter(&mut self, filter: Filter, tx: &mut Tx) {
        self.close_panel();
        self.filter = filter;
        self.search_from_top(tx);
        tx.focus("search", false);
    }

    pub fn on_query(&mut self, tx: &mut Tx) {
        self.close_panel();
        self.search_from_top(tx);
    }

    /// Hears every key first, whatever has the focus.
    pub fn on_key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        if let Some(panel) = &self.panel {
            let close = event.key == Key::Escape && !panel.recording;
            if close {
                self.close_panel();
                tx.focus("search", false);
            }
            return close;
        }
        let ctrl = event.mods.ctrl && !event.mods.alt;
        match &event.key {
            Key::Down => self.select(self.selected + 1, tx),
            Key::Up => self.select(self.selected.saturating_sub(1), tx),
            Key::Tab => {
                let count = FILTERS.len();
                let step = if event.mods.shift { count - 1 } else { 1 };
                let at = FILTERS.iter().position(|f| *f == self.filter);
                self.set_filter(FILTERS[(at.unwrap_or(0) + step) % count], tx);
            }
            Key::Enter => self.paste(self.selected),
            Key::Escape => self.hide(),
            Key::Delete if ctrl => self.remove(),
            Key::Command('p') => self.toggle_pin(),
            Key::Command(digit @ '1'..='9') => self.paste(*digit as usize - '1' as usize),
            _ => return false,
        }
        true
    }

    // Settings

    pub fn toggle_panel(&mut self, tx: &mut Tx) {
        if self.panel.is_some() {
            self.close_panel();
            tx.focus("search", false);
            return;
        }
        self.panel = Some(Panel { autostart: autostart::is_on(), ..Panel::default() });
        let app = self.app.clone();
        std::thread::spawn(move || {
            let apps = target::open_apps();
            app.update(|ui, _| {
                if let Some(panel) = &mut ui.panel {
                    panel.open_apps = apps;
                }
            });
        });
    }

    fn close_panel(&mut self) {
        self.stop_recording();
        self.panel = None;
    }

    /// Changes a setting, asking first if that deletes anything.
    pub fn change(&mut self, change: impl FnOnce(&mut Settings), tx: &mut Tx) {
        let mut next = self.settings.clone();
        change(&mut next);
        let deleted = next.would_delete(self.items.iter().map(|(item, _)| item), now());
        let Some(panel) = &mut self.panel else { return };
        if deleted > 0 {
            panel.pending = Some((next, deleted));
        } else {
            self.save(next, tx);
        }
    }

    pub fn save(&mut self, next: Settings, tx: &mut Tx) {
        let saved = next.save(&self.dir.join("settings.json"));
        if let Some(panel) = &mut self.panel {
            panel.pending = None;
            panel.save_failed = saved.is_err();
        }
        if saved.is_err() {
            return;
        }
        let resized = self.settings.size != next.size;
        self.settings = next;
        self.apply();
        if resized {
            self.resize(tx);
            if let Some(corner) = window::place(false, self.settings.scale()) {
                self.app.set_position(corner);
            }
        }
    }

    pub fn set_autostart(&mut self, on: bool) {
        let changed = autostart::set(&self.dir, on);
        if let Some(panel) = &mut self.panel {
            panel.save_failed = changed.is_err();
            panel.autostart = autostart::is_on();
        }
        self.update_tray();
    }

    pub fn toggle_recording(&mut self, tx: &mut Tx) {
        let Some(panel) = &mut self.panel else { return };
        if panel.recording {
            return self.stop_recording();
        }
        panel.recording = true;
        panel.shortcut_failed = false;
        self.shortcut.suspend();
        tx.focus("recorder", false);
    }

    /// Without new keys, the current shortcut stays.
    pub fn stop_recording(&mut self) {
        if let Some(panel) = &mut self.panel
            && panel.recording
        {
            panel.recording = false;
            self.shortcut.resume();
        }
    }

    pub fn on_recorded(&mut self, input: &PhysicalInput, _: &mut Tx) -> bool {
        let Some(panel) = &mut self.panel else {
            return false;
        };
        let PhysicalInput::Key { key, mods, pressed: true, .. } = input else {
            return false;
        };
        if !panel.recording {
            return false;
        }
        if *key == rune::PhysicalKeyCode::Escape {
            self.stop_recording();
        } else if let Some(keys) = shortcut::pressed(*key, *mods) {
            panel.recording = false;
            panel.shortcut_failed = self.shortcut.change(keys).is_err();
            self.update_tray();
        }
        true
    }
}

pub fn row_key(id: &str) -> String {
    format!("row-{id}")
}
