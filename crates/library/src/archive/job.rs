//! The two long steps of the archive wizard, with every machine-facing part given in (WIZ-ARCHIVE
//! step 4a): `inspect` reads the list and says what unpacking takes (nothing is written);
//! `unpack` makes the staging through `staging::run_unpack`, decides what is in it and keeps the
//! staging as a `Job` until it is installed or discarded. The installer probe, the reading of
//! an installer, the free space, the volumes and the names of the library are all injected, so
//! this is tested with synthetic archives and fakes.

use crate::archive::staging::{FreeSpace, Staging, Volumes};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use vuretro_core::pcprofile::{
    ArchiveIssue, ArchiveOutcome, ArchivePlan, ArchiveProgress, PcInstallerInfo,
};

/// What the library says about the names of games.
pub trait Names {
    /// Is there a game of this name (its entry or its folder)?
    fn taken(&self, name: &str) -> bool;
    /// The folder the game of this name would live in (under `pc_dir`).
    fn destination(&self, name: &str) -> PathBuf;
}

/// Everything the steps need from the machine.
pub struct Env<'a> {
    /// `<data>/native/pc`: the parent of every game's folder and of the staging.
    pub pc_dir: &'a Path,
    pub free: &'a dyn FreeSpace,
    pub vols: &'a dyn Volumes,
    pub names: &'a dyn Names,
    /// The version of the app, written into the marker.
    pub app: &'a str,
}

/// What the unpacked archive was decided to hold, as the install step needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    Installer {
        rel: String,
    },
    Disc {
        rel: String,
    },
    Game {
        root_rel: String,
        program_rel: String,
        /// Names at the top to remove (never opened) before the folder is moved.
        prune: Vec<String>,
    },
}

/// A staging folder waiting to be installed or discarded.
#[derive(Debug)]
pub struct Job {
    pub staging: Staging,
    pub archive: PathBuf,
    pub name: String,
    pub found: Found,
}

impl Job {
    /// The unpacked files: `.arc-<job>/content`.
    pub fn content(&self) -> PathBuf {
        self.staging.content()
    }

    /// Remove the staging now (every end of the job does).
    pub fn discard(&self) {
        todo!("4a")
    }
}

/// Read the list of `file` and say what unpacking takes. Writes nothing.
pub fn inspect(_env: &Env, _file: &Path) -> Result<ArchivePlan, ArchiveIssue> {
    todo!("4a")
}

/// Unpack `file` into a staging folder and decide what it holds. `probe` says whether a staged
/// file has an installer's signature; `info` reads a staged installer or disc.
pub fn unpack(
    _env: &Env,
    _file: &Path,
    _name: &str,
    _cancel: &AtomicBool,
    _progress: &(dyn Fn(&ArchiveProgress) + Sync),
    _probe: &dyn Fn(&Path) -> bool,
    _info: &dyn Fn(&Path) -> Result<PcInstallerInfo, String>,
) -> Result<(ArchiveOutcome, Job), ArchiveIssue> {
    todo!("4a")
}

/// REQ-WIZA-18: take the names a game root left aside out of the staging (never opened).
pub fn prune_ignored(_content: &Path, _names: &[String]) -> std::io::Result<()> {
    todo!("4a")
}
