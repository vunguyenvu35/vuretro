//! vuretro core: the innermost layer. It holds the domain (systems, games, settings), the
//! use cases (`service::App`) and the ports (`ports`) those use cases need. It does no
//! file, process or UI work itself, so it depends on neither Tauri, nor minifb, nor the
//! disk; adapters in `vuretro-library` and the Tauri shell plug into the ports.
//!
//! Dependency rule: everything else depends on this crate, never the other way round.

pub mod backup;
pub mod detect;
pub mod links;
pub mod mamecfg;
pub mod model;
pub mod patch;
pub mod paths;
pub mod pcprofile;
pub mod ports;
pub mod protocol;
pub mod quickexit;
pub mod registry;
pub mod service;
pub mod steam;
pub mod steam_library;
pub mod steam_opening;
pub mod steam_play;
pub mod storage;
