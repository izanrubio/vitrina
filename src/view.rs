//! The window: search, filters, the list and what is selected.

use crate::{
    items::{FILTERS, Filter, Kind, start_of},
    look::{self, Glow, Look, bold, button, line, mono, picture, sans},
    panel,
    store::{Item, now},
    ui::{Row, Ui, row_key},
    window,
};
use rune::{Color, Cx, El, ScrollSpec, Shadow, SurfaceFit, col, el, row, text, text_input};
use std::{borrow::Cow, f32::consts::PI};

const LIST_WIDTH: f32 = 340.0;
/// Laying out a whole book to show its first page would be slow.
const MAX_PREVIEW: usize = 20_000;

pub fn view(ui: &Ui, cx: &mut Cx<Ui>) -> El {
    cx.zoom(ui.settings.scale());
    cx.keyboard_focus_only();
    let dark = match ui.settings.theme.as_str() {
        "light" => false,
        "dark" => true,
        _ => cx.system_dark(),
    };
    let fixed = ui.settings.glow_color.as_deref();
    let look = Look::new(
        dark,
        Glow {
            strength: match ui.settings.glow.as_str() {
                "off" => 0.0,
                "soft" => 0.5,
                _ => 1.0,
            },
            fixed: fixed.and_then(look::parse_color),
        },
    );
    let glow = match ui.current() {
        Some((item, kind)) => look.glow_of(*kind, item.text.as_deref()),
        None => look.glow_of(Kind::Text, None),
    };
    let scale = cx.env().scale;
    let body = match (&ui.panel, ui.current()) {
        (Some(open), _) => panel::view(ui, open, &look),
        (None, Some((item, kind))) => row()
            .key("body")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(list(ui, look, scale))
            .child(el().w(1.0).h_full().fill(look.line))
            .child(selected(ui, item, *kind, &look, scale)),
        (None, None) => empty(ui, &look),
    };
    let content = col()
        .size(window::SIZE.0, window::SIZE.1)
        .absolute(0.0, 0.0)
        .child(header(ui, &look))
        .child(filters(ui, &look))
        .child(line(&look))
        .child(body);
    // Without acrylic, what is behind would make this hard to read.
    let glassy = cx.window_backdrop().is_active();
    let bg = if glassy { look.bg } else { look.bg.alpha(0.96) };
    let edge = look.line.mix(glow, 0.28 * look.glow.strength);
    lights(glow, &look)
        .into_iter()
        .fold(el().w_full().h_full().fill(bg), El::child)
        .child(content)
        .child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(8.0)
                .border_gradient(1.0, look.shine, edge),
        )
}

/// Light behind the glass, in the color of what is selected.
fn lights(glow: Color, look: &Look) -> Vec<El> {
    if look.glow.strength == 0.0 {
        return Vec::new();
    }
    let (width, height) = window::SIZE;
    let light = |key, color: Color, alpha: f32, at: [f32; 2], reach: [f32; 2]| {
        let color = color.alpha(alpha * look.glow.strength);
        el().key(key).absolute(0.0, 0.0).size(width, height).radial_gradient(
            at,
            [reach[0] * width, reach[1] * height],
            [(0.0, color), (1.0, color.alpha(0.0))],
        )
    };
    let violet = Color::srgb(0x704aff);
    vec![
        light("light-top", glow, 0.46, [0.92, -0.08], [0.55, 0.75]),
        light("light-bottom", glow, 0.3, [0.62, 1.12], [0.48, 0.62]),
        light("light-corner", violet, 0.32, [-0.06, 0.04], [0.45, 0.6]),
    ]
}

