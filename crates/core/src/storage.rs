//! What vuretro keeps on the disk, as the person sees it in the settings.

use serde::Serialize;

/// One thing the app keeps: a game, an engine, the cores...
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StorageItem {
    /// Names what it is (`games`, `engines`, `copies`, `roms`...), for the UI to group by.
    pub group: String,
    /// What the person calls it (a game, a system, an engine).
    pub label: String,
    /// The space it takes on the disk.
    pub bytes: u64,
    /// The name to clean it with (`clean_storage`), when it can be taken away without losing
    /// anything: the app makes it again when it needs it.
    pub clean: Option<String>,
}

/// Everything the app keeps, the biggest first.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct StorageReport {
    pub total: u64,
    pub items: Vec<StorageItem>,
}
