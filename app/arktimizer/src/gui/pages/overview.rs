use arktimizer_core::gpu_db;
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Color, Element, Length};

use arktimizer_core::hw::MemoryTier;
use arktimizer_core::plan::Key;
use arktimizer_core::preset::SG_GROUPS;

use crate::gui::style::*;
use crate::gui::widgets::{card, chip_small, hbar, kv, section};
use crate::gui::{App, Message, Page, btn};

pub fn view(app: &App) -> Element<'_, Message> {
    column![
        row![hardware(app), game(app)].spacing(18),
        recommendation(app),
        row![insights(app), menu_levels(app)].spacing(18),
    ]
    .spacing(18)
    .into()
}

fn hardware(app: &App) -> Element<'_, Message> {
    let h = &app.hw;
    let mut col = column![section("Your hardware", "Detected read-only from the system")].spacing(10);
    match h.primary_gpu() {
        Some(g) => {
            let tier = MemoryTier::from_vram_mib(g.vram_mib);
            let score = app.gpu_db.lookup(&g.name);
            col = col
                .push(kv("GPU", g.name.clone()))
                .push(kv("VRAM", format!("{:.1} GB  ·  {} tier", g.vram_mib as f64 / 1024.0, tier.label())))
                .push(kv("Driver", g.driver.clone().unwrap_or_else(|| "n/a".into())))
                .push(kv(
                    "Rough score",
                    score
                        .map(|s| format!("{} (GTX 1060 = 100, matched \"{}\")", s.score, s.pattern))
                        .unwrap_or_else(|| "not in Arktimizer's table: Auto-Tune will measure".into()),
                ));
        }
        None => col = col.push(text("No GPU detected (nvidia-smi missing, or no GPU reports VRAM).").size(13).color(AMBER)),
    }
    col = col
        .push(kv("CPU", format!("{} · {} threads", h.cpu.clone().unwrap_or_default(), h.cpu_threads.unwrap_or(0))))
        .push(kv("RAM", h.ram_mib.map(|r| format!("{:.1} GB", r as f64 / 1024.0)).unwrap_or_default()));
    if h.has_battery {
        let (p, c) = match h.on_ac {
            Some(true) => ("Laptop · on AC power", GREEN),
            Some(false) => ("Laptop · ON BATTERY: plug in for full performance", AMBER),
            None => ("Laptop · power source unknown", MUTED),
        };
        col = col.push(row![text("Power").size(13).color(MUTED).width(130), text(p).size(13).color(c)].spacing(8));
    }
    card(col).into()
}

fn game(app: &App) -> Element<'_, Message> {
    let mut col = column![section("ARK: Survival Ascended", "Found through your Steam libraries")].spacing(10);
    match &app.game {
        Some(g) => {
            let build = g.build_id.clone().unwrap_or_else(|| "unknown".into());
            let matches = g.build_id.as_deref() == Some(arktimizer_core::game::EVIDENCE_BUILD);
            col = col
                .push(kv("Install", g.root.display().to_string()))
                .push(row![
                    text("Build").size(13).color(MUTED).width(130),
                    text(build).size(13),
                    if matches {
                        chip_small("matches Arktimizer's research build", GREEN)
                    } else if g.build_id.is_none() {
                        chip_small("build not found in Steam's records: names are re-checked live", AMBER)
                    } else {
                        chip_small("differs from Arktimizer's research build: names are re-checked live", AMBER)
                    }
                ]
                .spacing(8)
                .align_y(Alignment::Center))
                .push(kv("Config", g.config_dir().display().to_string()))
                .push(kv(
                    "Engine.ini",
                    format!(
                        "{} override{}",
                        app.current.keys().filter(|k| k.file == arktimizer_core::plan::FileKind::Engine).count(),
                        if app.current.keys().filter(|k| k.file == arktimizer_core::plan::FileKind::Engine).count() == 1 { "" } else { "s" }
                    ),
                ))
                .push(kv("Status", if app.running { "running: close it before applying".into() } else { "closed".into() }));
            col = col.push(
                row![
                    btn("Launch ARK", Some(Message::LaunchGame), secondary),
                    btn("Open config folder", Some(Message::Open(g.config_dir())), ghost),
                    btn("Re-read files", Some(Message::Reload), ghost),
                ]
                .spacing(8),
            );
        }
        None => {
            col = col.push(text(app.game_error.clone().unwrap_or_default()).size(13).color(RED));
            col = col.push(text("Start Arktimizer with --game-dir \"/path/to/ARK Survival Ascended\" or set ARKTIMIZER_GAME_DIR.").size(13).color(MUTED));
        }
    }
    card(col).into()
}

