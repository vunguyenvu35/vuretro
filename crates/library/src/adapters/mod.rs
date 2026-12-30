//! Implementations of the `vuretro_core::ports` traits for a real machine.

mod archive;
mod art;
mod bundle;
mod cabextract;
mod catalog;
mod data_health;
mod dirs;
mod engines;
mod game_fixes;
mod gptk;
#[cfg(target_os = "macos")]
mod handoff;
mod install_mark;
mod installer;
mod installer_kind;
mod launcher;
mod lenient;
mod locator;
mod machine;
mod native_installer;
mod pc_art;
mod pc_profile;
mod pc_recipes;
mod pe_info;
mod renderer_files;
mod renderer_log;
mod screenscraper;
pub mod steam;
mod storage;
mod store;
mod windows_pc;
mod wine_installer;
#[cfg(target_os = "macos")]
mod wine_procs;

pub use archive::ZipBackup;
pub use art::ThumbnailsArt;
pub use catalog::FsCatalog;
pub use data_health::{
    DataFile, DataHealth, DataNotices, StartKind, StartNotice, UnsavedNotice, Why,
};
pub use dirs::system_paths;
pub use installer::BuildbotInstaller;
pub use launcher::ProcessLauncher;
pub use locator::FsLocator;
pub use machine::{graphics, Graphics, SysMachine};
pub use native_installer::RoadRashInstaller;
pub use pc_art::{cache_icon, cached_icon, icon_for, kept_icon, ExeSource, PcArtFiles};
pub use screenscraper::{DevLogin, ScreenScraperArt};
#[cfg(target_os = "macos")]
pub use steam::SteamAdapter;
pub use store::JsonStore;
pub use wine_installer::{LINE_BASE_AGAIN, LINE_BASE_SKIPPED, LINE_BASE_STEP};
pub use wine_installer::{
    LINE_DXVK_NOT_ADDED, LINE_PARTS_LEFT, LINE_PARTS_NOT_CHANGED, LINE_PUTTING_BACK,
};
#[cfg(target_os = "macos")]
pub use wine_procs::apps::PrefixApps;
