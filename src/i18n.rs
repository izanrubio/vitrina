//! Everything Vitrina says, in English and Spanish.

pub struct Texts {
    spanish: bool,
    pub search: &'static str,
    pub all: &'static str,
    pub pinned: &'static str,
    pub text: &'static str,
    pub link: &'static str,
    pub code: &'static str,
    pub color: &'static str,
    pub image: &'static str,
    pub empty: &'static str,
    pub no_results: &'static str,
    pub paste: &'static str,
    pub copy: &'static str,
    pub pin: &'static str,
    pub unpin: &'static str,
    pub remove: &'static str,
    pub remove_key: &'static str,
    pub recent: &'static str,
    pub settings: &'static str,
    pub appearance: &'static str,
    pub behavior: &'static str,
    pub history: &'static str,
    pub theme: &'static str,
    pub auto: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub glow: &'static str,
    pub off: &'static str,
    pub soft: &'static str,
    pub vivid: &'static str,
    pub glow_color: &'static str,
    pub glow_by_content: &'static str,
    pub size: &'static str,
    pub small: &'static str,
    pub normal: &'static str,
    pub large: &'static str,
    pub language: &'static str,
    pub opens_at: &'static str,
    pub center: &'static str,
    pub cursor: &'static str,
    pub paste_with: &'static str,
    pub double_click: &'static str,
    pub single_click: &'static str,
    pub suggestions: &'static str,
    pub suggestions_hint: &'static str,
    pub autostart: &'static str,
    pub max_items: &'static str,
    pub max_items_hint: &'static str,
    pub keep_for: &'static str,
    pub never: &'static str,
    pub privacy: &'static str,
    pub excluded: &'static str,
    pub excluded_hint: &'static str,
    pub cancel: &'static str,
    pub save_failed: &'static str,
    pub shortcut: &'static str,
    pub shortcut_hint: &'static str,
    pub press_keys: &'static str,
    pub shortcut_failed: &'static str,
    pub shortcut_taken: &'static str,
    pub characters: &'static str,
    pub open: &'static str,
    pub pause: &'static str,
    pub clear: &'static str,
    pub quit: &'static str,
}

pub static ENGLISH: Texts = Texts {
    spanish: false,
    search: "Search your clipboard…",
    all: "All",
    pinned: "Pinned",
    text: "Text",
    link: "Links",
    code: "Code",
    color: "Colors",
    image: "Images",
    empty: "Copy something and it will show up here",
    no_results: "Nothing matches your search",
    paste: "Paste",
    copy: "Copy",
    pin: "Pin",
    unpin: "Unpin",
    remove: "Delete",
    remove_key: "Ctrl+Del",
    recent: "Recent",
    settings: "Settings",
    appearance: "Appearance",
    behavior: "Behavior",
    history: "History",
    theme: "Theme",
    auto: "Automatic",
    light: "Light",
    dark: "Dark",
    glow: "Glow",
    off: "Off",
    soft: "Soft",
    vivid: "Vivid",
    glow_color: "Glow color",
    glow_by_content: "Follows what is selected",
    size: "Size",
    small: "Small",
    normal: "Normal",
    large: "Large",
    language: "Language",
    opens_at: "Opens",
    center: "In the center",
    cursor: "By the pointer",
    paste_with: "Paste with the mouse",
    double_click: "Double click",
    single_click: "Single click",
    suggestions: "Suggest by app",
    suggestions_hint: "Puts what suits the app you are in near the top",
    autostart: "Start with Windows",
    max_items: "Items to keep",
    max_items_hint: "Pinned items don't count and are never deleted",
    keep_for: "Delete automatically",
    never: "Never",
    privacy: "Privacy",
    excluded: "Never record from",
    excluded_hint: "Click an app and nothing you copy in it will be saved. Open it first if it isn't listed",
    cancel: "Cancel",
    save_failed: "The change could not be saved",
    shortcut: "Shortcut to open Vitrina",
    shortcut_hint: "Click it and press the keys you want",
    press_keys: "Press the keys… (Esc cancels)",
    shortcut_failed: "Windows or another app already uses those keys, so nothing changed",
    shortcut_taken: "Another app is using this shortcut. Choose a different one",
    characters: "characters",
    open: "Open",
    pause: "Pause capture",
    clear: "Clear history (keeps pinned)",
    quit: "Quit",
};

