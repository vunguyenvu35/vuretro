//! The two long steps of the archive wizard, with every machine-facing part given in (WIZ-ARCHIVE
//! step 4a): `inspect` reads the list and says what unpacking takes (nothing is written);
//! `unpack` makes the staging through `staging::run_unpack`, decides what is in it and keeps the
//! staging as a `Job` until it is installed or discarded. The installer probe, the reading of
//! an installer, the free space, the volumes and the names of the library are all injected, so
//! this is tested with synthetic archives and fakes.

use crate::archive::decide::{self, Choice, Decision, File, Nothing, Pick};
use crate::archive::extract::{check_entry_count, Control, Progress};
use crate::archive::plan;
use crate::archive::staging::{run_unpack_with, staging_parent, FreeSpace, Staging, Volumes};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use vuretro_core::pcprofile::{
    ArchiveChoice, ArchiveIssue, ArchiveOutcome, ArchivePlan, ArchiveProgress, ArchiveSpace,
    PcInstallerInfo,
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
        remove_logged(&self.staging);
    }
}

/// A staging folder that waits for the person's answer. Not a `Job`: nothing can install it.
#[derive(Debug)]
pub struct Question {
    pub staging: Staging,
    pub archive: PathBuf,
    pub name: String,
    pub choices: Vec<Choice>,
    /// The folder of the game and the names to remove, when a program is picked.
    pub root: String,
    pub prune: Vec<String>,
}

impl Question {
    /// Remove the staging now: no answer is coming.
    pub fn discard(&self) {
        remove_logged(&self.staging);
    }
}

/// What an unpack leaves behind.
#[derive(Debug)]
pub enum Waiting {
    /// For the install.
    Job(Job),
    /// For the answer of the person.
    Question(Question),
}

fn remove_logged(staging: &Staging) {
    if let Err(e) = staging.remove_now() {
        log::warn!("cannot remove {}: {e}", staging.root().display());
    }
}

/// What the list of an archive says, after the checks that need no disk.
struct Look {
    format: String,
    /// The files of the list, as `decide` sees them.
    files: Vec<File>,
    needed: plan::Needed,
    /// The name to propose.
    proposed: String,
}

fn format_of(file: &Path) -> String {
    file.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// Read the list and make the checks that need only names: split, readable, too many entries,
/// the first guess (REQ-WIZA-10, 11, 52, 53, 59).
fn look(file: &Path) -> Result<Look, ArchiveIssue> {
    crate::unpack::precheck(file).map_err(|e| e.issue())?;
    let format = format_of(file);
    let listed = crate::unpack::list(file).map_err(|_| ArchiveIssue::NotReadable {
        format: format.clone(),
    })?;
    check_entry_count(listed.len() as u64).map_err(|e| e.issue())?;
    let names: Vec<String> = listed.iter().map(|e| e.name.replace('\\', "/")).collect();
    plan::first_guess(&names)?;
    let archive_len = std::fs::metadata(file).map(|m| m.len()).unwrap_or(0);
    let sizes: Vec<Option<u64>> = listed.iter().map(|e| e.size).collect();
    let needed = plan::needed_size(&sizes, archive_len);
    let files: Vec<File> = names
        .iter()
        .zip(&sizes)
        .map(|(rel, size)| File {
            rel: rel.clone(),
            size: size.unwrap_or(0),
        })
        .collect();
    let found = decide::game_root(&files);
    let top = found.rel.rsplit('/').next().filter(|t| !t.is_empty());
    let stem = file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Look {
        format,
        files,
        needed,
        proposed: decide::propose_name(top, &stem),
    })
}

/// The room check (REQ-WIZA-30): where the staging goes, how much is free there, and the verdict.
/// The answer is `(parent, moved, room)`.
fn room(
    env: &Env,
    name: &str,
    needed: &plan::Needed,
) -> Result<(bool, Option<(u64, String)>), ArchiveIssue> {
    let dest = env.names.destination(name);
    let (parent, moved) = staging_parent(env.vols, env.pc_dir, &dest);
    let room = env.free.free_on(&parent);
    match plan::space_verdict(needed.bytes, room.as_ref().map(|r| r.0)) {
        plan::SpaceVerdict::NotEnough { needed, free } => Err(ArchiveIssue::NotEnoughSpace {
            needed,
            free,
            volume: room.map(|r| r.1).unwrap_or_default(),
        }),
        _ => Ok((moved, room)),
    }
}

/// Read the list of `file` and say what unpacking takes. Writes nothing.
pub fn inspect(env: &Env, file: &Path) -> Result<ArchivePlan, ArchiveIssue> {
    let look = look(file)?;
    // REQ-WIZA-17: a name that is taken is said before the disk is asked
    if env.names.taken(&look.proposed) {
        return Err(ArchiveIssue::NameInUse {
            name: look.proposed,
        });
    }
    let (moved_staging, room) = room(env, &look.proposed, &look.needed)?;
    let unpacked = look.needed.bytes;
    Ok(ArchivePlan {
        file: file.to_string_lossy().into_owned(),
        format: look.format,
        name: look.proposed,
        entries: look.files.len() as u64,
        unpacked_bytes: unpacked,
        size_assumed: look.needed.assumed,
        long_wait: plan::is_long_wait(unpacked),
        moved_staging,
        space: ArchiveSpace {
            needed: plan::with_margin(unpacked),
            free: room.as_ref().map(|r| r.0),
            volume: room.as_ref().map(|r| r.1.clone()),
            warn_after_unpack: plan::tight(unpacked, room.as_ref().map(|r| r.0)),
        },
        first_guess: "usable".into(),
    })
}

