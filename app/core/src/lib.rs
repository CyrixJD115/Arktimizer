//! Arktimizer core: everything except the user interface.
//!
//! - `catalog`: every setting Arktimizer knows (Engine.ini cvars, GameUserSettings keys, launch arguments, Linux variables)
//! - `preset`: presets from bare bones to beyond the menu, with VRAM caps
//! - `plan`: apply/revert Arktimizer's overrides across Engine.ini and GameUserSettings.ini as one transaction
//! - `hw`, `gpu_db`: hardware detection and the starting recommendation
//! - `bench`, `mangohud`, `autotune`: measurement and the benchmark-driven tuner
//! - `share`: reports for the project's GitHub issues (benchmarks, presets, problems), never sent by Arktimizer itself
//! - `framegen`, `fglayers`: frame generation, and one-click install of the open-source layers (OpenFG, FrameFlux)
//! - `steam`, `game`, `cvars`, `ini`, `profile`, `util`: plumbing

pub mod autotune;
pub mod bench;
pub mod capture;
pub mod catalog;
pub mod cvars;
pub mod game;
pub mod gpu_db;
pub mod hw;
pub mod ini;
pub mod mangohud;
pub mod fglayers;
pub mod framegen;
pub mod measured;
pub mod plan;
pub mod prefs;
pub mod preset;
pub mod profile;
pub mod share;
pub mod steam;
pub mod tuning;
pub mod userpreset;
pub mod util;