fn recommendation(app: &App) -> Element<'_, Message> {
    let r = &app.rec;
    let Some(p) = app.presets.get(&r.preset_id) else { return space().into() };
    let mut bars = column![].spacing(7);
    let max = r.estimates.iter().map(|e| e.fps).fold(60.0_f64, f64::max);
    let measured = r.estimates.iter().any(|e| e.source != gpu_db::Source::Table);
    for e in &r.estimates {
        let name = app.presets.get(&e.preset_id).map(|p| p.name.as_str()).unwrap_or("");
        let c = if e.preset_id == r.preset_id {
            ACCENT
        } else if e.fps >= 60.0 {
            alpha(ACCENT, 0.45)
        } else if e.fps >= 30.0 {
            alpha(AMBER, 0.6)
        } else {
            alpha(RED, 0.6)
        };
        bars = bars.push(
            row![
                text(name).size(13).width(90).color(if e.preset_id == r.preset_id { TEXT } else { MUTED }),
                hbar((e.fps / max) as f32, c, 170.0),
                text(format!("~{:.0} fps", e.fps)).size(13).font(MONO).color(MUTED).width(70),
                match e.source {
                    gpu_db::Source::Measured(_) => chip_small("measured", ACCENT),
                    gpu_db::Source::Scaled => chip_small("scaled", FAINT),
                    gpu_db::Source::Table => chip_small("table", FAINT),
                },
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        );
    }
    let mut notes = column![].spacing(6);
    for n in &r.notes {
        notes = notes.push(row![text("•").color(ACCENT), text(n.as_str()).size(13).color(MUTED)].spacing(8));
    }
    let left = column![
        row![text("RECOMMENDED START").size(12).font(BOLD).color(ACCENT), chip_small(p.tag.as_str(), ACCENT)].spacing(10),
        text(p.name.as_str()).size(30).font(HEAVY),
        text(p.summary.as_str()).size(14).color(MUTED),
        notes,
        row![
            btn("Preview & apply", Some(Message::LoadPreset(p.id.clone())), primary),
            btn("Compare presets", Some(Message::Nav(Page::Presets)), secondary),
            btn("Auto-Tune instead", Some(Message::Nav(Page::Tune)), ghost),
        ]
        .spacing(8),
    ]
    .spacing(10)
    .width(Length::FillPortion(5));
    let right = column![
        text(if measured {
            "From your captures · 60 fps target".to_string()
        } else {
            format!("Rough estimate · {} · 60 fps target", app.rec_basis)
        })
        .size(13)
        .font(BOLD),
        text(if measured {
            "Measured presets show your own median fps. The rest are scaled from them, so they already include your resolution, upscaler and CPU."
        } else {
            "From public benchmarks scaled by your GPU's score and capped by your CPU. Measure to be sure."
        })
            .size(12)
            .color(FAINT),
        bars,
    ]
    .spacing(10)
    .width(Length::FillPortion(4));
    container(row![left, right].spacing(32)).padding(24).width(Length::Fill).style(card_hi).into()
}

struct Insight {
    c: Color,
    title: String,
    body: String,
    action: Option<(&'static str, Message)>,
}

fn insights(app: &App) -> Element<'_, Message> {
    let get = |sec: &str, k: &str| app.current.get(&Key::gus(sec, k)).cloned();
    let main = arktimizer_core::catalog::GUS_MAIN;
    let nvidia_rtx = app.hw.primary_gpu().is_some_and(|g| g.vendor == "NVIDIA" && g.name.contains("RTX"));
    let vram = app.preset_hw.vram_mib.unwrap_or(0);
    let mut list: Vec<Insight> = Vec::new();

    let drift = app.drifted();
    if !drift.is_empty() {
        let names: Vec<String> = drift.iter().take(3).map(|(k, _, _)| k.name.clone()).collect();
        let more = if drift.len() > 3 { format!(" and {} more", drift.len() - 3) } else { String::new() };
        list.push(Insight {
            c: AMBER,
            title: format!("{} of Arktimizer's settings changed since they were applied", drift.len()),
            body: format!(
                "{}{more} no longer hold Arktimizer's value: changed in the game menu, by hand, or by ARK rewriting its files on exit. Re-apply to put Arktimizer's values back, or leave them if you changed them on purpose.",
                names.join(", ")
            ),
            action: Some(("Re-apply", Message::Reapply)),
        });
    }

