//! Shared building blocks: sidebar, cards, chips, impact bars, and the per-setting editor row.

use iced::widget::{button, column, container, pick_list, row, slider, space, text, text_input, toggler, tooltip};
use iced::{Alignment, Color, Element, Length};

use arktimizer_core::catalog::{Kind, Setting, Target, fmt_num};
use arktimizer_core::plan::Key;

use super::style::{self, *};
use super::{App, Message, Page, ToastKind, btn};

pub fn sidebar(app: &App) -> Element<'_, Message> {
    let mut items = column![].spacing(4);
    for p in Page::ALL {
        let active = app.page == p;
        let mut label = row![
            text(p.glyph()).size(15).width(22).color(if active { ACCENT } else { FAINT }),
            text(p.label()).size(14).font(if active { BOLD } else { iced::Font::DEFAULT }),
        ]
        .align_y(Alignment::Center);
        if p == Page::Tune && app.tune.as_ref().is_some_and(|t| !t.tuner.is_done()) {
            label = label.push(space::horizontal()).push(chip_small("RUNNING", AMBER));
        }
        if p == Page::Editor {
            let n = app.pending().len();
            if n > 0 {
                label = label.push(space::horizontal()).push(chip_small(format!("{n}"), ACCENT));
            }
        }
        items = items.push(button(label).width(Length::Fill).padding([9, 12]).style(style::nav(active)).on_press(Message::Nav(p)));
    }
    let applied = match &app.applied {
        Some(a) => column![
            text("APPLIED").size(11).color(FAINT).font(BOLD),
            text(if a.label.is_empty() { "Custom".to_string() } else { a.label.clone() }).size(13).color(TEXT),
            text(format!("{} settings", a.entries.len())).size(12).color(MUTED),
        ]
        .push(match app.drifted().len() {
            0 => column![],
            n => column![text(format!("{n} changed since: see Overview")).size(12).color(AMBER)],
        })
        .push(if app.game.as_ref().is_some_and(|g| g.engine_ini() != a.engine_ini) {
            column![text("Applied to another ARK install; this one is untouched").size(12).color(AMBER)]
        } else {
            column![]
        })
        .spacing(2),
        None => column![
            text("APPLIED").size(11).color(FAINT).font(BOLD),
            text("Nothing yet: game files untouched").size(13).color(MUTED),
        ]
        .spacing(2),
    };
    container(
        column![
            column![
                row![text("Ark").size(26).font(HEAVY).color(TEXT), text("timizer").size(26).font(HEAVY).color(ACCENT)],
                text("for ARK: Survival Ascended").size(12).color(MUTED),
            ]
            .spacing(0),
            space().height(18),
            items,
            space::vertical(),
            container(applied).padding(12).width(Length::Fill).style(well),
            button(text("Report a problem").size(12))
                .style(style::ghost)
                .padding([4, 8])
                .on_press(Message::Share(crate::gui::ShareWhat::Bug)),
            text(format!("v{} · unofficial fan tool, not affiliated with Studio Wildcard", env!("CARGO_PKG_VERSION"))).size(11).color(FAINT),
        ]
        .spacing(8)
        .padding([24, 16]),
    )
    .width(250)
    .height(Length::Fill)
    .style(style::sidebar)
    .into()
}

pub fn game_status(app: &App) -> Element<'_, Message> {
    let (label, c) = match (&app.game, app.running) {
        (None, _) => ("ARK not found".to_string(), RED),
        (Some(_), true) => ("ARK is running".to_string(), AMBER),
        (Some(g), false) => (format!("ARK closed · build {}", g.build_id.as_deref().unwrap_or("?")), GREEN),
    };
    let dot = container(space().width(8).height(8)).style(fill(c, 4.0));
    container(row![dot, text(label).size(13).color(TEXT)].spacing(8).align_y(Alignment::Center))
        .padding([7, 12])
        .style(chip(c))
        .into()
}

