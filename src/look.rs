//! Colors, letters and pictures shared by the whole window.

use crate::items::Kind;
use rune::{Color, Cursor, El, Family, Icon, TextStyle, Tx, el, icon, row};

#[derive(Clone, Copy)]
pub struct Look {
    pub dark: bool,
    pub glow: Glow,
    pub bg: Color,
    pub text: Color,
    pub muted: Color,
    pub line: Color,
    pub tile: Color,
    pub shine: Color,
    pub accent: Color,
    pub accent_soft: Color,
}

/// How much light there is, and its color unless it follows the content.
#[derive(Clone, Copy)]
pub struct Glow {
    pub strength: f32,
    pub fixed: Option<Color>,
}

impl Look {
    pub fn new(dark: bool, glow: Glow) -> Self {
        let pick = |light, in_dark| Color::srgba(if dark { in_dark } else { light });
        Self {
            dark,
            glow,
            bg: pick(0xf8f7fda8, 0x0d0b18bd),
            text: pick(0x1b1a22ff, 0xf3f2f8ff),
            muted: pick(0x5f5d6dff, 0xa3a1b3ff),
            line: pick(0x00000017, 0xffffff17),
            tile: pick(0xffffff99, 0xffffff11),
            shine: pick(0xfffffff2, 0xffffff33),
            accent: pick(0x6442f0ff, 0xa78bffff),
            accent_soft: pick(0x6442f021, 0x8c6eff33),
        }
    }

    /// What an item glows like; colors glow like themselves.
    pub fn glow_of(&self, kind: Kind, text: Option<&str>) -> Color {
        self.glow.fixed.unwrap_or_else(|| {
            Color::srgb(match kind {
                Kind::Text => 0x8f6bff,
                Kind::Link => 0x2fa4ff,
                Kind::Code => 0x22dba0,
                Kind::Image => 0xff5fae,
                Kind::Color => return text.and_then(parse_color).unwrap_or(self.accent),
            })
        })
    }

    /// The edge of a piece of glass, catching light from above.
    pub fn glass(&self, shape: El) -> El {
        shape.border_gradient(1.0, self.shine, self.line)
    }

    /// The keys to press, as small caps.
    pub fn key_cap(&self, name: impl Into<String>, size: f32) -> El {
        row()
            .center()
            .min_w(19.0)
            .px(5.0)
            .py(1.0)
            .radius(5.0)
            .fill(self.tile)
            .child(rune::text(name.into()).font(sans(size)).color(self.muted))
    }
}

/// Any color CSS understands.
pub fn parse_color(text: &str) -> Option<Color> {
    let color = csscolorparser::parse(text.trim()).ok()?;
    let [r, g, b, a] = color.to_rgba8();
    Some(Color::srgba_u8(r, g, b, a))
}

pub const fn sans(size: f32) -> TextStyle {
    TextStyle::new(size, 400.0)
}

pub const fn bold(size: f32) -> TextStyle {
    TextStyle::new(size, 600.0)
}

pub const fn mono(size: f32) -> TextStyle {
    sans(size).family(Family::Mono)
}

/// Something to press. `name` is what screen readers and the tooltip say.
pub fn button(
    key: impl Into<String>,
    name: &str,
    press: impl Fn(&mut crate::ui::Ui, &mut Tx) + 'static,
) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(name)
        .focusable(true)
        .center()
        .cursor(Cursor::Pointer)
        .on_press(press)
}

pub fn line(look: &Look) -> El {
    el().h(1.0).w_full().fill(look.line)
}

pub fn picture(of: &'static Icon, size: f32, color: Color) -> El {
    icon(of, size).color(color)
}

/// Icons from Lucide (ISC license), https://lucide.dev
macro_rules! lucide {
    ($($name:ident = $body:literal;)*) => {$(
        pub static $name: Icon = Icon::svg(
            stringify!($name),
            concat!(
                r#"<svg viewBox="0 0 24 24"><g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
                $body,
                "</g></svg>"
            ),
        );
    )*};
}

lucide! {
    TYPE = r#"<path d="M12 4v16"/><path d="M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2"/><path d="M9 20h6"/>"#;
    LINK = r#"<path d="M9 17H7A5 5 0 0 1 7 7h2"/><path d="M15 7h2a5 5 0 1 1 0 10h-2"/><path d="M8 12h8"/>"#;
    CODE = r#"<path d="m18 16 4-4-4-4"/><path d="m6 8-4 4 4 4"/><path d="m14.5 4-5 16"/>"#;
    PIN = r#"<path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/>"#;
    PIN_OFF = r#"<path d="M12 17v5"/><path d="M15 9.34V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H7.89"/><path d="m2 2 20 20"/><path d="M9 9v1.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h11"/>"#;
    SEARCH = r#"<path d="m21 21-4.34-4.34"/><circle cx="11" cy="11" r="8"/>"#;
    SETTINGS = r#"<path d="M14 17H5"/><path d="M19 7h-9"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/>"#;
    TRASH = r#"<path d="M10 11v6"/><path d="M14 11v6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M3 6h18"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#;
    COPY = r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#;
    EYE_OFF = r#"<path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.8 10.8 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/>"#;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_of_writing_a_color_is_understood() {
        for text in [
            "#7C5CFF",
            "#7c5cff80",
            "rgb(124 92 255 / 50%)",
            "hsl(252deg 100% 68%)",
            "oklch(0.65 0.2 290)",
        ] {
            assert!(parse_color(text).is_some(), "{text}");
        }
        assert_eq!(parse_color("#7C5CFF"), Some(Color::srgb(0x7c5cff)));
    }
}