/// The files of the unpacked tree as `decide` sees them (links are not followed; the unpack
/// removed them).
fn staged_files(content: &Path) -> std::io::Result<Vec<File>> {
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(content).follow_links(false) {
        let entry = entry.map_err(std::io::Error::other)?;
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(content)
            .map_err(std::io::Error::other)?
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        out.push(File {
            rel,
            size: entry.metadata().map(|m| m.len()).unwrap_or(0),
        });
    }
    Ok(out)
}

/// Unpack `file` into a staging folder and decide what it holds. `probe` says whether a staged
/// file has an installer's signature; `info` reads a staged installer or disc. A failure
/// removes the staging before it returns; a cancel retires it and deletes it on a thread.
pub fn unpack(
    env: &Env,
    file: &Path,
    name: &str,
    cancel: &AtomicBool,
    progress: &(dyn Fn(&ArchiveProgress) + Sync),
    probe: &dyn Fn(&Path) -> bool,
    info: &dyn Fn(&Path) -> Result<PcInstallerInfo, String>,
) -> Result<(ArchiveOutcome, Waiting), ArchiveIssue> {
    let look = look(file)?;
    if env.names.taken(name) {
        return Err(ArchiveIssue::NameInUse {
            name: name.to_string(),
        });
    }
    room(env, name, &look.needed)?;
    // the id is known when the staging is made, before the first byte (11c point 1)
    let job_id = std::sync::OnceLock::<String>::new();
    let forward = |p: &Progress| {
        progress(&ArchiveProgress {
            job: job_id.get().cloned(),
            phase: "unpacking".into(),
            files_done: p.files_done,
            files_total: p.files_total,
            bytes_done: p.bytes_done,
            bytes_total: p.bytes_total,
        })
    };
    let mut ctl = Control::new(cancel, &forward);
    if !look.needed.assumed {
        ctl.declared_total = Some(look.needed.bytes);
        ctl.margin = plan::margin(look.needed.bytes);
    }
    let destination = env.names.destination(name);
    let staged = run_unpack_with(
        env.pc_dir,
        &destination,
        file,
        &ctl,
        env.vols,
        env.app,
        &|st| {
            let _ = job_id.set(st.job().to_string());
        },
    )?;
    let staging = staged.staging;
    // a stop that came as the unpack ended is still a stop
    if cancel.load(Ordering::Relaxed) {
        match staging.retire() {
            Ok(retired) => {
                staging.delete_retired(retired);
            }
            Err(_) => remove_logged(&staging),
        }
        return Err(ArchiveIssue::Cancelled);
    }
    let fail = |staging: &Staging, issue: ArchiveIssue| {
        remove_logged(staging);
        issue
    };
    progress(&ArchiveProgress {
        job: Some(staging.job().to_string()),
        phase: "checking".into(),
        files_done: staged.extracted.files,
        files_total: staged.extracted.files,
        bytes_done: staged.extracted.bytes,
        bytes_total: Some(staged.extracted.bytes),
    });
    let content = staging.content();
    let files = match staged_files(&content) {
        Ok(f) => f,
        Err(e) => {
            return Err(fail(
                &staging,
                ArchiveIssue::Io {
                    detail: e.to_string(),
                },
            ))
        }
    };
    let decision = decide::decide(&files, name, &|rel| probe(&content.join(rel)));
    let archive = file.to_path_buf();
    let name = name.to_string();
    let picked = match decision {
        Decision::Game {
            root,
            program,
            prune,
        } => Found::Game {
            root_rel: root,
            program_rel: program,
            prune,
        },
        Decision::Installer { rel } => Found::Installer { rel },
        Decision::Disc { rel } => Found::Disc { rel },
        Decision::Ask {
            choices,
            root,
            prune,
        } => {
            let outcome = ArchiveOutcome::Ask {
                job: staging.job().to_string(),
                choices: choices.iter().map(shown).collect(),
            };
            let question = Question {
                staging,
                archive,
                name,
                choices,
                root,
                prune,
            };
            return Ok((outcome, Waiting::Question(question)));
        }
        Decision::Nothing(n) => {
            let issue = match n {
                Nothing::NoProgram => ArchiveIssue::NoGameProgram {
                    only_helpers: false,
                },
                Nothing::OnlyHelpers => ArchiveIssue::NoGameProgram { only_helpers: true },
                Nothing::UnsupportedDisc(ext) => ArchiveIssue::UnsupportedDisc { ext },
            };
            return Err(fail(&staging, issue));
        }
    };
    let (outcome, job) = settle(staging, archive, name, picked, info)?;
    Ok((outcome, Waiting::Job(job)))
}

/// A row of the question as the page gets it.
fn shown(choice: &Choice) -> ArchiveChoice {
    ArchiveChoice {
        rel: choice.rel.clone(),
        size: choice.size,
        what: match choice.what {
            Pick::Installer => "installer",
            Pick::Program => "program",
            Pick::Disc => "disc",
        }
        .into(),
        preselected: choice.preselected,
    }
}

/// What is in the staging is known: read a picked installer or disc, and make the job that waits
/// for the install. A failed read removes the staging.
fn settle(
    staging: Staging,
    archive: PathBuf,
    name: String,
    found: Found,
    info: &dyn Fn(&Path) -> Result<PcInstallerInfo, String>,
) -> Result<(ArchiveOutcome, Job), ArchiveIssue> {
    let job = staging.job().to_string();
    let read = |rel: &str| match info(&staging.content().join(rel)) {
        Ok(mut i) => {
            i.name = name.clone();
            Ok(i)
        }
        Err(detail) => {
            remove_logged(&staging);
            Err(ArchiveIssue::Io { detail })
        }
    };
    let outcome = match &found {
        Found::Game {
            root_rel,
            program_rel,
            ..
        } => ArchiveOutcome::Game {
            job,
            root_rel: root_rel.clone(),
            program_rel: program_rel.clone(),
            name: name.clone(),
        },
        Found::Installer { rel } => ArchiveOutcome::Installer {
            job,
            rel: rel.clone(),
            info: read(rel)?,
        },
        Found::Disc { rel } => ArchiveOutcome::Disc {
            job,
            rel: rel.clone(),
            info: read(rel)?,
        },
    };
    Ok((
        outcome,
        Job {
            staging,
            archive,
            name,
            found,
        },
    ))
}