pub static SPANISH: Texts = Texts {
    spanish: true,
    search: "Busca en tu portapapeles…",
    all: "Todo",
    pinned: "Fijados",
    text: "Texto",
    link: "Enlaces",
    code: "Código",
    color: "Colores",
    image: "Imágenes",
    empty: "Copia algo y aparecerá aquí",
    no_results: "No hay nada que coincida",
    paste: "Pegar",
    copy: "Copiar",
    pin: "Fijar",
    unpin: "Desfijar",
    remove: "Eliminar",
    remove_key: "Ctrl+Supr",
    recent: "Recientes",
    settings: "Ajustes",
    appearance: "Aspecto",
    behavior: "Comportamiento",
    history: "Historial",
    theme: "Tema",
    auto: "Automático",
    light: "Claro",
    dark: "Oscuro",
    glow: "Brillo",
    off: "Sin brillo",
    soft: "Suave",
    vivid: "Intenso",
    glow_color: "Color del brillo",
    glow_by_content: "Según lo seleccionado",
    size: "Tamaño",
    small: "Pequeño",
    normal: "Normal",
    large: "Grande",
    language: "Idioma",
    opens_at: "Se abre",
    center: "En el centro",
    cursor: "Junto al ratón",
    paste_with: "Pegar con el ratón",
    double_click: "Doble clic",
    single_click: "Un clic",
    suggestions: "Sugerencias por app",
    suggestions_hint: "Pone arriba lo que encaja con la app en la que estás",
    autostart: "Iniciar con Windows",
    max_items: "Elementos que guarda",
    max_items_hint: "Los fijados no cuentan y nunca se borran solos",
    keep_for: "Borrar automáticamente",
    never: "Nunca",
    privacy: "Privacidad",
    excluded: "No guardar nada de",
    excluded_hint: "Pulsa una app y no se guardará lo que copies en ella. Si no aparece, ábrela primero",
    cancel: "Cancelar",
    save_failed: "No se ha podido guardar el cambio",
    shortcut: "Atajo para abrir Vitrina",
    shortcut_hint: "Haz clic y pulsa las teclas que quieras",
    press_keys: "Pulsa las teclas… (Esc cancela)",
    shortcut_failed: "Windows u otra app ya usa esas teclas, así que no ha cambiado nada",
    shortcut_taken: "Otra app está usando este atajo. Elige uno distinto",
    characters: "caracteres",
    open: "Abrir",
    pause: "Pausar la captura",
    clear: "Vaciar historial (conserva los fijados)",
    quit: "Salir",
};

impl Texts {
    fn pick(&self, english: String, spanish: String) -> String {
        if self.spanish { spanish } else { english }
    }

    pub fn for_app(&self, app: &str) -> String {
        self.pick(format!("For {app}"), format!("Para {app}"))
    }

    pub fn days(&self, days: u64) -> String {
        let s = if days == 1 { "" } else { "s" };
        self.pick(format!("After {days} day{s}"), format!("Tras {days} día{s}"))
    }

    pub fn confirm_delete(&self, items: usize) -> String {
        let s = if items == 1 { "" } else { "s" };
        let verb = if items == 1 { "borrará" } else { "borrarán" };
        self.pick(
            format!("This deletes {items} item{s} now."),
            format!("Se {verb} {items} elemento{s} ahora."),
        )
    }

    /// How long ago something happened, in minutes, hours or days.
    pub fn ago(&self, at: u64, now: u64) -> String {
        let minutes = (now.saturating_sub(at) + 30_000) / 60_000;
        let (hours, days) = ((minutes + 30) / 60, (minutes + 720) / 1440);
        match minutes {
            0 => self.pick("just now".into(), "ahora".into()),
            1..60 => self.pick(format!("{minutes} min ago"), format!("hace {minutes} min")),
            60..1440 => self.pick(format!("{hours} h ago"), format!("hace {hours} h")),
            _ if days == 1 => self.pick("yesterday".into(), "ayer".into()),
            _ => self.pick(format!("{days} days ago"), format!("hace {days} días")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_reads_naturally() {
        const MINUTE: u64 = 60_000;
        for (minutes, text) in [
            (0, "ahora"),
            (5, "hace 5 min"),
            (90, "hace 2 h"),
            (1500, "ayer"),
            (4320, "hace 3 días"),
        ] {
            assert_eq!(SPANISH.ago(0, minutes * MINUTE), text);
        }
        // A clock set back must not break anything.
        assert_eq!(ENGLISH.ago(MINUTE, 0), "just now");
    }
}