pub fn pending_bar(app: &App, n: usize) -> Element<'_, Message> {
    let label = if app.draft.is_empty() && app.applied.is_some() {
        "Revert everything Arktimizer applied".to_string()
    } else {
        format!("{n} pending change{}", if n == 1 { "" } else { "s" })
    };
    let sub = if app.running {
        "Quit ARK to apply: it reads these files only at startup.".to_string()
    } else if app.draft_label.is_empty() {
        "Nothing is written until you review and apply.".to_string()
    } else {
        format!("{} · nothing is written until you review and apply", app.draft_label)
    };
    container(
        row![
            container(space().width(10).height(10)).style(fill(ACCENT, 5.0)),
            column![text(label).size(15).font(BOLD), text(sub).size(12).color(MUTED)].spacing(2),
            space::horizontal(),
            btn("Discard", Some(Message::DiscardDraft), ghost),
            btn("Review & apply", Some(Message::Review), primary),
        ]
        .spacing(14)
        .align_y(Alignment::Center),
    )
    .padding([12, 18])
    .max_width(820)
    .style(style::pending_bar)
    .into()
}

pub fn toast<'a>(msg: &'a str, kind: ToastKind) -> Element<'a, Message> {
    let c = match kind {
        ToastKind::Info => BLUE,
        ToastKind::Ok => GREEN,
        ToastKind::Error => RED,
    };
    container(
        row![
            container(space().width(4).height(28)).style(fill(c, 2.0)),
            text(msg).size(14).width(Length::Fill),
            button(text("✕").size(13)).style(ghost).padding([2, 8]).on_press(Message::DismissToast),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .padding([10, 12])
    .max_width(520)
    .style(style::toast(c))
    .into()
}

pub fn card<'a>(content: impl Into<Element<'a, Message>>) -> container::Container<'a, Message> {
    container(content).padding(20).width(Length::Fill).style(style::card)
}

pub fn section<'a>(title: impl text::IntoFragment<'a>, sub: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    column![text(title).size(17).font(HEAVY), text(sub).size(13).color(MUTED)].spacing(3).width(Length::Fill).into()
}

pub fn chip_small<'a>(label: impl text::IntoFragment<'a>, c: Color) -> Element<'a, Message> {
    container(text(label).size(11).font(BOLD).color(c).wrapping(text::Wrapping::None)).padding([2, 8]).style(chip(c)).into()
}

/// Three small cells: how much this setting costs (or uses VRAM, or changes the look).
pub fn impact<'a>(label: &'a str, level: u8, c: Color) -> Element<'a, Message> {
    let mut cells = row![].spacing(2);
    for i in 0..3u8 {
        cells = cells.push(container(space().width(7).height(10)).style(bar_cell(level > i, c)));
    }
    row![text(label).size(11).color(FAINT), cells].spacing(5).align_y(Alignment::Center).into()
}

pub fn evidence_chip<'a>(ev: &str, myth: bool) -> Element<'a, Message> {
    if myth || ev == "absent" {
        return chip_small("Myth · no effect", RED);
    }
    let first = ev.split('+').next().unwrap_or("");
    let (label, c, tip) = match first {
        "binary" | "asa" => (
            "Verified in game",
            GREEN,
            "The name (and usually its help text) was found in ASA's own binary. Existence is proven; the effect is described from the engine's help text.",
        ),
        "ue" => ("UE5 engine", BLUE, "Stock Unreal Engine 5 setting; the name exists in ASA's binary."),
        "proton" => ("Proton docs", BLUE, "Documented by Proton, GE-Proton, dxvk-nvapi or vkd3d-proton."),
        "community" => ("Community", VIOLET, "Reported by players (ProtonDB, Steam, Reddit). Measure it on your machine."),
        _ => ("Unverified", AMBER, "Not confirmed. Use with care."),
    };
    let extra = if ev.contains("community") && first != "community" { " · players" } else { "" };
    tooltip(
        chip_small(format!("{label}{extra}"), c),
        container(text(tip).size(12)).padding(10).max_width(320).style(well),
        tooltip::Position::Top,
    )
    .into()
}

