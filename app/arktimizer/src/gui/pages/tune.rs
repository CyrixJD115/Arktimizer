use iced::widget::{column, container, row, slider, space, text, toggler};
use iced::{Alignment, Element, Length};

use arktimizer_core::autotune::vram_mib;

use crate::gui::style::*;
use crate::gui::widgets::{card, chip_small, section};
use crate::gui::{App, Message, btn};

pub fn view(app: &App) -> Element<'_, Message> {
    match &app.tune {
        None => setup(app),
        Some(_) => session(app),
    }
}

fn setup(app: &App) -> Element<'_, Message> {
    let ladder = app.presets.usable_ladder(app.preset_hw.vram_mib);
    let start = app.presets.get(&app.rec.preset_id).map(|p| p.name.clone()).unwrap_or_default();
    let mut path = row![].spacing(6).align_y(Alignment::Center);
    for (i, p) in ladder.iter().enumerate() {
        if i > 0 {
            path = path.push(text("›").color(FAINT));
        }
        path = path.push(chip_small(p.name.as_str(), if p.id == app.rec.preset_id { ACCENT } else { MUTED }));
    }
    let low_need = app.tune_target * app.tune_low;
    let max_runs = (usize::BITS - ladder.len().leading_zeros()) as usize + app.tune_refine;
    let goal = card(
        column![
            section("Your goal", "Auto-Tune keeps the best-looking settings that meet all three"),
            goal_row("Average frame rate", format!("{:.0} fps", app.tune_target), slider(30.0..=360.0, app.tune_target, Message::TuneTarget).step(5.0).into()),
            frame_gen_hint(app),
            goal_row(
                "1% lows at least",
                format!("{:.0}% of target = {:.0} fps", app.tune_low * 100.0, low_need),
                slider(0.4..=0.9, app.tune_low, Message::TuneLow).step(0.05).into()
            ),
            goal_row(
                "Fine-tuning steps",
                format!("{} extra runs at most", app.tune_refine),
                slider(0.0..=10.0, app.tune_refine as f64, |v| Message::TuneRefine(v.round() as usize)).step(1.0).into()
            ),
            text(match app.preset_hw.vram_mib {
                Some(v) => format!("VRAM limit: a run fails if 99th-percentile VRAM use passes {:.1} GB (95% of your card).", v as f64 * 0.95 / 1024.0),
                None => "VRAM limit: not checked (VRAM size unknown).".into(),
            })
            .size(13)
            .color(FAINT),
        ]
        .spacing(16),
    );
    let how = card(
        column![
            section("How it works", "Each run needs a game restart, so Auto-Tune keeps them few"),
            row![text("Ladder").size(13).color(MUTED).width(90), path.wrap()].spacing(10),
            text(format!(
                "1. Starts at {start} (your hardware estimate) and binary-searches the ladder for the highest preset that meets the goal.\n\
2. Then fine-tunes on top of it: raises one area a step (shadows, clouds, fog, lighting…) or adds a small extra tweak, best look per cost first, keeping each that still passes.\n\
3. If even the cheapest preset misses, it looks for savings instead: cheaper tweaks, then lowering areas one by one.\n\
4. A run far slower than an earlier run of settings that cost at least as much is treated as a bad launch (frame generation not started, shaders compiling) and captured again.\n\
5. Applies the winner. At most about {max_runs} runs of {} seconds each.",
                app.bench_seconds
            ))
            .size(13)
            .color(MUTED),
            text("For every run: Arktimizer applies the settings → you start ARK and go to your test spot → press Left Shift + F2 (or let the capture start by itself, Benchmark page) → wait for the capture to finish → quit ARK. Arktimizer notices the new log and moves on by itself.")
                .size(13),
            toggler(app.tune_autolaunch)
                .label("Start ARK by itself for the next run (through Steam, with your launch options)")
                .on_toggle(Message::TuneAutolaunch)
                .size(18)
                .text_size(13),
            text("Needs MangoHud and Arktimizer benchmark logging in your launch options (Launch & Proton page). Use the same spot every run.").size(12).color(FAINT),
        ]
        .spacing(12),
    );
    let can_start = app.game.is_some() && !app.running;
    let start_row = row![
        btn("Start Auto-Tune", can_start.then_some(Message::TuneStart), primary),
        text(if app.running {
            "Quit ARK first."
        } else if !app.bench_env {
            "Tip: turn on Arktimizer benchmark logging on the Launch & Proton page first."
        } else {
            "Your current settings are remembered and can be restored at any point."
        })
        .size(13)
        .color(if app.running { AMBER } else { MUTED }),
    ]
    .spacing(14)
    .align_y(Alignment::Center);
    column![row![goal.width(Length::FillPortion(1)), how.width(Length::FillPortion(1))].spacing(18), start_row].spacing(18).into()
}