fn header(ui: &Ui, look: &Look) -> El {
    let t = ui.texts();
    let open = ui.panel.is_some();
    let color = if open { look.accent } else { look.muted };
    let search = text_input(&ui.query, sans(18.0))
        .key("search")
        .label(t.search)
        .single_line()
        .grow(1.0)
        .no_focus_ring()
        .color(look.text)
        .placeholder(t.search, look.muted)
        .on_edit(|ui: &mut Ui| &mut ui.query)
        .on_input_change(Ui::on_query);
    let settings = button("settings", t.settings, Ui::toggle_panel)
        .help(t.settings)
        .padding(6.0)
        .radius(9.0)
        .fill(if open { look.accent_soft } else { Color::TRANSPARENT })
        .hover(look.tile)
        .child(picture(&look::SETTINGS, 17.0, color));
    row()
        .items_center()
        .gap(12.0)
        .px(20.0)
        .pt(16.0)
        .pb(10.0)
        .child(picture(&look::SEARCH, 18.0, look.muted))
        .child(search)
        .child(settings)
}

fn filters(ui: &Ui, look: &Look) -> El {
    let t = ui.texts();
    let chip = |filter: Filter| {
        let name = match filter {
            Filter::All => t.all,
            Filter::Pinned => t.pinned,
            Filter::Kind(Kind::Text) => t.text,
            Filter::Kind(Kind::Link) => t.link,
            Filter::Kind(Kind::Code) => t.code,
            Filter::Kind(Kind::Color) => t.color,
            Filter::Kind(Kind::Image) => t.image,
        };
        let on = ui.panel.is_none() && ui.filter == filter;
        let chip =
            button(format!("filter-{filter:?}"), name, move |ui, tx| ui.set_filter(filter, tx))
                .a11y_selected(on)
                .h(27.0)
                .px(12.0)
                .radius(13.5)
                .hover(look.tile);
        if on {
            look.glass(chip.fill(look.accent_soft))
                .shadow(0.0, 14.0, look.accent.alpha(0.35))
                .shadow_outside()
                .child(text(name).font(bold(13.0)).color(look.accent))
        } else {
            chip.child(text(name).font(sans(13.0)).color(look.muted))
        }
    };
    FILTERS.into_iter().map(chip).fold(row().gap(4.0).px(16.0).pb(12.0), El::child)
}

fn empty(ui: &Ui, look: &Look) -> El {
    let t = ui.texts();
    let why = if ui.items.is_empty() { t.empty } else { t.no_results };
    row().w_full().grow(1.0).center().child(text(why).font(sans(13.0)).color(look.muted))
}

fn list(ui: &Ui, look: Look, scale: f32) -> El {
    let build = move |ui: &Ui, i: usize| match &ui.rows[i] {
        Row::Title(title) => el()
            .px(10.0)
            .pt(10.0)
            .pb(4.0)
            .child(text(title.clone()).font(bold(11.5)).color(look.muted).truncate()),
        Row::Item(item) => {
            let titles = ui.rows[..i].iter().filter(|row| matches!(row, Row::Title(_)));
            let position = i - titles.count();
            list_row(ui, *item, position, &look, scale)
        }
    };
    col()
        .key("list")
        .role("listbox")
        .w(LIST_WIDTH - 1.0)
        .h_full()
        .padding(8.0)
        .scroll(ScrollSpec::default())
        .child(col().w_full().virtual_rows(ui.rows.len(), 54.0, key, build))
}

fn key(ui: &Ui, row: usize) -> Cow<'_, str> {
    match &ui.rows[row] {
        Row::Title(title) => format!("title-{title}").into(),
        Row::Item(item) => row_key(&ui.items[*item].0.id).into(),
    }
}

