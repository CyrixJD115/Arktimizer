use iced::widget::{button, column, container, pick_list, row, space, text, text_input};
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
        section("Quality ladder", "Cheapest to most expensive. Auto-Tune searches this ladder."),
        tiles(app, ladder, vram, applied_label),
        fine_tune(app),
        section("Special purpose", "Not on the ladder"),
        tiles(app, special, vram, applied_label),
    ]
    .spacing(16);
    if let Some(p) = app.selected_preset.as_deref().and_then(|id| app.presets.get(id)) {
        col = col.push(detail(app, p));
    }
    col.push(yours(app)).into()
}

/// Sub-levels and per-dimension levels on top of one ladder preset.
fn fine_tune(app: &App) -> Element<'_, Message> {
    let t = &app.tuning;
    let pid = app.tune_preset.as_str();
    let ladder: Vec<Opt> = app.presets.ladder().iter().map(|p| Opt { value: p.id.clone(), label: p.name.clone() }).collect();
    let sel = ladder.iter().find(|o| o.value == pid).cloned();
    let base = t.base_levels(pid);
    let delta = t.cost_delta(pid, &app.tune_levels);
    let est = app.rec.estimates.iter().find(|e| e.preset_id == pid);
    let fps_line = match est {
        Some(e) => {
            let src = match e.source {
                gpu_db::Source::Measured(_) => "from your captures",
                gpu_db::Source::Scaled => "scaled from your captures",
                gpu_db::Source::Table => "rough estimate",
            };
            format!("~{:.0} fps ({src}; fine-tuning {:+.2} frame units)", gpu_db::tuned_fps(e.fps, pid, delta), delta)
        }
        None => format!("Fine-tuning {delta:+.2} frame units"),
    };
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
    let name = app.presets.get(pid).map(|p| t.label(p, &app.tune_levels)).unwrap_or_default();
    let mut col = column![
        section(
            "Fine-tune",
            "Pick a preset, then move it a step down or up, or set each area on its own. Medium is the preset exactly; Med-High raises the areas that look best per frame, for about half of High's cost."
        ),
        row![
            pick_list(ladder, sel, |o: Opt| Message::TunePreset(o.value)).width(170).text_size(13),
            sub("Low", "low"),
            sub("Medium", "medium"),
            sub("Med-High", "medhigh"),
            sub("High", "high"),
            space::horizontal(),
            column![text(name).size(15).font(BOLD), text(fps_line).size(12).color(MUTED)].spacing(2).align_x(Alignment::End),
            btn("Review & apply", Some(Message::TuneLoad), primary),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    ]
    .spacing(12);
    let mut grid = column![].spacing(6);
    for d in &t.dims {
        let cur = app.tune_levels.get(&d.id).copied().unwrap_or(0);
        let b = base.get(&d.id).copied().unwrap_or(0);
        let opts: Vec<Opt> = d
            .levels
            .iter()
            .enumerate()
            .map(|(i, l)| Opt {
                value: i.to_string(),
                label: format!("{}{} ({:+.2})", if i == b { "▶ " } else { "" }, l.name, l.cost - d.levels[b].cost),
            })
            .collect();
        let sel = opts.get(cur).cloned();
        let id = d.id.clone();
        grid = grid.push(
            container(
                row![
                    column![
                        row![text(d.name.as_str()).size(13).font(BOLD)]
                            .push(if cur != b { chip_small("changed", ACCENT) } else { chip_small("preset", FAINT) })
                            .spacing(8)
                            .align_y(Alignment::Center),
                        text(d.desc.as_str()).size(11).color(FAINT),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    pick_list(opts, sel, move |o: Opt| Message::TuneDim(id.clone(), o.value.parse().unwrap_or(0))).width(300).text_size(12),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(row_card),
        );
    }
    col = col.push(grid);
    card(col).into()
}

/// The player's own presets: save the current draft, load or delete saved ones.
fn yours(app: &App) -> Element<'_, Message> {
    let n = app.draft.len();
    let can_save = n > 0 && !app.save_name.trim().is_empty();
    let mut col = column![
        section("Your presets", "Save the settings you have now (the editor's draft) under a name. Files can be shared: drop one in the folder and it appears here."),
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
                    btn("Share", Some(Message::Share(crate::gui::ShareWhat::Preset(u.path.clone()))), ghost),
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
    let names = ["Low", "Medium", "High", "Epic", "Cinematic"];
    let mut summary = p.summary.clone();
    if summary.len() > 150 {
        let cut = summary.char_indices().take_while(|(i, _)| *i < 147).last().map(|(i, _)| i).unwrap_or(0);
        summary.truncate(cut);
        summary.push('…');
    }
    let body = column![
        chips,
        text(p.name.as_str()).size(20).font(HEAVY).color(if too_big { MUTED } else { TEXT }),
        text(format!("Menu base: {}", names.get(p.sg as usize).copied().unwrap_or("?"))).size(12).color(FAINT),
        text(summary).size(13).color(MUTED),
        space::vertical(),
        text(format!("{} Engine.ini · {} menu settings", p.engine.len() + p.nvidia.len(), p.gus.len() + SG_GROUPS.len()))
            .size(12)
            .color(FAINT),
    ]
    .spacing(6)
    .height(196);
    button(body).width(Length::Fill).padding(16).style(tile(selected)).on_press(Message::SelectPreset(p.id.clone())).into()
}

fn detail<'a>(app: &'a App, p: &'a Preset) -> Element<'a, Message> {
    let plan = app.presets.resolve(&app.cat, p, app.preset_hw);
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
    let too_big = app.preset_hw.vram_mib.is_some_and(|v| v < p.min_vram_mib);
    let mut head = column![
        row![
            column![text(p.name.as_str()).size(24).font(HEAVY), text(p.summary.as_str()).size(13).color(MUTED)].spacing(4).width(Length::Fill),
            btn("Preview & apply", Some(Message::LoadPreset(p.id.clone())), if too_big { amber } else { primary }),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
    ]
    .spacing(6);
    if too_big {
        head = head.push(
            text("This preset is meant for GPUs with more VRAM than yours. Expect stutter and very low 1% lows; Arktimizer still caps textures for your card.")
                .size(13)
                .color(AMBER),
        );
    }
    if let Some(cap) = app.presets.cap_for(app.preset_hw.vram_mib) {
        head = head.push(text(format!("VRAM cap for your {} card is applied: {}.", cap.tier, cap_text(cap))).size(12).color(FAINT));
    }
    card(
        column![
            head,
            section("Menu quality levels", "What each in-game quality group is set to"),
            sg,
            row![
                column![section("Menu settings", "GameUserSettings.ini"), menu].spacing(10).width(Length::Fill),
                column![section("Beyond the menu", "Engine.ini [SystemSettings]"), engine].spacing(10).width(Length::Fill),
            ]
            .spacing(28),
        ]
        .spacing(18),
    )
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
