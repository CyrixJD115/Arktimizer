use iced::widget::{button, canvas, column, container, pick_list, row, space, text, toggler};
use iced::{Alignment, Color, Element, Length};

use arktimizer_core::autotune::vram_mib;
use arktimizer_core::bench::Metrics;
use arktimizer_core::mangohud;

use crate::gui::chart::FrameChart;
use crate::gui::style::*;
use crate::gui::widgets::{card, chip_small, section, stat};
use crate::gui::{App, LogRow, Message, btn};

pub fn view(app: &App) -> Element<'_, Message> {
    if app.logs.is_empty() {
        return column![
            setup_card(app, true),
            card(
                column![
                    text("No runs yet").size(16).font(BOLD),
                    text(format!("Captures are saved to {}", mangohud::log_dir().display())).size(13).color(MUTED),
                    btn("Open folder", Some(Message::Open(mangohud::log_dir())), ghost),
                ]
                .spacing(8),
            ),
        ]
        .spacing(18)
        .into();
    }
    let selected = app.selected_log.as_ref().and_then(|p| app.logs.iter().find(|l| &l.path == p)).or(app.logs.first());
    let base = app.base_log.as_ref().and_then(|p| app.logs.iter().find(|l| &l.path == p));
    let mut col = column![].spacing(18);
    if let Some(sel) = selected {
        col = col.push(detail(app, sel, base));
    }
    col.push(table(app, selected, base)).push(setup_card(app, app.bench_setup_open)).into()
}

