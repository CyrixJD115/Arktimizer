# Known Limitations

## Structural (will not change without Studio Wildcard changes)
1. **No vanilla asset replacement.** FO cannot ship smaller, recompressed, or re-LOD'd versions of the game's textures, meshes, materials, or foliage (category 4).
2. **No engine-level changes.** No native code, no streamer or renderer changes, no shader changes.
3. **Reach:** FO runs only in sessions that load it. That means single-player and non-dedicated sessions, or servers whose admins add FO. It cannot help on servers without it.
4. **Session-only effect.** Runtime cvars reset when the game restarts. FO re-applies them each session (by design, D-002).
5. **Startup-only settings** can't be changed by a mod and need external configuration (category 3). FO only documents those.
6. **Game updates** can rename or remove cvars or require a recook (`ark.Mods.RejectModsCookedForPreviousEngineVersions`). FO may be temporarily inert
   after an ASA patch until re-verified and recooked.

## Current knowledge gaps (FO-00 → FO-01)
7. No FO benchmark exists yet. Every expected benefit in this repository is a **hypothesis**.
8. Cvar *mutability* in Shipping (cheat/read-only flags) is untested (E-03).
9. ASA's actual scalability mappings and device profiles are inside Oodle-compressed paks and unknown (D-006, E-02).
10. Automatic VRAM detection is unproven (E-01). Tier selection is manual.
11. Meanings of ASA-specific `ark.*` cvars come from adjacent help strings in the binary and are unverified.
12. The DevKit has not been installed or inspected. All DevKit facts come from official docs and installed mod artifacts.
13. Only one test GPU (RTX 3050 Laptop 4 GB) and one platform (Linux/Proton). Windows parity is unverified.

## Research access limits encountered in FO-00
- Nexus Mods pages (ASA #17, #18, #19, #3, #4) returned HTTP 403 to automated fetching. Those projects are documented from mirrors or search snippets (grade C).
- The Epic Games Store DevKit page returned HTTP 403. DevKit system requirements beyond disk space are unknown.
- Epic's UE 5.8 release-notes URL now serves 5.9. 5.8 details come from secondary sources [R27].
- "RE-ARK" could not be located.
- The CurseForge comment and issue tabs of surveyed mods were not read, so community-reported problems with those mods are unknown.

## Fairness and policy
- Visibility-affecting levers (grass, fog, clouds) are restricted to the labeled Entry tier (R-09). Server admins may still choose not to allow FO.
- FO makes no claim of Studio Wildcard endorsement [R13].
