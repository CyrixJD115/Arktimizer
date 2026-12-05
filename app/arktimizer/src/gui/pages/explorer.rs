use iced::widget::{button, column, container, row, space, text, text_input};
use iced::{Alignment, Element, Length};

use arktimizer_core::plan::Key;

use crate::gui::style::*;
use crate::gui::widgets::{card, chip_small, section};
use crate::gui::{App, Message, btn};

const PREFIXES: &[(&str, &str)] = &[
    ("r.", "Rendering"),
    ("ark.", "ARK"),
    ("foliage.", "Foliage"),
    ("grass.", "Grass"),
    ("fx.", "Effects"),
    ("t.", "Timing"),
    ("s.", "Streaming"),
    ("rhi.", "RHI"),
    ("au.", "Audio"),
    ("p.", "Physics"),
    ("net.", "Network"),
];

const SHOW_MAX: usize = 250;

pub fn view(app: &App) -> Element<'_, Message> {
    let intro = card(
        column![
            section(
                "Straight from your game binary",
                "Arktimizer reads ArkAscended.exe (never modifies it) and lists every console-variable name compiled into it. The list is built on your machine from your own copy of the game."
            ),
            row![
                text("⚠").color(AMBER),
                text("A name existing does not mean it does something useful in a shipping build: some are cheat-protected, read-only, or only used by developers. Names Arktimizer has researched carry its description and are easier to edit on the Settings editor page. Everything you add here is applied, backed up and reverted like any other change.")
                    .size(13)
                    .color(MUTED),
            ]
            .spacing(8),
        ]
        .spacing(12),
    );

    let names = match (&app.cvar_names, app.scanning, &app.scan_error) {
        (_, true, _) => {
            return column![intro, card(text("Scanning the game binary… (first time only; cached afterwards)").size(14).color(MUTED))]
                .spacing(18)
                .into();
        }
        (_, _, Some(e)) => {
            return column![intro, card(column![text(e.as_str()).color(RED), btn("Try again", Some(Message::Scan), secondary)].spacing(10))]
                .spacing(18)
                .into();
        }
        (Some(n), _, _) => n.as_slice(),
        (None, _, _) => {
            return column![intro, card(btn("Scan the game binary", Some(Message::Scan), primary))].spacing(18).into();
        }
    };

    let q = app.explorer_search.trim().to_ascii_lowercase();
    let mut filtered: Vec<&String> = names
        .iter()
        .filter(|n| app.explorer_prefix.is_none_or(|p| n.to_ascii_lowercase().starts_with(p)))
        .filter(|n| q.is_empty() || q.split_whitespace().all(|w| n.to_ascii_lowercase().contains(w)))
        .filter(|n| !n.to_ascii_lowercase().starts_with("sg."))
        .collect();
    // Researched names first, then the rest alphabetically.
    filtered.sort_by_key(|n| app.cat.engine(n).is_none());

    let mut chips = row![prefix_btn(app, None, "All")].spacing(6);
    for (p, l) in PREFIXES {
        chips = chips.push(prefix_btn(app, Some(p), l));
    }
    let header = column![
        row![
            text_input("Filter names, e.g. lumen reflections, shadow.virtual, streaming pool", &app.explorer_search)
                .on_input(Message::ExplorerSearch)
                .padding(10)
                .size(14)
                .style(input),
            btn("Rescan", Some(Message::Scan), ghost),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        chips.wrap(),
        text(format!(
            "{} of {} names{}{}",
            filtered.len().min(SHOW_MAX),
            filtered.len(),
            if filtered.len() > SHOW_MAX { " shown: narrow the filter to see the rest" } else { "" },
            app.engine_version.as_ref().map(|v| format!(" · engine {v}")).unwrap_or_default()
        ))
        .size(13)
        .color(MUTED),
    ]
    .spacing(12);

    let mut list = column![].spacing(6);
    for n in filtered.into_iter().take(SHOW_MAX) {
        list = list.push(name_row(app, n));
    }
    column![intro, header, list].spacing(18).into()
}

fn prefix_btn<'a>(app: &App, p: Option<&'static str>, label: &'a str) -> Element<'a, Message> {
    let active = app.explorer_prefix == p;
    button(text(label).size(12)).padding([5, 11]).style(list_item(active)).on_press(Message::ExplorerPrefix(p)).into()
}

fn name_row<'a>(app: &'a App, n: &'a str) -> Element<'a, Message> {
    let known = app.cat.engine(n);
    let key = Key::engine(n);
    let in_draft = app.draft.get(&key).cloned();
    let on_disk = app.current.get(&key).cloned();
    let mut left = row![text(n).size(13).font(MONO)].spacing(8).align_y(Alignment::Center);
    if let Some(s) = known {
        left = left.push(chip_small(s.label.as_str(), GREEN));
    }
    if let Some(v) = &on_disk {
        left = left.push(chip_small(format!("Engine.ini: {v}"), MUTED));
    }
    let mut col = column![left].spacing(4);
    if let Some(s) = known {
        col = col.push(text(s.desc.as_str()).size(12).color(MUTED));
    }
    let value = app.explorer_values.get(n).cloned().unwrap_or_default();
    let name = n.to_string();
    let name2 = n.to_string();
    let mut right = row![].spacing(6).align_y(Alignment::Center);
    match in_draft {
        Some(v) => {
            right = right
                .push(chip_small(format!("pending: {v}"), ACCENT))
                .push(btn("Remove", Some(Message::Unset(key)), ghost));
        }
        None if known.is_some() => {
            right = right.push(btn("Edit in editor", Some(Message::Find(n.to_string())), secondary));
        }
        None => {
            right = right
                .push(
                    text_input("value", &value)
                        .on_input(move |v| Message::ExplorerValue(name.clone(), v))
                        .on_submit(Message::ExplorerAdd(name2.clone()))
                        .width(110)
                        .size(13)
                        .padding(6)
                        .font(MONO)
                        .style(input),
                )
                .push(btn("Add", Some(Message::ExplorerAdd(n.to_string())), secondary));
        }
    }
    container(row![col.width(Length::Fill), space().width(8), right].align_y(Alignment::Center))
        .padding([6, 14])
        .width(Length::Fill)
        .style(row_card)
        .into()
}
