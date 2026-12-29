//! The history itself: what is kept, in which order, and where on disk.

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io, path::PathBuf};

/// Unpinned items kept before the oldest ones are dropped.
const MAX_UNPINNED: usize = 500;

/// Pastes remembered per app. Past this, old habits fade so new ones can win.
const MAX_HABIT: u32 = 50;

/// How many times each kind of content was pasted into an app.
pub type Habit = HashMap<String, u32>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageInfo {
    pub width: usize,
    pub height: usize,
    pub path: PathBuf,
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
        let file = dir.join("history.json");
        let items = match fs::read(&file) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(items) => items,
                Err(error) => {
                    // Keep an unreadable history aside instead of overwriting it.
                    eprintln!("history.json is unreadable: {error}");
                    fs::rename(&file, dir.join("history.broken.json"))?;
                    Vec::new()
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        // Only a convenience: if it is missing or damaged, start learning again.
        let habits = fs::read(dir.join("habits.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Ok(Self { dir, items, habits })
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn get(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    pub fn image_path(&self, id: &str) -> PathBuf {
        self.dir.join("images").join(format!("{id}.png"))
    }

    /// Puts an item on top. One already in the history moves up, keeping its
    /// pin and where it was pasted.
    pub fn add(&mut self, mut item: Item) -> io::Result<()> {
        if let Some(index) = self.items.iter().position(|old| old.id == item.id) {
            let old = self.items.remove(index);
            item.pinned |= old.pinned;
            item.pasted_in = old.pasted_in;
        }
        self.items.insert(0, item);
        let mut unpinned = 0;
        self.retain(|item| {
            unpinned += usize::from(!item.pinned);
            item.pinned || unpinned <= MAX_UNPINNED
        })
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
        for image in dropped.into_iter().filter_map(|item| item.image) {
            let _ = fs::remove_file(image.path);
        }
        self.save()
    }

    /// Written aside and swapped in, so a crash can't leave half a file.
    fn save(&self) -> io::Result<()> {
        self.replace("history.json", serde_json::to_vec(&self.items)?)?;
        self.replace("habits.json", serde_json::to_vec(&self.habits)?)
    }

    fn replace(&self, name: &str, bytes: Vec<u8>) -> io::Result<()> {
        let temp = self.dir.join(format!("{name}.tmp"));
        fs::write(&temp, bytes)?;
        fs::rename(temp, self.dir.join(name))
    }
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

    #[test]
    fn history_survives_a_restart_and_clearing_deletes_images() {
        let mut store = store("disk");
        let path = store.image_path("img");
        fs::write(&path, b"png").unwrap();
        let image = ImageInfo {
            width: 1,
            height: 1,
            path: path.clone(),
        };
        store
            .add(Item {
                id: "img".into(),
                text: None,
                image: Some(image),
                ..text("")
            })
            .unwrap();
        let mut reopened = Store::open(store.dir.clone()).unwrap();
        assert_eq!(reopened.items(), store.items());
        reopened.clear().unwrap();
        assert!(reopened.items().is_empty() && !path.exists());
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
    fn a_history_from_the_first_version_still_opens() {
        let store = store("upgrade");
        let old = br#"[{"id":"1","text":"a","image":null,"pinned":true,"at":5}]"#;
        fs::write(store.dir.join("history.json"), old).unwrap();
        assert_eq!(texts(&Store::open(store.dir.clone()).unwrap()), ["a"]);
    }

    #[test]
    fn an_unreadable_history_is_set_aside() {
        let store = store("broken");
        fs::write(store.dir.join("history.json"), b"{nope").unwrap();
        assert!(Store::open(store.dir.clone()).unwrap().items().is_empty());
        assert!(store.dir.join("history.broken.json").exists());
    }
}
