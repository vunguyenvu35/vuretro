//! Steam, the Windows client under Wine, in vuretro's one shared Steam setup (STEAM-1).
//!
//! Slice 2 (this branch): the games Steam installed, read from its manifests (`library`, with
//! the KeyValues reader `vdf`); both are plain file reading and build on every platform.
//!
//! SEAM (slice 1): slice 1 brings this module's setup, client, probe, command builder and removal
//! (macOS only). On merge, keep slice 1's `mod.rs` and add `pub mod library;` and `pub mod vdf;` (its own `guard` replaces this branch's stub)
//! to it outside its macOS-only parts.

pub mod guard;
pub mod library;
pub mod vdf;
