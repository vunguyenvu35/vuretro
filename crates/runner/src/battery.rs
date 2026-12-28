//! A console game's battery save on the disk (`saves/<game>.srm`) and its two earlier copies
//! (`.srm.bak`, `.srm.bak2`): the rules S1 to S7, S13 to S15, and the part of S11 that
//! belongs to a write, of DATA-SAFE-SAVES-1. Takes bytes and
//! knows no core.

use anyhow::{Context, Result};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vuretro_library::{safe_file, saves};
use vuretro_play::ports::Autosave;

pub struct Battery {
    path: PathBuf,
    /// The save as it was when the game was started, until a copy of it is made.
    start: Option<Vec<u8>>,
    /// The memory as it was loaded or last written. `None`: nothing was loaded into it.
    seen: Option<Vec<u8>>,
    /// How much save memory the core offered at the start. `None`: not known. 0: none, so what it
    /// offers later comes late, and the game started without its save.
    room: Option<usize>,
    /// The log says once that the save was not loaded.
    said_late: bool,
    /// A change that is not written yet.
    waiting: Option<Waiting>,
}

struct Waiting {
    /// When it was first seen; for memory that never rests and after an error, the last try.
    since: Instant,
    /// The last try failed.
    failed: bool,
    /// The memory at the last look.
    last: Vec<u8>,
}

/// Memory that never rests is written this often, and a failed save is tried again after it.
const AT_LATEST: Duration = Duration::from_secs(30);

impl Battery {
    /// Look at the save before the game starts. One that is there but cannot be read is an error,
    /// in words for the person who plays `title`; nothing is changed then.
    pub fn open(path: &Path, title: &str) -> Result<Battery> {
        let start = saves::read(path)
            .inspect_err(|e| log::error!("cannot read {}: {e}", path.display()))
            .ok()
            .with_context(|| saves::unreadable(title, path))?;
        let battery = Battery {
            path: path.into(),
            start,
            seen: None,
            room: None,
            said_late: false,
            waiting: None,
        };
        for file in [path, &battery.copy(1), &battery.copy(2)] {
            safe_file::sweep_tmp(file);
        }
        Ok(battery)
    }

    /// The first (1) or the second (2), older, copy.
    fn copy(&self, n: u8) -> PathBuf {
        let mut name = self.path.clone().into_os_string();
        name.push(if n == 1 { ".bak" } else { ".bak2" });
        name.into()
    }

    /// What the game gets: its save, or a good earlier copy when the file has no bytes at all. A
    /// save that was erased (all 0x00 or 0xFF) stays erased, and no file is a new game.
    pub fn to_load(&self) -> Option<Vec<u8>> {
        let start = self.start.as_ref()?;
        if !start.is_empty() {
            return Some(start.clone());
        }
        for copy in [self.copy(1), self.copy(2)] {
            match saves::read(&copy) {
                Ok(Some(save)) if !is_blank(&save) => {
                    log::warn!("the save is empty, using {}", copy.display());
                    return Some(save);
                }
                Ok(_) => {}
                Err(e) => log::warn!("cannot read {}: {e}", copy.display()),
            }
        }
        None
    }

    /// The core's save memory with the save in it, before the first frame. A core that offers none
    /// may write this file by itself: nothing is written unless it offers some later.
    pub fn loaded(&mut self, memory: &[u8]) {
        self.room = Some(memory.len());
        self.seen = (!memory.is_empty()).then(|| memory.to_vec());
    }

    /// Write `memory` if the game changed it. Returns the bytes written. On an error the save on
    /// the disk is as it was, and the next call tries again.
    ///
    /// Called at the end for every core: one that never offered memory may write this file itself
    /// when it is unloaded, right after this, so the save from the start is copied now (S14).
    pub fn save(&mut self, memory: &[u8]) -> io::Result<usize> {
        if self.is_without_memory() && memory.is_empty() {
            if let Some(start) = self.start.take_if(|start| !is_blank(start)) {
                if let Err(e) = self.keep(&start, false) {
                    log::warn!("cannot keep a copy of the save from the start: {e}");
                    self.start = Some(start);
                }
            }
        }
        if self.is_saved(memory) {
            return Ok(0);
        }
        // An erased save can come as no bytes at all (`genesis_plus_gx`). A file of 0 bytes would
        // bring the copy back at the next start, so it is written out as what it is: all 0xFF.
        let erased;
        let bytes = if memory.is_empty() {
            let seen = self.seen.as_ref().map_or(1, Vec::len);
            erased = vec![0xFF; self.room.filter(|room| *room > 0).unwrap_or(seen)];
            &erased
        } else {
            memory
        };
        let late = self.is_late();
        if let Some(start) = self.start.take_if(|start| !is_blank(start)) {
            if late && !self.said_late {
                log::warn!("the core offered its save memory too late to load the save into it");
                self.said_late = true;
            }
            if let Err(e) = self.keep(&start, late) {
                if late {
                    // the game never saw this save, so what it has is no progress on it
                    self.start = Some(start);
                    return Err(e);
                }
                // new progress is worth more than the copy; it is tried again at the next save
                log::warn!("cannot keep a copy of the earlier save: {e}");
                self.start = Some(start);
            }
        }
        if let Some(old) = saves::read(&self.path)? {
            let no_room = |room| !late && without_tail(&old).len() > room;
            if !is_blank(&old) && (is_blank(bytes) || self.room.is_some_and(no_room)) {
                self.keep(&old, late)?;
            }
        }
        self.set_state_aside();
        step();
        safe_file::replace(&self.path, |f| {
            step();
            f.write_all(bytes)?;
            step();
            Ok(())
        })?;
        step();
        self.seen = Some(memory.to_vec());
        Ok(bytes.len())
    }