pub fn target_chip<'a>(t: &Target) -> Element<'a, Message> {
    match t {
        Target::Engine => chip_small("Engine.ini", MUTED),
        Target::Gus(sec) if sec == "ScalabilityGroups" => chip_small("Menu quality", ACCENT),
        Target::Gus(_) => chip_small("Menu setting", ACCENT),
        Target::Launch => chip_small("Launch option", MUTED),
        Target::Env => chip_small("Environment", MUTED),
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Opt {
    pub value: String,
    pub label: String,
}

impl std::fmt::Display for Opt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

fn options(s: &Setting) -> Vec<Opt> {
    s.options.iter().map(|(v, l)| Opt { value: v.clone(), label: format!("{l}  ({v})") }).collect()
}

/// The editing control for an INI setting.
pub fn control<'a>(app: &'a App, s: &'a Setting, key: Key) -> Element<'a, Message> {
    let value = app.effective(&key);
    match s.kind {
        Kind::Bool => {
            let on = value.as_deref().and_then(Setting::parse_bool).or(s.default.as_deref().and_then(Setting::parse_bool));
            let k = key.clone();
            let t = toggler(on.unwrap_or(false))
                .on_toggle(move |b| Message::Set(k.clone(), s.bool_text(b).to_string()))
                .size(20);
            let state = match on {
                Some(true) => "On",
                Some(false) => "Off",
                None => "Game default",
            };
            row![text(state).size(13).color(MUTED), t].spacing(10).align_y(Alignment::Center).into()
        }
        Kind::Enum => {
            let opts = options(s);
            let sel = value.as_deref().or(s.default.as_deref()).and_then(|v| opts.iter().find(|o| o.value == v.trim()).cloned());
            let k = key.clone();
            let mut col = column![
                pick_list(opts, sel.clone(), move |o: Opt| Message::Set(k.clone(), o.value))
                    .placeholder(match &value {
                        Some(v) => format!("{v} (custom)"),
                        None => "Game default".into(),
                    })
                    .width(260)
                    .text_size(13)
            ]
            .align_x(Alignment::End);
            if sel.is_none() && value.is_none() {
                col = col.push(text("not set: the game decides").size(11).color(FAINT));
            }
            col.into()
        }
        Kind::Int | Kind::Float => number(app, s, key, value),
        _ => {
            let k = key.clone();
            let shown = app.text_edits.get(&key).cloned().or(value).unwrap_or_default();
            text_input("not set", &shown)
                .on_input(move |v| Message::TextEdit(k.clone(), v))
                .on_submit(Message::TextCommit(key))
                .width(260)
                .size(13)
                .padding(8)
                .style(input)
                .into()
        }
    }
}

fn number<'a>(app: &'a App, s: &'a Setting, key: Key, value: Option<String>) -> Element<'a, Message> {
    let editing = app.text_edits.get(&key).cloned();
    let tidy = value.as_deref().map(|v| v.trim().parse::<f64>().map(fmt_num).unwrap_or_else(|_| v.to_string()));
    let shown = editing.clone().or(tidy).unwrap_or_default();
    let placeholder = s.default.as_ref().map(|d| format!("default {d}")).unwrap_or_else(|| "game default".into());
    let k1 = key.clone();
    let field = text_input(&placeholder, &shown)
        .on_input(move |v| Message::TextEdit(k1.clone(), v))
        .on_submit(Message::TextCommit(key.clone()))
        .width(96)
        .size(13)
        .padding(7)
        .font(MONO)
        .style(input);
    let (Some(min), Some(max)) = (s.min, s.max) else {
        return field.into();
    };
    let step = s.step.unwrap_or(if s.kind == Kind::Int { 1.0 } else { 0.05 });
    let current = value.as_deref().or(s.default.as_deref()).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(min);
    let int = s.kind == Kind::Int;
    let k2 = key.clone();
    let sl = slider(min..=max, current.clamp(min, max), move |v: f64| {
        let v = (v / step).round() * step;
        Message::Set(k2.clone(), if int { format!("{}", v.round() as i64) } else { fmt_num(v) })
    })
    .step(step)
    .width(170);
    let mut r = row![sl, field].spacing(12).align_y(Alignment::Center);
    if editing.is_some() {
        r = r.push(button(text("Set").size(12)).style(secondary).padding([5, 10]).on_press(Message::TextCommit(key)));
    }
    r.into()
}

/// One row in the settings editor.
pub fn setting_row<'a>(app: &'a App, s: &'a Setting) -> Element<'a, Message> {
    let Some(key) = app.key_for(s) else { return space().into() };
    let applied = app.applied_plan();
    let in_draft = app.draft.get(&key).is_some();
    let changed = app.draft.get(&key) != applied.get(&key);
    let on_disk = app.current.get(&key).cloned();

    // Label and chips share one line and wrap onto the next when space runs out, so they never run into the control.
    let mut chips = row![text(&s.label).size(15).font(BOLD), target_chip(&s.target), evidence_chip(&s.evidence, s.myth)]
        .spacing(8)
        .align_y(Alignment::Center);
    if s.startup {
        chips = chips.push(chip_small("Restart", MUTED));
    }
    if s.advanced {
        chips = chips.push(chip_small("Advanced", MUTED));
    }
    if s.key.starts_with("sg.") && app.effective(&key).as_deref() == Some("4") {
        chips = chips.push(chip_small("Beyond menu", AMBER));
    }

    let title = column![
        chips.wrap().vertical_spacing(4),
        text(&s.key).size(12).font(MONO).color(FAINT),
    ]
    .spacing(3)
    .width(Length::Fill);

    let mut right = row![control(app, s, key.clone())].spacing(8).align_y(Alignment::Center);
    if in_draft {
        right = right.push(
            tooltip(
                button(text("↺").size(15)).style(ghost).padding([4, 8]).on_press(Message::Unset(key.clone())),
                container(text("Stop overriding: back to the value from before Arktimizer").size(12)).padding(8).style(well),
                tooltip::Position::Left,
            ),
        );
    } else {
        right = right.push(space().width(34));
    }

    let mut meta = row![
        impact("Cost", s.perf, AMBER),
        impact("VRAM", s.vram, VIOLET),
        impact("Look", s.visual, ACCENT),
        space::horizontal(),
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    let status = match (&on_disk, changed) {
        (_, true) => Some((format!("pending · now {}", on_disk.as_deref().unwrap_or("not set")), ACCENT)),
        (Some(v), false) if in_draft => Some((format!("Arktimizer set {v}"), MUTED)),
        (Some(v), false) => Some((format!("in your files: {v}"), FAINT)),
        (None, false) => None,
    };
    if let Some((st, c)) = status {
        meta = meta.push(text(st).size(12).color(c));
    }

    let mut col = column![
        row![title, right].spacing(16).align_y(Alignment::Center),
        text(&s.desc).size(13).color(MUTED),
    ]
    .spacing(8);
    if let Some(n) = &s.note {
        col = col.push(text(format!("Note: {n}")).size(12).color(FAINT));
    }
    if let Some(w) = &s.warn {
        col = col.push(row![text("⚠").size(13).color(AMBER), text(w).size(12).color(AMBER)].spacing(6));
    }
    col = col.push(meta);
    container(col).padding([14, 16]).width(Length::Fill).style(if changed { row_card_changed } else { row_card }).into()
}

pub fn stat<'a>(label: &'a str, value: String, sub: Option<String>, c: Color) -> Element<'a, Message> {
    let mut col = column![text(label).size(12).color(MUTED), text(value).size(24).font(HEAVY).color(c)].spacing(2);
    if let Some(s) = sub {
        col = col.push(text(s).size(12).color(FAINT));
    }
    container(col).padding([12, 16]).width(Length::Fill).style(row_card).into()
}

pub fn kv<'a>(k: &'a str, v: String) -> Element<'a, Message> {
    row![text(k).size(13).color(MUTED).width(130), text(v).size(13).width(Length::Fill)].spacing(8).into()
}

/// A horizontal bar (0..1) for small inline charts.
pub fn hbar<'a>(frac: f32, c: Color, width: f32) -> Element<'a, Message> {
    let f = frac.clamp(0.0, 1.0);
    container(row![
        container(space().width(Length::Fixed((width * f).max(2.0))).height(10)).style(fill(c, 5.0)),
        space().width(Length::Fixed(width * (1.0 - f))),
    ])
    .style(fill(SURFACE_3, 5.0))
    .into()
}
