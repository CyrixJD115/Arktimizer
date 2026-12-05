use iced::widget::{button, column, container, row, scrollable, space, text, text_input, toggler};
use iced::{Alignment, Element, Length};

use arktimizer_core::catalog::{CATEGORIES, Setting, Target};

use crate::gui::style::*;
use crate::gui::widgets::setting_row;
use crate::gui::{App, Message, Source};

fn matches(app: &App, s: &Setting) -> bool {
    if !s.target.is_ini() {
        return false;
    }
    let key = app.key_for(s);
    let touched = key.as_ref().is_some_and(|k| app.draft.get(k).is_some() || app.applied_plan().get(k).is_some());
    match app.source {
        Source::All => {}
        Source::Engine if s.target != Target::Engine => return false,
        Source::Menu if !matches!(s.target, Target::Gus(_)) => return false,
        _ => {}
    }
    if app.changed_only && !touched {
        return false;
    }
    // Advanced settings are hidden unless asked for, searched, set, or the category has nothing else.
    let category_all_advanced = !app.cat.ini_settings().any(|o| o.category == s.category && !o.advanced);
    if !app.show_advanced && s.advanced && !touched && app.search.is_empty() && !category_all_advanced {
        return false;
    }
    if app.search.trim().is_empty() {
        return s.category == app.category || app.changed_only;
    }
    let q = app.search.to_ascii_lowercase();
    q.split_whitespace().all(|w| {
        s.key.to_ascii_lowercase().contains(w) || s.label.to_ascii_lowercase().contains(w) || s.desc.to_ascii_lowercase().contains(w)
    })
}

pub fn view(app: &App) -> Element<'_, Message> {
    // category list
    let mut cats = column![].spacing(2);
    for c in CATEGORIES {
        let basic = app.cat.ini_settings().filter(|s| s.category == c.id && !s.advanced).count();
        let total = if app.show_advanced || basic == 0 { app.cat.ini_settings().filter(|s| s.category == c.id).count() } else { basic };
        let changed = app
            .cat
            .ini_settings()
            .filter(|s| s.category == c.id)
            .filter_map(|s| app.key_for(s))
            .filter(|k| app.draft.get(k).is_some())
            .count();
        let active = app.category == c.id && app.search.is_empty() && !app.changed_only;
        let mut r = row![text(c.label).size(14).width(Length::Fill)].align_y(Alignment::Center).spacing(6);
        if changed > 0 {
            r = r.push(container(text(format!("{changed}")).size(11).font(BOLD).color(ACCENT)).padding([1, 7]).style(chip(ACCENT)));
        }
        r = r.push(text(format!("{total}")).size(12).color(FAINT));
        cats = cats.push(button(r).width(Length::Fill).padding([8, 12]).style(list_item(active)).on_press(Message::Category(c.id.to_string())));
    }
    let blurb = CATEGORIES.iter().find(|c| c.id == app.category).map(|c| c.blurb).unwrap_or("");
    let left = container(scrollable(column![text("CATEGORIES").size(11).font(BOLD).color(FAINT), cats].spacing(10).padding([4, 0])))
        .width(250)
        .height(Length::Fill);

    // toolbar
    let src = |s: Source, label: &'static str| {
        button(text(label).size(13)).padding([6, 12]).style(list_item(app.source == s)).on_press(Message::SourceFilter(s))
    };
    let toolbar = row![
        text_input("Search every setting by name, cvar, or what it does: clouds, vram, shadows, dlss…", &app.search)
            .on_input(Message::Search)
            .padding(10)
            .size(14)
            .style(input)
            .width(Length::Fill),
        container(row![src(Source::All, "All"), src(Source::Menu, "Menu"), src(Source::Engine, "Engine.ini")].spacing(2))
            .padding(3)
            .style(well),
    ]
    .spacing(12)
    .align_y(Alignment::Center);
    let toggles = row![
        toggler(app.show_advanced).label("Advanced").on_toggle(Message::ShowAdvanced).size(18).text_size(13),
        toggler(app.changed_only).label("Changed only").on_toggle(Message::ChangedOnly).size(18).text_size(13),
    ]
    .spacing(18)
    .align_y(Alignment::Center);

    let list: Vec<&Setting> = app.cat.ini_settings().filter(|s| matches(app, s)).collect();
    let heading = if app.changed_only {
        format!("{} setting{} Arktimizer sets or will set", list.len(), if list.len() == 1 { "" } else { "s" })
    } else if !app.search.trim().is_empty() {
        format!("{} result{} for \"{}\"", list.len(), if list.len() == 1 { "" } else { "s" }, app.search.trim())
    } else {
        format!("{} · {}", CATEGORIES.iter().find(|c| c.id == app.category).map(|c| c.label).unwrap_or(""), blurb)
    };
    let mut rows = column![].spacing(10);
    if list.is_empty() {
        rows = rows.push(
            container(text("Nothing matches. Turn on Advanced, clear the search, or look in All console variables for undocumented names.").size(14).color(MUTED))
                .padding(24),
        );
    }
    for s in list {
        rows = rows.push(setting_row(app, s));
    }
    let right = column![
        toolbar,
        row![text(heading).size(14).color(MUTED), space::horizontal(), toggles].spacing(12).align_y(Alignment::Center),
        scrollable(container(rows).padding(iced::Padding { top: 0.0, right: 16.0, bottom: 120.0, left: 0.0 })).height(Length::Fill),
    ]
    .spacing(14)
    .width(Length::Fill);
    row![left, right].spacing(24).height(Length::Fill).into()
}