/// The answer to a question: `choice` is compared with its rows and never used as a path. `info`
/// reads a staged installer or disc. A choice that is not a row and a failed read remove the
/// staging, as a failure of the unpack does.
pub fn resolve(
    question: Question,
    choice: &str,
    info: &dyn Fn(&Path) -> Result<PcInstallerInfo, String>,
) -> Result<(ArchiveOutcome, Job), ArchiveIssue> {
    let Some(row) = question.choices.iter().find(|c| c.rel == choice) else {
        question.discard();
        return Err(ArchiveIssue::Io {
            detail: "this is not what was found in the archive: choose the file again".into(),
        });
    };
    let rel = row.rel.clone();
    let found = match row.what {
        Pick::Installer => Found::Installer { rel },
        Pick::Disc => Found::Disc { rel },
        Pick::Program => Found::Game {
            root_rel: question.root,
            program_rel: rel,
            prune: question.prune,
        },
    };
    settle(
        question.staging,
        question.archive,
        question.name,
        found,
        info,
    )
}

/// REQ-WIZA-18: take the names a game root left aside out of the staging (never opened). A link
/// is removed, never followed.
pub fn prune_ignored(content: &Path, names: &[String]) -> std::io::Result<()> {
    for name in names {
        // a name from the top of the tree: one component, nothing that leaves the folder
        if name.is_empty() || name.contains(['/', '\\']) || name == ".." || name == "." {
            continue;
        }
        let path = content.join(name);
        let kind = match std::fs::symlink_metadata(&path) {
            Ok(m) => m.file_type(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        if kind.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::fixtures::{listing, lying_zip, raw_zip_flags, size_and_mtime, zip_with};
    use std::collections::HashMap;
    use std::sync::Mutex;
    use vuretro_core::pcprofile::ArchiveIssue as I;

    const GB: u64 = 1_000_000_000;

    /// An archive name, its files, and the issue it ends with.
    type Case<'a> = (&'a str, Vec<(&'a str, &'a str)>, I);

    struct FakeFree {
        free: Option<(u64, String)>,
        calls: Mutex<Vec<PathBuf>>,
    }

    impl FreeSpace for FakeFree {
        fn free_on(&self, p: &Path) -> Option<(u64, String)> {
            self.calls.lock().unwrap().push(p.to_path_buf());
            self.free.clone()
        }
    }

    /// Devices by the longest folder that is a prefix of the path; 1 for the rest.
    struct FakeVols(HashMap<PathBuf, u64>);

    impl Volumes for FakeVols {
        fn device(&self, p: &Path) -> Option<u64> {
            self.0
                .iter()
                .filter(|(k, _)| p.starts_with(k))
                .max_by_key(|(k, _)| k.as_os_str().len())
                .map(|(_, d)| *d)
                .or(Some(1))
        }
    }

    struct FakeNames {
        taken: Vec<String>,
        pc_dir: PathBuf,
        asked: Mutex<Vec<String>>,
    }

    impl Names for FakeNames {
        fn taken(&self, name: &str) -> bool {
            self.asked.lock().unwrap().push(name.to_string());
            self.taken.iter().any(|t| t == name)
        }
        fn destination(&self, name: &str) -> PathBuf {
            self.pc_dir
                .join(name.to_ascii_lowercase().replace(' ', "-"))
        }
    }

    struct Rig {
        dir: tempfile::TempDir,
        pc_dir: PathBuf,
        free: FakeFree,
        vols: FakeVols,
        names: FakeNames,
    }

    impl Rig {
        fn new(free: Option<u64>) -> Rig {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir_all(dir.path().join("data")).unwrap();
            std::fs::create_dir_all(dir.path().join("dl")).unwrap();
            let pc_dir = dir.path().join("data/native/pc");
            Rig {
                free: FakeFree {
                    free: free.map(|f| (f, "Fake HD".to_string())),
                    calls: Mutex::new(Vec::new()),
                },
                vols: FakeVols(HashMap::new()),
                names: FakeNames {
                    taken: Vec::new(),
                    pc_dir: pc_dir.clone(),
                    asked: Mutex::new(Vec::new()),
                },
                pc_dir,
                dir,
            }
        }
        fn env(&self) -> Env<'_> {
            Env {
                pc_dir: &self.pc_dir,
                free: &self.free,
                vols: &self.vols,
                names: &self.names,
                app: "test",
            }
        }
        fn data(&self) -> PathBuf {
            self.dir.path().join("data")
        }
        fn archive(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
            let p = self.dir.path().join("dl").join(name);
            zip_with(&p, files);
            p
        }
    }

    const BLAZBLUE: &[(&str, &str)] = &[
        ("AnkerGames - Free Pre-installed PC Games.url", "x"),
        ("Read Me.txt", "x"),
        ("Run Me!.bat", "echo"),
        ("BlazBlue Centralfiction/BBCF.exe", "MZ"),
        ("BlazBlue Centralfiction/data/a.bin", "abc"),
        ("BlazBlue Centralfiction/Digital Extras/x.jpg", "j"),
        ("BlazBlue Centralfiction/steam_api.dll", "d"),
        ("BlazBlue Centralfiction/steam_api.rne", "r"),
        ("BlazBlue Centralfiction/steam_emu.ini", "i"),
    ];

    fn never_probe(p: &Path) -> bool {
        let l = p.to_string_lossy().to_ascii_lowercase();
        for bad in [".bat", ".cmd", ".url", ".lnk", ".vbs", ".ps1"] {
            assert!(!l.ends_with(bad), "the probe was given {l}");
        }
        false
    }

    fn info_of(p: &Path) -> Result<PcInstallerInfo, String> {
        Ok(PcInstallerInfo {
            file: p.to_string_lossy().into_owned(),
            name: "staged folder name".into(),
            kind: "inno".into(),
            silent: true,
            size: 7,
            preinstalled: false,
        })
    }

    fn quiet(_: &ArchiveProgress) {}

    fn run(
        rig: &Rig,
        file: &Path,
        name: &str,
        probe: &dyn Fn(&Path) -> bool,
    ) -> Result<(ArchiveOutcome, Job), ArchiveIssue> {
        unpack(
            &rig.env(),
            file,
            name,
            &AtomicBool::new(false),
            &quiet,
            probe,
            &info_of,
        )
        .map(ready)
    }

    /// An unpack that ended without a question.
    fn ready((outcome, waiting): (ArchiveOutcome, Waiting)) -> (ArchiveOutcome, Job) {
        match waiting {
            Waiting::Job(job) => (outcome, job),
            Waiting::Question(q) => panic!("a question: {q:?}"),
        }
    }

    /// An unpack that ends with the question: its rows as the page gets them, and what waits.
    fn asked(rig: &Rig, file: &Path, name: &str) -> (Vec<ArchiveChoice>, Question) {
        let (outcome, waiting) = unpack(
            &rig.env(),
            file,
            name,
            &AtomicBool::new(false),
            &quiet,
            &|p| p.ends_with("setup.exe"),
            &|p| panic!("read before the answer: {}", p.display()),
        )
        .unwrap();
        let ArchiveOutcome::Ask { job, choices } = outcome else {
            panic!("{outcome:?}")
        };
        let Waiting::Question(q) = waiting else {
            panic!("{waiting:?}")
        };
        assert_eq!(job, q.staging.job());
        (choices, q)
    }

    // --- inspect -------------------------------------------------------------------------------

    #[test]
    fn inspecting_the_blazblue_archive_gives_its_name_size_and_count_and_writes_nothing() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("BlazBlue-Centralfiction-AnkerGames.zip", BLAZBLUE);
        let before = listing(&rig.data());
        let (len, mtime) = size_and_mtime(&file);
        let plan = inspect(&rig.env(), &file).unwrap();
        assert_eq!(plan.name, "BlazBlue Centralfiction");
        assert_eq!(plan.format, "zip");
        assert_eq!(plan.entries, 9);
        let sum: u64 = BLAZBLUE.iter().map(|(_, c)| c.len() as u64).sum();
        assert_eq!(plan.unpacked_bytes, sum);
        assert!(!plan.size_assumed && !plan.long_wait && !plan.moved_staging);
        assert_eq!(plan.first_guess, "usable");
        assert_eq!(plan.space.free, Some(100 * GB));
        assert_eq!(plan.space.volume.as_deref(), Some("Fake HD"));
        assert_eq!(plan.space.needed, crate::archive::plan::with_margin(sum));
        assert_eq!(plan.space.warn_after_unpack, None);
        // REQ-WIZA-10: no file or folder appeared, and the archive is as it was
        assert_eq!(listing(&rig.data()), before);
        assert_eq!(size_and_mtime(&file), (len, mtime));
    }

    #[test]
    fn a_name_that_is_in_use_is_said_before_the_disk_is_asked() {
        let mut rig = Rig::new(Some(100 * GB));
        rig.names.taken.push("BlazBlue Centralfiction".into());
        let file = rig.archive("BlazBlue-Centralfiction-AnkerGames.zip", BLAZBLUE);
        let err = inspect(&rig.env(), &file).unwrap_err();
        assert_eq!(
            err,
            I::NameInUse {
                name: "BlazBlue Centralfiction".into()
            }
        );
        assert!(
            rig.free.calls.lock().unwrap().is_empty(),
            "REQ-WIZA-17 order"
        );
        assert!(!rig.pc_dir.exists());
    }

    #[test]
    fn too_little_room_stops_with_the_figures_and_the_volume_and_creates_nothing() {
        let rig = Rig::new(Some(1_000));
        let file = rig.archive("g.zip", BLAZBLUE);
        let before = listing(&rig.data());
        let err = inspect(&rig.env(), &file).unwrap_err();
        let sum: u64 = BLAZBLUE.iter().map(|(_, c)| c.len() as u64).sum();
        assert_eq!(
            err,
            I::NotEnoughSpace {
                needed: crate::archive::plan::with_margin(sum),
                free: 1_000,
                volume: "Fake HD".into()
            }
        );
        assert_eq!(listing(&rig.data()), before);
    }

    #[test]
    fn a_disk_that_cannot_be_asked_does_not_stop_the_plan() {
        let rig = Rig::new(None);
        let file = rig.archive("g.zip", BLAZBLUE);
        let plan = inspect(&rig.env(), &file).unwrap();
        assert_eq!((plan.space.free, plan.space.volume), (None, None));
        assert_eq!(plan.space.warn_after_unpack, None);
    }

    #[test]
    fn the_plan_says_when_the_room_after_unpacking_is_tight() {
        // 4 GB declared (no such bytes are written: only the list is read)
        let tight = |free: u64| {
            let rig = Rig::new(Some(free));
            let file = rig.dir.path().join("dl/big.zip");
            lying_zip(&file, "g/Game.exe", 1000, 4_000_000_000);
            inspect(&rig.env(), &file).unwrap()
        };
        let plan = tight(6 * GB);
        let t = plan.space.warn_after_unpack.unwrap();
        assert_eq!((t.unpacked, t.free_after), (4 * GB, 2 * GB));
        assert!(plan.long_wait, "4 GB is a long wait");
        assert_eq!(tight(9 * GB).space.warn_after_unpack, None);
    }

    #[test]
    fn staging_beside_the_library_is_said_in_the_plan_when_the_disks_differ() {
        let mut rig = Rig::new(Some(100 * GB));
        // `native/pc` is on one device, the folder the game would live in on another
        rig.vols.0.insert(rig.pc_dir.clone(), 1);
        rig.vols
            .0
            .insert(rig.pc_dir.join("blazblue-centralfiction"), 2);
        let file = rig.archive("BlazBlue-Centralfiction-AnkerGames.zip", BLAZBLUE);
        assert!(inspect(&rig.env(), &file).unwrap().moved_staging);
    }

    #[test]
    fn what_is_not_a_game_archive_is_said_from_the_names_alone() {
        let rig = Rig::new(Some(100 * GB));
        let before = listing(&rig.data());
        let cases: Vec<Case> = vec![
            (
                "rom.zip",
                vec![("game.sfc", "x")],
                I::NoWindowsProgram { console_hint: true },
            ),
            (
                "notes.zip",
                vec![("readme.txt", "x"), ("data.bin", "y")],
                I::NoWindowsProgram {
                    console_hint: false,
                },
            ),
            ("nested.zip", vec![("inner.zip", "x")], I::Nested),
            (
                "disc.zip",
                vec![("game.mdf", "x"), ("game.mds", "y")],
                I::UnsupportedDisc { ext: "mdf".into() },
            ),
        ];
        for (name, files, want) in cases {
            let file = rig.archive(name, &files);
            assert_eq!(inspect(&rig.env(), &file).unwrap_err(), want, "{name}");
        }
        // a disc image is something to install, not "no program"
        let file = rig.archive("d.zip", &[("game.iso", "x"), ("game.nfo", "y")]);
        assert!(inspect(&rig.env(), &file).is_ok());
        assert_eq!(listing(&rig.data()), before);
    }

    #[test]
    fn a_file_that_is_not_an_archive_cannot_be_read_and_nothing_is_written() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.dir.path().join("dl/fake.zip");
        std::fs::write(&file, "this is text").unwrap();
        let before = listing(&rig.data());
        assert_eq!(
            inspect(&rig.env(), &file).unwrap_err(),
            I::NotReadable {
                format: "zip".into()
            }
        );
        assert_eq!(listing(&rig.data()), before);
    }

    #[test]
    fn a_split_name_is_refused_before_anything_is_opened() {
        let rig = Rig::new(Some(100 * GB));
        for name in ["a.part1.rar", "a.7z.001", "a.z01"] {
            let file = rig.dir.path().join("dl").join(name);
            std::fs::write(&file, "x").unwrap();
            assert_eq!(inspect(&rig.env(), &file).unwrap_err(), I::Split, "{name}");
        }
    }

    // --- unpack ----------------------------------------------------------------------------------

    #[test]
    fn the_blazblue_archive_is_an_installed_game_with_bbcf_and_the_only_new_path_is_the_staging() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("BlazBlue-Centralfiction-AnkerGames.zip", BLAZBLUE);
        let (len, mtime) = size_and_mtime(&file);
        let (outcome, job) = run(&rig, &file, "BlazBlue Centralfiction", &never_probe).unwrap();
        let ArchiveOutcome::Game {
            job: id,
            root_rel,
            program_rel,
            name,
        } = outcome
        else {
            panic!("{outcome:?}")
        };
        assert_eq!(root_rel, "BlazBlue Centralfiction");
        assert_eq!(program_rel, "BlazBlue Centralfiction/BBCF.exe");
        assert_eq!(name, "BlazBlue Centralfiction");
        assert_eq!(id, job.staging.job());
        assert!(job.content().join(&program_rel).is_file());
        // REQ-WIZA-12: under <data> only `native/pc/.arc-<job>` is new
        let kids: Vec<String> = std::fs::read_dir(&rig.pc_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(kids, [format!(".arc-{id}")]);
        let top: Vec<String> = std::fs::read_dir(rig.data().join("native"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(top, ["pc"]);
        assert_eq!(size_and_mtime(&file), (len, mtime), "REQ-WIZA-45");
        assert_eq!(
            job.found,
            Found::Game {
                root_rel: "BlazBlue Centralfiction".into(),
                program_rel: "BlazBlue Centralfiction/BBCF.exe".into(),
                prune: vec![]
            }
        );
    }

    #[test]
    fn an_installer_is_found_by_its_probe_and_named_as_the_person_named_the_game() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive(
            "inst.zip",
            &[
                ("setup.exe", "MZ"),
                ("data1.cab", "c"),
                ("Run Me!.bat", "b"),
            ],
        );
        let probe = |p: &Path| {
            never_probe(p);
            p.ends_with("setup.exe")
        };
        let (outcome, job) = run(&rig, &file, "My Game", &probe).unwrap();
        let ArchiveOutcome::Installer { rel, info, .. } = outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(rel, "setup.exe");
        assert_eq!(info.name, "My Game", "not the name of the staging folder");
        assert!(info.file.ends_with("content/setup.exe"), "{}", info.file);
        assert_eq!(
            job.found,
            Found::Installer {
                rel: "setup.exe".into()
            }
        );
    }

    #[test]
    fn a_disc_image_is_handed_over_as_if_the_person_had_chosen_it() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive(
            "disc.zip",
            &[("game.iso", "ISO"), ("game.nfo", "n"), ("file_id.diz", "d")],
        );
        let seen = Mutex::new(Vec::<PathBuf>::new());
        let info = |p: &Path| {
            seen.lock().unwrap().push(p.to_path_buf());
            info_of(p)
        };
        let (outcome, job) = unpack(
            &rig.env(),
            &file,
            "Disc Game",
            &AtomicBool::new(false),
            &quiet,
            &never_probe,
            &info,
        )
        .map(ready)
        .unwrap();
        let ArchiveOutcome::Disc { rel, info, .. } = outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(rel, "game.iso");
        assert_eq!(info.name, "Disc Game");
        assert_eq!(
            seen.lock().unwrap().as_slice(),
            [job.content().join("game.iso")]
        );
    }

    #[test]
    fn every_failure_after_the_list_leaves_the_library_as_it_was() {
        let cases: Vec<Case> = vec![
            (
                "helpers.zip",
                vec![("vcredist_x64.exe", "x"), ("unins000.exe", "y")],
                I::NoGameProgram { only_helpers: true },
            ),
            (
                "lone.zip",
                vec![("Game.exe", "x")],
                I::NoGameProgram {
                    only_helpers: false,
                },
            ),
            (
                "mdf.zip",
                vec![("Crack/g.exe", "x"), ("game.mdf", "y"), ("game.mds", "z")],
                I::UnsupportedDisc { ext: "mdf".into() },
            ),
            (
                "evil.zip",
                vec![("../evil.exe", "x"), ("g.exe", "y")],
                I::UnsafeName {
                    name: "../evil.exe".into(),
                },
            ),
        ];
        for (name, files, want) in cases {
            let rig = Rig::new(Some(100 * GB));
            let file = rig.archive(name, &files);
            let before = listing(&rig.data());
            let err = run(&rig, &file, "Some Game", &never_probe).unwrap_err();
            assert_eq!(err, want, "{name}");
            // the folders `native` and `native/pc` may have been made, but no staging is left
            let left: Vec<String> = listing(&rig.data())
                .into_iter()
                .filter(|p| !before.contains(p))
                .filter(|p| !p.ends_with("native") && !p.ends_with("native/pc"))
                .collect();
            assert!(left.is_empty(), "{name}: {left:?}");
        }
    }

    #[test]
    fn a_protected_archive_ends_with_the_staging_gone() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.dir.path().join("dl/locked.zip");
        raw_zip_flags(&file, &[("g/game.exe", 0, b"x".to_vec(), b"x")], 1);
        let before = listing(&rig.data());
        let err = run(&rig, &file, "G", &never_probe).unwrap_err();
        assert_eq!(
            err,
            I::Protected {
                format: "zip".into()
            }
        );
        let left: Vec<String> = listing(&rig.data())
            .into_iter()
            .filter(|p| !before.contains(p))
            .filter(|p| !p.ends_with("native") && !p.ends_with("native/pc"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    // --- the question (4b) ---------------------------------------------------------------------

    /// Two programs that no name tells apart, their data beside them, and a note at the top.
    const TWO: &[(&str, &str)] = &[
        ("Read Me.txt", "note"),
        ("A/alpha.exe", "aaaa"),
        ("A/x.dat", "x"),
        ("A/y.dat", "y"),
        ("B/beta.exe", "bb"),
        ("B/x.dat", "x"),
        ("B/y.dat", "y"),
    ];

    const BOTH: &[(&str, &str)] = &[
        ("setup.exe", "MZ setup"),
        ("Game/game.exe", "MZ"),
        ("Game/a.dat", "a"),
        ("Game/b.dat", "b"),
    ];

    fn choice(rel: &str, size: u64, what: &str, preselected: bool) -> ArchiveChoice {
        ArchiveChoice {
            rel: rel.into(),
            size,
            what: what.into(),
            preselected,
        }
    }

    // A2
    #[test]
    fn two_games_are_a_question_that_keeps_the_unpacked_files_and_the_second_can_be_picked() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("two.zip", TWO);
        let (choices, q) = asked(&rig, &file, "Pack");
        assert_eq!(
            choices,
            [
                choice("A/alpha.exe", 4, "program", true),
                choice("B/beta.exe", 2, "program", false),
            ]
        );
        assert!(q.staging.content().join("B/beta.exe").is_file());
        let id = q.staging.job().to_string();
        let (outcome, job) = resolve(q, "B/beta.exe", &|p| {
            panic!("a program is not read: {}", p.display())
        })
        .unwrap();
        assert_eq!(
            outcome,
            ArchiveOutcome::Game {
                job: id.clone(),
                root_rel: String::new(),
                program_rel: "B/beta.exe".into(),
                name: "Pack".into(),
            }
        );
        assert_eq!(
            job.found,
            Found::Game {
                root_rel: String::new(),
                program_rel: "B/beta.exe".into(),
                prune: vec!["Read Me.txt".into()],
            }
        );
        assert_eq!(
            (job.staging.job(), job.name.as_str()),
            (id.as_str(), "Pack")
        );
        assert_eq!(job.archive, file);
        assert!(job.content().join("A/alpha.exe").is_file(), "all is kept");
        job.discard();
    }

    // A2: a game in a folder of the archive would else be placed one level too deep
    #[test]
    fn a_picked_game_keeps_the_root_of_the_question() {
        let rig = Rig::new(Some(100 * GB));
        let inner: Vec<(String, &str)> =
            TWO.iter().map(|(p, t)| (format!("Pack/{p}"), *t)).collect();
        let files: Vec<(&str, &str)> = inner.iter().map(|(p, t)| (p.as_str(), *t)).collect();
        let file = rig.archive("deep.zip", &files);
        let (_, q) = asked(&rig, &file, "Pack");
        assert_eq!(q.root, "Pack");
        let (outcome, job) = resolve(q, "Pack/B/beta.exe", &info_of).unwrap();
        assert!(
            matches!(&outcome, ArchiveOutcome::Game { root_rel, .. } if root_rel == "Pack"),
            "{outcome:?}"
        );
        assert!(
            matches!(&job.found, Found::Game { root_rel, .. } if root_rel == "Pack"),
            "{:?}",
            job.found
        );
        job.discard();
    }

    // A3
    #[test]
    fn an_installer_and_a_game_give_what_was_picked() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("both.zip", BOTH);
        let (choices, q) = asked(&rig, &file, "My Game");
        assert_eq!(
            choices,
            [
                choice("setup.exe", 8, "installer", true),
                choice("Game/game.exe", 2, "program", false),
            ]
        );
        let staged = q.staging.content().join("setup.exe");
        let (outcome, job) = resolve(q, "setup.exe", &info_of).unwrap();
        let ArchiveOutcome::Installer { job: id, rel, info } = outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(
            (id.as_str(), rel.as_str()),
            (job.staging.job(), "setup.exe")
        );
        assert_eq!(info.file, staged.to_string_lossy());
        assert_eq!(
            info.name, "My Game",
            "the name of the job, not the folder's"
        );
        assert_eq!(
            job.found,
            Found::Installer {
                rel: "setup.exe".into()
            }
        );
        job.discard();

        let (_, q) = asked(&rig, &file, "My Game");
        let (outcome, job) = resolve(q, "Game/game.exe", &info_of).unwrap();
        assert!(
            matches!(&outcome, ArchiveOutcome::Game { program_rel, .. } if program_rel == "Game/game.exe"),
            "{outcome:?}"
        );
        assert!(matches!(job.found, Found::Game { .. }), "{:?}", job.found);
        job.discard();
    }

    #[test]
    fn a_disc_that_is_picked_is_read_and_goes_to_the_disc_flow() {
        // `decide` offers no disc today; the row's kind exists, so the answer does
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("both.zip", BOTH);
        let (_, mut q) = asked(&rig, &file, "My Game");
        q.choices[0].what = Pick::Disc;
        let (outcome, job) = resolve(q, "setup.exe", &info_of).unwrap();
        assert!(
            matches!(outcome, ArchiveOutcome::Disc { .. }),
            "{outcome:?}"
        );
        assert_eq!(
            job.found,
            Found::Disc {
                rel: "setup.exe".into()
            }
        );
        job.discard();
    }

    // A4
    #[test]
    fn an_answer_that_is_not_a_row_ends_the_job_and_reads_nothing() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("both.zip", BOTH);
        let outside = rig.pc_dir.join("x");
        std::fs::create_dir_all(&rig.pc_dir).unwrap();
        std::fs::write(&outside, "mine").unwrap();
        let absolute = outside.to_string_lossy().into_owned();
        for bad in [
            "",
            "Game/a.dat",
            "setup.EXE",
            "./setup.exe",
            "../x",
            "../../x",
            absolute.as_str(),
        ] {
            let (_, q) = asked(&rig, &file, "My Game");
            let root = q.staging.root().to_path_buf();
            assert!(root.is_dir());
            let got = resolve(q, bad, &|p| panic!("{bad}: read {}", p.display()));
            assert!(matches!(got, Err(I::Io { .. })), "{bad}: {got:?}");
            assert!(!root.exists(), "{bad}: the staging is gone");
            assert_eq!(std::fs::read_to_string(&outside).unwrap(), "mine");
        }
    }

    // A4: a failed read, as at the unpack
    #[test]
    fn a_picked_installer_that_cannot_be_read_ends_the_job() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("both.zip", BOTH);
        let (_, q) = asked(&rig, &file, "My Game");
        let root = q.staging.root().to_path_buf();
        assert!(root.is_dir());
        let got = resolve(q, "setup.exe", &|_| Err("unreadable".into()));
        assert_eq!(
            got.unwrap_err(),
            I::Io {
                detail: "unreadable".into()
            }
        );
        assert!(!root.exists());
    }

    #[test]
    fn a_name_in_use_stops_the_unpack_before_any_staging() {
        let mut rig = Rig::new(Some(100 * GB));
        rig.names.taken.push("Taken".into());
        let file = rig.archive("g.zip", BLAZBLUE);
        assert_eq!(
            run(&rig, &file, "Taken", &never_probe).unwrap_err(),
            I::NameInUse {
                name: "Taken".into()
            }
        );
        assert!(!rig.pc_dir.exists());
    }

    #[test]
    fn not_enough_room_stops_the_unpack_before_any_staging() {
        let rig = Rig::new(Some(1_000));
        let file = rig.archive("g.zip", BLAZBLUE);
        assert!(matches!(
            run(&rig, &file, "G", &never_probe).unwrap_err(),
            I::NotEnoughSpace { .. }
        ));
        assert!(!rig.pc_dir.exists());
    }

    #[test]
    fn a_cancel_returns_cancelled_and_no_arc_folder_is_left() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("g.zip", BLAZBLUE);
        let err = unpack(
            &rig.env(),
            &file,
            "G",
            &AtomicBool::new(true),
            &quiet,
            &never_probe,
            &info_of,
        )
        .unwrap_err();
        assert_eq!(err, I::Cancelled);
        let arcs = std::fs::read_dir(&rig.pc_dir)
            .map(|d| {
                d.flatten()
                    .filter(|e| e.file_name().to_string_lossy().starts_with(".arc-"))
                    .count()
            })
            .unwrap_or(0);
        assert_eq!(arcs, 0);
    }

    #[test]
    fn a_stop_that_arrives_as_the_unpack_ends_is_still_a_stop_and_leaves_nothing() {
        // DEF-WIZA4A-03: the flag flips on the last progress report, after the last entry
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("g.zip", BLAZBLUE);
        let cancel = AtomicBool::new(false);
        let seen_end = AtomicBool::new(false);
        let sink = |p: &ArchiveProgress| {
            if p.phase == "unpacking" && p.files_done >= p.files_total {
                seen_end.store(true, Ordering::Relaxed);
                cancel.store(true, Ordering::Relaxed);
            }
        };
        let err = unpack(
            &rig.env(),
            &file,
            "G",
            &cancel,
            &sink,
            &never_probe,
            &info_of,
        )
        .unwrap_err();
        assert!(seen_end.load(Ordering::Relaxed), "the late flag was raised");
        assert_eq!(err, I::Cancelled);
        // the retired folder is deleted in the background: wait for it, then nothing is left
        let left = || -> Vec<String> {
            std::fs::read_dir(&rig.pc_dir)
                .map(|d| {
                    d.flatten()
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .filter(|n| n.starts_with(".arc-") || n.starts_with(".del-"))
                        .collect()
                })
                .unwrap_or_default()
        };
        for _ in 0..100 {
            if left().is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(left(), Vec::<String>::new());
    }

    #[test]
    fn progress_is_reported_while_unpacking_and_once_more_for_the_check_with_the_job() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("g.zip", BLAZBLUE);
        let got = Mutex::new(Vec::<ArchiveProgress>::new());
        let sink = |p: &ArchiveProgress| got.lock().unwrap().push(p.clone());
        let (_, job) = unpack(
            &rig.env(),
            &file,
            "G",
            &AtomicBool::new(false),
            &sink,
            &never_probe,
            &info_of,
        )
        .map(ready)
        .unwrap();
        let got = got.lock().unwrap();
        let unpacking: Vec<_> = got.iter().filter(|p| p.phase == "unpacking").collect();
        assert!(!unpacking.is_empty());
        let last = unpacking.last().unwrap();
        assert_eq!(Some(last.bytes_done), last.bytes_total, "ends at the total");
        // 11c point 1: the id is known before the first byte, so every report carries it
        assert!(unpacking
            .iter()
            .all(|p| p.job.as_deref() == Some(job.staging.job())));
        assert!(unpacking
            .windows(2)
            .all(|w| w[0].bytes_done <= w[1].bytes_done));
        let check = got.last().unwrap();
        assert_eq!(check.phase, "checking");
        assert_eq!(check.job.as_deref(), Some(job.staging.job()));
        assert_eq!(check.files_done, check.files_total);
    }

    #[test]
    fn the_loose_notes_of_a_game_at_the_top_are_named_for_pruning_and_pruned_unopened() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive(
            "top.zip",
            &[
                ("Game.exe", "MZ"),
                ("data/a.pak", "a"),
                ("data/b.pak", "b"),
                ("Read Me.txt", "r"),
                ("x.url", "u"),
                ("Crack/c.exe", "c"),
            ],
        );
        let (_, job) = run(&rig, &file, "Game", &never_probe).unwrap();
        let Found::Game {
            root_rel, prune, ..
        } = &job.found
        else {
            panic!("{:?}", job.found)
        };
        assert_eq!(root_rel, "");
        prune_ignored(&job.content(), prune).unwrap();
        assert!(job.content().join("Game.exe").is_file());
        for gone in ["Read Me.txt", "x.url", "Crack"] {
            assert!(!job.content().join(gone).exists(), "{gone}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn pruning_a_link_removes_the_link_and_not_what_it_points_to() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("keep.txt"), "k").unwrap();
        let content = dir.path().join("content");
        std::fs::create_dir_all(&content).unwrap();
        std::os::unix::fs::symlink(&outside, content.join("Crack")).unwrap();
        prune_ignored(&content, &["Crack".to_string()]).unwrap();
        assert!(content.join("Crack").symlink_metadata().is_err());
        assert!(outside.join("keep.txt").is_file());
    }

    #[test]
    fn discarding_a_job_removes_its_staging_and_can_be_done_twice() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive("g.zip", BLAZBLUE);
        let (_, job) = run(&rig, &file, "G", &never_probe).unwrap();
        assert!(job.staging.root().is_dir());
        job.discard();
        assert!(!job.staging.root().exists());
        job.discard();
    }

    #[test]
    fn a_list_of_twenty_thousand_entries_is_inspected_and_decided_within_two_seconds() {
        use std::io::Write;
        let rig = Rig::new(Some(100 * GB));
        let file = rig.dir.path().join("dl/Big-Game-FitGirl.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&file).unwrap());
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        w.start_file("Big Game/Big.exe", opts).unwrap();
        w.write_all(b"MZ").unwrap();
        for i in 0..20_000 {
            w.start_file(format!("Big Game/d{}/f{i}.dat", i % 40), opts)
                .unwrap();
            w.write_all(b"x").unwrap();
        }
        w.finish().unwrap();
        let t = std::time::Instant::now();
        let plan = inspect(&rig.env(), &file).unwrap();
        assert_eq!((plan.name.as_str(), plan.entries), ("Big Game", 20_001));
        let files: Vec<File> = (0..20_000)
            .map(|i| File {
                rel: format!("Big Game/d{}/f{i}.dat", i % 40),
                size: 1,
            })
            .chain(std::iter::once(File {
                rel: "Big Game/Big.exe".into(),
                size: 2,
            }))
            .collect();
        let d = decide::decide(&files, "Big Game", &|_| false);
        assert!(matches!(d, Decision::Game { .. }), "{d:?}");
        assert!(t.elapsed().as_secs_f32() < 2.0, "{:?}", t.elapsed());
    }
}
