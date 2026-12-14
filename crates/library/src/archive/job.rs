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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::fixtures::{listing, lying_zip, raw_zip_flags, size_and_mtime, zip_with};
    use std::collections::HashMap;
    use std::sync::Mutex;
    use vuretro_core::pcprofile::ArchiveIssue as I;

    const GB: u64 = 1_000_000_000;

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
        let cases: Vec<(&str, Vec<(&str, &str)>, I)> = vec![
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
        let cases: Vec<(&str, Vec<(&str, &str)>, I)> = vec![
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

    #[test]
    fn two_games_end_with_the_temporary_message_and_no_staging_until_the_question_exists() {
        let rig = Rig::new(Some(100 * GB));
        let file = rig.archive(
            "two.zip",
            &[
                ("A/alpha.exe", "a"),
                ("A/x.dat", "x"),
                ("A/y.dat", "y"),
                ("B/beta.exe", "b"),
                ("B/x.dat", "x"),
                ("B/y.dat", "y"),
            ],
        );
        let err = run(&rig, &file, "Pack", &never_probe).unwrap_err();
        assert_eq!(
            err,
            I::Io {
                detail: "not available in this build yet".into()
            }
        );
        let kids = std::fs::read_dir(&rig.pc_dir).unwrap().count();
        assert_eq!(kids, 0, "the staging was removed");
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
        .unwrap();
        let got = got.lock().unwrap();
        let unpacking: Vec<_> = got.iter().filter(|p| p.phase == "unpacking").collect();
        assert!(!unpacking.is_empty());
        let last = unpacking.last().unwrap();
        assert_eq!(Some(last.bytes_done), last.bytes_total, "ends at the total");
        assert!(unpacking.iter().all(|p| p.job.is_none()));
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
}
