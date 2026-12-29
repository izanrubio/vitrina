//! The history itself: what is kept, in which order, and where on disk.
//! Everything is written encrypted.

use crate::crypt;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Unpinned items kept before the oldest ones are dropped, unless changed.
const MAX_UNPINNED: usize = 500;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;

/// Pastes remembered per app. Past this, old habits fade so new ones can win.
const MAX_HABIT: u32 = 50;

/// How many times each kind of content was pasted into an app.
pub type Habit = HashMap<String, u32>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageInfo {
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// Hash of the content, so copying the same thing twice is one item.
    pub id: String,
    pub text: Option<String>,
    pub image: Option<ImageInfo>,
    pub pinned: bool,
    pub at: u64,
    /// Apps it was pasted into.
    #[serde(default)]
    pub pasted_in: Vec<String>,
}

pub struct Store {
    dir: PathBuf,
    items: Vec<Item>,
    habits: HashMap<String, Habit>,
    max_unpinned: usize,
    keep_days: u64,
}

/// Milliseconds since the epoch.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// FNV-1a: unlike std's hasher, the same in every version, as ids are saved.
pub fn content_id(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

impl Store {
    pub fn open(dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(dir.join("images"))?;
        let file = dir.join("history.dat");
        let items = match read(&file) {
            Ok(items) => items,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                // Keep an unreadable history aside instead of overwriting it.
                eprintln!("history.dat is unreadable: {error}");
                fs::rename(&file, dir.join("history.broken.dat"))?;
                Vec::new()
            }
            Err(error) => return Err(error),
        };
        let mut store = Self {
            items,
            // Only a convenience: if damaged, it starts learning again.
            habits: read(&dir.join("habits.dat")).unwrap_or_default(),
            dir,
            max_unpinned: MAX_UNPINNED,
            keep_days: 0,
        };
        store.encrypt_old_files()?;
        Ok(store)
    }

    /// Versions before encryption left plain files behind. They are deleted
    /// only once their encrypted copy is on disk.
    fn encrypt_old_files(&mut self) -> io::Result<()> {
        let old_history = self.dir.join("history.json");
        if !old_history.exists() {
            return Ok(());
        }
        if !self.dir.join("history.dat").exists() {
            let Ok(items) = serde_json::from_slice::<Vec<Item>>(&fs::read(&old_history)?) else {
                return fs::rename(&old_history, self.dir.join("history.broken.json"));
            };
            for item in items.iter().filter(|item| item.image.is_some()) {
                match fs::read(self.old_image_path(&item.id)) {
                    Ok(png) => self.save_image(&item.id, &png)?,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error),
                }
            }
            self.items = items;
            self.habits = fs::read(self.dir.join("habits.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default();
            self.save()?;
        }
        for item in self.items.iter().filter(|item| item.image.is_some()) {
            let _ = fs::remove_file(self.old_image_path(&item.id));
        }
        let _ = fs::remove_file(self.dir.join("habits.json"));
        // Last, as its presence is what says there is still work to do.
        fs::remove_file(old_history)
    }

    fn old_image_path(&self, id: &str) -> PathBuf {
        self.dir.join("images").join(format!("{id}.png"))
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn get(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    fn image_path(&self, id: &str) -> PathBuf {
        self.dir.join("images").join(format!("{id}.dat"))
    }

    pub fn has_image(&self, id: &str) -> bool {
        self.image_path(id).exists()
    }

    pub fn save_image(&self, id: &str, png: &[u8]) -> io::Result<()> {
        write(&self.image_path(id), png)
    }

    /// The PNG of an item in the history.
    pub fn image(&self, id: &str) -> io::Result<Vec<u8>> {
        let item = self.get(id).ok_or(io::ErrorKind::NotFound)?;
        Ok(crypt::decrypt(&fs::read(self.image_path(&item.id))?)?)
    }

    /// Puts an item on top. One already in the history moves up, keeping its
    /// pin and where it was pasted.
    pub fn add(&mut self, mut item: Item) -> io::Result<()> {
        if let Some(index) = self.items.iter().position(|old| old.id == item.id) {
            let old = self.items.remove(index);
            item.pinned |= old.pinned;
            item.pasted_in = old.pasted_in;
        }
        let now = item.at;
        self.items.insert(0, item);
        if self.prune(now)? {
            return Ok(());
        }
        self.save()
    }

    /// Zero days keeps items until the limit pushes them out.
    pub fn set_limits(&mut self, max_unpinned: usize, keep_days: u64) -> io::Result<()> {
        self.max_unpinned = max_unpinned;
        self.keep_days = keep_days;
        self.prune(now()).map(drop)
    }

    /// Drops what is over the limits, never pinned items. Says if anything was.
    pub fn prune(&mut self, now: u64) -> io::Result<bool> {
        let oldest = match self.keep_days {
            0 => 0,
            days => now.saturating_sub(days * DAY_MS),
        };
        let mut unpinned = 0;
        let keep: Vec<bool> = self
            .items
            .iter()
            .map(|item| {
                unpinned += usize::from(!item.pinned);
                item.pinned || (unpinned <= self.max_unpinned && item.at >= oldest)
            })
            .collect();
        if keep.iter().all(|keep| *keep) {
            return Ok(false);
        }
        let mut keep = keep.into_iter();
        self.retain(|_| keep.next().unwrap_or(true))?;
        Ok(true)
    }

    pub fn toggle_pin(&mut self, id: &str) -> io::Result<()> {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.pinned = !item.pinned;
        }
        self.save()
    }

    pub fn remove(&mut self, id: &str) -> io::Result<()> {
        self.retain(|item| item.id != id)
    }

    pub fn habit(&self, app: &str) -> Habit {
        self.habits.get(app).cloned().unwrap_or_default()
    }

    /// Learns that this item, of this kind, was wanted in this app.
    pub fn pasted(&mut self, id: &str, kind: &str, app: &str) -> io::Result<()> {
        let habit = self.habits.entry(app.into()).or_default();
        *habit.entry(kind.into()).or_default() += 1;
        if habit.values().sum::<u32>() > MAX_HABIT {
            habit.values_mut().for_each(|count| *count /= 2);
        }
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            if !item.pasted_in.iter().any(|known| known == app) {
                item.pasted_in.push(app.into());
            }
        }
        self.save()
    }

    /// Forgets everything that isn't pinned, and all it learned about apps.
    pub fn clear(&mut self) -> io::Result<()> {
        self.habits.clear();
        for item in &mut self.items {
            item.pasted_in.clear();
        }
        self.retain(|item| item.pinned)
    }

    fn retain(&mut self, mut keep: impl FnMut(&Item) -> bool) -> io::Result<()> {
        let (kept, dropped): (Vec<_>, Vec<_>) = self.items.drain(..).partition(|item| keep(item));
        self.items = kept;
        for item in dropped.iter().filter(|item| item.image.is_some()) {
            let _ = fs::remove_file(self.image_path(&item.id));
        }
        self.save()
    }

    fn save(&self) -> io::Result<()> {
        write(
            &self.dir.join("history.dat"),
            &serde_json::to_vec(&self.items)?,
        )?;
        write(
            &self.dir.join("habits.dat"),
            &serde_json::to_vec(&self.habits)?,
        )
    }
}

/// `InvalidData` means the file is there but makes no sense to this user.
fn read<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    let bytes = fs::read(path)?;
    let invalid = |error: String| io::Error::new(io::ErrorKind::InvalidData, error);
    let bytes = crypt::decrypt(&bytes).map_err(|e| invalid(e.to_string()))?;
    serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))
}

