use iced::widget::{column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use arktimizer_core::plan::FileKind;

use crate::gui::style::*;
use crate::gui::widgets::chip_small;
use crate::gui::{App, Message, Page, Review, btn};

pub fn view<'a>(app: &'a App, r: &'a Review) -> Element<'a, Message> {
    let revert = app.draft.is_empty();
    let title = if revert {
        "Revert everything Arktimizer applied?".to_string()
    } else {
        format!("Apply {}?", if app.draft_label.is_empty() { "these settings" } else { &app.draft_label })
    };
    let engine = r.changes.iter().filter(|c| c.key.file == FileKind::Engine).count();
    let menu = r.changes.len() - engine;
    let mut list = column![].spacing(3);
    for (kind, heading) in [(FileKind::Gus, "Menu settings · GameUserSettings.ini"), (FileKind::Engine, "Beyond the menu · Engine.ini")] {
        let items: Vec<_> = r.changes.iter().filter(|c| c.key.file == kind).collect();
        if items.is_empty() {
            continue;
        }
        list = list.push(text(heading).size(12).font(BOLD).color(FAINT));
        for c in items {
            let label = match kind {
                FileKind::Engine => app.cat.engine(&c.key.name),
                FileKind::Gus => app.cat.gus(&c.key.name),
            }
            .map(|s| s.label.clone())
            .unwrap_or_else(|| c.key.name.clone());
            list = list.push(
                row![
                    column![text(label).size(13), text(c.key.name.as_str()).size(11).font(MONO).color(FAINT)].width(Length::FillPortion(5)),
                    text(c.before.clone().unwrap_or_else(|| "not set".into())).size(13).font(MONO).color(MUTED).width(Length::FillPortion(2)),
                    text("→").color(FAINT),
                    text(c.after.clone().unwrap_or_else(|| "not set".into())).size(13).font(MONO).color(ACCENT).width(Length::FillPortion(2)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }
        list = list.push(space().height(8));
    }
    if r.changes.is_empty() && r.error.is_none() {
        list = list.push(text("Your files already have exactly these values.").size(14).color(MUTED));
    }
    let mut notes = column![].spacing(6);
    if menu > 0 {
        notes = notes.push(
            text(format!(
                "{menu} of these are in-game menu settings (GameUserSettings.ini). Arktimizer only writes graphics keys there; everything else in that file is left byte-for-byte as it is."
            ))
            .size(12)
            .color(MUTED),
        );
    }
    notes = notes.push(text("Both files are backed up first. Undo any time from Backups & history.").size(12).color(MUTED));
    for w in &r.warnings {
        notes = notes.push(text(format!("Note: {w}")).size(12).color(AMBER));
    }
    if let Some(e) = &r.error {
        notes = notes.push(text(e.as_str()).size(13).color(RED));
    }
    if app.running {
        notes = notes.push(text("ARK is running. Quit it first: it reads these files at startup and rewrites GameUserSettings.ini when it exits.").size(13).color(AMBER));
    }
    let can_apply = !app.running && r.error.is_none() && (!r.changes.is_empty() || revert || app.applied.is_none());
    container(
        column![
            row![
                text(title).size(22).font(HEAVY),
                space::horizontal(),
                chip_small(format!("{menu} menu"), ACCENT),
                chip_small(format!("{engine} Engine.ini"), MUTED),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            container(scrollable(list).height(Length::Shrink)).max_height(440.0),
            notes,
            row![
                btn("Cancel", Some(Message::CloseReview), ghost),
                space::horizontal(),
                btn("Edit first", Some(Message::CloseReviewTo(Page::Editor)), secondary),
                btn(if revert { "Revert" } else { "Apply" }, can_apply.then_some(Message::ConfirmApply), if revert { danger } else { primary }),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(16),
    )
    .padding(24)
    .max_width(860)
    .style(modal)
    .into()
}
