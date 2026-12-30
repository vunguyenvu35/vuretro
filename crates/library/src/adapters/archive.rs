use crate::safe_file;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::path::Path;
use vuretro_core::backup::{
    card, format_for, missing_list, no_safety_copy, not_copied, read_missing_list, restore_target,
    BackupContents, BackupManifest, BackupSummary, Card, CardKept, Console, LeftOut, RestoreFailed,
    Why, CARDS, CARD_FOLDERS, LARGEST_CARD, LISTED, LONGEST_LIST, MISSING, NOTHING_READ, NO_ROOM,
};
use vuretro_core::paths::Paths;
use vuretro_core::ports::Archive;

const MANIFEST: &str = "manifest.json";
/// A backup holds settings, saves and pictures: nothing in it is bigger than this, so a
/// zip claiming more is not one of ours.
const MAX_ENTRY: u64 = 1024 * 1024 * 1024;
const MAX_ENTRIES: usize = 200_000;

/// Backups as zip files: the manifest, then the data folder's files under `data/`.
pub struct ZipBackup {
    paths: Paths,
}

impl ZipBackup {
    pub fn new(paths: Paths) -> Self {
        ZipBackup { paths }
    }
}

fn err(what: &str, e: impl std::fmt::Display) -> String {
    format!("{what}: {e}")
}