/// Encrypted, written aside and swapped in, so a crash can't leave half a file.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_extension("tmp");
    fs::write(&temp, crypt::encrypt(bytes)?)?;
    fs::rename(temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("vitrina-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Store::open(dir).unwrap()
    }

    fn text(text: &str) -> Item {
        Item {
            id: content_id(text.as_bytes()),
            text: Some(text.into()),
            image: None,
            pinned: false,
            at: 0,
            pasted_in: Vec::new(),
        }
    }

    fn texts(store: &Store) -> Vec<&str> {
        store
            .items()
            .iter()
            .filter_map(|item| item.text.as_deref())
            .collect()
    }

    #[test]
    fn copying_again_moves_the_item_up_and_keeps_its_pin() {
        let mut store = store("again");
        store.add(text("a")).unwrap();
        store.toggle_pin(&content_id(b"a")).unwrap();
        store.add(text("b")).unwrap();
        store.add(text("a")).unwrap();
        assert_eq!(texts(&store), ["a", "b"]);
        assert!(store.items()[0].pinned);
    }

    #[test]
    fn the_limit_drops_the_oldest_but_never_pinned_items() {
        let mut store = store("limit");
        store.add(text("pinned")).unwrap();
        store.toggle_pin(&content_id(b"pinned")).unwrap();
        for n in 0..=MAX_UNPINNED {
            store.add(text(&n.to_string())).unwrap();
        }
        assert_eq!(store.items().len(), MAX_UNPINNED + 1);
        assert!(store.get(&content_id(b"pinned")).is_some());
        assert!(store.get(&content_id(b"0")).is_none());
    }

    fn image(id: &str) -> Item {
        Item {
            id: id.into(),
            text: None,
            image: Some(ImageInfo {
                width: 1,
                height: 1,
            }),
            ..text("")
        }
    }

    #[test]
    fn history_survives_a_restart_and_clearing_deletes_images() {
        let mut store = store("disk");
        store.save_image("img", b"png").unwrap();
        store.add(image("img")).unwrap();
        let mut reopened = Store::open(store.dir.clone()).unwrap();
        assert_eq!(reopened.items(), store.items());
        assert_eq!(reopened.image("img").unwrap(), b"png");
        reopened.clear().unwrap();
        assert!(reopened.items().is_empty() && !reopened.has_image("img"));
    }

    #[test]
    fn lower_limits_and_age_drop_only_unpinned_items() {
        let mut store = store("limits");
        for (name, age) in [("pinned", 90), ("old", 40), ("week", 5), ("new", 0)] {
            let at = now() - age * DAY_MS;
            store.add(Item { at, ..text(name) }).unwrap();
        }
        store.toggle_pin(&content_id(b"pinned")).unwrap();
        store.set_limits(500, 30).unwrap();
        assert_eq!(texts(&store), ["new", "week", "pinned"]);
        store.set_limits(1, 0).unwrap();
        assert_eq!(texts(&store), ["new", "pinned"]);
        assert_eq!(Store::open(store.dir.clone()).unwrap().items().len(), 2);
    }

    #[test]
    fn nothing_readable_is_left_on_disk() {
        let mut store = store("secret");
        store.save_image("img", b"SECRET").unwrap();
        store.add(image("img")).unwrap();
        store.add(text("SECRET")).unwrap();
        for dir in [store.dir.clone(), store.dir.join("images")] {
            for file in fs::read_dir(dir)
                .unwrap()
                .map(|entry| entry.unwrap().path())
            {
                if file.is_file() {
                    let bytes = fs::read(&file).unwrap();
                    assert!(!bytes.windows(6).any(|part| part == b"SECRET"), "{file:?}");
                }
            }
        }
    }

    #[test]
    fn pastes_are_learned_kept_and_forgotten_on_clear() {
        let mut store = store("habits");
        let id = content_id(b"a");
        store.add(text("a")).unwrap();
        store.toggle_pin(&id).unwrap();
        store.pasted(&id, "text", "code").unwrap();
        store.pasted(&id, "text", "code").unwrap();
        store.add(text("a")).unwrap();
        let mut store = Store::open(store.dir.clone()).unwrap();
        assert_eq!(store.habit("code")["text"], 2);
        assert_eq!(store.get(&id).unwrap().pasted_in, ["code"]);
        store.clear().unwrap();
        assert!(store.habit("code").is_empty());
        assert!(store.get(&id).unwrap().pasted_in.is_empty());
    }

    #[test]
    fn files_from_before_encryption_are_converted_and_deleted() {
        let store = store("upgrade");
        let dir = store.dir.clone();
        let old = br#"[{"id":"1","text":"a","image":null,"pinned":true,"at":5},
            {"id":"2","text":null,"image":{"width":1,"height":1,"path":"x"},"pinned":false,"at":4}]"#;
        fs::write(dir.join("history.json"), old).unwrap();
        fs::write(dir.join("habits.json"), br#"{"code":{"text":3}}"#).unwrap();
        fs::write(store.old_image_path("2"), b"png").unwrap();
        for _ in 0..2 {
            let store = Store::open(dir.clone()).unwrap();
            assert_eq!(texts(&store), ["a"]);
            assert!(store.items()[0].pinned);
            assert_eq!(store.image("2").unwrap(), b"png");
            assert_eq!(store.habit("code")["text"], 3);
        }
        assert!(!dir.join("history.json").exists() && !dir.join("habits.json").exists());
        assert!(!store.old_image_path("2").exists());
    }

    #[test]
    fn an_unreadable_history_is_set_aside() {
        let store = store("broken");
        fs::write(store.dir.join("history.dat"), b"nope").unwrap();
        assert!(Store::open(store.dir.clone()).unwrap().items().is_empty());
        assert!(store.dir.join("history.broken.dat").exists());
    }
}
