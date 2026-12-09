use iced::widget::{column, container, pick_list, row, text, text_input, toggler};
use iced::{Alignment, Element, Length};

use arktimizer_core::catalog::{Kind, Setting};

use crate::gui::style::*;
use crate::gui::widgets::{Opt, card, chip_small, evidence_chip, section};
use crate::gui::{App, Message, btn};

pub fn view(app: &App) -> Element<'_, Message> {
    let line = app.launch.render();
    let nvidia = app.preset_hw.nvidia;
    // Steam lines that differ from the builder (old pre-rename paths count as the same line: see old_paths).
    let normalized = |o: &str| arktimizer_core::steam::LaunchLine::parse(&arktimizer_core::util::modernize_launch_options(o)).render();
    let differing: Vec<(usize, &(String, String))> = app.steam_options.iter().enumerate().filter(|(_, (_, o))| normalized(o) != line).collect();
    let exact = app.steam_options.iter().all(|(_, o)| arktimizer_core::steam::LaunchLine::parse(o).render() == line);
    let in_steam: Element<'_, Message> = if !app.steam_options.is_empty() && exact {
        chip_small("Matches Steam", GREEN)
    } else {
        column![].into()
    };

    let output = container(
        column![
            row![
                section("Your launch options", "Paste into Steam → ARK: Survival Ascended → Properties → General → Launch Options"),
                in_steam,
                btn("Copy", Some(Message::Copy(line.clone())), primary),
                btn("Launch ARK", Some(Message::LaunchGame), secondary),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            container(text(line.clone()).size(14).font(MONO).color(ACCENT)).padding(14).width(Length::Fill).style(well),
            myth_warning(app),
            old_paths(app),
            text("Arktimizer never edits Steam's files: Steam overwrites them while it runs. Copy, paste, done.").size(12).color(FAINT),
        ]
        .spacing(12),
    )
    .padding(20)
    .width(Length::Fill)
    .style(card_hi);

    let mut steam = column![section("Steam has different launch options", "Read from Steam's localconfig.vdf (read-only)")].spacing(10);
    if app.steam_options.is_empty() {
        steam = steam.push(text("No launch options found for ARK (it may never have been started from this Steam account).").size(13).color(MUTED));
    }
    let accounts = app.steam_options.len();
    for (i, (id, o)) in differing {
        let account: Element<'_, Message> =
            if accounts > 1 { text(format!("Steam account {id}")).size(12).color(FAINT).into() } else { column![].into() };
        steam = steam.push(
            row![
                column![account, text(if o.is_empty() { "(empty)".to_string() } else { o.clone() }).size(13).font(MONO)]
                    .spacing(3)
                    .width(Length::Fill),
                btn("Load into builder", Some(Message::LoadSteam(i)), secondary),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }

    let bench = card(
        row![
            column![
                section("Arktimizer benchmark logging", "Adds MangoHud with Arktimizer's own config. Needed for the Benchmark and Auto-Tune pages."),
                text(if arktimizer_core::mangohud::mangohud_installed() {
                    "MangoHud is installed."
                } else {
                    "MangoHud was not found. Install it first (Arch: pacman -S mangohud)."
                })
                .size(12)
                .color(if arktimizer_core::mangohud::mangohud_installed() { FAINT } else { AMBER }),
            ]
            .spacing(6)
            .width(Length::Fill),
            toggler(app.bench_env).on_toggle(Message::BenchEnv).size(22),
        ]
        .align_y(Alignment::Center),
    );

    let mut env = column![section("Linux & Proton", "Environment variables and wrappers, placed before %command%")].spacing(10);
    for s in app.cat.env_settings().filter(|s| !s.myth) {
        if s.key == "MANGOHUD" {
            continue;
        }
        env = env.push(env_row(app, s, nvidia));
    }
    let mut args = column![section("Game arguments", "Placed after %command%. Every one here was found in ASA's binary.")].spacing(10);
    for s in app.cat.launch_settings().filter(|s| !s.myth) {
        args = args.push(arg_row(app, s));
    }
    let mut myths = column![section(
        "Myths: these do nothing for ASA",
        "Popular in guides and ProtonDB reports, but absent from ASA's binary, meant for another engine, or debugging switches that cost performance"
    )]
    .spacing(10);
    for s in app.cat.launch_settings().chain(app.cat.env_settings()).filter(|s| s.myth) {
        let in_line = app.launch.arg_value(&s.key).is_some() || app.launch.env_value(&s.key).is_some();
        let mut head = row![text(s.label.as_str()).size(14).font(MONO).color(TEXT), evidence_chip(&s.evidence, true)].spacing(10).align_y(Alignment::Center);
        if in_line {
            head = head.push(chip_small("in your launch options", RED));
            let msg = if app.launch.env_value(&s.key).is_some() {
                Message::EnvSet(s.key.clone(), None)
            } else {
                Message::ArgSet(s.key.clone(), None)
            };
            head = head.push(btn("Remove", Some(msg), ghost));
        }
        myths = myths.push(
            container(column![head, text(s.desc.as_str()).size(13).color(MUTED)].spacing(4)).padding([10, 14]).width(Length::Fill).style(row_card),
        );
    }

    let show_steam = app.steam_options.is_empty() || app.steam_options.iter().any(|(_, o)| normalized(o) != line);
    let middle: Element<'_, Message> = if show_steam {
        row![card(steam).width(Length::FillPortion(3)), bench.width(Length::FillPortion(2))].spacing(18).into()
    } else {
        bench.into()
    };
    column![
        output,
        middle,
        card(args),
        card(env),
        card(myths),
    ]
    .spacing(18)
    .into()
}

fn head<'a>(s: &'a Setting) -> Element<'a, Message> {
    column![
        row![text(s.label.as_str()).size(14).font(BOLD), evidence_chip(&s.evidence, false)].spacing(8).align_y(Alignment::Center),
        text(s.key.as_str()).size(12).font(MONO).color(FAINT),
    ]
    .spacing(2)
    .width(Length::Fill)
    .into()
}

