//! Frame generation: method, multiplier and how it reaches the game.

use iced::widget::{button, column, container, row, slider, space, text, toggler};
use iced::{Alignment, Element, Length};

use arktimizer_core::fglayers::{self, State, Tool};
use arktimizer_core::framegen::{self as fg, METHODS, Method};
use arktimizer_core::plan::Key;

use crate::gui::style::*;
use crate::gui::widgets::{card, chip_small, section};
use crate::gui::{App, Message, btn};

/// OpenFG and FrameFlux: installed or not, with one-click install, update and remove.
fn open_layers(app: &App) -> Element<'_, Message> {
    let mut c = column![
        text("Open-source layers").size(14).font(BOLD),
        text("Free frame generation without Lossless Scaling. Installed for your user only (no password) in ~/.local/share/fg-layers; \
              Steamtimizer uses the same copies.")
            .size(12)
            .color(MUTED),
    ]
    .spacing(8);
    for t in Tool::ALL {
        let st = app.fg_layers.iter().find(|(x, _)| *x == t).map(|(_, s)| s.clone()).unwrap_or(State::Missing);
        let busy = app.fg_tool_busy.is_some();
        let mut r = row![text(t.name()).size(13).font(BOLD).width(80), chip_small(st.describe(), if st.installed() { GREEN } else { FAINT }), space::horizontal()]
            .spacing(8)
            .align_y(Alignment::Center);
        match (&app.fg_tool_busy, &st) {
            (Some((x, step)), _) if *x == t => r = r.push(text(format!("⏳ {step}")).size(12).color(ACCENT)),
            (_, State::Missing) => r = r.push(btn(format!("Install {t}"), (!busy).then_some(Message::FgToolInstall(t)), primary)),
            (_, State::Managed(_)) => {
                r = r.push(btn("Update", (!busy).then_some(Message::FgToolInstall(t)), secondary));
                r = r.push(btn("Remove", (!busy).then_some(Message::FgToolRemove(t)), ghost));
            }
            (_, State::External(_)) => {}
        }
        c = c.push(r);
        if !st.installed() && app.fg_tool_busy.as_ref().is_none_or(|(x, _)| *x != t) {
            c = c.push(text(t.how()).size(11).color(FAINT));
        }
        if t == Tool::OpenFg && !st.installed() {
            let missing = fglayers::build_tools_missing();
            if !missing.is_empty() {
                c = c.push(text(format!("Needs build tools: {}. {}", missing.join(", "), fglayers::build_tools_hint())).size(11).color(AMBER));
            }
        }
    }
    container(c).padding([10, 14]).width(Length::Fill).style(well).into()
}

/// The frame generation in effect now: the game's files plus Steam's launch options (and Arktimizer's wrapper if Steam runs it).
pub fn now(app: &App) -> (Method, u32) {
    let get = |k: &str| app.cat.gus(k).and_then(|s| app.current.get(&Key::gus(s.section(), &s.key)).cloned());
    let mut env: std::collections::BTreeMap<String, String> = Default::default();
    if let Some((_, o)) = app.steam_options.first() {
        env.extend(arktimizer_core::steam::LaunchLine::parse(o).env);
    }
    if app.steam_uses_wrapper() {
        env.extend(fg::wrapper_env());
    }
    fg::active(get, &env)
}