/// Where [`ZipBackup::create`] is, for a test that spoils the file or ends the work there.
#[cfg_attr(not(test), allow(dead_code))] // only a test looks into it
enum Step<'a> {
    /// A file was listed and is opened next.
    Opening(&'a Path),
    /// So many bytes of a file are done; an error is one of the file that is read.
    Reading(u64),
    /// The same; an error is one of the new backup.
    Writing(u64),
    /// An old card is being put aside.
    Keeping,
    /// Another file is in the zip.
    Added,
    /// The zip is finished.
    Written(&'a mut File),
}

/// What was being done when a backup failed.
#[derive(Clone, Copy)]
enum Doing {
    /// Making a file beside the chosen place.
    Opening,
    Writing,
    /// Not one file could be read.
    NothingRead,
    Checking,
    /// The file is whole: it is forced to the disk and gets its name.
    Naming,
}

impl ZipBackup {
    /// The backup is written beside `dest`, read back, and only then takes that name: an older
    /// backup there stays as it is when anything fails (BACKUP-OVERWRITE-1), and also when the new
    /// one lacks something; that one gets a free name beside it (BACKUP-SAVES-SKIPPED-1).
    fn create(
        &self,
        dest: &Path,
        includes: &[&str],
        cards: bool,
        app_version: &str,
        created: u64,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> Result<BackupSummary, String> {
        let older = std::fs::metadata(dest).is_ok_and(|m| m.is_file());
        if dest.is_dir() {
            return Err("cannot create the backup file: a folder has this name".into());
        }
        safe_file::sweep_tmp(dest);
        let doing = Cell::new(Doing::Opening);
        let mut made = Made::default();
        let write = |file: &mut File| {
            doing.set(Doing::Writing);
            let mut cards = match cards {
                true => self.cards(at)?,
                false => Cards::default(),
            };
            // one card is in memory by now, so the format says what the file will really hold
            let manifest = serde_json::to_string_pretty(&BackupManifest {
                format: format_for(cards.first.is_some()),
                app_version: app_version.to_string(),
                created,
                includes: includes.iter().map(|s| s.to_string()).collect(),
            })?;
            made = self.write_zip(file, dest, &manifest, &mut cards, includes, at)?;
            if made.written.is_empty() && !made.left_out.is_empty() {
                doing.set(Doing::NothingRead);
                return Err(io::Error::other("nothing could be read"));
            }
            at(Step::Written(file))?;
            doing.set(Doing::Checking);
            check(file, &manifest, &made)?;
            doing.set(Doing::Naming);
            Ok(match made.left_out.is_empty() {
                true => safe_file::Name::This,
                false => safe_file::Name::Free,
            })
        };
        let used = safe_file::replace_or_beside(dest, write, not_complete).map_err(|e| {
            log::warn!("no backup was made: {e}");
            why_not(&e, doing.get(), dest, older)
        })?;
        // a link keeps its own name in the answer
        let asked = used == dest || std::fs::canonicalize(dest).is_ok_and(|real| real == used);
        let path = if asked { dest } else { &used };
        Ok(BackupSummary {
            path: path.to_string_lossy().into_owned(),
            files: made.written.len(),
            bytes: made.written.iter().map(|(_, size)| size).sum(),
            older_kept: !asked,
            left_out: made.left_out,
            left_out_more: made.left_out_more,
            cards_kept: Vec::new(),
        })
    }

    /// Writes what is in the covered places now. An error is one of the new file: what cannot be
    /// read is left out and told.
    fn write_zip(
        &self,
        out: &mut File,
        dest: &Path,
        manifest: &str,
        cards: &mut Cards,
        includes: &[&str],
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> io::Result<Made> {
        // the older backup, when it is in a folder that is backed up, by its own place
        let older = std::fs::canonicalize(dest).ok();
        let is_older = |path: &Path| {
            older.as_ref().is_some_and(|older| {
                [older.file_name(), dest.file_name()].contains(&path.file_name())
                    && std::fs::canonicalize(path).is_ok_and(|p| p == *older)
            })
        };
        let mut zip = zip::ZipWriter::new(out);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file(MANIFEST, opts)?;
        zip.write_all(manifest.as_bytes())?;
        let mut made = Made::default();
        let mut next = cards.first.take();
        while let Some((card, content)) = next {
            let name = format!("data/{}", card.rel);
            zip.start_file(&name, opts)?;
            at(Step::Writing(0))?;
            zip.write_all(&content)?;
            made.written.push((name, content.len() as u64));
            at(Step::Added)?;
            drop(content); // never two of them in memory
            next = self.next_card(cards, at)?;
        }
        made.left_out.append(&mut cards.left_out);
        for (place, was_there) in includes
            .iter()
            .map(|place| (place, self.is_there(place)))
            .collect::<Vec<_>>()
        {
            let mut left_out = Vec::new();
            if was_there {
                for found in self.files_of(place) {
                    let (rel, why) = match found {
                        Found::File(rel) => (rel, None),
                        Found::Other { rel, folder, why } => (rel, Some((folder, why))),
                    };
                    let path = self.paths.data_dir().join(&rel);
                    if is_older(&path) {
                        continue;
                    }
                    let not_read = match why {
                        Some(why) => Some(why),
                        None => match add_file(&mut zip, &path, &rel, at)? {
                            Added::All(size) => {
                                made.written.push((format!("data/{rel}"), size));
                                at(Step::Added)?;
                                None
                            }
                            Added::Gone => None,
                            Added::NotRead => Some((false, Why::Unreadable)),
                        },
                    };
                    if let Some((folder, why)) = not_read {
                        left_out.extend(self.left_out(&rel, folder, why));
                    }
                }
                // its drive was taken out: one line for the place, whatever failed before
                let gone = std::fs::metadata(self.paths.data_dir().join(place))
                    .is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
                if gone {
                    left_out = Vec::from_iter(self.left_out(place, false, Why::Away));
                }
            }
            made.left_out.extend(left_out);
        }
        made.left_out_more = made.left_out.len().saturating_sub(LISTED);
        made.left_out.truncate(LISTED);
        if !made.left_out.is_empty() {
            let list = missing_list(&made.left_out, made.left_out_more)?;
            zip.start_file(MISSING, opts)?;
            zip.write_all(list.as_bytes())?;
            made.list = Some(list.len() as u64);
        }
        zip.finish()?;
        Ok(made)
    }

    /// An error when one of `targets`, which a restore replaces, is there and is not in the safety
    /// copy (`held`). What else the copy lacks is only logged: the restore does not touch it. The
    /// `cards` of the restore have their own rule.
    fn check_copied(
        &self,
        targets: &[&Path],
        cards: &[&str],
        (held, lacks, more): &(HashSet<String>, Vec<LeftOut>, usize),
        lost: &mut Vec<LeftOut>,
    ) -> Result<(), String> {
        let mut same = None; // looked up only when a name is not enough
        for target in targets {
            let Some(rel) = self.rel(target) else {
                continue;
            };
            let name = rel.rsplit('/').next().unwrap_or_default();
            if held.contains(&rel) || left_on_purpose(name) {
                continue;
            }
            let Some((folder, why)) = in_the_way(target, self.paths.data_dir()) else {
                continue;
            };
            let same = same.get_or_insert_with(|| {
                let all = held.iter().map(|rel| self.paths.data_dir().join(rel));
                all.filter_map(|path| identity(&path))
                    .collect::<HashSet<_>>()
            });
            if identity(target).is_some_and(|id| same.contains(&id)) {
                continue; // another spelling of a file that is held
            }
            // the copy knows best why, and names a folder once
            let above = |l: &&LeftOut| {
                rel.strip_prefix(&l.path)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            };
            let told = lacks.iter().find(above).cloned();
            let Some(told) = told.or_else(|| LeftOut::new(&rel, folder, why)) else {
                continue;
            };
            if !lost.iter().any(|l| l.path == told.path) {
                // with the full path, to show it in its folder
                lost.extend(self.left_out(&told.path, told.folder, told.why));
            }
        }
        if !lost.is_empty() {
            return Err(not_copied(lost));
        }
        let untouched = lacks.iter().filter(|l| !cards.contains(&l.path.as_str()));
        let places: Vec<&str> = untouched.map(|l| l.place.as_str()).collect();
        if !places.is_empty() || *more > 0 {
            self.log(&format!(
                "the copy before a restore lacks {} place(s) that the restore does not change: {}",
                places.len() + more,
                places[..places.len().min(5)].join(", ")
            ));
        }
        Ok(())
    }

    /// Whatever stops the restore, the answer has the old cards that were put aside by then.
    fn restore(
        &self,
        src: &Path,
        safety: &Path,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> Result<BackupSummary, RestoreFailed> {
        let mut done = BackupSummary {
            path: src.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let mut left_out = Vec::new();
        match self.restore_into(&mut done, &mut left_out, src, safety, at) {
            Ok(()) => Ok(done),
            Err(text) => {
                let cards_kept = done.cards_kept;
                Err(RestoreFailed {
                    text,
                    cards_kept,
                    left_out,
                })
            }
        }
    }

    fn restore_into(
        &self,
        done: &mut BackupSummary,
        lost: &mut Vec<LeftOut>,
        src: &Path,
        safety: &Path,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> Result<(), String> {
        let file = File::open(src).map_err(|e| err("cannot open the file", e))?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| err("cannot read the backup", e))?;
        if zip.len() > MAX_ENTRIES {
            return Err("this backup has too many files".into());
        }
        // anything that is not a safe, allowed path inside the data folder is skipped
        let mut entries = Vec::new();
        let mut cards = Vec::new();
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|e| e.to_string())?;
            if !entry.is_file() {
                continue;
            }
            // a name that cannot be read is no safe path either: skipped like any other
            let name = entry.name().map(|n| n.into_owned()).ok();
            let Some(rel) = name.as_deref().and_then(restore_target) else {
                continue;
            };
            // a card is judged by itself, and does not stop the rest
            if let Some(card) = name.as_deref().and_then(|n| card(n.strip_prefix("data/")?)) {
                cards.push((i, card));
                continue;
            }
            if entry.size() > MAX_ENTRY {
                let name = name.unwrap_or_default();
                return Err(format!("{name} is too large for a backup"));
            }
            entries.push((i, self.paths.data_dir().join(rel)));
        }
        // before anything is written, also a mark in a folder
        let targets: Vec<&Path> = entries.iter().map(|(_, target)| target.as_path()).collect();
        let held = self.held_by(safety).map_err(|e| {
            log::warn!("the copy before a restore cannot be read: {e}");
            no_safety_copy("")
        });
        let checked = held.and_then(|held| {
            let cards: Vec<&str> = cards.iter().map(|(_, card)| card.rel).collect();
            self.check_copied(&targets, &cards, &held, lost)
                .map(|()| held.0)
        });
        let held = checked.inspect_err(|_| {
            // nothing was changed, so this copy holds only what is there; its name was a free one
            if let Err(e) = std::fs::remove_file(safety) {
                log::warn!("the copy before a refused restore stays: {e}");
            }
        })?;
        // the settings name the linked folder: they are read first and written last, so a restore
        // that stops halfway leaves the old ones, and the games of a folder that the new ones do
        // not name are protected before anything changes (SEC-AUDIT-1.3, R14)
        let (library, settings) = (self.paths.library_file(), self.paths.settings_file());
        let mut new_settings = Vec::new();
        for (i, _) in entries.iter().filter(|(_, target)| *target == settings) {
            new_settings.clear(); // of two entries the last one counts
            let entry = zip.by_index(*i).map_err(|e| e.to_string())?;
            entry
                .take(MAX_ENTRY)
                .read_to_end(&mut new_settings)
                .map_err(|e| {
                    err(
                        "the settings in the backup cannot be read, nothing was restored",
                        e,
                    )
                })?;
        }
        if entries.iter().any(|(_, target)| *target == settings) {
            super::store::protect_before_new_settings(&self.paths, &new_settings).map_err(|e| {
                err("the folders of the Windows games of the linked folder could not be protected, nothing was restored", e)
            })?;
        }
        // before all other files: when one cannot be written, everything else is as it was
        for (i, card) in cards {
            let not_restored = match card_in(&mut zip, i, card) {
                None => Some((false, Why::Damaged)),
                Some(content) => {
                    let size = content.len() as u64;
                    let put =
                        self.put_card(card, &content, &held, safety, &mut done.cards_kept, at);
                    let not_put = put.map_err(|e| err(&format!("cannot write {}", card.rel), e))?;
                    if not_put.is_none() {
                        done.files += 1;
                        done.bytes += size;
                    }
                    not_put
                }
            };
            if let Some((folder, why)) = not_restored {
                self.log(&format!(
                    "the memory card {} was not restored: {why:?}",
                    card.rel
                ));
                done.left_out.extend(match why {
                    // nothing on this computer is wrong
                    Why::Damaged => LeftOut::new(card.rel, folder, why),
                    _ => self.left_out(card.rel, folder, why),
                });
            }
        }
        let last = |target: &Path| match target {
            t if t == settings => 2,
            t if t == library => 1,
            _ => 0,
        };
        entries.sort_by_key(|(_, target)| last(target)); // keeps the order of the others

        for (i, target) in entries {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?.take(MAX_ENTRY);
            let cannot_write = |e| err(&format!("cannot write {}", target.display()), e);
            if target == settings {
                safe_file::replace(&settings, |f| f.write_all(&new_settings))
                    .map_err(cannot_write)?;
                done.bytes += new_settings.len() as u64;
            } else if target == library {
                safe_file::replace(&library, |f| {
                    done.bytes += std::io::copy(&mut entry, f)?;
                    Ok(())
                })
                .map_err(cannot_write)?;
            } else {
                if let Some(dir) = target.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| err("cannot create a folder", e))?;
                }
                let mut out = File::create(&target).map_err(cannot_write)?;
                done.bytes += std::io::copy(&mut entry, &mut out)
                    .map_err(|e| err("cannot restore a file", e))?;
            }
            done.files += 1;
        }
        Ok(())
    }

    /// Puts a whole card in its place, or says what is in the way; an error is one of writing it.
    /// The card that is there is not lost: the safety copy holds it, or it is put aside first.
    fn put_card(
        &self,
        card: Card,
        content: &[u8],
        held: &HashSet<String>,
        safety: &Path,
        cards_kept: &mut Vec<CardKept>,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> io::Result<Option<(bool, Why)>> {
        let target = self.paths.data_dir().join(card.rel);
        if let Some(in_the_way) = self.in_the_way_of(card) {
            return Ok(Some(in_the_way));
        }
        // a good card of exactly this name is in the copy; of any other file this is the last one
        if !held.contains(card.rel) && self.is_there(card.rel) {
            match self.put_aside(card, &target, safety, at) {
                Ok(kept) => {
                    self.log(&format!(
                        "the memory card {} that was there is now backups/{}",
                        card.rel, kept.kept
                    ));
                    cards_kept.push(kept);
                }
                Err(e) => {
                    log::warn!("the old {} cannot be put aside: {e}", card.rel);
                    return Ok(Some((false, Why::NotKept)));
                }
            }
        }
        safe_file::replace(&target, |file| {
            let mut written = 0;
            for part in content.chunks(64 * 1024) {
                at(Step::Writing(written))?;
                file.write_all(part)?;
                written += part.len() as u64;
            }
            Ok(())
        })?;
        Ok(None)
    }

    /// What makes it impossible to put a card in its place: a link there or on the way, which could
    /// lead out of the data folder, or something that is no file.
    fn in_the_way_of(&self, card: Card) -> Option<(bool, Why)> {
        let mut path = self.paths.data_dir().to_path_buf();
        let mut parts = card.rel.split('/').peekable();
        while let Some(part) = parts.next() {
            path.push(part);
            let is_card = parts.peek().is_none();
            match std::fs::symlink_metadata(&path) {
                Ok(m) if m.is_symlink() => return Some((false, Why::Link)),
                Ok(m) if m.is_dir() && is_card => return Some((true, Why::NotFile)),
                Ok(m) if m.is_dir() || (is_card && m.is_file()) => {}
                Ok(_) => return Some((false, Why::NotFile)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
                Err(_) => return Some((false, Why::Unreadable)),
            }
        }
        None
    }

    /// Copies the file in the place of a card into `backups`, under the time of the safety copy.
    /// A name in other case, which a Mac takes for the same, is made right: a file that replaces
    /// another one gets the old spelling, and then the next backup would not know the card.
    fn put_aside(
        &self,
        card: Card,
        target: &Path,
        safety: &Path,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> io::Result<CardKept> {
        let folder = target.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let mut name = None;
        for entry in std::fs::read_dir(folder)? {
            let found = entry?.file_name();
            if found == card.file() {
                name = Some(found);
                break;
            }
            if found.eq_ignore_ascii_case(card.file()) {
                name = Some(found);
            }
        }
        let name = name.ok_or(io::ErrorKind::NotFound)?;
        let old = folder.join(&name);

        let stem = safety.file_stem().unwrap_or_default().to_string_lossy();
        let time = stem.strip_prefix("before-restore-").unwrap_or(&stem);
        let backups = self.paths.data_dir().join("backups");
        std::fs::create_dir_all(&backups)?;
        let mut from = File::open(&old)?;
        let mut n = 1;
        let (kept, path, mut to) = loop {
            let number = match n {
                1 => String::new(),
                n => format!("-{n}"),
            };
            let kept = format!("before-restore-{time}{number}-{}", name.to_string_lossy());
            let path = backups.join(&kept);
            match File::options().write(true).create_new(true).open(&path) {
                Ok(file) => break (kept, path, file),
                Err(e) if std::fs::symlink_metadata(&path).is_err() => return Err(e),
                Err(_) => n += 1, // the name is taken
            }
        };
        let done = at(Step::Keeping)
            .and_then(|()| io::copy(&mut from, &mut to))
            .and_then(|_| safe_file::sync(&to))
            .and_then(|()| match name == card.file() {
                true => Ok(()),
                false => std::fs::rename(&old, target),
            });
        drop(to);
        if let Err(e) = done {
            // the old card is still in its place
            let _ = std::fs::remove_file(&path);
            return Err(e);
        }
        Ok(CardKept {
            console: card.console,
            file: card.file().to_string(),
            kept,
            show: path.to_string_lossy().into_owned(),
        })
    }

    /// A line in `logs/data.log`. A log that cannot be written stops nothing.
    fn log(&self, what: &str) {
        let now = httpdate::fmt_http_date(std::time::SystemTime::now());
        let _ = super::store::append_log(&self.paths, &format!("{now} backups: {what}\n"));
    }

    /// The files a backup holds, by their path in the data folder, and what it says it lacks.
    fn held_by(&self, zip: &Path) -> io::Result<(HashSet<String>, Vec<LeftOut>, usize)> {
        let mut zip = zip::ZipArchive::new(File::open(zip)?)?;
        let mut held = HashSet::new();
        for i in 0..zip.len() {
            let entry = zip.by_index(i)?;
            let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
            if let Some(rel) = name.strip_prefix("data/") {
                held.insert(rel.to_string());
            }
        }
        let (lacks, more) = missing_in(&mut zip);
        Ok((held, lacks, more))
    }

    /// The path in the data folder, with `/`.
    fn rel(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(self.paths.data_dir()).ok()?;
        let parts = rel.components().map(|c| c.as_os_str().to_string_lossy());
        Some(parts.collect::<Vec<_>>().join("/"))
    }

    /// Something has this name in the data folder, also a link that leads nowhere, or nobody can
    /// tell.
    fn is_there(&self, rel: &str) -> bool {
        !std::fs::symlink_metadata(self.paths.data_dir().join(rel))
            .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    }

    fn left_out(&self, rel: &str, folder: bool, why: Why) -> Option<LeftOut> {
        let show = self.is_there(rel).then(|| {
            let path = self.paths.data_dir().join(rel);
            path.to_string_lossy().into_owned()
        });
        LeftOut::new(rel, folder, why).map(|l| LeftOut { show, ..l })
    }

    /// The memory cards that are there, with the first good one read. Their folders are listed and
    /// the names compared: a Mac also answers to a name in other case, and then it is no card.
    fn cards(&self, at: &dyn Fn(Step) -> io::Result<()>) -> io::Result<Cards> {
        let mut cards = Cards::default();
        let mut good = Vec::new();
        for (console, folder) in CARD_FOLDERS {
            let path = self.paths.data_dir().join(folder);
            let on_the_way = path
                .ancestors()
                .take_while(|dir| *dir != self.paths.data_dir());
            let links: Vec<&Path> = on_the_way.filter(|dir| dir.is_symlink()).collect();
            let linked = !links.is_empty();
            let mut found = HashMap::new();
            let listed = std::fs::read_dir(&path).and_then(|all| {
                for entry in all {
                    let entry = entry?;
                    found.insert(entry.file_name(), entry);
                }
                Ok(())
            });
            let not_listed = match listed.map_err(|e| e.kind()) {
                Ok(()) => None,
                // behind a link that leads somewhere there may just be no cards
                Err(io::ErrorKind::NotFound) if links.iter().all(|link| link.exists()) => None,
                // not "away": to connect a drive would not help, a link to cards is not followed
                Err(_) if linked => Some(Why::Link),
                Err(io::ErrorKind::NotADirectory) => None,
                Err(_) => Some(Why::Unreadable),
            };
            if let Some(why) = not_listed {
                cards.left_out.extend(self.left_out(folder, true, why));
            }
            for card in CARDS.into_iter().filter(|card| card.console == console) {
                let Some(entry) = found.get(OsStr::new(card.file())) else {
                    continue;
                };
                let (folder, why) = match entry.metadata() {
                    _ if linked => (false, Why::Link),
                    Ok(m) if m.is_symlink() => (false, Why::Link),
                    Ok(m) if !m.is_file() => (m.is_dir(), Why::NotFile),
                    Ok(m) if !card.good_size(m.len()) => (false, Why::Size),
                    Ok(_) => {
                        good.push(card);
                        continue;
                    }
                    Err(e) if e.kind() == io::ErrorKind::NotFound => continue, // removed meanwhile
                    Err(_) => (false, Why::Unreadable),
                };
                cards.left_out.extend(self.left_out(card.rel, folder, why));
            }
        }
        cards.others = good.into_iter();
        cards.first = self.next_card(&mut cards, at)?;
        Ok(cards)
    }

    /// The next card that can be read and is whole; the ones before it are told.
    fn next_card(
        &self,
        cards: &mut Cards,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> io::Result<Option<(Card, Vec<u8>)>> {
        for card in cards.others.by_ref() {
            let path = self.paths.data_dir().join(card.rel);
            at(Step::Opening(&path))?;
            let mut content = Vec::new();
            let read = File::open(&path).and_then(|file| {
                at(Step::Reading(0))?;
                file.take(LARGEST_CARD + 1).read_to_end(&mut content)
            });
            let why = match read {
                Ok(size) if card.good_size(size as u64) => return Ok(Some((card, content))),
                Ok(_) => Why::Size,
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    if path.parent().is_some_and(Path::exists) {
                        continue; // removed since it was listed: nobody misses it
                    }
                    Why::Unreadable // its folder went meanwhile
                }
                Err(e) => {
                    log::warn!("not in the backup: {}: {e}", card.rel);
                    Why::Unreadable
                }
            };
            cards.left_out.extend(self.left_out(card.rel, false, why));
        }
        Ok(None)
    }

    /// What is in a covered place, in the order of the names. The place itself may be a link, as
    /// the app follows it; a link deeper could lead out of it, or in a circle.
    fn files_of(&self, place: &str) -> Vec<Found> {
        let data = self.paths.data_dir();
        let not_read = |rel: String, folder| Found::Other {
            rel,
            folder,
            why: Why::Unreadable,
        };
        let mut found = Vec::new();
        let mut folders = match std::fs::metadata(data.join(place)) {
            Ok(m) if m.is_dir() => vec![place.to_string()],
            Ok(m) if m.is_file() => return vec![Found::File(place.into())],
            Ok(_) => {
                let (rel, folder, why) = (place.into(), false, Why::NotFile);
                return vec![Found::Other { rel, folder, why }];
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => return found, // away
            Err(_) => return vec![not_read(place.into(), false)],
        };
        while let Some(folder) = folders.pop() {
            let mut entries = Vec::new();
            let listed = std::fs::read_dir(data.join(&folder)).and_then(|all| {
                for entry in all {
                    entries.push(entry?);
                }
                Ok(())
            });
            match listed {
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue, // removed meanwhile
                Err(_) => found.push(not_read(folder.clone(), true)),
                Ok(()) => {}
            }
            entries.sort_by_key(|e| e.file_name());
            let mut inner = Vec::new();
            for entry in entries {
                let name = entry.file_name().to_string_lossy().into_owned();
                let rel = format!("{folder}/{name}");
                let kind = match entry.file_type() {
                    Ok(kind) if kind.is_dir() => {
                        inner.push(rel);
                        continue;
                    }
                    kind => kind,
                };
                if left_on_purpose(&name) {
                    continue;
                }
                let why = match kind {
                    Ok(kind) if kind.is_file() => {
                        found.push(Found::File(rel));
                        continue;
                    }
                    Ok(kind) if kind.is_symlink() => Why::Link,
                    Ok(_) => Why::NotFile,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                    Err(_) => Why::Unreadable,
                };
                let folder = false;
                found.push(Found::Other { rel, folder, why });
            }
            folders.extend(inner.into_iter().rev());
        }
        found
    }
}

/// Files that no backup needs: the icons of programs are read again from the programs when missing;
/// a leftover of a killed save has the whole old file beside it, and a backup that is being
/// written is still such a file.
fn left_on_purpose(name: &str) -> bool {
    name.ends_with(".icon") || name.ends_with(".icon.tmp") || safe_file::is_tmp(name)
}

/// What a file written to `target` would replace or run into, if anything: whether that is a folder,
/// and why it is in no backup.
fn in_the_way(target: &Path, data: &Path) -> Option<(bool, Why)> {
    match std::fs::symlink_metadata(target) {
        Ok(m) if m.is_dir() => Some((true, Why::NotFile)),
        Ok(m) if m.is_symlink() => Some((false, Why::Link)),
        Ok(m) if m.is_file() => Some((false, Why::Unreadable)),
        Ok(_) => Some((false, Why::NotFile)),
        Err(e) if e.kind() != io::ErrorKind::NotFound => Some((false, Why::Unreadable)),
        // nothing, unless a folder above is a link that leads nowhere
        Err(_) => target
            .ancestors()
            .skip(1)
            .take_while(|dir| *dir != data)
            .find(|dir| std::fs::symlink_metadata(dir).is_ok())
            .filter(|dir| std::fs::metadata(dir).is_err())
            .map(|_| (false, Why::Away)),
    }
}

/// Tells whether two paths are the same file, whatever the spelling.
#[cfg(unix)]
fn identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path).ok()?;
    Some((m.dev(), m.ino()))
}

#[cfg(not(unix))]
fn identity(path: &Path) -> Option<std::path::PathBuf> {
    std::fs::canonicalize(path).ok()
}

/// The whole card in the `i`th entry of a backup; none when it is damaged in any way.
fn card_in(zip: &mut zip::ZipArchive<File>, i: usize, card: Card) -> Option<Vec<u8>> {
    let entry = zip.by_index(i).ok()?;
    let size = entry.size();
    if !card.good_size(size) {
        return None;
    }
    let mut content = Vec::new();
    // at its end the check sum is compared; one byte more than it says is enough to know
    let read = entry.take(size + 1).read_to_end(&mut content);
    let whole = read.is_ok_and(|read| read as u64 == size);
    whole.then_some(content)
}

/// What a backup says it lacks, and how many more: see [`read_missing_list`].
fn missing_in(zip: &mut zip::ZipArchive<File>) -> (Vec<LeftOut>, usize) {
    let entry = match zip.by_name(MISSING) {
        Err(zip::result::ZipError::FileNotFound) => return (Vec::new(), 0),
        entry => entry.map_err(io::Error::from),
    };
    let mut text = Vec::new();
    match entry.and_then(|e| e.take(LONGEST_LIST as u64 + 1).read_to_end(&mut text)) {
        Ok(_) => read_missing_list(&text),
        Err(_) => read_missing_list(b""),
    }
}

/// The memory cards for a new zip.
#[derive(Default)]
struct Cards {
    /// Read before the zip is begun: with it, the backup surely holds a card.
    first: Option<(Card, Vec<u8>)>,
    /// They look good, and are read one after the other when they are written.
    others: std::vec::IntoIter<Card>,
    left_out: Vec<LeftOut>,
}

/// What a covered place has, by its path in the data folder with `/`.
enum Found {
    File(String),
    /// It cannot go into a backup.
    Other {
        rel: String,
        folder: bool,
        why: Why,
    },
}

/// What a new zip holds, and what it does not.
#[derive(Default)]
struct Made {
    /// The name and the size of each file of the data folder.
    written: Vec<(String, u64)>,
    left_out: Vec<LeftOut>,
    left_out_more: usize,
    /// The size of [`MISSING`], when it is there.
    list: Option<u64>,
}

enum Added {
    All(u64),
    /// Removed since it was listed: nobody misses it.
    Gone,
    NotRead,
}

/// Puts one file into the zip, whole or not at all. An error is one of the zip.
fn add_file(
    zip: &mut zip::ZipWriter<&mut File>,
    path: &Path,
    rel: &str,
    at: &dyn Fn(Step) -> io::Result<()>,
) -> io::Result<Added> {
    at(Step::Opening(path))?;
    let mut src = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Added::Gone),
        Err(e) => {
            log::warn!("not in the backup: {rel}: {e}");
            return Ok(Added::NotRead);
        }
    };
    zip.start_file(
        format!("data/{rel}"),
        zip::write::SimpleFileOptions::default(),
    )?;
    let mut part = vec![0; 64 * 1024];
    let mut size = 0;
    loop {
        match at(Step::Reading(size)).and_then(|()| src.read(&mut part)) {
            Ok(0) => return Ok(Added::All(size)),
            Ok(n) => {
                size += n as u64;
                at(Step::Writing(size))?;
                zip.write_all(&part[..n])?;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => {
                log::warn!("not in the backup: {rel}: {e}");
                zip.abort_file()?;
                return Ok(Added::NotRead);
            }
        }
    }
}

/// The `n`th name, from 1 on, for a backup that is not complete, when `name` is taken: `x (not
/// complete).zip`, `x (not complete 2).zip`. A name that already ends so gets only the next number.
fn not_complete(name: &OsStr, n: u32) -> Option<OsString> {
    const WORDS: &str = " (not complete";
    let name = name.to_string_lossy();
    let (stem, zip) = match name
        .len()
        .checked_sub(4)
        .and_then(|i| name.split_at_checked(i))
    {
        Some((stem, end)) if end.eq_ignore_ascii_case(".zip") => (stem, end),
        _ => (&*name, ".zip"),
    };
    let said = || {
        let (stem, number) = stem.strip_suffix(')')?.rsplit_once(WORDS)?;
        match number.strip_prefix(' ') {
            Some(number) => Some((stem, number.parse::<u32>().ok()?.max(1))),
            None => number.is_empty().then_some((stem, 1)),
        }
    };
    let (stem, before) = said().unwrap_or((stem, 0));
    let number = match before.checked_add(n)? {
        1 => String::new(),
        n => format!(" {n}"),
    };
    let end = format!("{WORDS}{number}){zip}");
    let room = safe_file::LONGEST_NAME - end.len();
    Some(format!("{}{end}", safe_file::cut(stem, room)).into())
}

/// Reads the new zip back: it holds the manifest, the files that were written and the list of what
/// is missing, each with its name and size, and all of their bytes are right (the zip has a check sum of each).
fn check(file: &mut File, manifest: &str, made: &Made) -> io::Result<()> {
    let wrong = |what: String| Err(io::Error::new(io::ErrorKind::InvalidData, what));
    let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
    let list = made.list.map(|size| (MISSING.to_string(), size));
    if zip.len() != 1 + made.written.len() + usize::from(list.is_some()) {
        return wrong(format!("{} files in the zip", zip.len()));
    }
    let mut text = Vec::new();
    zip.by_index(0)?.read_to_end(&mut text)?;
    if text != manifest.as_bytes() {
        return wrong("another manifest".into());
    }
    for (i, (name, size)) in made.written.iter().chain(&list).enumerate() {
        let mut entry = zip.by_index(i + 1)?;
        // the end of the content is where the check sum is compared
        let read = io::copy(&mut entry, &mut io::sink())?;
        if entry.name()? != name.as_str() || entry.size() != *size || read != *size {
            return wrong(format!("{name} is not as it was written"));
        }
    }
    Ok(())
}

/// What the person is told about a backup that failed (screen spec of BACKUP-SYSTEM-1, 3b).
/// `older`: there was a backup of that name, and it is unchanged.
fn why_not(e: &io::Error, doing: Doing, dest: &Path, older: bool) -> String {
    let no_room = matches!(
        e.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded
    );
    // the file that has the name may not be written; another one could be made beside it
    let there = || match std::fs::symlink_metadata(dest) {
        Ok(_) => File::options().write(true).open(dest).err(),
        Err(_) => None,
    };
    let mut text = match doing {
        Doing::Checking => "The new backup could not be read back\n\
             It was not kept. Try again, or save it in another place."
            .to_string(),
        _ if no_room => {
            let beside = match older {
                true => "The new backup needs room beside the older one. ",
                false => "",
            };
            format!("{NO_ROOM}\n{beside}Free some space, or save it in another place.")
        }
        Doing::Opening => match there().map(|e| e.kind()) {
            Some(io::ErrorKind::PermissionDenied) => "The file you chose is read-only\n\
                 Vuretro did not replace it. Save under another name, or in another folder."
                .to_string(),
            None | Some(io::ErrorKind::ReadOnlyFilesystem) => {
                let beside = match older {
                    true => "It could not make a new file beside the older one. ",
                    false => "",
                };
                format!(
                    "Vuretro cannot save a backup in this folder\n{beside}Choose another folder."
                )
            }
            Some(_) => err("cannot create the backup file", e),
        },
        Doing::NothingRead => format!(
            "{NOTHING_READ}\nCheck that the Vuretro data folder can be opened, then back up again."
        ),
        Doing::Naming => err("cannot create the backup file", e),
        Doing::Writing => e.to_string(),
    };
    if older {
        text += "\nYour older backup is unchanged.";
    }
    text
}

impl Archive for ZipBackup {
    fn create_backup(
        &self,
        dest: &Path,
        includes: &[&str],
        cards: bool,
        app_version: &str,
        created: u64,
    ) -> Result<BackupSummary, String> {
        self.create(dest, includes, cards, app_version, created, &|_| Ok(()))
    }

    fn inspect_backup(&self, src: &Path) -> Result<BackupContents, String> {
        let file = File::open(src).map_err(|e| err("cannot open the file", e))?;
        let mut zip = zip::ZipArchive::new(file)
            .map_err(|_| "this is not a Vuretro backup (not a zip file)".to_string())?;
        let mut entry = zip
            .by_name(MANIFEST)
            .map_err(|_| "this zip is not a Vuretro backup (no manifest)".to_string())?;
        let mut text = String::new();
        entry
            .by_ref()
            .take(64 * 1024)
            .read_to_string(&mut text)
            .map_err(|e| err("cannot read the manifest", e))?;
        let manifest = serde_json::from_str(&text)
            .map_err(|_| "the backup manifest is damaged".to_string())?;
        drop(entry);
        let (missing, missing_more) = missing_in(&mut zip);
        let mut cards: Vec<Console> = Vec::new();
        for card in CARDS {
            let good = zip
                .by_name(&format!("data/{}", card.rel))
                .is_ok_and(|entry| entry.is_file() && card.good_size(entry.size()));
            if good && !cards.contains(&card.console) {
                cards.push(card.console);
            }
        }
        Ok(BackupContents {
            manifest,
            cards,
            missing,
            missing_more,
        })
    }

    fn restore_backup(&self, src: &Path, safety: &Path) -> Result<BackupSummary, RestoreFailed> {
        self.restore(src, safety, &|_| Ok(()))
    }

    fn write_text(&self, dest: &Path, text: &str) -> Result<(), String> {
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir).map_err(|e| err("cannot create the folder", e))?;
        }
        std::fs::write(dest, text).map_err(|e| err("cannot write the file", e))
    }
}

