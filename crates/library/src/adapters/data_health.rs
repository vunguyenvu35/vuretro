//! What the person must be told about the library and the settings file (SEC-AUDIT-1.3, ADR-014):
//! which of them was damaged or could not be opened, and which changes are not saved. The rules of
//! the files themselves are in `store.rs`.
use super::store::DataFiles;
use serde::Serialize;
use std::path::Path;
use std::sync::{mpsc, Arc};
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

/// Keeps the state up to date. A change of it is a change of `now`; the store gives it its `seq`.
#[derive(Default)]
pub(super) struct Notices {
    pub now: DataNotices,
    last_id: u64,
    /// Failed saves of the library and of the settings; they never go back.
    tries: [u64; 2],
}

impl Notices {
    fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    /// The file was loaded: what was known of it is no longer true, and nothing of it waits.
    pub fn loaded(&mut self, file: DataFile) {
        self.now.start.retain(|n| n.file != file);
        self.now.unsaved.retain(|n| n.file != file);
    }

    /// `loaded` found it like this. `show`: the copy, or the file that cannot be opened.
    pub fn found(
        &mut self,
        file: DataFile,
        kind: StartKind,
        games: Option<usize>,
        show: Option<&Path>,
    ) {
        let id = self.next_id();
        self.now.start.push(StartNotice {
            id,
            file,
            kind,
            games,
            copied: show.is_some() && matches!(kind, StartKind::Part | StartKind::Whole),
            show: show.map(text),
        });
    }

    /// The copy that a load could not make is there now.
    pub fn copied(&mut self, file: DataFile, copy: &Path) {
        for n in self.now.start.iter_mut().filter(|n| n.file == file) {
            n.copied = true;
            n.show = Some(text(copy));
        }
    }

    pub fn saved(&mut self, file: DataFile) {
        self.now.unsaved.retain(|n| n.file != file);
        let not_opened = [StartKind::Unreadable, StartKind::Away];
        self.now
            .start
            .retain(|n| n.file != file || !not_opened.contains(&n.kind));
    }

    /// A save failed; `asked`: the app wanted it, it is not our own new try. Returns whether this
    /// is news: it begins, or the cause is another one.
    pub fn not_saved(&mut self, file: DataFile, why: Why, asked: bool) -> bool {
        self.tries[file as usize] += u64::from(asked);
        let tries = self.tries[file as usize];
        let same = |n: &&mut UnsavedNotice| n.file == file && n.why == why;
        if let Some(known) = self.now.unsaved.iter_mut().find(same) {
            known.tries = tries;
            return false;
        }
        let id = self.next_id();
        self.now.unsaved.retain(|n| n.file != file);
        self.now.unsaved.push(UnsavedNotice {
            id,
            file,
            tries,
            why,
        });
        true
    }
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// A handle on the data files of a [`super::JsonStore`], for those who do not have the store.
#[derive(Clone)]
pub struct DataHealth(pub(super) Arc<DataFiles>);

impl DataHealth {
    pub fn notices(&self) -> DataNotices {
        self.0.notices()
    }

    /// `f` gets the new state after each change, on the thread that made the change; it replaces
    /// the `f` of before. No lock of the store is held then, but the caller's own may be: `f` must
    /// not call `App`. A state with a lower `seq` can come after a newer one.
    pub fn on_change(&self, f: impl Fn(&DataNotices) + Send + Sync + 'static) {
        self.0.on_change(Arc::new(f));
    }

    /// Tries once more to save what waits, as before closing. Returns when that is done, well or
    /// not, or when the time is up. Writes nothing when nothing waits.
    pub fn retry_within(&self, limit: Duration) {
        let (done, wait) = mpsc::channel();
        let data = self.0.clone();
        // a thread of its own: a drive that does not answer must not hold up the closing
        let started = std::thread::Builder::new().spawn(move || {
            data.retry();
            let _ = done.send(());
        });
        if started.is_ok() {
            let _ = wait.recv_timeout(limit);
        }
    }
}

#[cfg(test)]
mod tests;
