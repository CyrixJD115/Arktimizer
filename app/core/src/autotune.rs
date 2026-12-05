//! Auto-Tune: find the best-looking settings that still meet a frame-rate goal, by measuring real runs.
//!
//! Each step needs a game restart (Engine.ini is read at startup), so the tuner keeps the number of runs small:
//!   1. search the preset ladder (binary search, starting at the hardware estimate) for the highest preset that passes;
//!   2. refine: try upgrades one at a time on top of it (raise one fine-tune dimension a step, or add a "nicer" tweak),
//!      best visual value per cost first, keeping each that passes;
//!   3. rescue, only if even the cheapest preset fails: add cheaper tweaks and lower dimensions one at a time, keeping each,
//!      until the goal is met or nothing is left.
//!
//! Upgrades are opaque names supplied by the caller (see `tuning::Tuning::refine_order`). Names starting with `down:` or
//! `save:` make a configuration cheaper; everything else makes it more expensive.
//!
//! Launches are not always alike: on the owner's laptop identical settings measured 94 and 43 fps on two launches, because frame
//! generation did not start on one. A run that is far slower than an earlier run of a configuration that is no cheaper is
//! therefore not trusted: the tuner asks for that capture again once before deciding.
//!
//! The tuner is a pure state machine: the GUI applies its candidate, the user plays a capture, and the measured
//! metrics go back in. That keeps it fully unit-testable.

use crate::bench::{MIN_FRAMES, Metrics};
use crate::measured::INCONSISTENT_RATIO;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    pub target_fps: f64,
    /// 1% low must be at least this fraction of the target (0.6 = 36 fps lows for a 60 fps target).
    pub low_ratio: f64,
    /// Fail a run whose 99th-percentile VRAM use exceeds this (MiB). None = do not check.
    pub vram_limit_mib: Option<f64>,
    /// Maximum single-group upgrades to try after the ladder search.
    pub max_refine: usize,
}

impl Goal {
    // `!(a >= b)` on purpose: a NaN measurement must fail the goal, which `a < b` would not do.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn check(&self, m: &Metrics) -> Verdict {
        let mut reasons = Vec::new();
        if m.frames < MIN_FRAMES {
            reasons.push(format!("only {} frames captured (need {MIN_FRAMES})", m.frames));
        }
        if !(m.avg_fps >= self.target_fps) {
            reasons.push(format!("average {:.1} fps < {:.0} target", m.avg_fps, self.target_fps));
        }
        let low_need = self.target_fps * self.low_ratio;
        if !(m.low1 >= low_need) {
            reasons.push(format!("1% low {:.1} fps < {:.1} needed", m.low1, low_need));
        }
        if let (Some(lim), Some(v)) = (self.vram_limit_mib, m.vram_p99) {
            let mib = vram_mib(v);
            if mib > lim {
                reasons.push(format!("VRAM p99 {:.0} MiB > {:.0} MiB limit", mib, lim));
            }
        }
        Verdict { pass: reasons.is_empty(), reasons, retry: false }
    }
}

/// MangoHud logs `gpu_vram_used` in GiB; nvidia-smi logs MiB. Small numbers are GiB.
pub fn vram_mib(v: f64) -> f64 {
    if v < 128.0 { v * 1024.0 } else { v }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub pass: bool,
    pub reasons: Vec<String>,
    /// The run did not fit earlier runs; the same configuration should be captured again.
    pub retry: bool,
}

/// A configuration to measure: a ladder preset plus upgrades (see the module docs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub base: usize,
    pub upgrades: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub candidate: Candidate,
    pub metrics: Metrics,
    pub verdict: Verdict,
}

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Search { lo: usize, hi: usize, current: usize },
    Refine { queue: Vec<String>, tried: usize },
    Rescue { queue: Vec<String> },
    Done,
}