    /// Look at `memory`, every few seconds, also while the game is paused. A change is written once
    /// it is the same at two looks (the game may still be saving at the first), and after
    /// [`AT_LATEST`] when it never rests. After an error it is tried again that much later.
    pub fn look(&mut self, memory: &[u8], now: Instant) -> io::Result<Autosave> {
        if self.is_saved(memory) {
            self.waiting = None;
            return Ok(Autosave::Saved);
        }
        let waiting = self.waiting.get_or_insert_with(|| Waiting {
            since: now,
            failed: false,
            last: Vec::new(),
        });
        let rested = !waiting.failed && same(&waiting.last, memory);
        if !rested && now.duration_since(waiting.since) < AT_LATEST {
            // the copy is made only while something waits, and into the same room each time
            memory.clone_into(&mut waiting.last);
            return Ok(Autosave::Waiting);
        }
        let saved = self.save(memory);
        self.waiting = (saved.is_err() || !rested).then(|| Waiting {
            since: now,
            failed: saved.is_err(),
            last: memory.to_vec(),
        });
        saved.map(|_| Autosave::Saved)
    }

    /// Whether the file needs nothing of `memory`.
    fn is_saved(&self, memory: &[u8]) -> bool {
        match &self.seen {
            Some(seen) => same(seen, memory),
            None => self.is_late() && is_blank(memory),
        }
    }

    /// A state to carry on from holds an older save than the one that is written now, so it gets
    /// another name first (S11). The save is worth more: a failure is only logged, and the times
    /// of the two files tell at the next start.
    fn set_state_aside(&self) {
        let state = self.path.with_extension("stateauto");
        match std::fs::rename(&state, self.path.with_extension("stateauto.old")) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                log::warn!("cannot set {} aside: {e}", state.display());
            }
            _ => {}
        }
    }

    /// The core has not offered any save memory so far.
    pub fn is_without_memory(&self) -> bool {
        self.is_late() && self.seen.is_none()
    }

    fn is_late(&self) -> bool {
        self.room == Some(0)
    }

    /// Make `save` the first copy; the one before becomes the second, unless it is blank or the
    /// second is a good one that is longer. With late memory every session starts without its save,
    /// so there a good second copy, the oldest, always stays. There is always a whole copy of what
    /// was there.
    fn keep(&self, save: &[u8], late: bool) -> io::Result<()> {
        let (first, second) = (self.copy(1), self.copy(2));
        let before = saves::read(&first)?;
        if before.as_deref() == Some(save) {
            return Ok(());
        }
        let oldest = saves::read(&second)?;
        let moves = before.is_some_and(|before| {
            !is_blank(&before)
                && !oldest.is_some_and(|oldest| {
                    !is_blank(&oldest) && (late || is_longer(&oldest, &before))
                })
        });
        safe_file::replace(&first, |f| {
            step();
            f.write_all(save)?;
            // only now, so that a full disk costs no copy
            if moves {
                f.sync_all()?;
                step();
                std::fs::rename(&first, &second)?;
            }
            step();
            Ok(())
        })?;
        step();
        Ok(())
    }
}

/// A save without the run of 0xFF at its end: some cores leave that out once the game runs.
fn without_tail(save: &[u8]) -> &[u8] {
    let end = save.iter().rposition(|b| *b != 0xFF).map_or(0, |i| i + 1);
    &save[..end]
}

/// Whether two saves are equal but for 0xFF at the end.
fn same(a: &[u8], b: &[u8]) -> bool {
    a == b || without_tail(a) == without_tail(b)
}

/// No bytes, all 0x00 or all 0xFF.
fn is_blank(save: &[u8]) -> bool {
    without_tail(save).iter().all(|b| *b == 0)
}

/// Whether `a` is longer than `b`, both with and without the 0xFF at the end.
fn is_longer(a: &[u8], b: &[u8]) -> bool {
    a.len() > b.len() && without_tail(a).len() > without_tail(b).len()
}

