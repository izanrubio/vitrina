//! Sample history, for design work and pictures without anyone's clipboard.

use crate::{
    store::{ImageInfo, Item, Store, content_id, now},
    target::{App, Target},
    ui::Ui,
};
use std::path::PathBuf;

pub fn wanted() -> bool {
    std::env::args().any(|arg| arg == "--demo")
}

/// A folder of its own, filled anew each time.
pub fn fill_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("vitrina-demo");
    let _ = std::fs::remove_dir_all(&dir);
    let mut store = Store::open(dir.clone()).expect("a demo folder");
    let picture = picture();
    store.save_image("picture", &picture).expect("a demo picture");
    let code = "export function debounce(fn, ms = 200) {\n  let timer;\n  return (...args) => {\n    clearTimeout(timer);\n    timer = setTimeout(() => fn(...args), ms);\n  };\n}";
    let texts = [
        Some("#7C5CFF"),
        Some("https://github.com/anomalyco/rune"),
        None,
        Some(code),
        Some("Calle Mayor 12, 3.º B, 28013 Madrid"),
        Some("Nos vemos el jueves a las 10:30. Llevo yo la presentación."),
        Some("hsl(162 72% 46%)"),
        Some("SELECT name, total FROM orders WHERE total >= 100 && paid = 1;"),
        Some("https://www.rust-lang.org/learn"),
    ];
    for (i, text) in texts.into_iter().enumerate().rev() {
        let item = Item {
            id: text.map_or("picture".into(), |text| content_id(text.as_bytes())),
            text: text.map(Into::into),
            image: text.is_none().then_some(ImageInfo { width: 960, height: 540 }),
            pinned: i == 4,
            at: now() - (i * i) as u64 * 9 * 60_000,
            pasted_in: Vec::new(),
        };
        store.add(item).expect("a demo item");
    }
    dir
}

fn picture() -> Vec<u8> {
    let image = image::RgbImage::from_fn(960, 540, |x, y| {
        let t = (x + y) as f32 / 1500.0;
        let mix = |a: f32, b: f32| (a + (b - a) * t) as u8;
        image::Rgb([mix(255.0, 59.0), mix(138.0, 91.0), mix(92.0, 255.0)])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png).expect("a PNG");
    png.into_inner()
}

/// Opens as if from an editor. More arguments show other states.
pub fn start(ui: &mut Ui, tx: &mut rune::Tx) {
    let app = App { id: "code".into(), name: "Visual Studio Code".into() };
    ui.show_for(Target { window: 0, app: Some(app) }, tx);
    for arg in std::env::args() {
        match arg.split_once('=') {
            Some(("--select", n)) => ui.select(n.parse().unwrap_or(0), tx),
            Some(("--theme", theme)) => ui.settings.theme = theme.into(),
            Some(("--glow", glow)) => ui.settings.glow = glow.into(),
            Some(("--language", language)) => ui.settings.language = language.into(),
            _ if arg == "--panel" => ui.toggle_panel(tx),
            _ => {}
        }
    }
    ui.refresh();
}