/// How to capture, and the capture settings. Folds to one line once there are runs.
fn setup_card(app: &App, open: bool) -> Element<'_, Message> {
    let installed = mangohud::mangohud_installed();
    let config_ok = mangohud::config_path().exists();
    let line = {
        let mut l = arktimizer_core::steam::LaunchLine::default();
        for (k, v) in mangohud::launch_env() {
            l.set_env(&k, Some(&v));
        }
        l.render()
    };
    let secs = [30u32, 45, 60, 90, 120];
    let chips = row![
        if installed { chip_small("MangoHud installed", GREEN) } else { chip_small("MangoHud missing: pacman -S mangohud", RED) },
        if config_ok { chip_small("Arktimizer config written", GREEN) } else { chip_small("Arktimizer config not written yet", AMBER) },
    ]
    .spacing(8);
    if !open {
        let how = if app.bench_autostart > 0 {
            format!("Captures start {} after ARK starts and run {} s", autostart_label(app.bench_autostart).to_lowercase(), app.bench_seconds)
        } else {
            format!("Left Shift + F2 in game starts a {} s capture", app.bench_seconds)
        };
        return card(
            row![
                section("Capture setup", how),
                space::horizontal(),
                chips,
                btn("Show setup", Some(Message::BenchSetupOpen(true)), ghost),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .into();
    }
    let hide: Element<'_, Message> =
        if app.logs.is_empty() { space().into() } else { btn("Hide", Some(Message::BenchSetupOpen(false)), ghost).into() };
    card(
        column![
            row![
                section("How to benchmark", "Same spot, same time of day, same direction: only the settings should change between runs"),
                space::horizontal(),
                hide,
            ]
            .align_y(Alignment::Center),
            row![
                step_box("1", "Turn on logging", "Launch & Proton page → Arktimizer benchmark logging, then copy the line into Steam."),
                step_box("2", "Go to your test spot", "A demanding, repeatable place: your base, a jungle, a lake at noon."),
                if app.bench_autostart > 0 {
                    step_box("3", "Wait", "Capture starts by itself after the delay you set below, then stops by itself.")
                } else {
                    step_box("3", "Press Left Shift + F2", "MangoHud logs for the set time, then stops by itself.")
                },
                step_box("4", "Read and share it here", "New runs appear above within seconds. Share this run sends it to the project."),
            ]
            .spacing(12),
            row![
                text("Start automatically").size(13).color(MUTED),
                pick_list(AUTOSTART.map(|(v, l)| Auto(v, l)).to_vec(), Some(Auto(app.bench_autostart, autostart_label(app.bench_autostart))), |a: Auto| {
                    Message::BenchAutostart(a.0)
                })
                .text_size(13),
                text("after ARK starts. Pick a delay long enough to load in and walk to your test spot; the hotkey still works.")
                    .size(12)
                    .color(FAINT)
                    .width(Length::Fill),
                toggler(app.notify).label("Notify me when a capture ends").on_toggle(Message::Notify).size(18).text_size(13),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            row![
                text("Capture length").size(13).color(MUTED),
                pick_list(secs.to_vec(), Some(app.bench_seconds), Message::BenchSeconds).text_size(13),
                text("seconds").size(13).color(MUTED),
                space::horizontal(),
                chips,
                btn("Write config", Some(Message::WriteMangoConfig), secondary),
                btn("Copy launch line", Some(Message::Copy(line)), ghost),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(16),
    )
    .into()
}

fn step_box<'a>(n: &'a str, title: &'a str, body: &'a str) -> Element<'a, Message> {
    container(
        row![
            container(text(n).size(14).font(HEAVY).color(ACCENT)).padding([4, 10]).style(chip(ACCENT)),
            column![text(title).size(14).font(BOLD), text(body).size(12).color(MUTED)].spacing(3),
        ]
        .spacing(10),
    )
    .padding(12)
    .width(Length::Fill)
    .style(row_card)
    .into()
}

fn fps_color(fps: f64) -> Color {
    if fps >= 60.0 {
        GREEN
    } else if fps >= 40.0 {
        ACCENT
    } else if fps >= 30.0 {
        AMBER
    } else {
        RED
    }
}

fn delta(a: f64, b: f64) -> String {
    let d = a - b;
    let pct = if b.abs() > 1e-9 { d / b * 100.0 } else { 0.0 };
    format!("{}{:.1} ({:+.0}%) vs the run you compare against", if d >= 0.0 { "+" } else { "" }, d, pct)
}

fn detail<'a>(app: &'a App, sel: &'a LogRow, base: Option<&'a LogRow>) -> Element<'a, Message> {
    let Some(m) = sel.metrics else {
        return card(text(sel.error.clone().unwrap_or_else(|| "This log has no frames.".into())).color(RED)).into();
    };
    let bm: Option<Metrics> = base.filter(|b| b.path != sel.path).and_then(|b| b.metrics);
    let stats = row![
        stat("Average", format!("{:.1} fps", m.avg_fps), bm.map(|b| delta(m.avg_fps, b.avg_fps)), fps_color(m.avg_fps)),
        stat("1% low", format!("{:.1} fps", m.low1), bm.map(|b| delta(m.low1, b.low1)), fps_color(m.low1)),
        stat("0.1% low", format!("{:.1} fps", m.low01), bm.map(|b| delta(m.low01, b.low01)), fps_color(m.low01)),
        stat("Frame-time spread", format!("{:.1} ms", m.ft_stdev), Some("standard deviation: lower is smoother".into()), TEXT),
        stat("Stutters", format!("{}", m.over50), Some(format!("frames over 50 ms · {} over 33 ms", m.over33)), if m.over50 > 0 { AMBER } else { GREEN }),
        stat(
            "VRAM (p99)",
            m.vram_p99.map(|v| format!("{:.2} GB", vram_mib(v) / 1024.0)).unwrap_or_else(|| "n/a".into()),
            m.vram_med.map(|v| format!("median {:.2} GB", vram_mib(v) / 1024.0)),
            TEXT
        ),
    ]
    .spacing(10);
    let mut verdict = column![].spacing(4);
    if let Some(b) = bm {
        // Noise threshold: with single runs, 3% of the baseline (docs/BENCHMARKING.md); repeat runs make it stricter.
        let mde = (b.avg_fps * 0.03).max(0.5);
        let d = m.avg_fps - b.avg_fps;
        let (msg, c) = if d.abs() < mde {
            (format!("Within run-to-run noise (±{mde:.1} fps): no real difference measured."), MUTED)
        } else if d > 0.0 {
            (format!("Faster than the comparison run by {d:.1} fps (more than the ±{mde:.1} fps noise threshold)."), GREEN)
        } else {
            (format!("Slower than the comparison run by {:.1} fps (more than the ±{mde:.1} fps noise threshold).", -d), RED)
        };
        verdict = verdict.push(text(msg).size(13).color(c));
        verdict = verdict.push(text("Repeat each run 3 times for a firm answer; the CLI's `bench compare` does the full statistics.").size(12).color(FAINT));
    }
    // Chart legend, only needed when a comparison run is drawn too.
    let legend: Element<'a, Message> = if bm.is_some() {
        row![
            container(space().width(14).height(3)).style(fill(ACCENT, 1.0)),
            text("this run").size(12).color(MUTED),
            container(space().width(14).height(3)).style(fill(AMBER, 1.0)),
            text("comparison run").size(12).color(MUTED),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    } else {
        space().into()
    };
    let mut body = column![
            row![
                column![
                    text(format!("{} — {}", run_name(sel), short_settings(app, sel))).size(16).font(BOLD),
                    text(match base.filter(|b| b.path != sel.path) {
                        Some(b) => format!("{} frames · {:.0} s · compared with {} ({})", m.frames, m.seconds, run_name(b), short_settings(app, b)),
                        None => format!("{} frames · {:.0} s · pick \"Compare to this\" on another run below to see the difference", m.frames, m.seconds),
                    })
                    .size(12)
                    .color(FAINT)
                ]
                .spacing(2),
                space::horizontal(),
                legend,
                btn(
                    if app.bench_details_open { "Hide details" } else { "Details" },
                    Some(Message::BenchDetailsOpen(!app.bench_details_open)),
                    ghost
                ),
                btn("Share this run on GitHub", Some(Message::Share(crate::gui::ShareWhat::Bench(sel.path.clone()))), primary),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            stats,
            canvas(FrameChart { frames: sel.frametimes.clone(), base: base.filter(|b| b.path != sel.path).map(|b| b.frametimes.clone()) })
                .width(Length::Fill)
                .height(200),
            verdict,
        ]
        .spacing(14);
    if app.bench_details_open {
        body = body.push(details(app, sel, base));
    }
    card(body).into()
}

fn table<'a>(app: &'a App, selected: Option<&'a LogRow>, base: Option<&'a LogRow>) -> Element<'a, Message> {
    let hdr = |s: &'a str, w: u32| text(s).size(12).font(BOLD).color(FAINT).width(Length::FillPortion(w as u16));
    let mut rows = column![
        row![hdr("Run", 4), hdr("Settings", 5), hdr("Avg fps", 2), hdr("1% low", 2), hdr("0.1% low", 2), hdr("VRAM p99", 2), hdr("", 3)]
            .spacing(8)
            .padding([0, 12])
    ]
    .spacing(4);
    for l in &app.logs {
        let is_sel = selected.is_some_and(|s| s.path == l.path);
        let is_base = base.is_some_and(|b| b.path == l.path);
        let cell = |s: String, c: Color, w: u16| text(s).size(13).font(MONO).color(c).width(Length::FillPortion(w));
        let r = match l.metrics {
            Some(m) => row![
                text(run_name(l)).size(13).width(Length::FillPortion(4)),
                text(short_settings(app, l)).size(12).color(MUTED).width(Length::FillPortion(5)),
                cell(format!("{:.1}", m.avg_fps), fps_color(m.avg_fps), 2),
                cell(format!("{:.1}", m.low1), fps_color(m.low1), 2),
                cell(format!("{:.1}", m.low01), MUTED, 2),
                cell(m.vram_p99.map(|v| format!("{:.2} GB", vram_mib(v) / 1024.0)).unwrap_or_else(|| "—".into()), MUTED, 2),
            ],
            None => row![
                text(run_name(l)).size(13).width(Length::FillPortion(4)),
                text(l.error.clone().unwrap_or_default()).size(12).color(RED).width(Length::FillPortion(13)),
            ],
        };
        let base_btn: Element<'a, Message> = if is_base {
            button(text("Comparing to ✓").size(12)).style(amber).padding([4, 10]).on_press(Message::SetBase(None)).into()
        } else {
            button(text("Compare to this").size(12)).style(ghost).padding([4, 10]).on_press(Message::SetBase(Some(l.path.clone()))).into()
        };
        let r = r.push(container(base_btn).width(Length::FillPortion(3)).align_x(Alignment::End)).spacing(8).align_y(Alignment::Center);
        rows = rows.push(button(r).width(Length::Fill).padding([8, 12]).style(list_item(is_sel)).on_press(Message::SelectLog(l.path.clone())));
    }
    card(
        column![
            row![
                section(
                    "Runs",
                    "Newest first. Click a run to open it; \"Compare to this\" makes it the baseline the others are measured against."
                ),
                                btn("Refresh", Some(Message::RefreshLogs), ghost),
                btn("Open folder", Some(Message::Open(mangohud::log_dir())), ghost),
            ]
            .align_y(Alignment::Center),
            rows,
        ]
        .spacing(12),
    )
    .into()
}