/// Between two things done to the disk: a test can end the process here.
#[cfg(not(test))]
fn step() {}
#[cfg(test)]
use tests::step;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::Cell;
    use std::fs;
    use std::process::Command;

    thread_local! {
        /// How many more steps of the writes are done before this process kills itself.
        static STEPS_LEFT: Cell<Option<u32>> = const { Cell::new(None) };
    }

    /// Called by the code between any two things it does to the disk.
    pub(super) fn step() {
        match STEPS_LEFT.get() {
            Some(0) => {
                let me = std::process::id().to_string();
                let _ = Command::new("/bin/kill").args(["-9", &me]).status();
                loop {
                    std::thread::park(); // until the signal arrives
                }
            }
            left => STEPS_LEFT.set(left.map(|n| n - 1)),
        }
    }

    /// The folder `saves` with one game in it.
    struct Saves(tempfile::TempDir);

    impl Saves {
        fn new() -> Saves {
            Saves(tempfile::tempdir().unwrap())
        }
        fn with(files: &[(&str, &[u8])]) -> Saves {
            let saves = Saves::new();
            for (name, bytes) in files {
                fs::write(saves.at(name), bytes).unwrap();
            }
            saves
        }
        fn at(&self, name: &str) -> PathBuf {
            self.0.path().join(name)
        }
        fn read(&self, name: &str) -> Option<Vec<u8>> {
            fs::read(self.at(name)).ok()
        }
        fn srm(&self) -> Option<Vec<u8>> {
            self.read("game.srm")
        }
        fn bak(&self) -> Option<Vec<u8>> {
            self.read("game.srm.bak")
        }
        fn bak2(&self) -> Option<Vec<u8>> {
            self.read("game.srm.bak2")
        }
        fn names(&self) -> Vec<String> {
            names(self.0.path())
        }
        /// Start the game with a core whose memory is `memory` before the save is put in it.
        fn start(&self, memory: &[u8]) -> (Battery, Vec<u8>) {
            start(self.0.path(), memory)
        }
        /// A whole session: start, then save each of `saves`.
        fn session(&self, saves: &[&[u8]]) {
            let (mut battery, _) = self.start(&[0; 64]);
            for save in saves {
                battery.save(save).unwrap();
            }
        }
    }

    pub(crate) fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn start(dir: &Path, memory: &[u8]) -> (Battery, Vec<u8>) {
        let mut battery = Battery::open(&dir.join("game.srm"), "Game").unwrap();
        let mut memory = memory.to_vec();
        if let Some(data) = battery.to_load() {
            let n = data.len().min(memory.len());
            memory[..n].copy_from_slice(&data[..n]);
        }
        battery.loaded(&memory);
        (battery, memory)
    }

    const A: &[u8] = &[1; 64];
    const B: &[u8] = &[2; 64];
    const C: &[u8] = &[3; 64];
    const D: &[u8] = &[4; 64];
    const ZERO: &[u8] = &[0; 64];
    const FF: &[u8] = &[0xFF; 64];

    fn some(bytes: &[u8]) -> Option<Vec<u8>> {
        Some(bytes.to_vec())
    }

    // B5 (03a)
    #[test]
    fn the_first_write_keeps_the_save_from_the_start_and_later_ones_leave_the_copy() {
        let s = Saves::with(&[("game.srm", A)]);
        let (mut battery, memory) = s.start(ZERO);
        assert_eq!(memory, A);
        assert_eq!(battery.save(B).unwrap(), 64);
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(B), some(A), None));
        battery.save(C).unwrap();
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(C), some(A), None));
        drop(battery);
        s.session(&[D]);
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(D), some(C), some(A)));
    }

    // B22 (03b)
    #[test]
    fn the_copies_are_the_saves_of_the_last_two_starts() {
        let s = Saves::with(&[("game.srm", A)]);
        for save in [B, C, D] {
            s.session(&[save]);
        }
        let all = || (s.srm(), s.bak(), s.bak2());
        assert_eq!(all(), (some(D), some(C), some(B)));
        s.session(&[]);
        s.session(&[D]); // what it was at the start already
        assert_eq!(all(), (some(D), some(C), some(B)));
        // the start save equals the first copy
        fs::write(s.at("game.srm"), C).unwrap();
        s.session(&[A]);
        assert_eq!(all(), (some(A), some(C), some(B)));
    }

    // a new game: the first save makes no copy, there is nothing to copy
    #[test]
    fn a_new_game_makes_only_its_save() {
        let s = Saves::new();
        s.session(&[A, B]);
        assert_eq!(s.names(), ["game.srm"]);
        assert_eq!(s.srm(), some(B));
    }

    // B6 (04a)
    #[test]
    fn an_erased_save_is_written_and_the_good_one_stays_in_the_copy() {
        for blank in [ZERO, FF] {
            let s = Saves::with(&[("game.srm", A)]);
            s.session(&[blank]);
            assert_eq!((s.srm(), s.bak()), (some(blank), some(A)));
            // a second session that starts blank and ends blank
            let other: &[u8] = if blank == ZERO { FF } else { ZERO };
            s.session(&[other]);
            assert_eq!((s.srm(), s.bak(), s.bak2()), (some(other), some(A), None));
            // and one that begins again
            s.session(&[B]);
            assert_eq!((s.srm(), s.bak(), s.bak2()), (some(B), some(A), None));
        }
    }

    // B6, B8 (04b)
    #[test]
    fn a_core_with_less_room_changes_nothing_until_the_game_saves_and_the_long_save_stays() {
        let long: Vec<u8> = (0..128 * 1024).map(|i| (i % 251) as u8).collect();
        let s = Saves::with(&[("game.srm", &long)]);
        let small = vec![0; 32 * 1024];
        let (mut battery, mut memory) = s.start(&small);
        assert!(memory == long[..32 * 1024]);
        assert_eq!(battery.save(&memory).unwrap(), 0);
        assert_eq!(s.names(), ["game.srm"]);
        assert!(s.srm().unwrap() == long);
        memory[5] = 99;
        battery.save(&memory).unwrap();
        assert!((s.srm().unwrap(), s.bak().unwrap()) == (memory, long.clone()));
        for n in 100..104 {
            let (mut battery, mut memory) = s.start(&small);
            let before = memory.clone();
            memory[5] = n;
            battery.save(&memory).unwrap();
            assert!(s.srm().unwrap() == memory);
            assert!(s.bak().unwrap() == before);
            assert!(s.bak2().unwrap() == long, "the long one is not pushed out");
        }
    }

    // B7 (05a)
    #[test]
    fn a_save_that_cannot_be_read_is_an_error_and_nothing_changes() {
        let s = Saves::with(&[("game.srm.bak", A)]);
        fs::create_dir(s.at("game.srm")).unwrap();
        let e = Battery::open(&s.at("game.srm"), "Zelda")
            .err()
            .expect("an error");
        let text = format!("{e:#}");
        assert!(text.starts_with("vuretro cannot open the saved game of Zelda, so the game was not started. Nothing was changed."), "{text}");
        assert!(text.contains("game.stateauto"), "{text}");
        assert_eq!(s.names(), ["game.srm", "game.srm.bak"]);
    }

    // B7 (05a, 05f), unix
    #[cfg(unix)]
    #[test]
    fn a_save_without_permission_is_an_error_until_it_can_be_read() {
        use std::os::unix::fs::PermissionsExt;
        let s = Saves::with(&[("game.srm", A)]);
        let chmod = |m| {
            fs::set_permissions(s.at("game.srm"), fs::Permissions::from_mode(m)).unwrap();
        };
        chmod(0o000);
        assert!(Battery::open(&s.at("game.srm"), "Game").is_err());
        assert_eq!(s.names(), ["game.srm"]);
        chmod(0o644);
        assert_eq!(s.srm(), some(A));
        assert_eq!(s.start(ZERO).1, A);
    }

    // B9 (04c, 04d)
    #[test]
    fn without_a_copy_a_normal_save_is_written_and_a_blank_one_is_not() {
        let s = Saves::with(&[("game.srm", A)]);
        fs::create_dir(s.at("game.srm.bak")).unwrap(); // no copy can be made
        let (mut battery, _) = s.start(ZERO);
        for bad in [ZERO, FF, &[]] {
            battery.save(bad).unwrap_err();
            assert_eq!(s.srm(), some(A));
        }
        battery.save(B).unwrap();
        assert_eq!(s.srm(), some(B));
        battery.save(ZERO).unwrap_err();
        assert_eq!(s.srm(), some(B));
        assert_eq!(s.names(), ["game.srm", "game.srm.bak"]);
        // the cause is gone: the same save is written at the next try
        fs::remove_dir(s.at("game.srm.bak")).unwrap();
        battery.save(ZERO).unwrap();
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(ZERO), some(B), some(A)));
    }

    // B10 (04e)
    #[test]
    fn an_empty_file_loads_the_first_good_copy() {
        let load = |files: &[(&str, &[u8])]| {
            let s = Saves::with(files);
            let before = s.names();
            let memory = s.start(FF).1;
            assert_eq!(s.names(), before);
            memory
        };
        let empty = ("game.srm", &[][..]);
        let (bak, bak2) = ("game.srm.bak", "game.srm.bak2");
        assert_eq!(load(&[empty, (bak, A), (bak2, B)]), A);
        assert_eq!(load(&[empty, (bak2, B)]), B);
        assert_eq!(load(&[empty, (bak, ZERO), (bak2, B)]), B);
        assert_eq!(load(&[empty, (bak, &[]), (bak2, B)]), B);
        assert_eq!(load(&[empty]), FF);
        assert_eq!(load(&[]), FF);
    }

    // B10: the copy that was loaded is not pushed out by the empty file
    #[test]
    fn a_save_loaded_from_the_copy_is_written_only_when_it_changed() {
        let s = Saves::with(&[("game.srm", &[]), ("game.srm.bak", A)]);
        let (mut battery, memory) = s.start(ZERO);
        assert_eq!(battery.save(&memory).unwrap(), 0);
        battery.save(B).unwrap();
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(B), some(A), None));
    }

    // B21 (04e, 04f)
    #[test]
    fn an_erased_save_stays_erased_and_a_missing_one_is_a_new_game() {
        for blank in [ZERO, FF] {
            let s = Saves::with(&[("game.srm", blank), ("game.srm.bak", A)]);
            assert_eq!(s.start(&[7; 64]).1, blank);
        }
        let s = Saves::with(&[("game.srm.bak", A), ("game.srm.bak2", B)]);
        assert_eq!(s.start(&[7; 64]).1, [7; 64]);
        s.session(&[C]);
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(C), some(A), some(B)));
    }

    // B19 (04c)
    #[test]
    fn a_save_made_and_erased_in_one_session_is_in_the_copy() {
        for blank in [ZERO, FF, &[]] {
            let s = Saves::with(&[("game.srm", A)]);
            s.session(&[B, blank]);
            assert_eq!((s.bak(), s.bak2()), (some(B), some(A)));
            // the memory is gone (0 bytes): a file of 0 bytes would bring the copy back (04e)
            let written = if blank.is_empty() { FF } else { blank };
            assert_eq!(s.srm(), some(written));
        }
    }

    // B20 (04c): a copy of another save is not enough
    #[test]
    fn a_copy_of_another_save_does_not_allow_a_blank_one() {
        let s = Saves::with(&[("game.srm", B), ("game.srm.bak", A)]);
        fs::create_dir(s.at("game.srm.bak2")).unwrap(); // the copy cannot move on
        fs::write(s.at("game.srm.bak2/inside"), "x").unwrap();
        let (mut battery, _) = s.start(ZERO);
        battery.save(ZERO).unwrap_err();
        assert_eq!((s.srm(), s.bak()), (some(B), some(A)));
        assert_eq!(s.names(), ["game.srm", "game.srm.bak", "game.srm.bak2"]);
    }

    // B26 (02e)
    #[test]
    fn missing_ff_at_the_end_is_no_change() {
        // a new game and an existing save, both in a memory of 64 bytes full of 0xFF
        let s = Saves::new();
        let (mut battery, _) = s.start(FF);
        for same in [FF, &FF[..10], &[]] {
            assert_eq!(battery.save(same).unwrap(), 0);
        }
        assert!(s.names().is_empty());

        let short = &A[..20];
        let s = Saves::with(&[("game.srm", short)]);
        let (mut battery, memory) = s.start(FF);
        assert_eq!(memory.len(), 64);
        for same in [&memory[..], &memory[..30], short] {
            assert_eq!(battery.save(same).unwrap(), 0);
        }
        assert_eq!(s.names(), ["game.srm"]);
        // one real change: exactly what the core gives
        assert_eq!(battery.save(&B[..20]).unwrap(), 20);
        assert_eq!((s.srm(), s.bak()), (some(&B[..20]), some(short)));
    }

    // B9 with S6: too little room for the save that is there
    #[test]
    fn without_a_copy_a_save_that_is_too_long_for_the_core_is_not_cut() {
        let s = Saves::with(&[("game.srm", A)]);
        fs::create_dir(s.at("game.srm.bak")).unwrap();
        let (mut battery, _) = s.start(&[0; 32]);
        battery.save(&B[..32]).unwrap_err();
        assert_eq!(s.srm(), some(A));
        fs::remove_dir(s.at("game.srm.bak")).unwrap();
        battery.save(&B[..32]).unwrap();
        assert_eq!((s.srm(), s.bak()), (some(&B[..32]), some(A)));
    }

    // B29 (04g)
    #[test]
    fn a_save_erased_to_no_bytes_stays_erased_at_the_next_start() {
        let s = Saves::with(&[("game.srm", &A[..20])]);
        let (mut battery, _) = s.start(FF);
        assert_eq!(battery.save(&[]).unwrap(), 64);
        assert_eq!((s.srm(), s.bak()), (some(FF), some(&A[..20])));
        assert_eq!(s.start(ZERO).1, FF);
    }

    // 04g: as long as the memory was at the start, not as the save was last
    #[test]
    fn a_save_erased_to_no_bytes_is_as_long_as_the_memory_at_the_start() {
        let s = Saves::with(&[("game.srm", A)]);
        let (mut battery, _) = s.start(ZERO);
        battery.save(&[5, 6, 7]).unwrap(); // the core leaves out the end
        assert_eq!(battery.save(&[]).unwrap(), 64);
        assert_eq!(s.srm(), some(FF));
        assert_eq!(s.bak(), some(&[5, 6, 7]));
    }

    // C1: a name so long that the save fits on the disk and its copies do not
    #[test]
    fn a_game_with_a_very_long_name_saves_and_what_cannot_be_copied_is_not_erased() {
        for letters in [225, 235, 241, 245, 246, 247, 250, 251] {
            let s = Saves::new();
            let game = "a".repeat(letters);
            let path = s.at(&format!("{game}.srm"));
            for (n, save) in [A, B, C].into_iter().enumerate() {
                let mut battery = Battery::open(&path, "Game").unwrap();
                let before = [None, Some(A), Some(B)][n];
                assert_eq!(battery.to_load().as_deref(), before, "{letters}");
                battery.loaded(before.unwrap_or(ZERO));
                battery.save(save).unwrap();
                assert_eq!(fs::read(&path).unwrap(), save, "{letters}");
            }
            let mut battery = Battery::open(&path, "Game").unwrap();
            battery.loaded(C);
            let erased = battery.save(ZERO);
            let copies = letters + ".srm.bak2".len() <= 255;
            assert_eq!(erased.is_ok(), copies, "{letters}");
            assert_eq!(fs::read(&path).unwrap(), if copies { ZERO } else { C });
            // and the game goes on
            battery.save(D).unwrap();
            assert_eq!(fs::read(&path).unwrap(), D, "{letters}");
            if copies {
                assert_eq!(s.read(&format!("{game}.srm.bak")).as_deref(), Some(C));
            }
        }
    }

    // B30 (03a): an ordinary save whose end becomes 0xFF and changes back
    #[test]
    fn a_save_that_ends_in_ff_for_a_while_makes_no_more_copies() {
        let mut short = C.to_vec();
        short[10..].fill(0xFF);
        for ends_in_ff in [&short[..], &short[..10]] {
            let s = Saves::with(&[("game.srm", A), ("game.srm.bak", D)]);
            let (mut battery, _) = s.start(FF);
            for save in [B, ends_in_ff, B, ends_in_ff] {
                battery.save(save).unwrap();
                assert_eq!(s.srm(), some(save));
                assert_eq!((s.bak(), s.bak2()), (some(A), some(D)));
            }
        }
    }

    // B30 (03e)
    #[test]
    fn a_copy_with_more_ff_at_its_end_moves_on() {
        let with_end = |byte: u8, ff: usize| {
            let mut save = vec![byte; 64];
            save[64 - ff..].fill(0xFF);
            save
        };
        let (older, old, new) = (with_end(1, 0), with_end(2, 8), with_end(3, 0));
        let s = Saves::with(&[
            ("game.srm", &new),
            ("game.srm.bak", &old),
            ("game.srm.bak2", &older),
        ]);
        s.session(&[D]);
        assert_eq!(
            (s.srm(), s.bak(), s.bak2()),
            (some(D), Some(new), Some(old))
        );
    }

    // B31 (04i)
    #[test]
    fn late_memory_is_written_after_the_save_from_the_start_is_in_the_copy() {
        for save in [B, &B[..10]] {
            let s = Saves::with(&[("game.srm", A)]);
            let (mut battery, _) = s.start(&[]);
            battery.look(&[], Instant::now()).unwrap(); // not there yet
            for blank in [ZERO, FF] {
                assert_eq!(battery.save(blank).unwrap(), 0);
            }
            assert_eq!((s.srm(), s.names()), (some(A), vec!["game.srm".into()]));
            battery.save(save).unwrap();
            battery.save(C).unwrap();
            battery.save(save).unwrap();
            assert_eq!((s.srm(), s.bak(), s.bak2()), (some(save), some(A), None));
        }
    }

    // B31, S6: memory that came late and is then erased
    #[test]
    fn late_memory_that_is_erased_leaves_the_good_save_in_the_copy() {
        for blank in [ZERO, FF, &[]] {
            let s = Saves::with(&[("game.srm", A)]);
            let (mut battery, _) = s.start(&[]);
            battery.save(B).unwrap();
            battery.save(blank).unwrap();
            let written = if blank.is_empty() { FF } else { blank };
            assert_eq!(
                (s.srm(), s.bak(), s.bak2()),
                (some(written), some(B), some(A))
            );
        }
    }

    // B31 (04i): no copy, no write; told by the error
    #[test]
    fn late_memory_is_not_written_when_the_good_save_cannot_be_copied() {
        let s = Saves::with(&[("game.srm", A)]);
        fs::create_dir(s.at("game.srm.bak")).unwrap();
        let (mut battery, _) = s.start(&[]);
        for save in [B, C] {
            battery.save(save).unwrap_err();
            assert_eq!(s.srm(), some(A));
        }
        fs::remove_dir(s.at("game.srm.bak")).unwrap();
        battery.save(C).unwrap();
        assert_eq!((s.srm(), s.bak()), (some(C), some(A)));
    }

    // B31 (04i)
    #[test]
    fn late_memory_over_a_blank_or_missing_save_needs_no_copy() {
        for before in [None, Some(ZERO), Some(FF), Some(&[][..])] {
            let s = Saves::new();
            fs::create_dir(s.at("game.srm.bak")).unwrap(); // none can be made
            if let Some(before) = before {
                fs::write(s.at("game.srm"), before).unwrap();
            }
            let (mut battery, _) = s.start(&[]);
            battery.save(B).unwrap();
            assert_eq!(s.srm(), some(B));
        }
    }

    // B31 (04i): each session of such a core starts without its save
    #[test]
    fn with_late_memory_the_second_copy_keeps_the_oldest_good_save() {
        let s = Saves::with(&[("game.srm", A)]);
        for n in 10..14 {
            let (mut battery, _) = s.start(&[]);
            battery.save(&[n; 64]).unwrap();
        }
        assert_eq!(s.srm(), some(&[13; 64]));
        assert_eq!((s.bak(), s.bak2()), (some(&[12; 64]), some(A)));
        // a blank second copy is not worth keeping
        fs::write(s.at("game.srm.bak2"), ZERO).unwrap();
        s.start(&[]).0.save(B).unwrap();
        assert_eq!((s.bak(), s.bak2()), (some(&[13; 64]), some(&[12; 64])));
    }

    // B15, B25 (07c, 07g): whoever writes the save sets an older state aside first
    #[test]
    fn a_state_from_before_the_save_is_set_aside_when_the_save_is_written() {
        let s = Saves::with(&[("game.srm", A), ("game.stateauto", b"state")]);
        let (mut battery, memory) = s.start(ZERO);
        battery.save(&memory).unwrap();
        assert_eq!(s.names(), ["game.srm", "game.stateauto"], "nothing changed");
        battery.save(B).unwrap();
        assert_eq!(s.read("game.stateauto"), None);
        assert_eq!(s.read("game.stateauto.old"), some(b"state"));
        battery.save(C).unwrap(); // nothing to set aside: the older one stays
        assert_eq!(s.read("game.stateauto.old"), some(b"state"));
    }

    // S11: the save is worth more than the order of the two files
    #[test]
    fn a_state_that_cannot_be_set_aside_does_not_stop_the_save() {
        let s = Saves::with(&[("game.srm", A), ("game.stateauto", b"state")]);
        fs::create_dir_all(s.at("game.stateauto.old/in the way")).unwrap();
        s.session(&[B]);
        assert_eq!(s.srm(), some(B));
        assert_eq!(s.read("game.stateauto"), some(b"state"));
    }

    // B28 (03d): the core writes the file after the end of the session
    #[test]
    fn the_save_of_a_core_that_writes_it_itself_is_copied_before_the_core_is_unloaded() {
        let s = Saves::with(&[("game.srm", A)]);
        for (n, now) in [B, C, D].into_iter().enumerate() {
            let (mut battery, _) = s.start(&[]);
            assert_eq!(battery.look(&[], Instant::now()).unwrap(), Autosave::Saved);
            assert_eq!(battery.save(&[]).unwrap(), 0);
            assert_eq!(s.bak(), some([A, B, C][n]));
            fs::write(s.at("game.srm"), now).unwrap();
        }
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(D), some(C), some(B)));
        // a blank one makes no copy
        fs::write(s.at("game.srm"), ZERO).unwrap();
        s.start(&[]).0.save(&[]).unwrap();
        assert_eq!((s.srm(), s.bak(), s.bak2()), (some(ZERO), some(C), some(B)));
    }

    // a core that never offers save memory has a file of its own (S14)
    #[test]
    fn without_save_memory_nothing_is_ever_written() {
        let s = Saves::with(&[("game.srm", A)]);
        let (mut battery, _) = s.start(&[]);
        assert_eq!(battery.look(&[], Instant::now()).unwrap(), Autosave::Saved);
        assert_eq!(s.names(), ["game.srm"]);
        assert_eq!(s.srm(), some(A));
    }

    // ---- when it is written

    /// A game that is looked at every 2 s of a made-up clock.
    struct Looks {
        battery: Battery,
        clock: Instant,
        secs: u64,
    }

    impl Looks {
        fn start(s: &Saves) -> (Looks, Vec<u8>) {
            let (battery, memory) = s.start(ZERO);
            let clock = Instant::now();
            let looks = Looks {
                battery,
                clock,
                secs: 0,
            };
            (looks, memory)
        }
        fn next(&mut self, memory: &[u8]) -> io::Result<Autosave> {
            self.secs += 2;
            let now = self.clock + Duration::from_secs(self.secs);
            self.battery.look(memory, now)
        }
    }

    // B3 (02c)
    #[test]
    fn unchanged_memory_is_not_written_in_ten_minutes() {
        for files in [&[("game.srm", A)][..], &[]] {
            let s = Saves::with(files);
            let (mut looks, memory) = Looks::start(&s);
            // a file written again would be a new one with this time gone
            let before = s.names();
            for _ in 0..300 {
                assert_eq!(looks.next(&memory).unwrap(), Autosave::Saved);
            }
            assert_eq!(s.names(), before);
        }
        // and not again after it was written
        let s = Saves::with(&[("game.srm", A)]);
        let (mut looks, _) = Looks::start(&s);
        looks.next(B).unwrap();
        looks.next(B).unwrap();
        fs::write(s.at("game.srm"), "marked").unwrap();
        for _ in 0..300 {
            assert_eq!(looks.next(B).unwrap(), Autosave::Saved);
        }
        assert_eq!(s.srm(), some(b"marked"));
    }

    // B4 (02a)
    #[test]
    fn one_change_is_written_once_it_rests_for_one_look() {
        let s = Saves::with(&[("game.srm", A)]);
        let (mut looks, _) = Looks::start(&s);
        looks.next(A).unwrap();
        assert_eq!(looks.next(B).unwrap(), Autosave::Waiting);
        assert_eq!(s.srm(), some(A), "the game may still be saving");
        assert_eq!(looks.next(C).unwrap(), Autosave::Waiting);
        assert_eq!(s.srm(), some(A));
        assert_eq!(looks.next(C).unwrap(), Autosave::Saved);
        assert_eq!((s.srm(), s.bak()), (some(C), some(A)));
        // a change that comes much later waits for its rest again
        for _ in 0..60 {
            looks.next(C).unwrap();
        }
        assert_eq!(looks.next(D).unwrap(), Autosave::Waiting);
        assert_eq!(s.srm(), some(C));
        assert_eq!(looks.next(D).unwrap(), Autosave::Saved);
        assert_eq!(s.srm(), some(D));
    }

    // S2: changed and changed back before it was written
    #[test]
    fn a_change_that_is_taken_back_is_not_written() {
        let s = Saves::with(&[("game.srm", A)]);
        let (mut looks, _) = Looks::start(&s);
        assert_eq!(looks.next(B).unwrap(), Autosave::Waiting);
        assert_eq!(looks.next(A).unwrap(), Autosave::Saved);
        assert_eq!(looks.next(B).unwrap(), Autosave::Waiting);
        assert_eq!(s.names(), ["game.srm"]);
    }

    // B4 (02b)
    #[test]
    fn memory_that_never_rests_is_written_every_thirty_seconds() {
        let s = Saves::with(&[("game.srm", A)]);
        let (mut looks, _) = Looks::start(&s);
        let mut written = Vec::new();
        for n in 0..60u8 {
            let memory = [n + 100; 64];
            if looks.next(&memory).unwrap() == Autosave::Saved {
                assert_eq!(s.srm(), some(&memory));
                written.push(looks.secs);
            }
        }
        // the first change was seen after 2 s
        assert_eq!(written, [32, 62, 92]);
        assert_eq!(s.bak(), some(A), "still the save of the start");
    }

    // B26 with looks: 0xFF that is left out at the end does not count as movement either
    #[test]
    fn a_missing_end_of_ff_does_not_keep_the_memory_from_resting() {
        let s = Saves::new();
        let (battery, _) = s.start(FF);
        let mut looks = Looks {
            battery,
            clock: Instant::now(),
            secs: 0,
        };
        let mut save = B[..20].to_vec();
        save.extend([0xFF; 44]);
        assert_eq!(looks.next(&save).unwrap(), Autosave::Waiting);
        assert_eq!(looks.next(&save[..20]).unwrap(), Autosave::Saved);
        assert_eq!(s.srm(), some(&save[..20]));
    }

    // B24 (08c)
    #[test]
    fn a_failed_save_is_tried_again_every_thirty_seconds_without_a_new_change() {
        let s = Saves::with(&[("game.srm", A)]);
        let (mut looks, _) = Looks::start(&s);
        // something is in the way of the save
        fs::remove_file(s.at("game.srm")).unwrap();
        fs::create_dir(s.at("game.srm")).unwrap();
        looks.next(B).unwrap();
        looks.next(B).unwrap_err();
        for _ in 0..14 {
            assert_eq!(looks.next(B).unwrap(), Autosave::Waiting);
        }
        looks.next(B).unwrap_err();
        fs::remove_dir(s.at("game.srm")).unwrap();
        for _ in 0..14 {
            assert_eq!(looks.next(B).unwrap(), Autosave::Waiting);
            assert_eq!(s.srm(), None);
        }
        assert_eq!(looks.next(B).unwrap(), Autosave::Saved);
        assert_eq!(s.srm(), some(B));
        // the next change does not wait for the 30 s of the failure
        looks.next(C).unwrap();
        assert_eq!(looks.next(C).unwrap(), Autosave::Saved);
    }

    // B24 (08c): at the end it is tried at once
    #[test]
    fn a_failed_save_is_tried_again_at_the_end() {
        let s = Saves::new();
        let (mut looks, _) = Looks::start(&s);
        fs::create_dir(s.at("game.srm")).unwrap();
        looks.next(B).unwrap();
        looks.next(B).unwrap_err();
        fs::remove_dir(s.at("game.srm")).unwrap();
        assert_eq!(looks.battery.save(B).unwrap(), 64);
        assert_eq!(s.srm(), some(B));
    }

    // the game went back to what is in the file: nothing is missing any more
    #[test]
    fn a_failed_save_that_is_no_longer_wanted_is_over() {
        let s = Saves::with(&[("game.srm", A)]);
        fs::create_dir(s.at("game.srm.bak")).unwrap();
        let (mut looks, _) = Looks::start(&s);
        looks.next(ZERO).unwrap();
        looks.next(ZERO).unwrap_err();
        assert_eq!(looks.next(A).unwrap(), Autosave::Saved);
    }

    /// What one look costs, and one write (09a). `cargo test --release ... -- --ignored
    /// --nocapture what_a_look_costs`
    #[test]
    #[ignore = "a measurement"]
    fn what_a_look_costs() {
        for size in [32 << 10, 128 << 10, 1 << 20, 16 << 20] {
            let s = Saves::new();
            let mut memory: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
            fs::write(s.at("game.srm"), &memory).unwrap();
            let (mut battery, _) = start(s.0.path(), &memory);
            let clock = Instant::now();
            let mut secs = 0;
            let mut timed = |change: bool, looks: usize| {
                let mut took: Vec<Duration> = (0..100)
                    .map(|n| {
                        if change {
                            memory[size - 1] = n;
                        }
                        // the last look is timed: of an unchanged save, of a new change (1) or
                        // of one that rested and is written (2)
                        for _ in 1..looks {
                            secs += 2;
                            let _ = battery.look(&memory, clock + Duration::from_secs(secs));
                        }
                        secs += 2;
                        let now = clock + Duration::from_secs(secs);
                        let start = Instant::now();
                        let _ = std::hint::black_box(battery.look(&memory, now));
                        start.elapsed()
                    })
                    .collect();
                took.sort();
                (took[50], took[95])
            };
            let same = timed(false, 1);
            let write = timed(true, 2);
            let change = timed(true, 1);
            println!("{size} bytes, median and p95: unchanged {same:?}, changed {change:?}, written {write:?}");
        }
    }

    // ---- processes that are killed, and a disk that fills up

    const DIR: &str = "VURETRO_TEST_SAVES_DIR";
    const DO: &str = "VURETRO_TEST_SAVES_DO";
    const BIG: usize = 64 * 1024;

    fn whole(n: u8) -> Vec<u8> {
        vec![n; BIG]
    }

    /// What the tests below run in a process of its own.
    #[test]
    #[ignore = "started by the tests below"]
    fn the_process_of_the_tests_below() {
        let (Ok(dir), Ok(what)) = (std::env::var(DIR), std::env::var(DO)) else {
            return;
        };
        let dir = Path::new(&dir);
        let words: Vec<_> = what.split(' ').collect();
        let number = |i: usize| words[i].parse::<u32>().unwrap();
        match words[0] {
            // one session that saves and is killed after so many steps
            "steps" => {
                let (mut battery, _) = start(dir, &whole(0));
                STEPS_LEFT.set(Some(number(1)));
                for save in &words[2..] {
                    battery.save(&whole(save.parse().unwrap())).unwrap();
                }
            }
            // the same with memory that comes after the start
            "late" => {
                let (mut battery, _) = start(dir, &[]);
                STEPS_LEFT.set(Some(number(1)));
                battery.save(&whole(5)).unwrap();
            }
            // session after session, for ever; every save is another one
            "loop" => {
                for n in (1..=250u8).cycle() {
                    let (mut battery, _) = start(dir, &whole(0));
                    battery.save(&whole(n)).unwrap();
                    battery.save(&whole(n + 1)).unwrap();
                    let _ = fs::write(dir.join("../running"), "");
                }
            }
            // a save on a disk that is full before the end of it
            "full" => {
                let (mut battery, _) = start(dir, &whole(0));
                battery.save(&whole(9)).unwrap_err();
            }
            "state" => {
                use vuretro_play::ports::Files;
                let path = dir.join("game.state1");
                crate::files::DiskFiles.write(&path, &whole(9)).unwrap_err();
            }
            other => panic!("{other}"),
        }
    }

    #[cfg(unix)]
    mod killed {
        use super::*;
        use std::os::unix::process::ExitStatusExt;
        use std::process::Stdio;

        /// The test above in a process of its own. `limit`: no file can get longer than 4 KiB, and a
        /// write that goes on fails ("error") or kills the process ("kill").
        fn process(dir: &Path, what: &str, limit: &str) -> Command {
            let limit = match limit {
                "error" => "trap '' XFSZ; ulimit -f 8; ",
                "kill" => "ulimit -c 0; ulimit -f 8; ",
                _ => "",
            };
            let mut c = Command::new("/bin/sh");
            c.arg("-c")
                .arg(format!("{limit}exec \"$0\" \"$@\""))
                .arg(std::env::current_exe().unwrap())
                .args(["--exact", "--ignored"])
                .arg("battery::tests::the_process_of_the_tests_below")
                .env(DIR, dir)
                .env(DO, what)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            c
        }

        /// Every file with a real name is one whole save.
        fn check_whole(s: &Saves, when: &str) {
            for name in s.names().iter().filter(|n| !n.starts_with('.')) {
                let bytes = s.read(name).unwrap();
                assert_eq!(bytes.len(), BIG, "{when}: {name}");
                assert!(bytes.iter().all(|b| *b == bytes[0]), "{when}: {name}");
            }
        }

        // B2 (01b): at each step of a session that writes `saves` over 1, with 2 and 3 as copies
        fn kill_at_each_step(session: &str, saves: &str) {
            let mut steps = 0;
            loop {
                let s = Saves::with(&[
                    ("game.srm", &whole(1)),
                    ("game.srm.bak", &whole(2)),
                    ("game.srm.bak2", &whole(3)),
                    ("game.stateauto", &whole(9)),
                ]);
                let what = format!("{session} {steps} {saves}");
                let status = process(s.0.path(), &what, "").status().unwrap();
                check_whole(&s, &what);
                assert!(s.srm().is_some(), "{what}: there is a save");
                // S11: never a state beside a save that is newer; and it is not lost
                let states = [s.read("game.stateauto"), s.read("game.stateauto.old")];
                let newer = s.srm() != Some(whole(1));
                assert!(!(newer && states[0].is_some()), "{what}");
                assert!(states.contains(&Some(whole(9))), "{what}");
                // the save that was replaced last is whole in a copy
                match s.srm().unwrap()[0] {
                    1 => {}
                    // or in the second, once 5 itself is being copied before it is erased
                    5 => assert!([s.bak(), s.bak2()].contains(&Some(whole(1))), "{what}"),
                    0 => assert!(s.bak() == Some(whole(5)), "{what}"),
                    other => panic!("{what}: {other}"),
                }
                // the next start loads what is there and goes on
                let (mut battery, memory) = s.start(&whole(0));
                assert!(Some(memory) == s.srm());
                battery.save(&whole(77)).unwrap();
                assert!(s.srm() == Some(whole(77)));
                check_whole(&s, &what);
                if status.success() {
                    break;
                }
                assert_eq!(status.signal(), Some(9), "{what}");
                steps += 1;
            }
            assert!(steps >= 6, "only {steps} steps were seen");
        }

        #[test]
        fn at_each_step_of_an_ordinary_save_one_whole_save_is_left() {
            kill_at_each_step("steps", "5");
        }

        #[test]
        fn at_each_step_of_erasing_a_save_the_good_one_is_left() {
            kill_at_each_step("steps", "5 0");
        }

        // S15
        #[test]
        fn at_each_step_of_writing_late_memory_one_whole_save_is_left() {
            kill_at_each_step("late", "");
        }

        // B2 (01b): at any moment
        #[test]
        fn a_process_killed_fifty_times_while_it_saves_leaves_whole_saves() {
            let dir = tempfile::tempdir().unwrap();
            let s = Saves(tempfile::tempdir_in(dir.path()).unwrap());
            fs::write(s.at("game.srm"), whole(1)).unwrap();
            for n in 0..50u64 {
                let running = dir.path().join("running");
                let _ = fs::remove_file(&running);
                let mut child = process(s.0.path(), "loop", "").spawn().unwrap();
                let start = std::time::Instant::now();
                while !running.exists() && start.elapsed().as_secs() < 60 {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                let ran = running.exists();
                std::thread::sleep(std::time::Duration::from_micros(n * 997 % 40_000));
                child.kill().unwrap();
                child.wait().unwrap();
                assert!(ran, "it never saved");
                check_whole(&s, &format!("kill {n}"));
                assert!(s.srm().is_some() && s.bak().or(s.bak2()).is_some());
            }
        }

        // B1, 03: the new first copy is whole before the older ones move
        #[test]
        fn a_copy_that_stops_halfway_leaves_both_copies() {
            for limit in ["error", "kill"] {
                let s = Saves::with(&[
                    ("game.srm", &whole(1)),
                    ("game.srm.bak", &whole(2)),
                    ("game.srm.bak2", &whole(3)),
                ]);
                let status = process(s.0.path(), "full", limit).status().unwrap();
                assert_eq!(status.success(), limit == "error", "{status}");
                let all = [s.srm(), s.bak(), s.bak2()];
                assert!(all == [1, 2, 3].map(|n| Some(whole(n))), "{limit}");
            }
        }

        // B1 (01a), and a kill in the middle of the bytes. Real writes that stop after 4 KiB; the
        // Mac's own disk is not filled.
        #[test]
        fn a_write_that_stops_halfway_leaves_the_old_save() {
            for (what, name) in [("full", "game.srm"), ("state", "game.state1")] {
                let s = Saves::with(&[(name, &whole(1))]);
                let status = process(s.0.path(), what, "error").status().unwrap();
                assert!(status.success(), "{what}: the failure is reported");
                assert!(s.read(name) == Some(whole(1)), "{what}");
                assert_eq!(s.names(), [name], "{what}: nothing is left behind");

                let status = process(s.0.path(), what, "kill").status().unwrap();
                assert!(status.signal().is_some(), "{what}: {status}");
                assert!(s.read(name) == Some(whole(1)), "{what}");
                check_whole(&s, what);
            }
        }
    }
}
