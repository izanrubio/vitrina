//! The global shortcut that opens Vitrina, and remembering the chosen one.

use crate::ui::Ui;
use rune::{AppHandle, Mods, PhysicalKeyCode, Shortcut, ShortcutId};
use std::{fs, io, path::PathBuf};

const DEFAULT: &str = "Alt+KeyV";

pub struct Chosen {
    /// As it is saved: `Control+Shift+KeyV`.
    pub keys: String,
    file: PathBuf,
    app: AppHandle<Ui>,
    id: Option<ShortcutId>,
}

impl Chosen {
    pub fn load(file: PathBuf, app: AppHandle<Ui>) -> Self {
        let keys = fs::read_to_string(&file).unwrap_or_else(|_| DEFAULT.into());
        Self { keys: keys.trim().into(), file, app, id: None }
    }

    /// False when another app got hold of the shortcut first.
    pub fn is_active(&self) -> bool {
        self.id.is_some()
    }

    fn take(&self, keys: &str) -> io::Result<ShortcutId> {
        let shortcut: Shortcut = keys.parse().map_err(io::Error::other)?;
        self.app.register_shortcut(shortcut, Ui::toggle).map_err(io::Error::other)
    }

    /// Lets go of it while a new one is being pressed, so that pressing the
    /// current one doesn't close the window.
    pub fn suspend(&mut self) {
        if let Some(id) = self.id.take() {
            let _ = self.app.unregister_shortcut(id);
        }
    }

    /// Takes the chosen shortcut again. If another app owns it, the tray icon
    /// still opens Vitrina.
    pub fn resume(&mut self) {
        if self.id.is_none() {
            let taken = self.take(&self.keys);
            self.id = taken
                .inspect_err(|error| eprintln!("{} is not available: {error}", self.keys))
                .ok();
        }
    }

    /// Switches to `keys`, or keeps the current shortcut if they can't be used.
    pub fn change(&mut self, keys: String) -> io::Result<()> {
        self.suspend();
        let result = self.take(&keys).and_then(|id| {
            self.id = Some(id);
            fs::write(&self.file, &keys)
        });
        match result {
            Ok(()) => self.keys = keys,
            Err(_) => {
                self.suspend();
                self.resume();
            }
        }
        result
    }
}

/// The shortcut being pressed, or none if it isn't one yet. Plain keys and
/// Shift alone would get in the way of typing, so only function keys may go
/// without Ctrl, Alt or Win.
pub fn pressed(key: PhysicalKeyCode, mods: Mods) -> Option<String> {
    let key = format!("{key:?}");
    let digits = |rest: &str| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit());
    let function = key.strip_prefix('F').is_some_and(digits);
    let usable = function
        || key.starts_with("Key")
        || key.strip_prefix("Digit").is_some_and(digits)
        || key.starts_with("Arrow")
        || ["Space", "Backquote", "Insert", "Home", "End", "PageUp", "PageDown"]
            .contains(&&key[..]);
    if !usable || !(function || mods.ctrl || mods.alt || mods.logo) {
        return None;
    }
    let held =
        [(mods.ctrl, "Control"), (mods.alt, "Alt"), (mods.shift, "Shift"), (mods.logo, "Super")];
    let held = held.iter().filter(|(on, _)| *on).map(|(_, name)| *name);
    Some(held.chain([&key[..]]).collect::<Vec<_>>().join("+"))
}

/// The keys as they read on the keyboard: `Alt+KeyV` becomes `Alt`, `V`.
pub fn key_names(shortcut: &str) -> Vec<&str> {
    let name = |key| match key {
        "Control" => "Ctrl",
        "Super" => "Win",
        "Backquote" => "`",
        "ArrowUp" => "↑",
        "ArrowDown" => "↓",
        "ArrowLeft" => "←",
        "ArrowRight" => "→",
        key => key.strip_prefix("Key").or(key.strip_prefix("Digit")).unwrap_or(key),
    };
    shortcut.split('+').map(name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinations_are_read_and_incomplete_or_typing_keys_are_not() {
        let [none, ctrl, alt, shift] = [0, 1, 2, 3].map(|held| Mods {
            ctrl: held == 1,
            alt: held == 2,
            shift: held == 3,
            ..Mods::default()
        });
        let ctrl_shift = Mods { shift: true, ..ctrl };
        use PhysicalKeyCode as Key;
        for (key, mods, keys) in [
            (Key::KeyV, alt, Some("Alt+KeyV")),
            (Key::Space, ctrl_shift, Some("Control+Shift+Space")),
            (Key::F8, none, Some("F8")),
            (Key::ArrowUp, ctrl, Some("Control+ArrowUp")),
            (Key::ControlLeft, ctrl, None),
            (Key::KeyV, none, None),
            (Key::KeyV, shift, None),
            (Key::Tab, alt, None),
        ] {
            assert_eq!(pressed(key, mods).as_deref(), keys);
            // What is saved has to be understood when it is read back.
            assert!(keys.is_none_or(|keys| keys.parse::<Shortcut>().is_ok()));
        }
    }

    #[test]
    fn shortcuts_are_shown_with_the_names_on_the_keys() {
        assert_eq!(key_names("Control+Shift+KeyV"), ["Ctrl", "Shift", "V"]);
        assert_eq!(key_names("Super+Digit1"), ["Win", "1"]);
    }
}
