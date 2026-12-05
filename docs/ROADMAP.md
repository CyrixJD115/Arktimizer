# Roadmap

Milestone detail (objectives, requirements, dependencies, risks, deliverables, acceptance criteria) lives in `planning/MILESTONES.md`.
This page explains the sequencing and the one deliberate change from the original plan.

```
FO-00 Research & feasibility ─────────── ✅ done (2026-12-05)
   │
FO-01 Runtime texture-budget prototype ── needs: DevKit (T-001), harness+variance (T-002..T-004)
   │      go/no-go: E-03 (are the cvars live in Shipping from a mod?)
FO-02 Asset-replacement feasibility gate ─ hands-on confirmation of category-4 finding
   │
FO-03 Environmental optimization ──────── foliage/Nanite/VSM/clouds levers measured
   │
FO-04 Visual fidelity validation ──────── blind A/B, FLIP/SSIM, pop-in audits
   │
FO-05 NVIDIA 4 GB release candidate ───── first public CurseForge release (PC)
   │
FO-06 6 GB + 8 GB expansion ───────────── external testers required
   │
FO-07 12 GB+ expansion ────────────────── incl. frame-gen VRAM overhead on RTX 40/50
```

## The change from the brief, stated plainly (D-009)
The brief's FO-01 ("texture optimization prototype") and FO-02 ("asset replacement feasibility") assumed FO could ship optimized texture and mesh variants.
Research shows a conventional ASA mod has **no documented way to replace vanilla assets**. Therefore:
- **FO-01** prototypes the *runtime* texture-residency budget (streaming pool, screen-size cap, per-texture bias), which is the part of texture optimization a
  mod can actually control.
- **FO-02** remains, as a **hands-on gate** that tests every candidate override mechanism in the DevKit before we accept the category-4 conclusion as final.
- The deliverable is **still a conventional DevKit mod** (D-001). Nothing moved to a companion app.

## Release gating
No milestone after FO-01 starts until the previous milestone's acceptance criteria are met. A negative experimental result is a valid milestone outcome and is published.

## Indicative effort (not commitments)
| Milestone | Main effort driver |
|---|---|
| FO-01 | DevKit setup (unknown on Linux); 5 benchmark saves; ~60 benchmark runs |
| FO-02 | 1–2 weeks of DevKit experiments |
| FO-03/04 | Many benchmark and visual-audit cycles |
| FO-05 | Packaging, UI polish, documentation |
| FO-06/07 | Recruiting testers (R-16) |