#[derive(Clone, Debug)]
pub struct Tuner {
    pub goal: Goal,
    phase: Phase,
    /// Highest passing ladder index so far.
    best_base: Option<usize>,
    /// Upgrades kept during refinement.
    kept: Vec<String>,
    pub history: Vec<Step>,
    /// Upgrades to try on top of ladder preset i, in priority order (supplied by the caller).
    upgrade_order: Vec<Vec<String>>,
    /// Cheaper changes to try on the cheapest preset when nothing passes.
    rescue: Vec<String>,
    /// Candidates already measured a second time because the first run looked like a bad launch.
    retried: Vec<Candidate>,
}

fn makes_cheaper(u: &str) -> bool {
    u.starts_with("down:") || u.starts_with("save:")
}

/// `a` is known to cost no more than `b`: same or lower preset, and every upgrade of `a` also in `b` (no cheaper-making changes).
fn no_dearer(a: &Candidate, b: &Candidate) -> bool {
    a.base <= b.base
        && a.upgrades.iter().chain(&b.upgrades).all(|u| !makes_cheaper(u))
        && a.upgrades.iter().all(|u| b.upgrades.contains(u))
}

impl Tuner {
    /// `upgrade_order[i]`: upgrades to try on ladder preset i, best visual value per cost first. `rescue`: cheaper changes for
    /// the cheapest preset, most saving first.
    pub fn new(goal: Goal, ladder_len: usize, start: usize, upgrade_order: Vec<Vec<String>>, rescue: Vec<String>) -> Self {
        assert!(ladder_len > 0);
        let start = start.min(ladder_len - 1);
        Tuner {
            goal,
            phase: Phase::Search { lo: 0, hi: ladder_len - 1, current: start },
            best_base: None,
            kept: Vec::new(),
            history: Vec::new(),
            upgrade_order,
            rescue,
            retried: Vec::new(),
        }
    }

    pub fn is_done(&self) -> bool {
        self.phase == Phase::Done
    }

    /// The configuration to measure next, or None when finished.
    pub fn candidate(&self) -> Option<Candidate> {
        match &self.phase {
            Phase::Search { current, .. } => Some(Candidate { base: *current, upgrades: Vec::new() }),
            Phase::Refine { queue, .. } => {
                let base = self.best_base?;
                let mut upgrades = self.kept.clone();
                upgrades.push(queue.first()?.clone());
                Some(Candidate { base, upgrades })
            }
            Phase::Rescue { queue } => {
                let mut upgrades = self.kept.clone();
                upgrades.push(queue.first()?.clone());
                Some(Candidate { base: 0, upgrades })
            }
            Phase::Done => None,
        }
    }

    /// The best configuration found so far (falls back to the cheapest preset if nothing passed).
    pub fn best(&self) -> Candidate {
        Candidate { base: self.best_base.unwrap_or(0), upgrades: self.kept.clone() }
    }

    pub fn found_passing(&self) -> bool {
        self.best_base.is_some()
    }

