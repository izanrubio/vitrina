//! What people can adjust, kept in `settings.json`.

use crate::{store::Item, target::App};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// Words rather than enums, so a file from a newer version still loads.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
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
    /// Damaged or missing settings fall back to the defaults.
    pub fn load(file: &Path) -> Self {
        let bytes = fs::read(file).ok();
        bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        fs::write(file, serde_json::to_vec_pretty(self)?)
    }

    pub fn spanish(&self) -> bool {
        const SPANISH: u16 = 0x0a;
        match self.language.as_str() {
            "es" => true,
            "en" => false,
            _ => unsafe { GetUserDefaultUILanguage() & 0x3ff == SPANISH },
        }
    }

    /// How much bigger than normal everything is.
    pub fn scale(&self) -> f32 {
        match self.size.as_str() {
            "small" => 0.88,
            "large" => 1.2,
            _ => 1.0,
        }
    }

    pub fn excludes(&self, app: &App) -> bool {
        self.excluded.iter().any(|other| other.id == app.id)
    }

    /// Excluded apps first, then the open ones, each once.
    pub fn app_choices(&self, open: &[App]) -> Vec<App> {
        let open = open.iter().filter(|app| !self.excludes(app));
        self.excluded.iter().chain(open).cloned().collect()
    }

    /// How many items these limits would delete. The store applies the same rule.
    pub fn would_delete<'a>(&self, items: impl Iterator<Item = &'a Item>, now: u64) -> usize {
        let oldest = crate::store::oldest_kept(self.keep_days, now);
        items
            .filter(|item| !item.pinned)
            .enumerate()
            .filter(|(i, item)| *i >= self.max_items || item.at < oldest)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::tests::item;

    #[test]
    fn new_limits_announce_what_they_would_delete_never_counting_pinned_items() {
        const DAY: u64 = 86_400_000;
        let now = 100 * DAY;
        let mut items =
            [0, 1, 10, 40, 100].map(|age| Item { at: now - age * DAY, ..item(Some("x")) });
        items[4].pinned = true;
        for (max_items, keep_days, deleted) in [(500, 0, 0), (3, 0, 1), (500, 7, 2), (1, 7, 3)] {
            let settings = Settings { max_items, keep_days, ..Settings::default() };
            assert_eq!(settings.would_delete(items.iter(), now), deleted);
        }
    }

    #[test]
    fn an_excluded_app_stays_listed_when_closed_and_only_once_when_open() {
        let [bank, chat] = ["bank", "chat"].map(|id| App { id: id.into(), name: id.into() });
        let settings = Settings { excluded: vec![bank.clone()], ..Settings::default() };
        let ids = |open: &[App]| settings.app_choices(open).into_iter().map(|app| app.id);
        assert!(ids(std::slice::from_ref(&chat)).eq(["bank", "chat"]));
        assert!(ids(&[bank, chat]).eq(["bank", "chat"]));
    }
}