#[cfg(test)]
mod cards;
#[cfg(test)]
mod incomplete;
#[cfg(test)]
mod restore_cards;

#[cfg(test)]
impl ZipBackup {
    /// As the app does it: with a copy of what is there now.
    fn restore_after_copy(&self, src: &Path) -> Result<BackupSummary, String> {
        let dir = tempfile::tempdir().unwrap();
        let copy = dir.path().join("copy.zip");
        self.create_backup(&copy, vuretro_core::backup::ALLOWED, true, "1", 1)?;
        self.restore_backup(src, &copy).map_err(|e| e.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(dir: &Path) {
        for (p, body) in [
            ("settings.json", "{}"),
            ("library.json", "{\"a\":1}"),
            ("config/controls.json", "c"),
            ("config/controls/games/Zelda.json", "z"),
            ("saves/zelda.srm", "sram"),
            ("covers/zelda.png", "pic"),
            ("roms/snes/zelda.sfc", "ROM"),
            ("system/neogeo.zip", "BIOS"),
            ("cores/x.dylib", "core"),
        ] {
            let f = dir.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, body).unwrap();
        }
    }

    fn names(zip: &Path) -> Vec<String> {
        let mut z = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
        let mut v: Vec<String> = (0..z.len())
            .map(|i| z.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn a_backup_holds_what_was_chosen_and_never_roms_bios_or_cores() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data");
        data(&src);
        let b = ZipBackup::new(Paths::new(&src));
        let dest = dir.path().join("out/b.zip");
        let s = b
            .create_backup(
                &dest,
                &["settings.json", "library.json", "config", "saves"],
                true,
                "9.9",
                123,
            )
            .unwrap();
        assert_eq!(s.files, 5);
        assert_eq!(
            names(&dest),
            [
                "data/config/controls.json",
                "data/config/controls/games/Zelda.json",
                "data/library.json",
                "data/saves/zelda.srm",
                "data/settings.json",
                "manifest.json",
            ]
        );
        let m = b.inspect_backup(&dest).unwrap().manifest;
        assert_eq!(
            (m.format, m.app_version.as_str(), m.created),
            (1, "9.9", 123)
        );
    }

    /// The tile icons of Windows games can be read again from the programs: not worth the room.
    #[test]
    fn a_backup_with_covers_leaves_out_the_program_icons() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data");
        data(&src);
        for f in ["covers/Game.pcgame.icon", "covers/Game.pcgame.icon.tmp"] {
            std::fs::write(src.join(f), b"png").unwrap();
        }
        let dest = dir.path().join("b.zip");
        ZipBackup::new(Paths::new(&src))
            .create_backup(&dest, &["covers"], true, "1", 1)
            .unwrap();
        assert_eq!(names(&dest), ["data/covers/zelda.png", "manifest.json"]);
    }

    // DATA-SAFE-SAVES-1, B14 (03c)
    #[test]
    fn a_backup_carries_a_save_with_its_earlier_copies_and_no_leftover_of_a_killed_save() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a");
        data(&src);
        let saves = [
            ("saves/zelda.srm.bak", "one"),
            ("saves/zelda.srm.bak2", "two"),
            ("saves/zelda.stateauto", "state"),
            ("saves/.my.12-3.tmpx", "mine"), // not one of ours
        ];
        for (name, body) in saves {
            std::fs::write(src.join(name), body).unwrap();
        }
        for left in ["saves/.zelda.srm.12-3.tmp", "saves/.zelda.state1.9-1.tmp"] {
            std::fs::write(src.join(left), "ha").unwrap();
        }
        let dest = dir.path().join("b.zip");
        ZipBackup::new(Paths::new(&src))
            .create_backup(&dest, &["saves"], true, "1", 1)
            .unwrap();
        let fresh = dir.path().join("fresh");
        let s = ZipBackup::new(Paths::new(&fresh))
            .restore_after_copy(&dest)
            .unwrap();
        assert_eq!(s.files, 5, "{:?}", names(&dest));
        for (name, body) in saves.into_iter().chain([("saves/zelda.srm", "sram")]) {
            assert_eq!(std::fs::read_to_string(fresh.join(name)).unwrap(), body);
        }
    }

