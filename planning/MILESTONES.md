# Milestones

Each milestone lists objectives, technical requirements, dependencies, risks, deliverables, and acceptance criteria (brief §10).
The narrative and rationale live in `docs/ROADMAP.md`. Status as of 2026-12-05: **FO-00 complete**, FO-01 not started.

## FO-00: Research and technical feasibility ✅
- **Objectives:** establish the repo; research the DevKit, existing projects, and engine systems; classify features into categories 1–5; plan.
- **Requirements:** read-only access to an ASA install; web research.
- **Dependencies:** none.
- **Risks:** fabricated research (mitigated by evidence grades and local verification).
- **Deliverables:** this repository; docs/TECHNICAL_FEASIBILITY.md.
- **Acceptance:** every brief §13 deliverable exists; every claim is graded; blockers reported. **Met.**

## FO-01: Runtime texture-budget prototype (re-scoped; D-009)
- **Objectives:** a working DevKit environment; benchmark harness and variance; minimal FO-Core prototype; answers to E-01/02/03/04/05/06; the texture-pool
  knee for 4 GB (E-12/13/14); the Lumen Lite evaluation (E-11).
- **Requirements:** DevKit (T-001); the 5 benchmark saves (T-003); MangoHud and nvidia-smi logging (T-002).
- **Dependencies:** FO-00.
- **Risks:** R-02, R-06, R-07 (blocker), R-12.
- **Deliverables:** prototype mod (dev build, unpublished); `research/data/CVAR_MUTABILITY_*`, `SCALABILITY_*`; benchmark records for baseline and E-11/12/13/14.
- **Acceptance:** (1) the prototype applies, reads back, and reverts cvars in single-player, with every cvar's status logged; (2) baseline variance known
  (≤ 3% average-FPS CoV target, otherwise the scenarios are redesigned); (3) at least one runtime texture lever shows a measured VRAM p99 reduction greater than
  run-to-run noise **with** a visual delta within the rubric limit, *or* a documented negative result; (4) E-01 answered.

## FO-02: Asset replacement feasibility (formal gate)
- **Objectives:** confirm or refute, hands-on in the DevKit, whether any supported mechanism lets a mod replace or override vanilla textures, meshes, materials,
  or foliage settings (including Sparse Data Overrides, E-09, and any answer from T-005).
- **Requirements:** a DevKit environment; a test mod attempting each candidate mechanism.
- **Dependencies:** FO-01 (DevKit, T-005).
- **Risks:** R-01; ToS concerns if a mechanism is "possible but unsupported".
- **Deliverables:** `research/ASSET_OVERRIDE_TEST.md` with each attempted mechanism and its result; decision D-0xx.
- **Acceptance:** each mechanism is documented as works / fails / unsupported, with evidence. If one works *and is supported*, a scoped plan for FO-03 asset work
  follows; otherwise FO-03 proceeds runtime-only.

## FO-03: Environmental optimization
- **Objectives:** foliage, grass, Nanite and voxel density, VSM, clouds and fog levers measured (E-07, E-16, E-17, E-18); performance-tier tables filled for 4 GB.
- **Dependencies:** FO-01 harness and prototype; FO-02 outcome.
- **Risks:** R-05, R-09.
- **Deliverables:** FO_PROFILES performance-tier values with ExperimentRefs; scenario A/C/D records.
- **Acceptance:** each adopted value shows benefit > MDE (D-011) and passes the visual rubric; scenario A near-field foliage is unchanged in blind A/B.

## FO-04: Visual fidelity validation
- **Objectives:** a systematic visual audit of all candidate profiles: blind A/B with ≥ 5 viewers where possible, FLIP/SSIM, and pop-in review on traversal.
- **Dependencies:** FO-03.
- **Deliverables:** `benchmarks/RESULTS/visual_audit_*`; profile adjustments.
- **Acceptance:** "Balanced" and "High Fidelity" profiles are not reliably distinguishable from vanilla at the same `sg.*` in blind A/B on preserved classes (creature
  skin, faces, terrain, large surfaces). Any noticeable change is documented.

## FO-05: NVIDIA 4 GB release candidate
- **Objectives:** ship FO (memory tier 4GB; all four performance tiers) on CurseForge, PC-only.
- **Requirements:** cooked via CurseForge cloud cooking [R6]; verify_cvars report for the release build; diagnostics panel (C-12).
- **Dependencies:** FO-04.
- **Risks:** R-03, R-04, R-14.
- **Deliverables:** published mod; release notes listing measured results with links to records; COMPATIBILITY entry for the RTX 3050 Laptop 4 GB.
- **Acceptance:** all FO_CORE requirements pass; no claim on the CurseForge page lacks a benchmark record; the revert test leaves the session identical to vanilla.

## FO-06: 6 GB and 8 GB expansion
- **Objectives:** memory-tier rows for 6 GB and 8 GB, from external testers' data (R-16).
- **Dependencies:** FO-05; at least 2 testers per tier, ideally laptop + desktop.
- **Acceptance:** each tier is validated on at least 2 GPUs; untested GPUs are listed as untested.

## FO-07: 12 GB+ expansion
- **Objectives:** 12 GB and 16 GB+ rows (likely mostly "default" plus performance-tier only); frame-generation VRAM overhead measured on RTX 40/50.
- **Acceptance:** same as FO-06.
