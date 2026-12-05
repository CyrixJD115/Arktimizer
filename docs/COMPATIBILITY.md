# Compatibility

**Nothing is supported yet.** FO has not been built or released. This page lists what has been *tested*, and the rule for adding entries.

## Game builds
| Game build (Steam) | Engine string | FO version | verify_cvars | Mutability (E-03) | Status |
|---|---|---|---|---|---|
| 26821536 | 5.8.3-841608+++ARK1+Rel-1.97 | — | 131/133 registered (research/data/CVAR_CHECK_build26821536.md) | not tested | research only |

## GPUs
Status values: **untested** · **tested (proton)** · **tested (windows)** · **validated** (≥2 machines with the same GPU class).

| GPU | VRAM | Form | Memory tier | Status | Record |
|---|---|---|---|---|---|
| RTX 3050 Laptop | 4 GB | laptop (hybrid Intel UHD) | 4GB | untested (reference device; FO-01) | — |
| *all other NVIDIA GPUs* | — | — | — | **untested** | — |

Expected feature availability by generation (not FO support): see research/NVIDIA_COMPATIBILITY.md.

## Platforms
| Platform | Status |
|---|---|
| Windows (Steam / Epic / Microsoft Store) | untested |
| Linux via Proton (Steam) | untested (reference platform for FO-01 measurements) |
| Xbox / PlayStation | out of scope until after FO-05 |

## Other mods
| Mod | Interaction | Status |
|---|---|---|
| Lily's Tweaker, A Simple Performance Mod, MAV'S Zero Lag, other command runners | May set the same cvars; last writer wins. FO reports conflicts (C-07) | untested |
| Engine.ini configs (Ultimate Engine Tweaks, Perfect Balance, SGSF) | FO's runtime values outrank ini values for the same cvar; FO reports conflicts | untested |

## Rule for adding an entry
An entry moves out of "untested" only with a linked result record (docs/BENCHMARKING.md §5) and the FO version and game build it was measured on.