    let fsr = get("Startup", "FSRQualityMode").and_then(|v| v.parse::<i32>().ok());
    if fsr == Some(4) {
        list.push(Insight {
            action: None,
            c: AMBER,
            title: "FSR is on Ultra Performance".into(),
            body: if nvidia_rtx {
                "That renders at a third of your resolution per axis (640×360 at 1080p), the main reason ASA looks blurry. Your RTX GPU can run DLSS: Balanced or Performance looks much sharper at a similar cost.".into()
            } else {
                "That renders at a third of your resolution per axis (640×360 at 1080p). Try Balanced or Performance and win the frames back elsewhere (clouds, foliage, shadows).".into()
            },
        });
    }
    let fg = get("Startup", "FrameGenerationMethod").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
    let dlfg = get(main, "bEnableDLFG").is_some_and(|v| v.eq_ignore_ascii_case("true"));
    if fg != 0 || dlfg {
        list.push(Insight {
            c: BLUE,
            title: "Frame generation is on".into(),
            body: "It doubles the frames you see, not the frames the game simulates: input still responds at the base rate, and it needs a 50 to 60 fps base to feel smooth. Benchmark with it off to see your real frame rate.".into(),
            action: None,
        });
    }
    if let Some(sp) = get(main, "ScreenPercentage").and_then(|v| v.parse::<f64>().ok())
        && sp < 0.7 {
            list.push(Insight {
                c: AMBER,
                title: format!("Resolution scale is {:.0}%", sp * 100.0),
                body: "A low resolution scale combined with an upscaler stacks the blur. Prefer one: let DLSS or FSR set the internal resolution and keep this at 100%.".into(),
                action: None,
            });
        }
    let tex = get("ScalabilityGroups", "sg.TextureQuality").and_then(|v| v.parse::<u8>().ok());
    if vram > 0 && vram <= 5631 && tex.is_some_and(|t| t >= 2) {
        list.push(Insight {
            c: RED,
            title: "Textures above Medium on a 4 GB card".into(),
            body: "High and Epic textures overflow 4 GB of VRAM; the spill into system RAM shows up as stutter and low 1% lows. Arktimizer's presets cap textures at Medium here.".into(),
            action: None,
        });
    }
    if get(main, "bUseVSync").is_some_and(|v| v.eq_ignore_ascii_case("true")) {
        list.push(Insight {
            c: MUTED,
            title: "V-Sync is on".into(),
            body: "Fine for play, but turn it off for benchmarks or every run will read as your refresh rate.".into(),
            action: None,
        });
    }
    let engine_overrides = app.current.keys().filter(|k| k.file == arktimizer_core::plan::FileKind::Engine).count();
    if engine_overrides == 0 {
        list.push(Insight {
            c: ACCENT,
            title: "No Engine.ini overrides yet".into(),
            body: "Everything comes from the game menu. The biggest wins the menu cannot reach: cheaper volumetric clouds, a foliage triangle budget, and Nanite detail. The Low+ and Medium presets set these.".into(),
            action: None,
        });
    }
    if app.hw.on_ac == Some(false) {
        list.push(Insight { c: AMBER, title: "On battery".into(), body: "Laptop GPUs drop to a fraction of their speed unplugged. Plug in, or use the Battery saver preset.".into(), action: None });
    }
    if list.is_empty() {
        list.push(Insight { c: GREEN, title: "Nothing stands out".into(), body: "Your current settings have no obvious problems. Benchmark to fine-tune.".into(), action: None });
    }
    let mut col = column![section("What Arktimizer sees in your settings", "Read from your config files (graphics keys only)")].spacing(12);
    for i in list {
        let mut r = row![
            container(space().width(4).height(Length::Fixed(42.0))).style(fill(i.c, 2.0)),
            column![text(i.title).size(14).font(BOLD), text(i.body).size(13).color(MUTED)].spacing(3).width(Length::Fill),
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        if let Some((label, msg)) = i.action {
            r = r.push(btn(label, (!app.running).then_some(msg), amber));
        }
        col = col.push(r);
    }
    card(col).width(Length::FillPortion(3)).into()
}

fn menu_levels(app: &App) -> Element<'_, Message> {
    let names = ["Low", "Medium", "High", "Epic", "Cinematic"];
    let mut col = column![section("Menu quality now", "Scalability groups in GameUserSettings.ini")].spacing(9);
    for g in SG_GROUPS {
        let v = app.current.get(&Key::gus("ScalabilityGroups", g)).and_then(|v| v.parse::<usize>().ok());
        let label = g.trim_start_matches("sg.").trim_end_matches("Quality");
        let mut cells = row![].spacing(3);
        for i in 0..4 {
            cells = cells.push(container(space().width(22).height(8)).style(bar_cell(v.is_some_and(|v| v >= i), ACCENT)));
        }
        col = col.push(
            row![
                text(label).size(13).color(MUTED).width(140),
                cells,
                text(v.map(|v| names.get(v).copied().unwrap_or("?").to_string()).unwrap_or_else(|| "—".into())).size(12).color(FAINT),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }
    card(col).width(Length::FillPortion(2)).into()
}
