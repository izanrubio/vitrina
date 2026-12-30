//! The settings panel.

use crate::{
    look::{self, Look, bold, button, parse_color, picture, sans},
    settings::Settings,
    shortcut::key_names,
    ui::{Panel, Ui},
};
use rune::{Color, Cursor, El, ScrollSpec, col, el, row, text};

const SWATCHES: [&str; 7] =
    ["#8f6bff", "#2fa4ff", "#22dba0", "#ffb02e", "#ff6a3d", "#ff5fae", "#e8e6f5"];

pub fn view(ui: &Ui, panel: &Panel, look: &Look) -> El {
    let t = ui.texts();
    // While a limit waits for a yes, it shows as chosen.
    let settings = panel.pending.as_ref().map_or(&ui.settings, |(next, _)| next);
    let title = |name: &'static str| {
        el().pt(18.0).pb(4.0).child(text(name).font(bold(12.0)).color(look.accent))
    };
    let mut page = col()
        .key("panel")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(22.0)
        .pt(6.0)
        .pb(22.0)
        .scroll(ScrollSpec::default());
    if panel.save_failed {
        page = page.child(problem(t.save_failed, look));
    }

    page = page
        .child(title(t.appearance))
        .child(choice(
            look,
            t.theme,
            "",
            &settings.theme,
            [("auto", t.auto), ("light", t.light), ("dark", t.dark)],
            |settings, theme| settings.theme = theme,
        ))
        .child(choice(
            look,
            t.glow,
            "",
            &settings.glow,
            [("off", t.off), ("soft", t.soft), ("vivid", t.vivid)],
            |settings, glow| settings.glow = glow,
        ));
    if settings.glow != "off" {
        page = page.child(swatches(ui, look));
    }
    let days = [0, 1, 7, 30].map(|n| if n == 0 { t.never.into() } else { t.days(n) });
    let days = [0, 1, 7, 30].into_iter().zip(days).collect::<Vec<_>>();
    page = page
        .child(choice(
            look,
            t.size,
            "",
            &settings.size,
            [("small", t.small), ("normal", t.normal), ("large", t.large)],
            |settings, size| settings.size = size,
        ))
        .child(choice(
            look,
            t.language,
            "",
            &settings.language,
            [("auto", t.auto), ("es", "Español"), ("en", "English")],
            |settings, language| settings.language = language,
        ))
        .child(title(t.behavior))
        .child(recorder(ui, panel, look));
    if !panel.recording && (panel.shortcut_failed || !ui.shortcut.is_active()) {
        let why = if panel.shortcut_failed { t.shortcut_failed } else { t.shortcut_taken };
        page = page.child(problem(why, look));
    }
    page = page
        .child(choice(
            look,
            t.opens_at,
            "",
            &settings.at_cursor,
            [(false, t.center), (true, t.cursor)],
            |settings, at_cursor| settings.at_cursor = at_cursor,
        ))
        .child(choice(
            look,
            t.paste_with,
            "",
            &settings.single_click,
            [(false, t.double_click), (true, t.single_click)],
            |settings, single| settings.single_click = single,
        ))
        .child(switch(look, t.suggestions, t.suggestions_hint, settings.suggestions, |ui, tx| {
            ui.change(|settings| settings.suggestions = !settings.suggestions, tx)
        }))
        .child(switch(look, t.autostart, "", panel.autostart, |ui, _| {
            let on = ui.panel.as_ref().is_some_and(|panel| panel.autostart);
            ui.set_autostart(!on);
        }))
        .child(title(t.history))
        .child(choice(
            look,
            t.max_items,
            t.max_items_hint,
            &settings.max_items,
            [100, 500, 1000, 2000].map(|n| (n, n.to_string())),
            |settings, max| settings.max_items = max,
        ))
        .child(choice(look, t.keep_for, "", &settings.keep_days, days, |settings, days| {
            settings.keep_days = days
        }))
        .child(title(t.privacy))
        .child(setting(look, t.excluded, t.excluded_hint, el()))
        .child(apps(ui, panel, look));
    let whole = col().key("settings-page").w_full().grow(1.0).min_h(0.0).child(page);
    match &panel.pending {
        Some((next, deleted)) => whole.child(confirm(ui, next, *deleted, look)),
        None => whole,
    }
}