    #[test]
    fn restoring_into_another_data_folder_brings_the_files_back() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a");
        data(&src);
        let dest = dir.path().join("b.zip");
        ZipBackup::new(Paths::new(&src))
            .create_backup(
                &dest,
                &["settings.json", "config", "saves", "covers"],
                true,
                "1",
                1,
            )
            .unwrap();

        let fresh = dir.path().join("fresh");
        let s = ZipBackup::new(Paths::new(&fresh))
            .restore_after_copy(&dest)
            .unwrap();
        assert_eq!(s.files, 5);
        assert_eq!(
            std::fs::read_to_string(fresh.join("saves/zelda.srm")).unwrap(),
            "sram"
        );
        assert_eq!(
            std::fs::read_to_string(fresh.join("config/controls/games/Zelda.json")).unwrap(),
            "z"
        );
        assert!(!fresh.join("roms").exists());
    }

    #[test]
    fn a_hostile_zip_cannot_write_outside_the_data_folder_or_plant_roms() {
        let dir = tempfile::tempdir().unwrap();
        let evil = dir.path().join("evil.zip");
        {
            let mut z = zip::ZipWriter::new(File::create(&evil).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            for name in [
                "manifest.json",
                "data/settings.json",
                "data/../escaped.txt",
                "../escaped2.txt",
                "/abs.txt",
                "data/roms/planted.zip",
                "data/config/../../escaped3.txt",
            ] {
                z.start_file(name, o).unwrap();
                z.write_all(b"x").unwrap();
            }
            z.finish().unwrap();
        }
        let fresh = dir.path().join("fresh");
        let s = ZipBackup::new(Paths::new(&fresh))
            .restore_after_copy(&evil)
            .unwrap();
        assert_eq!(s.files, 1, "only data/settings.json is safe");
        assert!(fresh.join("settings.json").exists());
        for p in [
            "escaped.txt",
            "escaped2.txt",
            "abs.txt",
            "escaped3.txt",
            "roms",
        ] {
            assert!(
                !dir.path().join(p).exists() && !fresh.join(p).exists(),
                "{p}"
            );
        }
    }

    #[test]
    fn files_that_are_not_backups_are_refused_politely() {
        let dir = tempfile::tempdir().unwrap();
        let b = ZipBackup::new(Paths::new(dir.path().join("d")));
        let txt = dir.path().join("a.txt");
        std::fs::write(&txt, "hello").unwrap();
        assert!(b
            .inspect_backup(&txt)
            .unwrap_err()
            .contains("not a Vuretro backup"));
        let plain = dir.path().join("plain.zip");
        {
            let mut z = zip::ZipWriter::new(File::create(&plain).unwrap());
            z.start_file("x.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            z.finish().unwrap();
        }
        assert!(b
            .inspect_backup(&plain)
            .unwrap_err()
            .contains("no manifest"));
        assert!(b.inspect_backup(&dir.path().join("missing.zip")).is_err());
    }

    #[test]
    fn a_failed_backup_leaves_no_half_written_file() {
        let dir = tempfile::tempdir().unwrap();
        let b = ZipBackup::new(Paths::new(dir.path().join("d")));
        // a directory where the file should go makes the create fail up front
        let dest = dir.path().join("blocked");
        std::fs::create_dir_all(&dest).unwrap();
        assert!(b
            .create_backup(&dest, &["settings.json"], true, "1", 1)
            .is_err());
        assert!(dest.is_dir());
    }

    /// BACKUP-OVERWRITE-1: a new backup never harms the older one. The names O1 to O8 are those of
    /// docs/03-design/BACKUP-SYSTEM-1/tech-design.md, section 7.
    mod over_an_older_one {
        use super::*;
        use std::io::Seek;
        use std::path::PathBuf;

        const ALL: [&str; 4] = ["settings.json", "library.json", "config", "saves"];
        const OLD: &[u8] = b"the older backup";

        struct Bed {
            dir: tempfile::TempDir,
            backup: ZipBackup,
        }
        impl Bed {
            fn new() -> Bed {
                let dir = tempfile::tempdir().unwrap();
                let src = dir.path().join("data");
                data(&src);
                std::fs::create_dir(dir.path().join("out")).unwrap();
                let backup = ZipBackup::new(Paths::new(&src));
                Bed { dir, backup }
            }
            fn with_older() -> Bed {
                let b = Bed::new();
                std::fs::write(b.dest(), OLD).unwrap();
                b
            }
            fn at(&self, name: &str) -> PathBuf {
                self.dir.path().join(name)
            }
            fn dest(&self) -> PathBuf {
                self.at("out/b.zip")
            }
            fn make(&self) -> Result<BackupSummary, String> {
                self.backup.create_backup(&self.dest(), &ALL, true, "1", 1)
            }
            /// The only file in the folder is the older one, as it was.
            #[track_caller]
            fn older_is_whole(&self) {
                assert_eq!(files_in(&self.at("out")), ["b.zip"]);
                assert_eq!(std::fs::read(self.dest()).unwrap(), OLD);
            }
        }

        fn files_in(dir: &Path) -> Vec<String> {
            let mut v: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            v.sort();
            v
        }

        fn rewrite(file: &mut File, bytes: &[u8]) -> io::Result<()> {
            file.set_len(0)?;
            file.rewind()?;
            file.write_all(bytes)
        }

        const UNCHANGED: &str = "Your older backup is unchanged.";
        /// Screen spec, 3b: the lines of a failure, with an older backup of that name and without.
        const FULL: [&str; 2] = [
            "Not enough room for the backup\nThe new backup needs room beside the older one. Free some space, or save it in another place.\nYour older backup is unchanged.",
            "Not enough room for the backup\nFree some space, or save it in another place.",
        ];
        const FOLDER: [&str; 2] = [
            "Vuretro cannot save a backup in this folder\nIt could not make a new file beside the older one. Choose another folder.\nYour older backup is unchanged.",
            "Vuretro cannot save a backup in this folder\nChoose another folder.",
        ];
        const NOT_READ: [&str; 2] = [
            "The new backup could not be read back\nIt was not kept. Try again, or save it in another place.\nYour older backup is unchanged.",
            "The new backup could not be read back\nIt was not kept. Try again, or save it in another place.",
        ];

        #[cfg(unix)]
        fn chmod(path: &Path, mode: u32) {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
        }

        /// O1, O6, O10: 09a, 09f
        #[cfg(unix)]
        #[test]
        fn an_error_after_a_file_that_cannot_be_read_fails_the_new_backup_only() {
            for older in [true, false] {
                let b = if older { Bed::with_older() } else { Bed::new() };
                let save = b.at("data/saves/zelda.srm");
                chmod(&save, 0o000);
                if File::open(&save).is_ok() {
                    return; // root reads everything
                }
                // such a file is left out (09a, 10a); the new file fails later
                let fails = |now: Step| match now {
                    Step::Written(_) => Err(io::Error::other("made up")),
                    _ => Ok(()),
                };
                let made = b.backup.create(&b.dest(), &ALL, true, "1", 1, &fails);
                let e = made.unwrap_err();
                assert!(e.starts_with("made up"), "{e}");
                assert_eq!(e.ends_with(&format!("\n{UNCHANGED}")), older, "{e}");
                assert_eq!(e.contains("older"), older, "{e}");
                if older {
                    b.older_is_whole();
                } else {
                    assert!(files_in(&b.at("out")).is_empty());
                }
            }
        }

        /// O2, O6, O10: 09a, 09f
        #[test]
        fn a_disk_that_fills_up_fails_the_new_backup_only() {
            for older in [true, false] {
                for at_the_end in [false, true] {
                    let b = if older { Bed::with_older() } else { Bed::new() };
                    let full = |now: Step| match now {
                        Step::Added if at_the_end => Ok(()),
                        _ => Err(io::ErrorKind::StorageFull.into()),
                    };
                    let e = b
                        .backup
                        .create(&b.dest(), &ALL, true, "1", 1, &full)
                        .unwrap_err();
                    assert_eq!(e, FULL[usize::from(!older)]);
                    if older {
                        b.older_is_whole();
                    } else {
                        assert!(files_in(&b.at("out")).is_empty());
                    }
                }
            }
        }

        /// O3, O10: 09b, 09f
        #[cfg(unix)]
        #[test]
        fn a_folder_that_takes_no_second_file_is_refused() {
            for older in [true, false] {
                let b = if older { Bed::with_older() } else { Bed::new() };
                chmod(&b.at("out"), 0o555);
                let root = File::create(b.at("out/try")).is_ok();
                let made = b.make();
                chmod(&b.at("out"), 0o755);
                if root {
                    return; // root writes everywhere
                }
                assert_eq!(made.unwrap_err(), FOLDER[usize::from(!older)]);
                if older {
                    b.older_is_whole();
                } else {
                    assert!(files_in(&b.at("out")).is_empty());
                }
            }
        }

        /// O4, O10: 09c, 09f. Every byte counts: the content of a file, a name, the list at the end.
        #[test]
        fn a_new_backup_that_cannot_be_read_back_whole_does_not_take_the_name() {
            let good = Bed::new();
            good.make().unwrap();
            let bytes = std::fs::read(good.dest()).unwrap();
            let find = |what: &[u8]| bytes.windows(what.len()).position(|w| w == what).unwrap();
            let last_name = bytes.len() - 30;
            // the packed content comes after the name of the entry
            let content = find(b"data/saves/zelda.srm") + b"data/saves/zelda.srm".len() + 1;
            type Spoil<'a> = &'a dyn Fn(&mut Vec<u8>);
            let spoils: [Spoil; 6] = [
                &|z| z[content] ^= 0xFF,
                &|z| z[last_name] ^= 0xFF,
                &|z| z.truncate(z.len() / 2),
                &|z| z.clear(),
                &|z| z[find(b"manifest.json") + 14] ^= 0xFF,
                &|z| z.truncate(z.len() - 1),
            ];
            for (n, spoil) in spoils.iter().enumerate() {
                for older in [true, false] {
                    let b = if older { Bed::with_older() } else { Bed::new() };
                    let spoilt = |now: Step| {
                        if let Step::Written(file) = now {
                            let mut zip = Vec::new();
                            file.rewind()?;
                            file.read_to_end(&mut zip)?;
                            spoil(&mut zip);
                            rewrite(file, &zip)?;
                        }
                        Ok(())
                    };
                    let made = b.backup.create(&b.dest(), &ALL, true, "1", 1, &spoilt);
                    let e = made.expect_err(&format!("spoil {n}"));
                    assert_eq!(e, NOT_READ[usize::from(!older)], "spoil {n}");
                    if older {
                        b.older_is_whole();
                    } else {
                        assert!(files_in(&b.at("out")).is_empty());
                    }
                }
            }
        }

        /// O4: a zip that is whole, but is not the one that was to be written.
        #[test]
        fn a_new_backup_with_other_files_does_not_take_the_name() {
            let other = |change: &dyn Fn(&Path)| {
                let b = Bed::new();
                change(&b.at("data"));
                b.make().unwrap();
                std::fs::read(b.dest()).unwrap()
            };
            let others = [
                other(&|d| std::fs::remove_file(d.join("saves/zelda.srm")).unwrap()),
                other(&|d| std::fs::write(d.join("saves/more.srm"), "x").unwrap()),
                other(&|d| {
                    std::fs::rename(d.join("saves/zelda.srm"), d.join("saves/zeldb.srm")).unwrap()
                }),
                other(&|d| std::fs::write(d.join("saves/zelda.srm"), "longer").unwrap()),
            ];
            // one file more at the end, which only the number of files shows
            let mut more = zip::ZipWriter::new_append(io::Cursor::new(other(&|_| ()))).unwrap();
            more.start_file("data/saves/z", zip::write::SimpleFileOptions::default())
                .unwrap();
            let more = more.finish().unwrap().into_inner();
            for (n, zip) in others.iter().chain([&more]).enumerate() {
                let b = Bed::with_older();
                let swap = |now: Step| match now {
                    Step::Written(file) => rewrite(file, zip),
                    _ => Ok(()),
                };
                let made = b.backup.create(&b.dest(), &ALL, true, "1", 1, &swap);
                assert_eq!(made.unwrap_err(), NOT_READ[0], "zip {n}");
                b.older_is_whole();
            }
        }

        /// O5: 09d
        #[test]
        fn a_whole_new_backup_takes_the_place_of_the_older_one() {
            let b = Bed::with_older();
            #[cfg(unix)]
            chmod(&b.dest(), 0o600);
            // names and contents that a zip may keep in another way
            let odd = ["saves/Pokémon 日本 [!].srm", "saves/empty.srm", "saves/.x"];
            for name in odd {
                std::fs::write(b.at("data").join(name), "").unwrap();
            }
            #[cfg(unix)]
            std::fs::write(b.at(r"data/saves/back\slash.srm"), "b").unwrap();
            let big: Vec<u8> = (0..3_000_000u32)
                .map(|i| (i.wrapping_mul(i) >> 7) as u8)
                .collect();
            std::fs::write(b.at("data/saves/big.state1"), &big).unwrap();
            // nothing has the name before the new one is whole
            let look = |_: Step| {
                assert_eq!(std::fs::read(b.dest())?, OLD);
                Ok(())
            };
            let s = b
                .backup
                .create(&b.dest(), &ALL, true, "1", 1, &look)
                .unwrap();
            assert_eq!(files_in(&b.at("out")), ["b.zip"]);
            let mut zip = zip::ZipArchive::new(File::open(b.dest()).unwrap()).unwrap();
            assert_eq!(zip.len(), s.files + 1);
            for i in 0..zip.len() {
                let mut entry = zip.by_index(i).unwrap();
                let name = entry.name().unwrap().into_owned();
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes).unwrap();
                if name != MANIFEST {
                    assert_eq!(bytes, std::fs::read(b.at(&name)).unwrap(), "{name}");
                }
            }
            assert_eq!(
                b.backup.inspect_backup(&b.dest()).unwrap().manifest.created,
                1
            );
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::metadata(b.dest()).unwrap().permissions().mode();
                assert_eq!(mode & 0o777, 0o600);
            }
        }

        /// O9, section 2 and 09b: a read-only file, a folder, a link. A file is told by its own
        /// words (screen spec, 3c), because another one could be made in that folder.
        #[cfg(unix)]
        #[test]
        fn what_has_the_chosen_name_is_replaced_only_when_it_may_be() {
            let b = Bed::with_older();
            chmod(&b.dest(), 0o444);
            if File::options().write(true).open(b.dest()).is_err() {
                let e = b.make().unwrap_err();
                assert_eq!(e, format!("The file you chose is read-only\nVuretro did not replace it. Save under another name, or in another folder.\n{UNCHANGED}"));
                b.older_is_whole();
            }

            let b = Bed::new();
            std::fs::create_dir(b.dest()).unwrap();
            let e = b.make().unwrap_err();
            assert!(!e.contains("older backup"), "{e}");
            assert!(b.dest().is_dir());
            assert_eq!(files_in(&b.at("out")), ["b.zip"]);

            let b = Bed::new();
            std::fs::write(b.at("real.zip"), OLD).unwrap();
            std::os::unix::fs::symlink("../real.zip", b.dest()).unwrap();
            b.make().unwrap();
            assert!(b.dest().is_symlink());
            assert_eq!(names(&b.at("real.zip")).len(), 6);
        }

        /// Section 2: the backup is saved inside a folder that is backed up.
        #[test]
        fn a_backup_in_a_folder_that_is_backed_up_does_not_hold_itself_or_the_older_one() {
            let b = Bed::new();
            let mut places = vec![b.at("data/saves/b.zip")];
            #[cfg(unix)]
            {
                // the same folder by another way
                std::os::unix::fs::symlink("data", b.at("way")).unwrap();
                places.push(b.at("way/saves/b.zip"));
            }
            for dest in places {
                std::fs::write(b.at("data/saves/b.zip"), OLD).unwrap();
                let s = b.backup.create_backup(&dest, &ALL, true, "1", 1).unwrap();
                assert_eq!(s.files, 5, "{:?}", names(&dest));
                assert!(!names(&dest).iter().any(|n| n.contains("b.zip")));
            }
        }

        /// Section 2: what a stopped backup left goes a day later, and only that.
        #[test]
        fn a_leftover_of_a_stopped_backup_is_swept() {
            let b = Bed::with_older();
            for (name, hours) in [(".b.zip.12-3.tmp", 25), (".b.zip.12-4.tmp", 1)] {
                let f = File::create(b.at("out").join(name)).unwrap();
                let age = std::time::Duration::from_secs(hours * 3600);
                f.set_modified(std::time::SystemTime::now() - age).unwrap();
            }
            b.make().unwrap();
            assert_eq!(files_in(&b.at("out")), [".b.zip.12-4.tmp", "b.zip"]);
        }

        /// The budget of the design, section 7.
        #[test]
        #[ignore = "measures time with 500 MB; run it by name, in a release build"]
        fn what_a_backup_costs() {
            let b = Bed::new();
            let mut x = 1u64;
            for n in 0..50 {
                let mut bytes = Vec::with_capacity(10 << 20);
                while bytes.len() < 10 << 20 {
                    x = x
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    // half of it can be packed
                    bytes.extend_from_slice(&((x >> 32) as u32).to_le_bytes());
                    bytes.extend_from_slice(&[0; 4]);
                }
                std::fs::write(b.at(&format!("data/saves/{n}.state1")), bytes).unwrap();
            }
            for _ in 0..3 {
                let start = std::time::Instant::now();
                b.make().unwrap();
                println!("500 MB of saves: {:?}", start.elapsed());
            }
        }
    }
}
