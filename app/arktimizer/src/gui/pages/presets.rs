use iced::widget::{button, column, container, pick_list, row, space, text, text_input, tooltip};
use iced::{Alignment, Element, Length};

use arktimizer_core::plan::FileKind;
use arktimizer_core::preset::{Preset, SG_GROUPS};

use crate::gui::style::*;
use crate::gui::widgets::{Opt, card, chip_small, section};
use arktimizer_core::gpu_db;
use crate::gui::{App, Message, btn};

pub fn view(app: &App) -> Element<'_, Message> {
    let vram = app.preset_hw.vram_mib;
    let applied_label = app.applied.as_ref().map(|a| a.label.as_str()).unwrap_or("");
    let ladder: Vec<&Preset> = app.presets.presets.iter().filter(|p| p.ladder).collect();
    let special: Vec<&Preset> = app.presets.presets.iter().filter(|p| !p.ladder).collect();

    let mut col = column![
        section("Quality ladder", "Cheapest to most expensive. Pick one to fine-tune and apply it; Auto-Tune searches this ladder."),
        tiles(app, ladder, vram, applied_label),
        section("Special purpose", "For a job rather than a quality level"),
        tiles(app, special, vram, applied_label),
    ]
    .spacing(16);
    match app.selected_preset.as_deref().and_then(|id| app.presets.get(id)) {
        Some(p) if p.ladder => col = col.push(fine_tune(app, p)),
        Some(p) => col = col.push(special_panel(app, p)),
        None => {}
    }
    col.push(yours(app)).into()
}

/// Name, summary and the VRAM notes of a preset, with its one apply button.
fn header<'a>(app: &'a App, p: &'a Preset, title: String, sub: Option<String>, apply: Message) -> Element<'a, Message> {
    let too_big = app.preset_hw.vram_mib.is_some_and(|v| v < p.min_vram_mib);
    let mut right = column![].spacing(2).align_x(Alignment::End);
    if let Some(sub) = sub {
        right = right.push(text(sub).size(12).color(MUTED));
    }
    let mut head = column![
        row![
            column![text(title).size(22).font(HEAVY), text(p.summary.as_str()).size(13).color(MUTED)].spacing(4).width(Length::Fill),
            right,
            btn("Review & apply", Some(apply), if too_big { amber } else { primary }),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
    ]
    .spacing(6);
    if too_big {
        head = head.push(
            text("Meant for GPUs with more VRAM than yours: expect stutter and low 1% lows. Arktimizer still caps textures for your card.")
                .size(12)
                .color(AMBER),
        );
    }
    if let Some(cap) = app.presets.cap_for(app.preset_hw.vram_mib) {
        head = head.push(text(format!("VRAM cap for your {} card applies: {}.", cap.tier, cap_text(cap))).size(11).color(FAINT));
    }
    head.into()
}

/// The selected ladder preset: sub-levels and per-area levels, then every setting on request.
fn fine_tune<'a>(app: &'a App, p: &'a Preset) -> Element<'a, Message> {
    let t = &app.tuning;
    let pid = p.id.as_str();
    let base = t.base_levels(pid);
    let delta = t.cost_delta(pid, &app.tune_levels);
    let fps_line = app.rec.estimates.iter().find(|e| e.preset_id == pid).map(|e| {
        let src = match e.source {
            gpu_db::Source::Measured(_) => "from your captures",
            gpu_db::Source::Scaled => "scaled from your captures",
            gpu_db::Source::Table => "rough estimate",
        };
        format!("~{:.0} fps, {src}", gpu_db::tuned_fps(e.fps, pid, delta))
    });
    let medium = t.shifted(pid, 0);
    let high = t.shifted(pid, 1);
    let sub = |label: &'static str, key: &'static str| {
        let target = t.sub_levels(pid, key).unwrap_or_default();
        // At the ends of a preset's range a step changes nothing, and Med-High equals High when High raises only one area:
        // show such a step as unavailable rather than selected.
        let possible = key == "medium" || (target != medium && (key != "medhigh" || target != high));
        let on = possible && app.tune_levels == target;
        btn(label, possible.then_some(Message::TuneSub(key)), if on { primary } else { secondary })
    };
    let steps = row![
        sub("Low", "low"),
        sub("Medium", "medium"),
        sub("Med-High", "medhigh"),
        sub("High", "high"),
        text("Medium is the preset as designed. Med-High raises the areas that look best per frame, for about half of High's cost. Or set each area below.")
            .size(12)
            .color(FAINT)
            .width(Length::Fill),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let area = |d: &'a arktimizer_core::tuning::Dim| -> Element<'a, Message> {
        let cur = app.tune_levels.get(&d.id).copied().unwrap_or(0);
        let b = base.get(&d.id).copied().unwrap_or(0);
        let opts: Vec<Opt> = d
            .levels
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let label = if i == b { format!("{} · preset", l.name) } else { format!("{} · {:+.2} cost", l.name, l.cost - d.levels[b].cost) };
                Opt { value: i.to_string(), label }
            })
            .collect();
        let sel = opts.get(cur).cloned();
        let id = d.id.clone();
        let mut name = row![text(d.name.as_str()).size(13).font(BOLD)].spacing(8).align_y(Alignment::Center);
        if cur != b {
            name = name.push(chip_small("changed", ACCENT));
        }
        container(
            row![
                tooltip(name, container(text(d.desc.as_str()).size(12)).padding(10).max_width(340).style(well), tooltip::Position::Top),
                space::horizontal(),
                pick_list(opts, sel, move |o: Opt| Message::TuneDim(id.clone(), o.value.parse().unwrap_or(0))).width(240).text_size(12),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .width(Length::Fill)
        .style(row_card)
        .into()
    };
    let mut grid = column![].spacing(6);
    for pair in t.dims.chunks(2) {
        let mut r = row![].spacing(8);
        for d in pair {
            r = r.push(container(area(d)).width(Length::FillPortion(1)));
        }
        if pair.len() == 1 {
            r = r.push(space().width(Length::FillPortion(1)));
        }
        grid = grid.push(r);
    }
    let mut col = column![
        header(app, p, t.label(p, &app.tune_levels), fps_line, Message::TuneLoad),
        steps,
        grid,
    ]
    .spacing(14);
    col = col.push(show_all(app, || t.plan_for(&app.cat, &app.presets, p, app.preset_hw, &app.tune_levels)));
    card(col).into()
}

/// A special-purpose preset: no fine-tuning, just what it sets.
fn special_panel<'a>(app: &'a App, p: &'a Preset) -> Element<'a, Message> {
    let col = column![header(app, p, p.name.clone(), None, Message::LoadPreset(p.id.clone()))]
        .push(show_all(app, || app.presets.resolve(&app.cat, p, app.preset_hw)))
        .spacing(14);
    card(col).into()
}

/// "Show every setting" and, when open, the menu levels and every key the plan writes.
fn show_all<'a>(app: &'a App, plan: impl FnOnce() -> arktimizer_core::plan::Plan) -> Element<'a, Message> {
    let toggle = btn(
        if app.preset_all_open { "Hide the settings list" } else { "Show every setting it writes" },
        Some(Message::PresetShowAll(!app.preset_all_open)),
        ghost,
    );
    if !app.preset_all_open {
        return toggle.into();
    }
    column![toggle, all_settings(app, &plan())].spacing(14).into()
}