fn list_row(ui: &Ui, item: usize, position: usize, look: &Look, scale: f32) -> El {
    let (item, kind) = &ui.items[item];
    let glow = look.glow_of(*kind, item.text.as_deref());
    let on = position == ui.selected;
    let shown = match (&item.text, &item.image) {
        (Some(text), _) => first_line(text),
        (None, Some(image)) => format!("{} × {}", image.width, image.height),
        _ => String::new(),
    };
    let font = match kind {
        Kind::Code | Kind::Color => mono(13.0),
        _ => rune::TextStyle::new(13.0, 500.0),
    };
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .child(text(shown.clone()).font(font.lh(19.0)).color(look.text).truncate())
        .child(text(ui.texts().ago(item.at, now())).font(sans(11.5).lh(17.0)).color(look.muted));
    let mut line = row()
        .key(row_key(&item.id))
        .role("option")
        .label(shown)
        .a11y_selected(on)
        .w_full()
        .items_center()
        .gap(11.0)
        .px(10.0)
        .py(8.0)
        .radius(14.0)
        .on_press(move |ui: &mut Ui, tx: &mut rune::Tx| {
            if ui.settings.single_click {
                ui.paste(position);
            } else {
                ui.select(position, tx);
                tx.focus("search", false);
            }
        })
        .on_double_press(move |ui: &mut Ui| {
            if !ui.settings.single_click {
                ui.paste(position);
            }
        })
        .child(thumb(ui, item, *kind, glow, on, look, scale))
        .child(words);
    if item.pinned {
        line = line.child(picture(&look::PIN, 13.0, look.accent));
    }
    if position < 9 {
        line = line.child(look.key_cap((position + 1).to_string(), 11.0));
    }
    if !on {
        return line.hover(look.tile);
    }
    if look.glow.strength == 0.0 {
        return line.fill(look.tile).border(1.0, look.line);
    }
    line.linear_gradient(100.0 * PI / 180.0, [(0.0, glow.alpha(0.34)), (1.0, glow.alpha(0.1))])
        .border_gradient(1.0, look.shine, glow.alpha(0.42))
        .box_shadow(Shadow { y: 4.0, blur: 22.0, spread: -8.0, color: glow, ..Shadow::default() })
        .shadow_outside()
}

fn first_line(text: &str) -> String {
    let words = start_of(text.trim_start(), 400).split_whitespace();
    let line: String = words.collect::<Vec<_>>().join(" ");
    line.chars().take(120).collect()
}

fn thumb(ui: &Ui, item: &Item, kind: Kind, glow: Color, on: bool, look: &Look, scale: f32) -> El {
    let tile = el().size(38.0, 38.0).radius(10.0).center();
    let lit = on && look.glow.strength > 0.0;
    let tile = if lit {
        tile.box_shadow(Shadow { blur: 18.0, spread: -3.0, color: glow, ..Shadow::default() })
            .shadow_outside()
    } else {
        tile
    };
    let icon = match kind {
        Kind::Image => {
            let image = ui.image(&item.id, 76.0, scale);
            return tile.fill(look.tile).pixels_fit(image.pixels(), SurfaceFit::Fill);
        }
        Kind::Color => {
            let color = item.text.as_deref().and_then(look::parse_color);
            return look.glass(tile.fill(color.unwrap_or(look.tile)));
        }
        Kind::Text => &look::TYPE,
        Kind::Link => &look::LINK,
        Kind::Code => &look::CODE,
    };
    look.glass(tile.fill(look.tile).gradient(glow.alpha(0.3), glow.alpha(0.0))).child(picture(
        icon,
        16.0,
        look.text.mix(glow, 0.5),
    ))
}