const AUTOSTART: [(u32, &str); 7] = [
    (0, "Off (hotkey)"),
    (60, "1 minute"),
    (90, "1.5 minutes"),
    (120, "2 minutes"),
    (180, "3 minutes"),
    (240, "4 minutes"),
    (300, "5 minutes"),
];

fn autostart_label(v: u32) -> &'static str {
    AUTOSTART.iter().find(|(s, _)| *s == v).map(|(_, l)| *l).unwrap_or("Custom")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Auto(u32, &'static str);

impl std::fmt::Display for Auto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.1)
    }
}

/// `ArkAscended_2026-12-05_11-16-50` -> `Dec 5 · 11:16:50`
fn run_name(l: &LogRow) -> String {
    let n = l.name.strip_prefix("ArkAscended_").unwrap_or(&l.name);
    match n.split_once('_') {
        Some((d, t)) => {
            let mut p = d.split('-');
            let (_, m, day) = (p.next(), p.next().and_then(|m| m.parse::<usize>().ok()), p.next().and_then(|d| d.parse::<u32>().ok()));
            const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            match (m.and_then(|m| M.get(m.wrapping_sub(1))), day) {
                (Some(m), Some(day)) => format!("{m} {day} · {}", t.replace('-', ":")),
                _ => n.to_string(),
            }
        }
        None => n.to_string(),
    }
}

