use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length};

use arktimizer_core::plan::{FileKind, backup_dir};
use arktimizer_core::util::state_dir;

use crate::gui::style::*;
use crate::gui::widgets::{card, chip_small, section};
use crate::gui::{App, Message, btn};

pub fn view(app: &App) -> Element<'_, Message> {
    let mut applied = column![].spacing(10);
    match &app.applied {
        None => {
            applied = applied.push(section("Nothing applied", "The game's files are exactly as they were before Arktimizer (or as you left them)."));
        }
        Some(a) => {
            applied = applied.push(
                row![
                    section("Applied now", "Every key Arktimizer changed, with the value it replaced"),
                                        btn("Revert everything", (!app.running).then_some(Message::RevertAll), danger),
                ]
                .align_y(Alignment::Center),
            );
            applied = applied.push(
                text(format!("{} · {} · {} settings", if a.label.is_empty() { "Custom" } else { &a.label }, a.applied_at, a.entries.len()))
                    .size(13)
                    .color(MUTED),
            );
            let mut list = column![].spacing(3);
            for e in &a.entries {
                let now = app.current.get(&e.key);
                let drifted = now.map(|v| v != &e.value).unwrap_or(true);
                let mut r = row![
                    text(e.key.file.file_name()).size(12).color(FAINT).width(150),
                    text(e.key.name.as_str()).size(13).font(MONO).width(Length::FillPortion(4)),
                    text(e.previous.clone().unwrap_or_else(|| "not set".into())).size(13).font(MONO).color(MUTED).width(Length::FillPortion(1)),
                    text("→").color(FAINT),
                    text(e.value.as_str()).size(13).font(MONO).color(ACCENT).width(Length::FillPortion(1)),
                ]
                .spacing(10)
                .align_y(Alignment::Center);
                if drifted {
                    r = r.push(chip_small("changed since", AMBER));
                }
                list = list.push(r);
            }
            applied = applied.push(list);
            if a.entries.iter().any(|e| app.current.get(&e.key) != Some(&e.value)) {
                applied = applied.push(
                    text("Keys marked 'changed since' were edited after Arktimizer set them (by you, or the game rewriting its files). Revert leaves those alone.")
                        .size(12)
                        .color(AMBER),
                );
            }
        }
    }

    let mut backups = column![
        row![
            section("Backups", "Taken before every write. The .original copies are from before Arktimizer first touched each file and are never deleted."),
                        btn("Open folder", Some(Message::Open(backup_dir())), ghost),
        ]
        .align_y(Alignment::Center)
    ]
    .spacing(6);
    if app.backups.is_empty() {
        backups = backups.push(text("No backups yet: Arktimizer has not written anything.").size(13).color(MUTED));
    }
    for b in app.backups.iter().take(40) {
        let name = b.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        backups = backups.push(
            container(
                row![
                    if b.original { chip_small("original", GREEN) } else { chip_small(if b.kind == FileKind::Engine { "Engine" } else { "Menu" }, MUTED) },
                    text(name).size(13).font(MONO).width(Length::Fill),
                    text(format!("{:.1} KB", b.size as f64 / 1024.0)).size(12).color(FAINT),
                    btn("Restore", (!app.running).then_some(Message::Restore(b.path.clone())), secondary),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .style(row_card),
        );
    }

    let mut hist = column![section("History", "Every apply, revert and restore")].spacing(6);
    if app.history.is_empty() {
        hist = hist.push(text("Nothing yet.").size(13).color(MUTED));
    }
    for h in app.history.iter().take(60) {
        hist = hist.push(
            row![
                text(h.at.as_str()).size(12).font(MONO).color(FAINT).width(190),
                text(h.label.as_str()).size(13).width(Length::Fill),
                text(format!("{} settings", h.settings)).size(12).color(MUTED),
                text(h.files.as_str()).size(12).color(FAINT).width(260),
            ]
            .spacing(10),
        );
    }
    column![
        card(applied),
        row![card(backups).width(Length::FillPortion(3)), card(hist).width(Length::FillPortion(2))].spacing(18).align_y(Alignment::Start),
        card(
            row![
                column![
                    section("Where Arktimizer keeps its records", "Private to your user (folders 0700, backups 0600): backups include GameUserSettings.ini, which holds server passwords"),
                    text(state_dir().display().to_string()).size(13).font(MONO).color(MUTED),
                ]
                .spacing(8)
                .width(Length::Fill),
                btn("Open", Some(Message::Open(state_dir())), ghost),
            ]
            .align_y(Alignment::Center)
        ),
    ]
    .spacing(18)
    .into()
}