/// The selected item in full, and what can be done with it.
fn selected(ui: &Ui, item: &Item, kind: Kind, look: &Look, scale: f32) -> El {
    let t = ui.texts();
    let detail = match (&item.text, &item.image) {
        (Some(text), _) => format!("{} {}", text.chars().count(), t.characters),
        (None, Some(image)) => format!("{} × {}", image.width, image.height),
        _ => String::new(),
    };
    let (pin, unpinned) = if item.pinned { (&look::PIN_OFF, t.unpin) } else { (&look::PIN, t.pin) };
    let action = |key: &str, icon, name: &str, keys: &str, press: fn(&mut Ui)| {
        let help = if keys.is_empty() { name.into() } else { format!("{name} ({keys})") };
        button(key, name, move |ui, _| press(ui))
            .help(help)
            .padding(7.0)
            .radius(9.0)
            .hover(look.tile)
            .child(picture(icon, 15.0, look.text))
    };
    let violet = Color::srgb(0x7a59ff);
    let white = Color::WHITE;
    let paste = button("paste", t.paste, |ui, _| ui.paste(ui.selected))
        .gap(8.0)
        .h(31.0)
        .pl(14.0)
        .pr(8.0)
        .radius(9.0)
        .fill(violet)
        .gradient(violet, Color::srgb(0x5a35e8))
        .border_gradient(1.0, white.alpha(0.4), white.alpha(0.0))
        .hover(white.alpha(0.1))
        .box_shadow(Shadow { y: 4.0, blur: 22.0, spread: -4.0, color: violet, ..Shadow::default() })
        .child(text(t.paste).font(bold(13.0)).color(white))
        .child(
            row()
                .center()
                .min_w(19.0)
                .h(18.0)
                .radius(5.0)
                .fill(white.alpha(0.2))
                .child(text("↵").font(sans(11.0)).color(white)),
        );
    let actions = row()
        .items_center()
        .gap(4.0)
        .px(14.0)
        .py(10.0)
        .child(text(detail).font(sans(11.5)).color(look.muted).grow(1.0))
        .child(action("copy", &look::COPY, t.copy, "", Ui::copy))
        .child(action("pin", pin, unpinned, "Ctrl+P", Ui::toggle_pin))
        .child(action("remove", &look::TRASH, t.remove, t.remove_key, Ui::remove))
        .child(paste);
    col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .child(
            col()
                .key(format!("preview-{}", item.id))
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .padding(16.0)
                .child(preview(ui, item, kind, look, scale)),
        )
        .child(line(look))
        .child(actions)
}

fn preview(ui: &Ui, item: &Item, kind: Kind, look: &Look, scale: f32) -> El {
    let whole = item.text.as_deref().unwrap_or_default();
    let glow = look.glow_of(kind, Some(whole));
    let fill = |shape: El| shape.w_full().grow(1.0).min_h(0.0).radius(16.0);
    if let Some(size) = &item.image {
        let image = ui.image(&item.id, 480.0, scale);
        // As big as it fits, but never bigger than it is.
        let room = (window::SIZE.0 - LIST_WIDTH - 32.0, 340.0);
        let (width, height) = (size.width as f32 / scale, size.height as f32 / scale);
        let fit = (room.0 / width).min(room.1 / height).min(1.0);
        return fill(row()).center().child(
            el().size(width * fit, height * fit)
                .radius(12.0)
                .pixels_fit(image.pixels(), SurfaceFit::Fit)
                .box_shadow(Shadow {
                    y: 10.0,
                    blur: 44.0,
                    spread: -8.0,
                    color: glow.alpha(look.glow.strength),
                    ..Shadow::default()
                })
                .shadow_outside(),
        );
    }
    if kind == Kind::Color {
        let color = look::parse_color(whole).unwrap_or(look.tile);
        let name = row()
            .px(10.0)
            .py(4.0)
            .radius(8.0)
            .fill(Color::BLACK.alpha(0.55))
            .child(text(whole.trim().to_string()).font(mono(13.0)).color(Color::WHITE));
        return look
            .glass(fill(col()).items_start().justify_end().padding(14.0).fill(color))
            .child(name);
    }
    let shown = start_of(whole, MAX_PREVIEW);
    let words = text(shown.to_string()).selectable(true);
    let page = look.glass(fill(col()).fill(look.tile)).key("page").px(18.0).py(16.0);
    if kind == Kind::Code {
        let words = words.font(mono(12.5).lh(18.0)).color(look.text);
        return page.scroll_xy().child(words);
    }
    let color = if kind == Kind::Link { look.accent } else { look.text };
    page.scroll(ScrollSpec::default())
        .child(words.font(sans(14.0).lh(20.0)).color(color).w_full().wrap_anywhere())
}
