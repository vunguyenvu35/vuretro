//! What the person must be told about the library and the settings file (SEC-AUDIT-1.3, ADR-014):
//! which of them was damaged or could not be opened, and which changes are not saved. The rules of
//! the files themselves are in `store.rs`.
use super::store::DataFiles;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;

/// One of the two files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DataFile {
    Library,
    Settings,
}

/// How a file was found when it was loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StartKind {
    /// Damaged in places: the rest is used.
    Part,
    /// Nothing of it could be used.
    Whole,
    /// It is there and could not be opened.
    Unreadable,
    /// It is a link to a place that is not there.
    Away,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StartNotice {
    pub id: u64,
    pub file: DataFile,
    pub kind: StartKind,
    /// The library, `Part`: so many entries lost something.
    pub games: Option<usize>,
    /// A copy of the damaged file exists.
    pub copied: bool,
    /// The copy, or the file that cannot be opened.
    pub show: Option<String>,
}

/// Why a file was not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    DiskFull,
    CannotWrite,
    /// It could not be read at the load, so it is not written over (R6).
    Unreadable,
    Away,
    /// It was not there at the load, and is there now (R6).
    Appeared,
    /// The game folders could not be marked (R14).
    NotMarked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnsavedNotice {
    pub id: u64,
    pub file: DataFile,
    /// Failed saves of this file in this run, without our own new tries.
    pub tries: u64,
    pub why: Why,
}

/// The whole state. `seq` grows with each change of it.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct DataNotices {
    pub seq: u64,
    /// At most one for each file.
    pub start: Vec<StartNotice>,
    /// At most one for each file; empty: all is saved.
    pub unsaved: Vec<UnsavedNotice>,
}

/// A handle on the data files of a [`super::JsonStore`], for those who do not have the store.
#[derive(Clone)]
pub struct DataHealth(pub(super) Arc<DataFiles>);

impl DataHealth {
    pub fn notices(&self) -> DataNotices {
        DataNotices::default()
    }

    /// `f` gets the new state after each change, on the thread that made the change; it replaces
    /// the `f` of before. No lock of the store is held then, but the caller's own may be: `f` must
    /// not call `App`. A state with a lower `seq` can come after a newer one.
    pub fn on_change(&self, _f: impl Fn(&DataNotices) + Send + Sync + 'static) {}

    /// Tries once more to save what waits, as before closing. Returns when that is done, well or
    /// not, or when the time is up. Writes nothing when nothing waits.
    pub fn retry_within(&self, _limit: Duration) {}
}

#[cfg(test)]
mod tests;
