# Risk Register

Likelihood and impact: L/M/H. Owner: project lead unless noted.

| ID | Risk | L | I | Mitigation | Status |
|---|---|---|---|---|---|
| R-01 | Vanilla asset replacement is not possible for conventional mods | **Realized** | H | FO rescoped to runtime budgets (D-009). FO-02 formally confirms or refutes it with hands-on DevKit work | open (realized) |
| R-02 | Key cvars are cheat-flagged, read-only, or blocked in Shipping or on servers | M | H | E-03 before any profile work; profiles built only from cvars that pass mutability tests | open |
| R-03 | ASA engine or content updates break FO (`ark.Mods.RejectModsCookedForPreviousEngineVersions`; history of "please recook"; UltimateGraphicOptimizer broke after an update) | H | M | Verify script per build; recook checklist; profile rows tied to a build; FO warns when the build changes (C-11/§5) | open |
| R-04 | **Reach:** mods load only where the server/session runs them, so FO cannot help a player on a server that doesn't run it | **Certain** | H | Make FO server-neutral and consent-first so admins can add it safely; document clearly; single-player works fully | accepted |
| R-05 | ASA's own controllers (vertex-count scaling, dynamic resolution) fight FO's settings → oscillation | M | M | E-07; FO tunes the controller's targets rather than overriding its outputs | open |
| R-06 | Measurement noise and Proton-vs-Windows differences invalidate conclusions | M | H | E-19 variance first; minimum detectable effect; T-015 Windows parity; never generalize Proton results to Windows without data | open |
| R-07 | DevKit access: Windows-only, 1.2–1.5 TB SSD; reference machine is Linux | H | H | T-001 (try Heroic/Wine first; fall back to Windows install). **Blocker for FO-01 prototype work** | open (blocker) |
| R-08 | Lumen Lite is Beta in UE 5.8; ASA enables it only "with select PC settings" → instability or changes | M | M | Treat VI-01 as a recommendation only; re-test per patch | open |
| R-09 | PvP fairness: visibility changes (grass, fog, clouds) seen as an advantage → server admins reject FO | M | M | Default profiles keep grass, fog, and clouds present; removal limited to the Entry tier and labeled | open |
| R-10 | GTX 900/10 frozen at the 580 driver branch; below or at the game's minimum spec | H | L | Explicitly "untested / best effort" | accepted |
| R-11 | Studio Wildcard changes policy or blocks client cvar changes from mods | L | H | Monitor DevKit changelog and patch notes; keep FO small so it can pivot | open |
| R-12 | Laptop thermal and power variance (reference device is a laptop) | H | M | Warm-up, AC power, fixed power profile, repeated runs, record clocks, temperature, and power | open |
| R-13 | Licensing of research tools (ooz/pyooz/ooz-rs have no license file; repak/retoc fetch a proprietary DLL from a mirror) | M | M | D-006: research-only use, no vendoring, no proprietary-DLL downloads from mirrors | open |
| R-14 | User expectations shaped by competitors' unverified claims ("+X FPS") | H | M | Publish methodology and raw data; never make percentage claims without records (dev rule 14) | open |
| R-15 | Conflicts with Engine.ini tweaks and other runtime optimization mods | H | M | C-07 conflict detection and reporting; documentation | open |
| R-16 | Single-tester bias: only one GPU available (RTX 3050 Laptop 4 GB) | **Certain** | H | Recruit community testers with the result template for the 6/8/12/16 GB milestones; FO-06/07 gated on external data | open |
| R-17 | Privacy: config files and console history contain server IPs and passwords | M | M | Never commit user configs; diagnostics export (C-12) must redact | open |