/// Rendered fps from the newest capture of the settings applied now (frame generation aside: it changes what is shown, not
/// what is rendered). Captures of other settings say nothing about these, so they are skipped.
fn rendered_estimate(app: &App) -> Option<(f64, String)> {
    let base = |label: &str| label.split(arktimizer_core::measured::FRAME_GEN_SUFFIX).next().unwrap_or("").trim().to_string();
    let applied = app.applied.as_ref()?;
    let now_base = base(&applied.label);
    for l in &app.logs {
        let Some(m) = l.metrics else { continue };
        let label = match (&l.context, &l.applied_before) {
            (Some(c), _) => c.label.clone(),
            (None, Some(e)) => e.label.clone(),
            (None, None) => continue,
        };
        if base(&label) != now_base {
            continue;
        }
        let mut d = arktimizer_core::capture::describe(l.context.as_ref(), l.applied_before.as_ref(), &app.cat, &app.presets, &app.tuning, app.preset_hw);
        if l.context.is_none() {
            // Not recorded: today's frame generation applies only if nothing was applied after the capture.
            if l.applied_before.as_ref().map(|e| e.at.as_str()) != Some(applied.applied_at.as_str()) {
                continue;
            }
            d.frame_gen = now(app);
        }
        let (mth, x) = d.frame_gen;
        let (rendered, _, counted) = d.rates(m.avg_fps);
        let note = match (mth, counted) {
            (Method::Off, _) => "capture of these settings, no frame generation".to_string(),
            (_, Some(true)) => format!("capture of these settings: {:.0} fps shown ÷ {x}x", m.avg_fps),
            (_, Some(false)) => "capture of these settings, rendered frames".to_string(),
            (_, None) => continue,
        };
        return Some((rendered, note));
    }
    None
}