    /// Phase label for display.
    pub fn phase_label(&self) -> &'static str {
        match self.phase {
            Phase::Search { .. } => "Searching presets",
            Phase::Refine { .. } => "Fine-tuning",
            Phase::Rescue { .. } => "Looking for savings",
            Phase::Done => "Done",
        }
    }

    /// Upper bound on the runs still needed (for progress display).
    pub fn remaining_estimate(&self) -> usize {
        match &self.phase {
            Phase::Search { lo, hi, .. } => {
                let span = hi.saturating_sub(*lo) + 1;
                (usize::BITS - span.leading_zeros()) as usize + self.goal.max_refine
            }
            Phase::Refine { queue, tried } => queue.len().min(self.goal.max_refine.saturating_sub(*tried)),
            Phase::Rescue { queue } => queue.len(),
            Phase::Done => 0,
        }
    }

    /// Feed the metrics measured for `candidate()`.
    pub fn report(&mut self, metrics: Metrics) -> Verdict {
        let cand = self.candidate().expect("report() after done");
        let mut verdict = self.goal.check(&metrics);
        let suspect = !self.retried.contains(&cand)
            && self
                .history
                .iter()
                .any(|s| !s.verdict.retry && no_dearer(&cand, &s.candidate) && metrics.avg_fps * INCONSISTENT_RATIO < s.metrics.avg_fps);
        if suspect {
            self.retried.push(cand.clone());
            verdict.pass = false;
            verdict.retry = true;
            verdict.reasons.insert(
                0,
                "far slower than an earlier run of settings that cost at least as much: probably a bad launch (frame generation not \
                 started, shaders still compiling). Restart ARK and capture this one again."
                    .into(),
            );
            self.history.push(Step { candidate: cand, metrics, verdict: verdict.clone() });
            return verdict;
        }
        self.history.push(Step { candidate: cand, metrics, verdict: verdict.clone() });
        let pass = verdict.pass;
        match self.phase.clone() {
            Phase::Search { mut lo, mut hi, current } => {
                if pass {
                    self.best_base = Some(current);
                    lo = current + 1;
                } else if current == 0 {
                    hi = 0;
                    lo = 1; // nothing cheaper to try
                } else {
                    hi = current - 1;
                }
                if lo <= hi {
                    let next = lo + (hi - lo) / 2;
                    // Prefer probing upward from a pass, downward from a fail, without repeating a measured index.
                    self.phase = Phase::Search { lo, hi, current: next };
                } else {
                    self.start_refine();
                }
            }
            Phase::Refine { mut queue, tried } => {
                let g = queue.remove(0);
                if pass {
                    self.kept.push(g);
                }
                let tried = tried + 1;
                if queue.is_empty() || tried >= self.goal.max_refine {
                    self.phase = Phase::Done;
                } else {
                    self.phase = Phase::Refine { queue, tried };
                }
            }
            Phase::Rescue { mut queue } => {
                // Savings are kept whether or not they were enough on their own.
                self.kept.push(queue.remove(0));
                if pass {
                    self.best_base = Some(0);
                    self.phase = Phase::Done;
                } else if queue.is_empty() {
                    self.phase = Phase::Done;
                } else {
                    self.phase = Phase::Rescue { queue };
                }
            }
            Phase::Done => {}
        }
        verdict
    }

    fn start_refine(&mut self) {
        match self.best_base {
            Some(b) if self.goal.max_refine > 0 => {
                let queue = self.upgrade_order.get(b).cloned().unwrap_or_default();
                self.phase = if queue.is_empty() { Phase::Done } else { Phase::Refine { queue, tried: 0 } };
            }
            Some(_) => self.phase = Phase::Done,
            None if !self.rescue.is_empty() => self.phase = Phase::Rescue { queue: self.rescue.clone() },
            None => self.phase = Phase::Done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(fps: f64, low: f64) -> Metrics {
        Metrics {
            frames: 3000,
            seconds: 60.0,
            avg_fps: fps,
            low1: low,
            low01: low * 0.8,
            ft_stdev: 2.0,
            over33: 0,
            over50: 0,
            vram_med: Some(3.0),
            vram_p99: Some(3.4),
        }
    }

    fn goal() -> Goal {
        Goal { target_fps: 60.0, low_ratio: 0.6, vram_limit_mib: Some(3900.0), max_refine: 3 }
    }

    /// Simulated game: fps falls with preset index and with each upgrade.
    fn run(t: &mut Tuner, mut fps_at: impl FnMut(&Candidate) -> f64) -> usize {
        let mut runs = 0;
        while let Some(c) = t.candidate() {
            let f = fps_at(&c);
            t.report(m(f, f * 0.7));
            runs += 1;
            assert!(runs < 30, "tuner did not terminate");
        }
        runs
    }

    #[test]
    fn finds_highest_passing_preset_then_refines() {
        let order = vec![vec!["sg.TextureQuality".into(), "sg.ShadowQuality".into(), "sg.FoliageQuality".into()]; 8];
        let mut t = Tuner::new(goal(), 8, 3, order, Vec::new());
        // Presets 0..=4 pass (fps 105 - 10*i: idx4 = 65), idx5 = 55 fails.
        let runs = run(&mut t, |c| {
            let base = 105.0 - 10.0 * c.base as f64;
            let cost: f64 = c.upgrades.iter().map(|g| if g == "sg.TextureQuality" { 2.0 } else { 9.0 }).sum();
            base - cost
        });
        let best = t.best();
        assert_eq!(best.base, 4, "{:?}", t.history.iter().map(|s| (&s.candidate, s.verdict.pass)).collect::<Vec<_>>());
        // 65 - 2 = 63 passes; 63 - 9 = 54 fails; foliage also fails.
        assert_eq!(best.upgrades, vec!["sg.TextureQuality".to_string()]);
        assert!(runs <= 7, "{runs} runs");
    }

    #[test]
    fn nothing_passes_returns_cheapest() {
        let mut t = Tuner::new(goal(), 6, 2, vec![vec!["sg.ShadowQuality".into()]; 6], Vec::new());
        run(&mut t, |_| 20.0);
        assert!(!t.found_passing());
        assert_eq!(t.best().base, 0);
        assert!(t.history.iter().any(|s| s.candidate.base == 0));
    }

    #[test]
    fn everything_passes_reaches_top_then_refines_beyond_it() {
        let mut t = Tuner::new(goal(), 5, 1, vec![vec!["dim:shadows".into()]; 5], Vec::new());
        run(&mut t, |_| 200.0);
        assert_eq!(t.best().base, 4);
        assert_eq!(t.best().upgrades, vec!["dim:shadows".to_string()]);
    }

    #[test]
    fn a_half_speed_launch_is_captured_again() {
        // The owner's session: Potato+ (1) averaged 88 but its 1% lows missed the goal; Potato (0) then measured 43 on a launch
        // where frame generation did not start. That must not end the search on a fail: Potato is captured again (94).
        let mut t = Tuner::new(goal(), 3, 1, vec![Vec::new(); 3], Vec::new());
        assert_eq!(t.candidate().unwrap().base, 1);
        assert!(!t.report(m(88.0, 30.0)).pass);
        assert_eq!(t.candidate().unwrap().base, 0);
        let v = t.report(m(43.0, 38.0));
        assert!(v.retry && !v.pass);
        assert_eq!(t.candidate().unwrap().base, 0, "same configuration again");
        assert!(t.report(m(94.0, 60.0)).pass);
        assert!(t.is_done());
        assert_eq!(t.best().base, 0);
        // A second slow run of the same configuration is believed.
        let mut t = Tuner::new(goal(), 3, 1, vec![Vec::new(); 3], Vec::new());
        t.report(m(88.0, 30.0));
        assert!(t.report(m(43.0, 38.0)).retry);
        assert!(!t.report(m(43.0, 38.0)).retry);
    }

    #[test]
    fn rescue_keeps_savings_until_the_goal_is_met() {
        let rescue = vec!["save:a".to_string(), "down:shadows".to_string(), "down:clouds".to_string()];
        let mut t = Tuner::new(goal(), 3, 0, vec![Vec::new(); 3], rescue);
        run(&mut t, |c| 50.0 + 6.0 * c.upgrades.len() as f64);
        assert!(t.found_passing());
        assert_eq!(t.best().base, 0);
        assert_eq!(t.best().upgrades, vec!["save:a".to_string(), "down:shadows".to_string()]);
    }

    #[test]
    fn vram_and_frames_gate() {
        let g = goal();
        let mut x = m(100.0, 80.0);
        x.vram_p99 = Some(4.0); // GiB
        assert!(!g.check(&x).pass);
        x.vram_p99 = Some(3.5);
        assert!(g.check(&x).pass);
        x.frames = 10;
        assert!(!g.check(&x).pass);
    }
}
