//! The icon next to the clock, which is how to reach Vitrina without keys.

use crate::{autostart, i18n::Texts, ui::Ui};
use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

pub fn menu(texts: &Texts, keys: &str, paused: bool) -> Vec<TrayItem> {
    let mut open = TrayItem::action("open", texts.open);
    if let Ok(shortcut) = keys.parse() {
        open = open.key_equivalent(shortcut);
    }
    vec![
        open,
        TrayItem::Separator,
        TrayItem::check("pause", texts.pause, paused),
        TrayItem::check("autostart", texts.autostart, autostart::is_on()),
        TrayItem::action("clear", texts.clear),
        TrayItem::Separator,
        TrayItem::action("quit", texts.quit),
    ]
}

pub fn build(app: AppHandle<Ui>, menu: Vec<TrayItem>) -> Option<Tray> {
    let small = TrayIcon::from_png(include_bytes!("../icons/32x32.png"));
    let large = TrayIcon::from_png(include_bytes!("../icons/64x64.png"));
    let icon = small.and_then(|small| Ok(small.with_representation(large?)));
    let tray = icon.and_then(|icon| {
        let spec = TraySpec::new(crate::ID, crate::NAME, icon).tooltip(crate::NAME).menu(menu);
        Tray::new(spec, move |event| match event {
            TrayEvent::Activate { .. } => app.update(Ui::toggle),
            TrayEvent::Menu(id) => app.update(move |ui, tx| ui.on_tray(&id, tx)),
            _ => {}
        })
    });
    tray.inspect_err(|error| eprintln!("No tray icon: {error}")).ok()
}