fn dlss_fg_ok(app: &App) -> (bool, bool) {
    let name = app.hw.primary_gpu().map(|g| g.name.to_ascii_uppercase()).unwrap_or_default();
    let rtx50 = name.contains("RTX 50") || name.contains("RTX PRO");
    (name.contains("RTX 40") || rtx50, rtx50)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let c = &app.fg;
    let inst = &app.fg_installed;
    let (now_m, now_x) = now(app);
    let (dlss_ok, mfg_ok) = dlss_fg_ok(app);

    // ---- what runs now
    let now_text = if now_m == Method::Off { "Off".to_string() } else { format!("{} {now_x}x", fg::info(now_m).name) };
    let base = rendered_estimate(app);
    let status = card(
        row![
            column![text("Running now").size(12).color(FAINT), text(now_text).size(18).font(HEAVY).color(ACCENT)].spacing(2),
            space::horizontal(),
            column![text("Display").size(12).color(FAINT), text(format!("{} Hz", c.refresh)).size(18).font(HEAVY)].spacing(2),
            space().width(30),
            column![
                text("Rendered fps").size(12).color(FAINT),
                text(base.as_ref().map(|(f, _)| format!("~{f:.0}")).unwrap_or_else(|| "not measured yet".into())).size(18).font(HEAVY),
            ]
            .spacing(2),
            space().width(20),
            btn("Re-check", Some(Message::FgDetect), ghost),
        ]
        .align_y(Alignment::Center),
    );

    // ---- methods
    let mut methods = column![section(
        "Method",
        "The game's own options need nothing extra. Layers work on any game through Vulkan and are started by Arktimizer's launch wrapper."
    )]
    .spacing(8);
    if cfg!(windows) {
        methods = methods.push(
            text("On Windows the layers below are Linux-only. For Lossless Scaling, use the Lossless Scaling app itself (set ARK to scale \
                  with LSFG in its profile); the game's own FSR and DLSS options work here as on Linux.")
                .size(12)
                .color(AMBER),
        );
    }
    for i in METHODS.iter().filter(|i| !cfg!(windows) || i.in_game) {
        let (avail, chip): (bool, Element<'_, Message>) = match i.method {
            Method::Off => (true, chip_small("no frame generation", FAINT)),
            Method::GameFsr => (true, chip_small("no extra tool · any GPU", GREEN)),
            Method::GameDlss if dlss_ok => (true, chip_small(if mfg_ok { "your RTX supports up to 4x" } else { "your RTX supports 2x" }, GREEN)),
            Method::GameDlss => (false, chip_small("needs RTX 40 or newer", RED)),
            m => match inst.ready(m) {
                Ok(()) => (true, chip_small("installed", GREEN)),
                Err(e) => (true, chip_small(e, AMBER)),
            },
        };
        let selected = c.method == i.method;
        let max = if i.method == Method::GameDlss && !mfg_ok { 2 } else { i.max };
        let head = row![
            text(if selected { "●" } else { "○" }).size(16).color(if selected { ACCENT } else { FAINT }),
            text(i.name).size(14).font(BOLD),
            if i.method == Method::Off { chip_small("1x", FAINT) } else { chip_small(format!("up to {max}x"), BLUE) },
            chip,
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        let mut body = column![head, text(i.what).size(12).color(MUTED)].spacing(4);
        if !i.needs.is_empty() {
            body = body.push(text(format!("Needs: {}", i.needs)).size(11).color(FAINT));
        }
        let b = button(container(body).width(Length::Fill)).padding([10, 14]).width(Length::Fill).style(list_item(selected));
        methods = methods.push(if avail { b.on_press(Message::FgMethod(i.method)) } else { b });
    }

    if !cfg!(windows) {
        methods = methods.push(open_layers(app));
    }

    // ---- multiplier and planner
    let info = fg::info(c.method);
    let eff = c.effective();
    let cap_note = if c.method != Method::Off && c.multiplier > eff {
        format!("{}x chosen; {} supports at most {}x, so {}x is used.", c.multiplier, info.short, info.max, eff)
    } else if c.method == Method::Off {
        "Method is Off: every frame is rendered.".into()
    } else {
        format!("{eff} frames shown per rendered frame ({} generated).", eff - 1)
    };
    // One click per multiplier; the ones the method cannot do are shown but not offered.
    let quick = row((1..=fg::MAX_MULTIPLIER).map(|x| {
        let on = c.multiplier == x;
        let allowed = c.method == Method::Off || x <= info.max;
        let b = button(text(format!("{x}x")).size(13)).padding([5, 11]).style(if on { primary } else if allowed { secondary } else { ghost });
        if allowed { b.on_press(Message::FgMult(x)).into() } else { b.into() }
    }))
    .spacing(6);
    let mut mult = column![
        row![
            section("Multiplier", "Frames shown for every rendered frame"),
            text(format!("{}x", c.multiplier)).size(22).font(HEAVY).color(ACCENT),
        ]
        .align_y(Alignment::Center),
        quick,
        text(cap_note).size(12).color(if c.multiplier > eff && c.method != Method::Off { AMBER } else { MUTED }),
    ]
    .spacing(10);
    let fitted = base.as_ref().map(|(r, _)| fg::fit(c, *r));
    let mut lines = column![].spacing(4);
    match (&base, &fitted) {
        (Some((r, note)), Some(f)) => {
            let cap_txt = if f.capped { format!(", held at {:.0} by the cap", f.rendered) } else { String::new() };
            lines = lines.push(text(format!("Rendered ~{r:.0} fps ({note}){cap_txt} × {eff} = ~{:.0} fps shown on your {} Hz display.", f.shown, c.refresh)).size(13));
            if eff > 1 && f.shown >= c.refresh as f64 * 0.95 && !f.over {
                lines = lines.push(text("That fills your display exactly: the best case for smoothness.").size(12).color(GREEN));
            }
            if eff > 1 && f.rendered < 40.0 {
                lines = lines.push(
                    text(format!("{:.0} rendered fps is what the game responds at: fine for exploring, laggy for fast fights. Generated frames smear more below about 40.", f.rendered))
                        .size(12)
                        .color(AMBER),
                );
            }
            if f.over {
                lines = lines.push(
                    text(format!("More frames than your {} Hz display shows: the extra ones are dropped or tear. A frame limit in the game, or a lower multiplier, fixes it.", c.refresh))
                        .size(12)
                        .color(AMBER),
                );
            }
            if f.under {
                lines = lines.push(
                    text(format!("You render ~{r:.0}, short of the {:.0} fps cap, so the display is not filled and frames repeat unevenly. Lower settings, or a higher multiplier.", c.refresh as f64 / eff as f64))
                        .size(12)
                        .color(AMBER),
                );
            }
            if let Some(k) = f.suggested.filter(|k| *k != eff) {
                let msg = if k < eff {
                    format!("{k}x would also fill your display ({:.0} rendered × {k}): fewer generated frames, so fewer artifacts and more real frames to aim with.", c.refresh as f64 / k as f64)
                } else {
                    format!("{k}x is the lowest multiplier that fills your display at this rendered rate.")
                };
                lines = lines.push(row![text(msg).size(12).color(BLUE).width(Length::Fill), btn(format!("Use {k}x"), Some(Message::FgMult(k)), ghost)].spacing(8).align_y(Alignment::Center));
            }
        }
        _ => {
            let label = app.applied.as_ref().map(|a| a.label.split(arktimizer_core::measured::FRAME_GEN_SUFFIX).next().unwrap_or("").to_string()).unwrap_or_default();
            let mut t = format!("No capture of your current settings ({label}) yet, so Arktimizer cannot say how many frames you render. Capture one on the Benchmark page.");
            if let Some(cap) = c.rendered_cap() {
                t.push_str(&format!(" Meanwhile the cap holds rendering at {cap} fps: {cap} × {eff} = {} shown on your {} Hz display.", cap * eff, c.refresh));
            }
            lines = lines.push(text(t).size(12).color(MUTED));
        }
    }
    mult = mult.push(container(lines).padding(12).width(Length::Fill).style(well));
    let refresh = row(
        [60u32, 75, 120, 144, 165, 240]
            .into_iter()
            .map(|hz| button(text(format!("{hz}")).size(12)).padding([4, 9]).style(if c.refresh == hz { primary } else { secondary }).on_press(Message::FgRefresh(hz)).into()),
    )
    .spacing(6);
    mult = mult.push(row![text("Display refresh (Hz)").size(13).color(MUTED), refresh].spacing(10).align_y(Alignment::Center));

    // ---- layer options
    let mut layer_opts = column![].spacing(10);
    if !info.in_game {
        layer_opts = layer_opts.push(section("Layer options", "Passed to the layer as environment variables by Arktimizer's launch wrapper"));
        if c.method == Method::Lsfg {
            layer_opts = layer_opts.push(
                row![
                    text("Flow scale").size(13).width(120),
                    slider(0.25..=1.0, c.flow_scale, Message::FgFlow).step(0.05),
                    text(format!("{:.2}", c.flow_scale)).size(14).font(MONO).width(50),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
            layer_opts = layer_opts.push(text("Motion is estimated at this fraction of your resolution. 0.7-0.85 is cheaper with little visible loss at 1080p.").size(11).color(FAINT));
        }
        layer_opts = layer_opts.push(toggler(c.performance).label("Performance mode (lighter model, slightly lower quality)").on_toggle(Message::FgPerf).size(18).text_size(13));
        let cap_label = match (c.method, c.rendered_cap()) {
            (Method::Lsfg, Some(cap)) => format!("Cap rendered fps at refresh ÷ multiplier ({cap} fps, VKD3D_FRAME_RATE): lsfg-vk paces by V-Sync and needs this"),
            (Method::Lsfg, None) => "Cap rendered fps at refresh ÷ multiplier (VKD3D_FRAME_RATE)".to_string(),
            _ => format!("Tell the layer your refresh rate ({} Hz) so it does not generate frames the display cannot show", c.refresh),
        };
        layer_opts = layer_opts.push(
            toggler(c.hud_counts_generated)
                .label("Show generated frames in MangoHud (loads it below the layer, so the overlay and benchmarks count every frame you see)")
                .on_toggle(Message::FgHud)
                .size(18)
                .text_size(13),
        );
        layer_opts = layer_opts.push(toggler(c.cap_rendered).label(cap_label).on_toggle(Message::FgCap).size(18).text_size(13));
        layer_opts = layer_opts.push(
            text("Turn V-Sync on in the game menu for lsfg-vk. Layers set the game's own frame generation to off, so frames are not generated twice.")
                .size(11)
                .color(FAINT),
        );
    }

    // ---- apply
    let wrapper = fg::wrapper_path().display().to_string();
    let in_builder = app.launch.has_wrapper(&wrapper);
    let inline_line = {
        let mut l = app.launch.clone();
        l.set_wrapper(&wrapper, false);
        let env = c.layer_env(inst.lsfg_dll.as_deref());
        if c.hud_counts_generated && !env.is_empty() && l.env_value("MANGOHUD") == Some("1") {
            l.set_env("MANGOHUD", None);
            l.set_env("VK_INSTANCE_LAYERS", Some(fg::MANGOHUD_LAYER));
        }
        for (k, v) in env {
            l.set_env(&k, Some(&v));
        }
        l.render()
    };
    let steam_chip = if app.steam_uses_wrapper() {
        chip_small("Steam already runs Arktimizer's wrapper: changes apply on the next launch", GREEN)
    } else if info.in_game {
        chip_small("The game's own setting: no launch options needed", GREEN)
    } else {
        chip_small("Steam does not run Arktimizer's wrapper yet: copy your launch options once", AMBER)
    };
    let apply = card(
        column![
            section("Apply", "The game's own setting is written to GameUserSettings.ini (you review it first). Layer settings go to Arktimizer's launch wrapper."),
            row![
                btn(format!("Apply {}", if eff <= 1 { "Off".to_string() } else { format!("{} {eff}x", info.short) }), Some(Message::FgApply), primary),
                btn("Copy launch options", Some(Message::Copy(app.launch.render())), secondary),
                btn("Copy with variables inline (no wrapper)", (!info.in_game).then_some(Message::Copy(inline_line)), ghost),
                space::horizontal(),
                steam_chip,
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            toggler(in_builder)
                .label(format!("Use Arktimizer's launch wrapper in my launch options ({wrapper} %command%): paste once, then switch methods and multipliers here without touching Steam"))
                .on_toggle(Message::FgUseWrapper)
                .size(18)
                .text_size(12),
            container(text(app.launch.render()).size(13).font(MONO).color(ACCENT)).padding(10).width(Length::Fill).style(well),
        ]
        .spacing(12),
    );

    let cautions = card(
        column![
            section("Good to know", "From the layers' own documentation and Arktimizer's tests"),
            text("• Online play: a Vulkan layer runs inside the game process. MangoHud and the Steam overlay do this too and are widely used with ASA's BattlEye, but Arktimizer found no report confirming lsfg-vk, OpenFG or FrameFlux with BattlEye. Try a layer in single player first.").size(12).color(MUTED),
            text("• MangoHud with a layer: started the usual way (MANGOHUD=1) it may load above the layer and count only rendered frames. Arktimizer's wrapper loads it below the layer instead (the switch under Layer options), and records with every capture what MangoHud counted.").size(12).color(MUTED),
            text("• Input lag: the game responds at the rendered rate. 3x and higher only feel smooth with 40+ rendered fps, and artifacts grow with the multiplier.").size(12).color(MUTED),
            text("• lsfg-vk troubleshooting (its docs): disable other overlays to test, try windowed mode on Wayland, and keep lsfg-vk.dll on your home partition if Steam's sandbox cannot see another drive.").size(12).color(MUTED),
        ]
        .spacing(8),
    );

    let mut right = column![card(mult)].spacing(18);
    if !info.in_game {
        right = right.push(card(layer_opts));
    }
    column![
        status,
        row![card(methods).width(Length::FillPortion(5)), right.width(Length::FillPortion(4))].spacing(18),
        apply,
        cautions,
    ]
    .spacing(18)
    .into()
}