fn described(app: &App, l: &LogRow) -> arktimizer_core::capture::Described {
    arktimizer_core::capture::describe(l.context.as_ref(), l.applied_before.as_ref(), &app.cat, &app.presets, &app.tuning, app.preset_hw)
}

/// One line for the runs table: settings label and frame generation.
fn short_settings(app: &App, l: &LogRow) -> String {
    let d = described(app, l);
    let label = d.settings.split(" (applied ").next().unwrap_or(&d.settings).to_string();
    match d.frame_gen {
        (arktimizer_core::framegen::Method::Off, _) if d.recorded => format!("{label} · no FG"),
        (arktimizer_core::framegen::Method::Off, _) => label,
        (m, x) => {
            let counted = l.metrics.and_then(|mt| d.rates(mt.avg_fps).2);
            let what = match counted {
                Some(false) => " (fps = rendered)",
                _ => "",
            };
            format!("{label} · {} {x}x{what}", arktimizer_core::framegen::info(m).short)
        }
    }
}

/// Everything known about what the selected run measured, and on what machine.
fn details<'a>(app: &'a App, sel: &'a LogRow, base: Option<&'a LogRow>) -> Element<'a, Message> {
    let d = described(app, sel);
    let kv = |k: &str, v: String| {
        row![text(k.to_string()).size(12).color(FAINT).width(150), text(v).size(13).width(Length::Fill)].spacing(10).into()
    };
    let mut setup: Vec<Element<'a, Message>> = vec![
        kv("Settings", d.settings.clone()),
        kv("Preset", d.preset.clone().unwrap_or_else(|| "none (custom or menu settings)".into())),
        kv(
            "Fine-tuning",
            if !d.recorded {
                "not recorded for this run".into()
            } else if d.tuned.is_empty() {
                "none: every area as the preset".into()
            } else {
                d.tuned.iter().map(|(a, l)| format!("{a}: {l}")).collect::<Vec<_>>().join(" · ")
            },
        ),
    ];
    for (k, v) in &d.rows {
        setup.push(kv(k, v.clone()));
    }
    if let (Some(m), (fgm, x)) = (sel.metrics, d.frame_gen)
        && fgm != arktimizer_core::framegen::Method::Off
        && x > 1
    {
        let (rendered, shown, counted) = d.rates(m.avg_fps);
        let (r, s) = match counted {
            Some(true) => (
                format!("~{rendered:.0} ({:.1} measured ÷ {x}x)", m.avg_fps),
                format!("{shown:.1} (MangoHud counted generated frames, so these numbers are what you saw)"),
            ),
            Some(false) => (
                format!("{rendered:.1} (MangoHud counted only rendered frames: it loaded above the frame-generation layer)"),
                format!("~{shown:.0} ({:.1} × {x}x; the 1% lows above are rendered-frame lows)", m.avg_fps),
            ),
            None => ("unclear".into(), "unclear: MangoHud may have counted rendered or all frames".into()),
        };
        setup.push(kv("Rendered fps", r));
        setup.push(kv("Shown fps", s));
    }
    if !d.recorded {
        setup.push(
            text("Arktimizer started keeping full details with each capture on 2026-12-05. For older runs only the last apply before the capture is known.")
                .size(11)
                .color(FAINT)
                .into(),
        );
    }

    let sys = |k: &str| sel.system.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    let mut machine: Vec<Element<'a, Message>> = Vec::new();
    if let Some(v) = sys("cpu") {
        machine.push(kv("CPU", v));
    }
    if let Some(v) = sys("gpu") {
        machine.push(kv("GPU", v));
    }
    let driver = sys("driver").or_else(|| app.hw.primary_gpu().and_then(|g| g.driver.clone()));
    if let Some(v) = driver {
        machine.push(kv("GPU driver", v));
    }
    if let Some(v) = sys("ram").and_then(|r| r.parse::<f64>().ok()) {
        machine.push(kv("RAM", format!("{:.0} GB", v / 1024.0 / 1024.0)));
    }
    if let Some(v) = sys("kernel") {
        machine.push(kv("Kernel", v));
    }
    if let Some(v) = sys("cpuscheduler") {
        let note = if v == "powersave" { " (CPU power-saving governor: gamemoderun or a performance profile can help CPU-heavy scenes)" } else { "" };
        machine.push(kv("CPU governor", format!("{v}{note}")));
    }
    let s = &sel.sensors;
    let f = |k: &str| s.get(k);
    let mut sensors: Vec<String> = Vec::new();
    if let Some(v) = f("gpu_load") {
        sensors.push(format!("GPU load {v:.0}%"));
    }
    if let Some(v) = f("gpu_power") {
        sensors.push(format!("GPU power {v:.0} W"));
    }
    if let Some(v) = f("gpu_temp") {
        sensors.push(format!("GPU {v:.0} °C"));
    }
    if let Some(v) = f("gpu_core_clock") {
        sensors.push(format!("GPU clock {v:.0} MHz"));
    }
    if let Some(v) = f("cpu_load") {
        sensors.push(format!("CPU load {v:.0}%"));
    }
    if let Some(v) = f("cpu_temp") {
        sensors.push(format!("CPU {v:.0} °C"));
    }
    if let Some(v) = f("ram_used") {
        sensors.push(format!("RAM used {v:.1} GB"));
    }
    if !sensors.is_empty() {
        machine.push(kv("During the run (median)", sensors.join(" · ")));
    }
    let mut hints: Vec<Element<'a, Message>> = Vec::new();
    if let (Some(m), Some(w)) = (sel.metrics, f("gpu_power").filter(|w| *w > 1.0)) {
        let eff = m.avg_fps / w;
        machine.push(kv("fps per GPU watt", format!("{eff:.2}")));
        // Same settings, much less output per watt: points at a launch problem (frame generation not starting).
        if let Some(b) = base.filter(|b| b.path != sel.path)
            && let (Some(bm), Some(bw)) = (b.metrics, b.sensors.get("gpu_power").filter(|w| *w > 1.0))
        {
            let beff = bm.avg_fps / bw;
            let same = described(app, b).settings == d.settings;
            if same && beff > eff * 1.35 {
                hints.push(
                    text(format!(
                        "Same settings as the comparison run but {:.0}% less fps per GPU watt ({eff:.2} vs {beff:.2}): this launch likely ran without frame generation, or was still compiling shaders. Capture it again.",
                        (1.0 - eff / beff) * 100.0
                    ))
                    .size(12)
                    .color(AMBER)
                    .into(),
                );
            }
        }
    }
    if let Some(load) = f("gpu_load") {
        let msg = if load >= 90.0 {
            "The GPU was the limit (90%+ busy): lower GPU settings or resolution scale raise fps."
        } else if load < 70.0 {
            "The GPU was often waiting (under 70% busy): the CPU, a frame cap or V-Sync held fps back, so GPU settings matter less here."
        } else {
            ""
        };
        if !msg.is_empty() {
            hints.push(text(msg).size(12).color(MUTED).into());
        }
    }

    container(
        column![
            section("What this run measured", "The settings in effect when the capture finished, and the machine it ran on"),
            row![
                column(setup).spacing(6).width(Length::FillPortion(1)),
                column![column(machine).spacing(6)].push(column(hints).spacing(6)).spacing(10).width(Length::FillPortion(1)),
            ]
            .spacing(24),
        ]
        .spacing(12),
    )
    .padding(16)
    .style(row_card)
    .into()
}