/// The player's own presets: save the current draft, load or delete saved ones.
fn yours(app: &App) -> Element<'_, Message> {
    let n = app.draft.len();
    let can_save = n > 0 && !app.save_name.trim().is_empty();
    let mut col = column![
        section("Your presets", "Save the editor's draft under a name. Share one with the project, or drop a preset file someone sent you into the folder."),
        row![
            text_input("Name, e.g. Low+ with nicer clouds", &app.save_name)
                .on_input(Message::SaveName)
                .on_submit(Message::SaveUserPreset)
                .padding(9)
                .size(13)
                .style(input)
                .width(Length::Fill),
            btn(format!("Save {n} settings"), can_save.then_some(Message::SaveUserPreset), primary),
            btn("Open folder", Some(Message::Open(arktimizer_core::userpreset::dir())), ghost),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    ]
    .spacing(12);
    if app.user_presets.is_empty() {
        col = col.push(text("No saved presets yet.").size(13).color(MUTED));
    }
    for u in &app.user_presets {
        let engine = u.plan.values.keys().filter(|k| k.file == FileKind::Engine).count();
        col = col.push(
            container(
                row![
                    column![
                        text(u.name.as_str()).size(14).font(BOLD),
                        text(format!(
                            "{} menu · {} Engine.ini{}",
                            u.plan.len() - engine,
                            engine,
                            if u.saved_at.is_empty() { String::new() } else { format!(" · saved {}", u.saved_at.get(..10).unwrap_or(&u.saved_at)) }
                        ))
                        .size(12)
                        .color(MUTED),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    btn("Load and review", Some(Message::LoadUserPreset(u.path.clone())), secondary),
                    btn("Share on GitHub", Some(Message::Share(crate::gui::ShareWhat::Preset(u.path.clone()))), secondary),
                    btn("Delete", Some(Message::DeleteUserPreset(u.path.clone())), ghost),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([10, 14])
            .width(Length::Fill)
            .style(row_card),
        );
    }
    for e in &app.user_preset_errors {
        col = col.push(text(format!("⚠ Skipped {e}")).size(12).color(AMBER));
    }
    card(col).into()
}

fn tiles<'a>(app: &'a App, list: Vec<&'a Preset>, vram: Option<u64>, applied_label: &'a str) -> iced::widget::Column<'a, Message> {
    let mut rows = column![].spacing(14);
    for chunk in list.chunks(4) {
        let mut r = row![].spacing(14);
        for p in chunk {
            r = r.push(preset_tile(app, p, vram, applied_label));
        }
        for _ in chunk.len()..4 {
            r = r.push(space().width(Length::Fill));
        }
        rows = rows.push(r);
    }
    rows
}

fn preset_tile<'a>(app: &'a App, p: &'a Preset, vram: Option<u64>, applied_label: &str) -> Element<'a, Message> {
    let selected = app.selected_preset.as_deref() == Some(p.id.as_str());
    let too_big = vram.is_some_and(|v| v < p.min_vram_mib);
    let mut chips = row![chip_small(p.tag.as_str(), if p.id == "ultraplus" || p.id == "cinematic" { AMBER } else { ACCENT })].spacing(6);
    if app.rec.preset_id == p.id {
        chips = chips.push(chip_small("Recommended", GREEN));
    }
    if applied_label == p.name {
        chips = chips.push(chip_small("Applied", BLUE));
    }
    if too_big {
        chips = chips.push(chip_small(format!("needs {} GB", nominal_gb(p.min_vram_mib)), RED));
    }
    let mut summary = p.summary.clone();
    if summary.len() > 150 {
        let cut = summary.char_indices().take_while(|(i, _)| *i < 147).last().map(|(i, _)| i).unwrap_or(0);
        summary.truncate(cut);
        summary.push('…');
    }
    let body = column![
        chips,
        text(p.name.as_str()).size(20).font(HEAVY).color(if too_big { MUTED } else { TEXT }),
        text(summary).size(13).color(MUTED),
    ]
    .spacing(6)
    .height(170);
    button(body).width(Length::Fill).padding(16).style(tile(selected)).on_press(Message::SelectPreset(p.id.clone())).into()
}

fn all_settings<'a>(app: &'a App, plan: &arktimizer_core::plan::Plan) -> Element<'a, Message> {
    let names = ["Low", "Med", "High", "Epic", "Cine"];
    let mut sg = row![].spacing(10);
    for g in SG_GROUPS {
        let lvl = plan.get(&arktimizer_core::plan::Key::gus("ScalabilityGroups", g)).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        let mut cells = column![].spacing(3);
        for i in (0..4).rev() {
            cells = cells.push(container(space().width(26).height(7)).style(bar_cell(lvl >= i, ACCENT)));
        }
        sg = sg.push(
            column![
                cells,
                text(g.trim_start_matches("sg.").trim_end_matches("Quality").replace("GlobalIllumination", "GI").replace("AntiAliasing", "AA"))
                    .size(11)
                    .color(MUTED),
                text(names.get(lvl).copied().unwrap_or("?")).size(11).color(FAINT),
            ]
            .spacing(4)
            .align_x(Alignment::Center)
            .width(Length::Fill),
        );
    }
    let mut menu = column![].spacing(4);
    let mut engine = column![].spacing(4);
    for (k, v) in &plan.values {
        if k.section == "ScalabilityGroups" {
            continue;
        }
        let s = match k.file {
            FileKind::Engine => app.cat.engine(&k.name),
            FileKind::Gus => app.cat.gus(&k.name),
        };
        let label = s.map(|s| s.label.clone()).unwrap_or_else(|| k.name.clone());
        let shown = s.and_then(|s| s.option_label(v)).map(|l| format!("{l} ({v})")).unwrap_or_else(|| v.clone());
        let line = row![text(label).size(13).width(Length::Fill), text(shown).size(13).font(MONO).color(ACCENT)].spacing(8);
        match k.file {
            FileKind::Engine => engine = engine.push(line),
            FileKind::Gus => menu = menu.push(line),
        }
    }
    column![
        section("Menu quality levels", "What each in-game quality group is set to"),
        sg,
        row![
            column![section("Menu settings", "GameUserSettings.ini"), menu].spacing(10).width(Length::Fill),
            column![section("Beyond the menu", "Engine.ini [SystemSettings]"), engine].spacing(10).width(Length::Fill),
        ]
        .spacing(28),
    ]
    .spacing(18)
    .into()
}

fn cap_text(c: &arktimizer_core::preset::Cap) -> String {
    let mut parts: Vec<String> =
        c.max_sg.iter().map(|(g, l)| format!("{} ≤ {}", g.trim_start_matches("sg.").trim_end_matches("Quality"), l)).collect();
    parts.extend(c.engine.iter().map(|(k, v)| format!("{k}={v}")));
    parts.join(", ")
}

/// Nominal card size for a VRAM threshold (cards report a little under their marketed size).
pub fn nominal_gb(mib: u64) -> u64 {
    match mib {
        0..=4096 => 4,
        4097..=6144 => 6,
        6145..=8192 => 8,
        8193..=10240 => 10,
        10241..=12288 => 12,
        _ => mib.div_ceil(1024),
    }
}