fn env_row<'a>(app: &'a App, s: &'a Setting, nvidia: bool) -> Element<'a, Message> {
    let applies = match s.gpu.as_deref() {
        Some("nvidia") => nvidia,
        Some("amd") => app.hw.gpus.iter().any(|g| g.vendor == "AMD"),
        _ => true,
    };
    let control: Element<'a, Message> = match s.kind {
        Kind::Wrapper => {
            let k = s.key.clone();
            toggler(app.launch.has_wrapper(&s.key)).on_toggle(move |b| Message::Wrapper(k.clone(), b)).size(20).into()
        }
        Kind::Enum => {
            let mut opts = vec![Opt { value: String::new(), label: "not set".into() }];
            opts.extend(s.options.iter().map(|(v, l)| Opt { value: v.clone(), label: format!("{l} ({v})") }));
            let cur = app.launch.env_value(&s.key).unwrap_or("");
            let sel = opts.iter().find(|o| o.value == cur).cloned();
            let k = s.key.clone();
            pick_list(opts, sel, move |o: Opt| Message::EnvSet(k.clone(), (!o.value.is_empty()).then_some(o.value)))
                .width(230)
                .text_size(13)
                .into()
        }
        _ => {
            let k = s.key.clone();
            text_input("not set", app.launch.env_value(&s.key).unwrap_or(""))
                .on_input(move |v| Message::EnvSet(k.clone(), (!v.is_empty()).then_some(v)))
                .width(230)
                .size(13)
                .padding(7)
                .font(MONO)
                .style(input)
                .into()
        }
    };
    let mut top = row![head(s), control].spacing(12).align_y(Alignment::Center);
    if !applies {
        top = top.push(chip_small(if s.gpu.as_deref() == Some("nvidia") { "NVIDIA only" } else { "AMD only" }, MUTED));
    }
    let mut col = column![top, text(s.desc.as_str()).size(12).color(MUTED)].spacing(6);
    if let Some(n) = &s.note {
        col = col.push(text(format!("Note: {n}")).size(12).color(FAINT));
    }
    if let Some(w) = &s.warn {
        col = col.push(text(format!("⚠ {w}")).size(12).color(AMBER));
    }
    if s.key == "WINE_CPU_TOPOLOGY"
        && let Some(p) = arktimizer_core::hw::performance_cpus()
    {
        let v = arktimizer_core::hw::wine_topology(&p);
        col = col.push(
            row![
                btn(format!("Use performance cores only ({v})"), Some(Message::EnvSet(s.key.clone(), Some(v.clone()))), secondary),
                text(format!("Your CPU is hybrid: {} of its threads are on performance cores (from /sys/devices/cpu_core).", p.len()))
                    .size(12)
                    .color(FAINT),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }
    container(col).padding([10, 14]).width(Length::Fill).style(row_card).into()
}

fn arg_row<'a>(app: &'a App, s: &'a Setting) -> Element<'a, Message> {
    let current = app.launch.arg_value(&s.key);
    let control: Element<'a, Message> = match s.kind {
        Kind::Flag => {
            let k = s.key.clone();
            toggler(current.is_some()).on_toggle(move |b| Message::ArgSet(k.clone(), b.then(String::new))).size(20).into()
        }
        _ => {
            let k = s.key.clone();
            let w = if s.key == "-ExecCmds=" { 340 } else { 140 };
            let ph = if s.key == "-ExecCmds=" { "r.Cmd 1, t.MaxFPS 60" } else { "not set" };
            let on_input = move |v: String| {
                if k == "-ExecCmds=" { Message::ExecCmds(v) } else { Message::ArgSet(k.clone(), (!v.is_empty()).then_some(v)) }
            };
            text_input(ph, current.as_deref().unwrap_or("")).on_input(on_input).width(w).size(13).padding(7).font(MONO).style(input).into()
        }
    };
    let mut col = column![row![head(s), control].spacing(12).align_y(Alignment::Center), text(s.desc.as_str()).size(12).color(MUTED)].spacing(6);
    if let Some(w) = &s.warn {
        col = col.push(text(format!("⚠ {w}")).size(12).color(AMBER));
    }
    if s.key == "-ExecCmds=" {
        let n = app.draft.values.keys().filter(|k| k.file == arktimizer_core::plan::FileKind::Engine).count();
        let len = current.as_deref().map(str::len).unwrap_or(0);
        col = col.push(
            row![
                btn("Fill from Arktimizer's Engine.ini settings", (n > 0).then_some(Message::ExecFromPlan), secondary),
                text(format!(
                    "{n} settings. A backup route if ARK ignores or rewrites Engine.ini: the game runs them as console commands at startup."
                ))
                .size(12)
                .color(FAINT),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
        if len > 900 {
            col = col.push(
                text(format!("⚠ {len} characters: very long launch options may be cut off. Keep the most important settings."))
                    .size(12)
                    .color(AMBER),
            );
        }
    }
    container(col).padding([10, 14]).width(Length::Fill).style(row_card).into()
}

/// A visible warning when the line carries options that do nothing for ASA.
fn myth_warning(app: &App) -> Element<'_, Message> {
    let myths = app.myths_in_line();
    if myths.is_empty() {
        return column![].into();
    }
    let n = myths.len();
    row![
        text("⚠").size(14).color(AMBER),
        text(format!(
            "{} {} nothing for ASA: {}. {} not in the game's binary (see Myths below).",
            n,
            if n == 1 { "option here does" } else { "options here do" },
            myths.join(", "),
            if n == 1 { "It is" } else { "They are" },
        ))
        .size(13)
        .color(AMBER)
        .width(Length::Fill),
        btn(if n == 1 { "Remove it" } else { "Remove them" }, Some(Message::RemoveMyths), amber),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

/// Steam launch options still naming the folder from before the rename. They work (Arktimizer left links), but copying the
/// line above into Steam moves them to the new paths.
fn old_paths(app: &App) -> Element<'_, Message> {
    if app.steam_options.iter().any(|(_, o)| o.contains("fidelity-optimizer")) {
        text("Steam still uses the old fidelity-optimizer folder. It keeps working through a link; the line above has the new arktimizer paths, so paste it into Steam when convenient.")
            .size(12)
            .color(AMBER)
            .into()
    } else {
        column![].into()
    }
}