fn problem(why: &'static str, look: &Look) -> El {
    let red = Color::srgb(if look.dark { 0xffb4ab } else { 0xb3261e });
    let why = text(why).font(sans(13.0)).color(red).w_full().wrap();
    el().role("alert").py(6.0).child(why)
}

fn setting(look: &Look, name: &'static str, hint: &'static str, control: El) -> El {
    let mut words =
        col().grow(1.0).min_w(0.0).child(text(name).font(bold(13.0).lh(19.0)).color(look.text));
    if !hint.is_empty() {
        let hint = text(hint).font(sans(11.5).lh(16.0)).color(look.muted);
        words = words.child(hint.w_full().wrap());
    }
    row().w_full().min_h(46.0).items_center().gap(16.0).child(words).child(control)
}

fn choice<T, V: PartialEq<T>, N: Into<String>>(
    look: &Look,
    name: &'static str,
    hint: &'static str,
    value: &V,
    options: impl IntoIterator<Item = (T, N)>,
    set: impl Fn(&mut Settings, V) + Copy + 'static,
) -> El
where
    T: Clone + Into<V> + 'static,
{
    let mut group = look
        .glass(row().padding(3.0).gap(3.0).radius(11.0).fill(look.tile))
        .role("group")
        .label(name);
    for (i, (option, label)) in options.into_iter().enumerate() {
        let on = *value == option;
        let label = label.into();
        let press = move |ui: &mut Ui, tx: &mut rune::Tx| {
            let option = option.clone();
            ui.change(|settings| set(settings, option.into()), tx);
        };
        let mut part = button(format!("{name}-{i}"), &label, press)
            .a11y_selected(on)
            .h(28.0)
            .px(12.0)
            .radius(8.0);
        let (font, color) = if on {
            part = look.glass(part.fill(look.accent_soft));
            (bold(13.0), look.text)
        } else {
            part = part.hover(look.tile);
            (sans(13.0), look.muted)
        };
        group = group.child(part.child(text(label).font(font).color(color)));
    }
    setting(look, name, hint, group)
}

fn switch(
    look: &Look,
    name: &'static str,
    hint: &'static str,
    on: bool,
    press: impl Fn(&mut Ui, &mut rune::Tx) + 'static,
) -> El {
    let (track, knob) =
        if on { (Color::srgb(0x6a48f2), Color::WHITE) } else { (look.tile, look.muted) };
    let knob = el()
        .key("knob")
        .size(17.0, 17.0)
        .radius(8.5)
        .fill(knob)
        .absolute(if on { 20.0 } else { 3.0 }, 3.0);
    let control = el()
        .key(format!("switch-{name}"))
        .role("switch")
        .label(name)
        .checked(on)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(40.0, 23.0)
        .radius(11.5)
        .fill(track)
        .border(1.0, if on { track } else { look.muted })
        .on_press(press)
        .child(knob);
    setting(look, name, hint, control)
}

fn swatches(ui: &Ui, look: &Look) -> El {
    let t = ui.texts();
    let chosen = ui.settings.glow_color.as_deref();
    let swatch = |color: Option<&'static str>| {
        let name = color.unwrap_or(t.glow_by_content);
        let dot = el().size(20.0, 20.0).radius(10.0).border(1.0, look.line);
        let dot = match color {
            Some(color) => dot.fill(parse_color(color).unwrap_or(look.tile)),
            None => {
                let around = ["#8f6bff", "#2fa4ff", "#22dba0", "#ffb02e", "#ff5fae", "#8f6bff"];
                let stop = |(i, color)| (i as f32 / 5.0, parse_color(color).unwrap_or(look.tile));
                let stops: Vec<_> = around.into_iter().enumerate().map(stop).collect();
                dot.conic_gradient([0.5, 0.5], 0.0, stops)
            }
        };
        let on = chosen == color;
        let ring = if on { look.text } else { Color::TRANSPARENT };
        button(format!("swatch-{name}"), name, move |ui, tx| {
            ui.change(|settings| settings.glow_color = color.map(Into::into), tx)
        })
        .a11y_selected(on)
        .help(name)
        .size(28.0, 28.0)
        .radius(14.0)
        .border(2.0, ring)
        .child(dot)
    };
    let group = row().px(7.0).py(3.0).radius(11.0).fill(look.tile);
    let group =
        [None].into_iter().chain(SWATCHES.map(Some)).map(swatch).fold(look.glass(group), El::child);
    setting(look, t.glow_color, "", group)
}

