# Optimization Philosophy

> **Optimize what is expensive, not everything that looks good.**

## Principles

| ID | Principle | In practice |
|---|---|---|
| P1 | **Measure first.** No lever is adopted without a benchmark record showing benefit above run-to-run noise (D-011). | Profiles ship with `ExperimentRef`s; unmeasured rows are "Experimental". |
| P2 | **Reduce cost before removing features.** Lower sample counts, resolutions, and budgets before turning a system off. | Clouds: fewer ray samples before `r.VolumetricCloud 0`. Grass: density before `grass.Enable 0`. GI: Lumen Lite before GI off. |
| P3 | **Spend VRAM where the eye looks.** Creature skin, faces, terrain, and large surfaces keep detail. Small, distant, repeated, and occluded things give it up first. | Screen-size-driven streaming, hidden-primitive scaling, class-level texture-group biases (if available). |
| P4 | **Respect the player's choices.** FO does not overwrite the settings menu (`sg.*`) unless the player opts in. | Recommendations with measured costs instead of forced presets. |
| P5 | **Reversible and local.** Session-only cvars, never user files, one-click revert. | D-002, C-01, C-02. |
| P6 | **Honest labeling.** Proven vs experimental, tested vs untested GPUs, Proton vs Windows results. No percentages without records. | dev rules 12–14. |
| P7 | **Work with the engine, not against it.** If ASA already runs a controller (vertex-count scaling, dynamic resolution), tune its targets instead of fighting its outputs. | E-07. |
| P8 | **Fairness.** Default profiles must not create PvP visibility advantages (no removal of grass, fog, or clouds outside the clearly labeled Entry tier). | R-09. |
| P9 | **Frame consistency over peak FPS.** 1% lows, frame-time variance, and stutter count matter more than average FPS. | Benchmark primary metrics. |
| P10 | **Small and maintainable.** Fewer, well-understood levers beat a 200-line ini of folklore. | Cvar admission rule D-011. |

## What "high visual quality" means operationally
A change preserves fidelity if, at the player's own `sg.*` settings, it **passes the visual rubric** (docs/BENCHMARKING.md §6): no blur or pop-in
regression on preserved classes, no lighting-atmosphere change in blind A/B, and no shadow artifacts. Any visible change must be named in the UI and changelog.