fn session(app: &App) -> Element<'_, Message> {
    let t = app.tune.as_ref().expect("session");
    let done = t.tuner.is_done();
    let runs = t.tuner.history.len();
    let cand = t.tuner.candidate();
    let now = cand.as_ref().map(|c| t.describe(c)).unwrap_or_else(|| t.describe(&t.tuner.best()));
    let status_color = if done { GREEN } else if app.running { AMBER } else { ACCENT };
    let waiting = if done {
        "Finished"
    } else if app.running {
        "ARK is running: capture with Left Shift + F2, then quit"
    } else {
        "Waiting for you to launch ARK and capture a run"
    };
    let mut head = column![
        row![
            chip_small(t.tuner.phase_label(), status_color),
            text(format!("Run {} · about {} more at most", runs + usize::from(!done), t.tuner.remaining_estimate())).size(13).color(MUTED),
            space::horizontal(),
            if done {
                btn("Close", Some(Message::TuneStop(false)), primary)
            } else {
                btn("Launch ARK", (!app.running).then_some(Message::LaunchGame), primary)
            },
            btn("Stop & restore previous settings", (!app.running).then_some(Message::TuneStop(true)), danger),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        text(if done { format!("Result: {now}") } else { format!("Now testing: {now}") }).size(26).font(HEAVY),
        text(waiting).size(14).color(status_color),
        text(t.status.as_str()).size(13).color(MUTED),
    ]
    .spacing(10);
    if let Some(e) = &t.error {
        head = head.push(text(e.as_str()).size(13).color(RED));
    }
    let mut steps = column![
        row![
            text("#").size(12).color(FAINT).width(30),
            text("Settings").size(12).color(FAINT).width(Length::FillPortion(5)),
            text("Avg").size(12).color(FAINT).width(Length::FillPortion(1)),
            text("1% low").size(12).color(FAINT).width(Length::FillPortion(1)),
            text("VRAM p99").size(12).color(FAINT).width(Length::FillPortion(1)),
            text("Result").size(12).color(FAINT).width(Length::FillPortion(5)),
        ]
        .spacing(8)
    ]
    .spacing(6);
    for (i, s) in t.tuner.history.iter().enumerate() {
        let m = &s.metrics;
        steps = steps.push(
            container(
                row![
                    text(format!("{}", i + 1)).size(13).width(30),
                    text(t.describe(&s.candidate)).size(13).width(Length::FillPortion(5)),
                    text(format!("{:.1}", m.avg_fps)).size(13).font(MONO).width(Length::FillPortion(1)),
                    text(format!("{:.1}", m.low1)).size(13).font(MONO).width(Length::FillPortion(1)),
                    text(m.vram_p99.map(|v| format!("{:.2} GB", vram_mib(v) / 1024.0)).unwrap_or_else(|| "—".into()))
                        .size(13)
                        .font(MONO)
                        .width(Length::FillPortion(1)),
                    row![
                        if s.verdict.retry {
                            chip_small("again", AMBER)
                        } else if s.verdict.pass {
                            chip_small("pass", GREEN)
                        } else {
                            chip_small("miss", RED)
                        },
                        text(if s.verdict.pass { "met the goal".to_string() } else { s.verdict.reasons.join("; ") }).size(12).color(MUTED),
                    ]
                    .spacing(8)
                    .width(Length::FillPortion(5)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([8, 10])
            .style(row_card),
        );
    }
    if runs == 0 {
        steps = steps.push(text("No runs measured yet.").size(13).color(MUTED));
    }
    let g = &t.tuner.goal;
    column![
        container(head).padding(22).width(Length::Fill).style(card_hi),
        card(
            column![
                section(
                    "Runs",
                    "Goal checks per run"
                ),
                text(format!(
                    "Goal: ≥ {:.0} fps average, 1% low ≥ {:.0} fps{}",
                    g.target_fps,
                    g.target_fps * g.low_ratio,
                    g.vram_limit_mib.map(|v| format!(", VRAM ≤ {:.1} GB", v / 1024.0)).unwrap_or_default()
                ))
                .size(13)
                .color(FAINT),
                steps
            ]
            .spacing(12)
        ),
    ]
    .spacing(18)
    .into()
}

/// Frame generation shows two frames per rendered frame, and MangoHud counts both, so the goal means something different.
fn frame_gen_hint(app: &App) -> Element<'_, Message> {
    let (method, x) = crate::gui::pages::framegen::now(app);
    let on = method != arktimizer_core::framegen::Method::Off && x > 1;
    let quick = |fps: f64, label: String| {
        let sel = (app.tune_target - fps).abs() < 0.5;
        btn(label, Some(Message::TuneTarget(fps)), if sel { primary } else { secondary })
    };
    let m = if on { x as f64 } else { 2.0 };
    let text_line = if on {
        format!(
            "{} {x}x is on. MangoHud counts the generated frames, so {:.0} fps here is about {:.0} rendered, \
             which is what you feel when aiming. Rendered rates under about 40 make generated frames smear and add lag. \
             Change the method or multiplier on the Frame generation page.",
            arktimizer_core::framegen::info(method).short,
            app.tune_target,
            app.tune_target / x as f64
        )
    } else {
        "Frame generation is off, so the target is real rendered frames. With frame generation on, multiply it.".to_string()
    };
    let suffix = if on { format!(" ({x}x)") } else { " FG".to_string() };
    column![
        text(text_line).size(12).color(if on { AMBER } else { FAINT }),
        row![
            text("Quick targets:").size(12).color(MUTED),
            quick(60.0, "60".into()),
            quick((40.0 * m).round(), format!("{:.0}{suffix}", 40.0 * m)),
            quick((45.0 * m).round(), format!("{:.0}{suffix}", 45.0 * m)),
            quick((60.0 * m).round(), format!("{:.0}{suffix}", 60.0 * m)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        text(format!("With frame generation{}: about 40, 45 and 60 rendered frames per second.", if on { format!(" at {x}x") } else { " at 2x".into() }))
            .size(11)
            .color(FAINT),
    ]
    .spacing(8)
    .into()
}

fn goal_row<'a>(label: &'a str, value: String, control: Element<'a, Message>) -> Element<'a, Message> {
    column![
        row![text(label).size(14), space::horizontal(), text(value).size(15).font(HEAVY).color(ACCENT)].align_y(Alignment::Center),
        control,
    ]
    .spacing(8)
    .into()
}