fn recorder(ui: &Ui, panel: &Panel, look: &Look) -> El {
    let t = ui.texts();
    let control = button("recorder", t.shortcut, Ui::toggle_recording)
        .on_physical_input(Ui::on_recorded)
        .on_focus_lost(|ui: &mut Ui, _| ui.stop_recording())
        .gap(5.0)
        .px(12.0)
        .h(36.0)
        .radius(10.0)
        .fill(look.tile);
    let control = if panel.recording {
        control
            .border(2.0, look.accent)
            .child(text(t.press_keys).font(sans(13.0)).color(look.accent))
    } else {
        key_names(&ui.shortcut.keys)
            .into_iter()
            .map(|name| look.key_cap(name, 13.0))
            .fold(look.glass(control), El::child)
    };
    setting(look, t.shortcut, t.shortcut_hint, control)
}

fn apps(ui: &Ui, panel: &Panel, look: &Look) -> El {
    let app_chip = |app: crate::target::App| {
        let on = ui.settings.excludes(&app);
        let chip = row().gap(6.0);
        let chip = if on { chip.child(picture(&look::EYE_OFF, 14.0, look.text)) } else { chip };
        let font = if on { bold(13.0) } else { sans(13.0) };
        let chip = chip.items_center().child(text(app.name.clone()).font(font).color(look.text));
        let (fill, edge) =
            if on { (look.accent_soft, look.accent) } else { (look.tile, look.line) };
        button(format!("app-{}", app.id), &app.name.clone(), move |ui, tx| {
            let app = app.clone();
            ui.change(
                |settings| {
                    if settings.excludes(&app) {
                        settings.excluded.retain(|other| other.id != app.id);
                    } else {
                        settings.excluded.push(app);
                    }
                },
                tx,
            )
        })
        .a11y_selected(on)
        .h(32.0)
        .px(12.0)
        .radius(16.0)
        .fill(fill)
        .border(1.0, edge)
        .hover(look.tile)
        .child(chip)
    };
    let group = row().w_full().flex_wrap().gap(8.0).pt(6.0).pb(10.0);
    let choices = ui.settings.app_choices(&panel.open_apps);
    choices.into_iter().map(app_chip).fold(group, El::child)
}

fn confirm(ui: &Ui, next: &Settings, deleted: usize, look: &Look) -> El {
    let t = ui.texts();
    let next = next.clone();
    let style = |answer: El, name: &'static str, fill: Color, color: Color| {
        let words = text(name).font(bold(13.0)).color(color);
        answer.h(30.0).px(12.0).radius(8.0).fill(fill).child(words)
    };
    let cancel = button("cancel", t.cancel, |ui, _| {
        if let Some(panel) = &mut ui.panel {
            panel.pending = None;
        }
    });
    let cancel = style(cancel, t.cancel, look.tile, look.text);
    let remove = button("confirm", t.remove, move |ui, tx| ui.save(next.clone(), tx));
    let remove = style(remove, t.remove, Color::srgb(0xc5283d), Color::WHITE);
    let question = text(t.confirm_delete(deleted)).font(sans(13.0)).color(look.text);
    el().px(22.0).pb(16.0).child(
        row()
            .role("alert")
            .w_full()
            .items_center()
            .gap(8.0)
            .px(14.0)
            .py(10.0)
            .radius(12.0)
            .fill(Color::srgb(if look.dark { 0x3a1720 } else { 0xfff1ef }))
            .child(question.grow(1.0))
            .child(cancel)
            .child(remove),
    )
}
