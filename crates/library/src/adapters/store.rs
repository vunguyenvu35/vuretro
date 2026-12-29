use super::data_health::{self, DataHealth, DataNotices, Notices, StartKind, Why};
use super::lenient::{self, Found};
use super::storage;
use crate::safe_file;
use serde::Serialize;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;
use vuretro_controls::{macros, macros::MacroConfig, ControlsConfig};
use vuretro_core::model::{GameMeta, Settings, SlotInfo, SAVE_SLOTS};
use vuretro_core::paths::Paths;
use vuretro_core::ports::Store;
use vuretro_settings::scoped::Overrides;
use vuretro_settings::GameSettings;

/// Keeps the app's data as JSON files (and preview images) under the data folder.
pub struct JsonStore {
    paths: Paths,
    data: Arc<DataFiles>,
}

/// The library and the settings file: shared by the store and its [`DataHealth`].
pub(super) struct DataFiles {
    paths: Paths,
    /// Loads and saves of the library and the settings follow one another (R13).
    files: Mutex<Files>,
    listener: Mutex<Option<Listener>>,
}

type Listener = Arc<dyn Fn(&DataNotices) + Send + Sync>;

/// What is known about the two files between a load and the next save.
#[derive(Default)]
struct Files {
    settings: State,
    library: State,
    /// What the last failed save should have written, until a save works or a load puts something
    /// else in its place: a restored file must not get the old values back.
    waiting_settings: Option<Settings>,
    waiting_library: Option<Library>,
    notices: Notices,
    /// The linked folder that the settings file named when it was last read or written.
    linked: Option<String>,
    /// The linked folder may be lost, and the game folders are not marked yet (R14).
    marks_due: bool,
    /// The linked folder of the last save of the settings that failed, when the file names another
    /// one or none (R16).
    unsaved_link: Option<String>,
    /// The note about it is on the disk.
    noted: bool,
    /// `data.log` has a line that the note could not be made.
    note_failure_told: bool,
    /// Lines that `data.log` could not take, for example because the disk is full.
    unlogged: Vec<String>,
}

type Library = HashMap<String, GameMeta>;

/// Whether a save may write over the file.
#[derive(Default, Clone, Copy)]
enum State {
    /// Not looked at by this store.
    #[default]
    NotLoaded,
    /// Understood or copied, or written by us.
    Clean,
    /// Not understood, and there is no copy of it yet: no copy, no save (R4).
    CopyDue { newer: bool },
    /// What is in memory is not what is in the file, if there is one: it could not be read, or it
    /// was not there when we looked. No save until a load works or nothing is there (R6).
    Unreadable(io::ErrorKind),
}

/// How much of a file was understood.
#[derive(Clone, Copy, PartialEq)]
enum Read {
    Whole,
    /// All but fields that this version does not know.
    Newer,
    /// Damaged, unreadable or missing.
    Lost,
}

/// One of the two files that are read part by part and never written over without a copy.
trait DataFile: Serialize + Default + Clone {
    /// The first part of the names of its copies.
    const STEM: &'static str;
    const FILE: data_health::DataFile;
    fn path(paths: &Paths) -> PathBuf;
    fn state(files: &mut Files) -> &mut State;
    fn waiting(files: &mut Files) -> &mut Option<Self>;
    /// `None`: nothing of it can be used.
    fn read(raw: &Value) -> (Option<Self>, Found);
    /// The library: how many of its entries lost something. `replaced`: some byte was not valid.
    fn damaged_games(_raw: &Value, _replaced: bool) -> Option<usize> {
        None
    }
    /// After each look at the file: `self` is what the app goes on with. An error: the game folders
    /// could not be marked.
    fn looked(&self, _read: Read, _files: &mut Files, _paths: &Paths) -> io::Result<()> {
        Ok(())
    }
    /// What must be done before the file is written over; an error stops the save.
    fn before_write(&self, _files: &mut Files, _paths: &Paths) -> io::Result<()> {
        Ok(())
    }
    fn written(&self, _files: &mut Files, _paths: &Paths) {}
    /// A save of it failed.
    fn not_written(&self, _files: &mut Files) {}
}

impl DataFile for Settings {
    const STEM: &'static str = "settings";
    const FILE: data_health::DataFile = data_health::DataFile::Settings;
    fn path(paths: &Paths) -> PathBuf {
        paths.settings_file()
    }
    fn state(files: &mut Files) -> &mut State {
        &mut files.settings
    }
    fn waiting(files: &mut Files) -> &mut Option<Self> {
        &mut files.waiting_settings
    }
    fn read(raw: &Value) -> (Option<Self>, Found) {
        lenient::read(raw)
    }
    fn looked(&self, read: Read, files: &mut Files, paths: &Paths) -> io::Result<()> {
        let before = std::mem::replace(&mut files.linked, linked(self));
        let unlinked = before.is_some() && before != files.linked;
        files.noted = storage::link_is_unsaved(paths);
        let link_lost = files.noted || files.unsaved_link.is_some();
        if unlinked || link_lost || known_link(self, read).is_none() {
            files.marks_due = true;
        }
        // now, because a restored file is good and may never be saved; when it fails, the next
        // save tries again, and does not write without the marks
        self.before_write(files, paths)?;
        files.forget_unsaved_link(paths);
        Ok(())
    }
    fn before_write(&self, files: &mut Files, paths: &Paths) -> io::Result<()> {
        let unlinked = files.linked.is_some() && files.linked != linked(self);
        // the games of a link that was never saved, and that this save does not name
        let lost = files.unsaved_link.is_some() && files.unsaved_link != linked(self);
        if unlinked || lost || files.marks_due {
            storage::protect_all(paths)?;
            files.marks_due = false;
        }
        Ok(())
    }
    fn written(&self, files: &mut Files, paths: &Paths) {
        files.linked = linked(self);
        files.forget_unsaved_link(paths);
    }
    fn not_written(&self, files: &mut Files) {
        let link = linked(self);
        if link.is_none() || link == files.linked {
            return; // an earlier link that waits keeps its note
        }
        if files.unsaved_link.is_some() && files.unsaved_link != link {
            files.marks_due = true;
        }
        files.unsaved_link = link;
    }
}

impl Files {
    /// The link is saved, or the game folders are marked.
    fn forget_unsaved_link(&mut self, paths: &Paths) {
        if self.noted || self.unsaved_link.is_some() {
            self.noted = !storage::remove_unsaved_link_note(paths);
        }
        self.unsaved_link = None;
        self.note_failure_told = false;
    }
}

fn linked(settings: &Settings) -> Option<String> {
    settings.rom_dir.clone().filter(|d| !d.is_empty())
}

/// The linked folder, when a file read like this says it for certain. `None`: there may be one that
/// we cannot read. A newer version may keep it under another name (Q-08).
fn known_link(settings: &Settings, read: Read) -> Option<Option<String>> {
    match (read, linked(settings)) {
        (Read::Whole, link) => Some(link),
        (Read::Newer, Some(link)) => Some(Some(link)),
        _ => None,
    }
}

/// The linked folder that the settings file on the disk names, as [`known_link`] says. Only reads.
pub(super) fn linked_folder_on_disk(paths: &Paths) -> Option<Option<String>> {
    linked_folder_in(&std::fs::read(paths.settings_file()).ok()?)
}

fn linked_folder_in(settings_file: &[u8]) -> Option<Option<String>> {
    let Parsed { value, found, .. } = parse::<Settings>(settings_file);
    let read = how_read(&value, found);
    known_link(&value?, read)
}

/// Before the settings file is replaced by one with these bytes, as a restore does: marks the game
/// folders, unless no folder is linked now or the new file names the same one. An error: they are
/// not all marked, and the file must stay.
pub(super) fn protect_before_new_settings(paths: &Paths, new: &[u8]) -> io::Result<()> {
    match linked_folder_on_disk(paths) {
        Some(None) => Ok(()),
        now if now.is_some() && now == linked_folder_in(new) => Ok(()),
        _ => storage::protect_all(paths),
    }
}

fn how_read<T>(value: &Option<T>, found: Found) -> Read {
    match value {
        Some(_) if found == Found::default() => Read::Whole,
        Some(_) if found.bad == 0 => Read::Newer,
        _ => Read::Lost,
    }
}

impl DataFile for Library {
    const STEM: &'static str = "library";
    const FILE: data_health::DataFile = data_health::DataFile::Library;
    fn path(paths: &Paths) -> PathBuf {
        paths.library_file()
    }
    fn state(files: &mut Files) -> &mut State {
        &mut files.library
    }
    fn waiting(files: &mut Files) -> &mut Option<Self> {
        &mut files.waiting_library
    }
    fn read(raw: &Value) -> (Option<Self>, Found) {
        let mut all = Found::default();
        let Some(entries) = raw.as_object() else {
            return (None, all);
        };
        let mut games = HashMap::with_capacity(entries.len());
        for (path, entry) in entries {
            let (game, found) = lenient::read(entry);
            all.bad += found.bad;
            all.unknown += found.unknown;
            games.extend(game.map(|g| (path.clone(), g)));
        }
        (Some(games), all)
    }
    fn damaged_games(raw: &Value, replaced: bool) -> Option<usize> {
        let mark = char::REPLACEMENT_CHARACTER;
        let damaged = |(path, entry): &(&String, &Value)| {
            lenient::read::<GameMeta>(entry).1.bad > 0
                || (replaced && (path.contains(mark) || entry.to_string().contains(mark)))
        };
        Some(raw.as_object()?.iter().filter(damaged).count())
    }
}

/// `logs/data.log` is emptied before the next line when it is larger than this.
const LOG_LIMIT: u64 = 256 * 1024;
/// So many lines wait at most for a log that cannot be written.
const UNLOGGED_LIMIT: usize = 8;

impl JsonStore {
    pub fn new(paths: Paths) -> Self {
        let data = Arc::new(DataFiles {
            paths: paths.clone(),
            files: Mutex::default(),
            listener: Mutex::default(),
        });
        JsonStore { paths, data }
    }

    /// What the person must be told about these files, and the last try to save them.
    pub fn health(&self) -> DataHealth {
        DataHealth(self.data.clone())
    }

    /// See [`DataFiles::save_with`].
    #[cfg(test)]
    #[allow(private_bounds)] // the tests beside this file only call it
    pub(super) fn save_with<T: DataFile>(
        &self,
        value: &T,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) {
        self.data.save_with(value, write);
    }
}

impl DataFiles {
    fn files(&self) -> MutexGuard<'_, Files> {
        // a lock that a panic left behind is taken over: a save must not stop the app
        self.files.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn notices(&self) -> DataNotices {
        self.files().notices.now.clone()
    }

    pub(super) fn on_change(&self, f: Listener) {
        *self.listener.lock().unwrap_or_else(|e| e.into_inner()) = Some(f);
    }

    /// Does `work` under the lock. When that changed the notices, the listener is told after the
    /// lock is released, so it may ask for them.
    fn with_files<R>(&self, work: impl FnOnce(&mut Files) -> R) -> R {
        let mut files = self.files();
        let before = files.notices.now.clone();
        let result = work(&mut files);
        let changed = files.notices.now != before;
        let now = changed.then(|| {
            files.notices.now.seq += 1;
            files.notices.now.clone()
        });
        drop(files);
        if let Some(now) = now {
            // a copy: this lock is not held either while it runs
            let listener = (self.listener.lock())
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            if let Some(tell) = listener {
                tell(&now);
            }
        }
        result
    }

    fn load<T: DataFile>(&self) -> T {
        self.with_files(|files| self.look::<T>(files))
    }

    /// Reads the file and learns whether a save may write over it.
    fn look<T: DataFile>(&self, files: &mut Files) -> T {
        *T::waiting(files) = None;
        files.notices.loaded(T::FILE);
        let (value, read) = self.read_and_copy::<T>(files);
        if let Err(e) = value.looked(read, files, &self.paths) {
            let what = format!("games not marked, {}", error_kind(&e));
            self.log(files, &T::path(&self.paths), &what);
        }
        value
    }

    /// What was not understood is copied first (R4).
    fn read_and_copy<T: DataFile>(&self, files: &mut Files) -> (T, Read) {
        let path = T::path(&self.paths);
        safe_file::sweep_tmp(&path);
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound && nothing_at(&path) => {
                // a file that is there at the next save was put there by someone else
                *T::state(files) = State::Unreadable(io::ErrorKind::AlreadyExists);
                return (T::default(), Read::Lost);
            }
            Err(e) => {
                *T::state(files) = State::Unreadable(e.kind());
                let (kind, show) = match leads_nowhere(&path) {
                    true => (StartKind::Away, None),
                    false => (StartKind::Unreadable, Some(path.as_path())),
                };
                files.notices.found(T::FILE, kind, None, show);
                self.log(files, &path, &format!("unreadable, {}", error_kind(&e)));
                return (T::default(), Read::Lost);
            }
        };
        let Parsed {
            value,
            found,
            games,
        } = parse::<T>(&bytes);
        *T::state(files) = State::Clean;
        let read = how_read(&value, found);
        let newer = read == Read::Newer;
        let what = match &value {
            Some(_) if read == Read::Whole => return (value.unwrap_or_default(), read),
            Some(_) if newer => format!("newer, {} unknown", found.unknown),
            Some(_) => format!("damaged, {} bad, {} unknown", found.bad, found.unknown),
            None => "damaged, whole file".to_string(),
        };
        // `Some`: to be told, with the copy if there is one; the same damage is told once
        let (copy, tell) = match self.copy::<T>(&bytes, newer) {
            Ok((copy, new)) => (
                format!("copy {}", name_of(&copy)),
                new.then_some(Some(copy)),
            ),
            Err(e) => {
                *T::state(files) = State::CopyDue { newer };
                (format!("no copy, {}", error_kind(&e)), Some(None))
            }
        };
        if let (Some(copy), false) = (tell, newer) {
            let (kind, games) = match value {
                Some(_) => (StartKind::Part, games),
                None => (StartKind::Whole, None),
            };
            files.notices.found(T::FILE, kind, games, copy.as_deref());
        }
        self.log(files, &path, &format!("{what}, {copy}"));
        (value.unwrap_or_default(), read)
    }

    /// The copy, and whether it is new.
    fn copy<T: DataFile>(&self, bytes: &[u8], newer: bool) -> io::Result<(PathBuf, bool)> {
        let kind = if newer { "-newer" } else { "" };
        let dir = self.paths.data_dir().join("damaged");
        safe_file::keep_copy(
            bytes,
            &dir,
            &format!("{}{kind}", T::STEM),
            SystemTime::now(),
        )
        .map(|(name, new)| (dir.join(name), new))
    }

    fn save<T: DataFile>(&self, value: &T) {
        self.save_with(value, |f, bytes| f.write_all(bytes));
    }

    /// `write` puts the bytes in the file; the tests pass one that fails. A save that works also
    /// saves the other file, if it waits.
    fn save_with<T: DataFile>(
        &self,
        value: &T,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) {
        self.with_files(|files| {
            if self.try_save(files, value, true, write) {
                self.save_waiting(files);
            }
            self.note_unsaved_link(files);
        });
    }

    /// One more try for all that waits; nothing is written when nothing does.
    pub(super) fn retry(&self) {
        self.with_files(|files| {
            self.save_waiting(files);
            self.note_unsaved_link(files);
        });
    }

    fn save_waiting(&self, files: &mut Files) {
        self.save_if_waiting::<Settings>(files);
        self.save_if_waiting::<Library>(files);
    }

    fn save_if_waiting<T: DataFile>(&self, files: &mut Files) {
        // cloned: it must still wait when the try ends in a panic
        if let Some(value) = T::waiting(files).clone() {
            self.try_save(files, &value, false, |f, bytes| f.write_all(bytes));
        }
    }

    /// Whether it worked. If not, the value waits. `asked`: the app wants this save.
    fn try_save<T: DataFile>(
        &self,
        files: &mut Files,
        value: &T,
        asked: bool,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) -> bool {
        let path = T::path(&self.paths);
        let saved = self.write_over(files, value, &path, write);
        match saved {
            Ok(()) => {
                *T::state(files) = State::Clean;
                *T::waiting(files) = None;
                files.notices.saved(T::FILE);
                value.written(files, &self.paths);
                self.write_log(files);
                true
            }
            Err((why, e)) => {
                if asked {
                    *T::waiting(files) = Some(value.clone());
                }
                value.not_written(files);
                // our own tries come with every change: one line for each cause
                if files.notices.not_saved(T::FILE, why, asked) || asked {
                    self.log(files, &path, &format!("not saved, {}", error_kind(&e)));
                }
                false
            }
        }
    }

    fn write_over<T: DataFile>(
        &self,
        files: &mut Files,
        value: &T,
        path: &Path,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) -> Result<(), (Why, io::Error)> {
        // a full disk is the cause at any stage; a link that leads nowhere next to it
        let because = |why: Why| {
            move |e: io::Error| match e.kind() {
                io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => (Why::DiskFull, e),
                _ if leads_nowhere(path) => (Why::Away, e),
                _ => (why, e),
            }
        };
        if let Err(e) = self.may_write_over::<T>(files, path) {
            let why = match *T::state(files) {
                State::Unreadable(io::ErrorKind::AlreadyExists) => Why::Appeared,
                // the link led nowhere at the load
                State::Unreadable(io::ErrorKind::NotFound) => Why::Away,
                State::Unreadable(_) => Why::Unreadable,
                _ => Why::CannotWrite,
            };
            return Err(because(why)(e));
        }
        value
            .before_write(files, &self.paths)
            .map_err(because(Why::NotMarked))?;
        serde_json::to_vec_pretty(value)
            .map_err(io::Error::from)
            .and_then(|bytes| safe_file::replace(path, |f| write(f, &bytes)))
            .map_err(because(Why::CannotWrite))
    }

    /// Leaves the note that a linked folder is not saved (R16). When it cannot be made, the game
    /// folders that are there are marked, and every later save tries again.
    fn note_unsaved_link(&self, files: &mut Files) {
        if files.unsaved_link.is_none() || files.noted {
            return;
        }
        match storage::note_unsaved_link(&self.paths) {
            Ok(()) => files.noted = true,
            Err(e) => {
                let _ = storage::protect_all(&self.paths);
                if !std::mem::replace(&mut files.note_failure_told, true) {
                    let what = format!("link not noted, {}", error_kind(&e));
                    self.log(files, &self.paths.settings_file(), &what);
                }
            }
        }
    }

    fn may_write_over<T: DataFile>(&self, files: &mut Files, path: &Path) -> io::Result<()> {
        if let State::NotLoaded = T::state(files) {
            self.look::<T>(files);
        }
        match *T::state(files) {
            State::NotLoaded | State::Clean => {}
            State::CopyDue { newer } => match std::fs::read(path) {
                Ok(bytes) => {
                    let (copy, _) = self.copy::<T>(&bytes, newer)?;
                    files.notices.copied(T::FILE, &copy);
                    let kind = if newer { "newer" } else { "damaged" };
                    self.log(files, path, &format!("{kind}, copy {}", name_of(&copy)));
                    *T::state(files) = State::Clean;
                }
                Err(_) if nothing_at(path) => {
                    *T::state(files) = State::Unreadable(io::ErrorKind::AlreadyExists);
                }
                Err(e) => return Err(e),
            },
            // stays so until the file is written: a save that fails is no load
            State::Unreadable(_) if nothing_at(path) => {}
            State::Unreadable(kind) => return Err(kind.into()),
        }
        Ok(())
    }

    /// One line in `logs/data.log`: the app has no other log. `what` never holds a key or a value
    /// of the file, nor the text of a parser's error, which can quote them (R9).
    fn log(&self, files: &mut Files, file: &Path, what: &str) {
        let line = format!(" {}: {what}\n", name_of(file));
        // a line that waits already is not repeated: a failing save comes with every change
        let waits = files.unlogged.iter().any(|l| l.ends_with(&line));
        if !waits && files.unlogged.len() < UNLOGGED_LIMIT {
            let time = httpdate::fmt_http_date(SystemTime::now());
            files.unlogged.push(time + &line);
        }
        self.write_log(files);
    }

    /// Writes the lines that wait. When the log cannot take them, they wait for the next line or
    /// the next save that works.
    fn write_log(&self, files: &mut Files) {
        if files.unlogged.is_empty() {
            return;
        }
        if append_log(&self.paths, &files.unlogged.concat()).is_ok() {
            files.unlogged.clear();
        }
    }
}

/// Adds whole lines to `logs/data.log`, all of them or none.
pub(super) fn append_log(paths: &Paths, lines: &str) -> io::Result<()> {
    // one at a time: a line that did not fit is cut off again
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(paths.logs_dir())?;
    let mut log = OpenOptions::new()
        .append(true)
        .create(true)
        .open(paths.logs_dir().join("data.log"))?;
    let mut size = log.metadata()?.len();
    if size > LOG_LIMIT {
        log.set_len(0)?;
        size = 0;
    }
    log.write_all(lines.as_bytes())
        // no half line: they are all written again later
        .inspect_err(|_| drop(log.set_len(size)))
}

/// Whether there is nothing under this name. A link that leads nowhere is something.
fn nothing_at(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
}

/// Whether this is a link to a place that is not there.
fn leads_nowhere(path: &Path) -> bool {
    let gone = std::fs::metadata(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    gone && !nothing_at(path)
}

fn name_of(file: &Path) -> Cow<'_, str> {
    file.file_name().unwrap_or_default().to_string_lossy()
}

/// The system's kind and number of an error, never its text.
pub(super) fn error_kind(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(n) => format!("{:?} (os error {n})", e.kind()),
        None => format!("{:?}", e.kind()),
    }
}

struct Parsed<T> {
    /// `None`: not JSON, or not a record at the top.
    value: Option<T>,
    found: Found,
    /// The library: so many entries lost something.
    games: Option<usize>,
}

/// An invalid byte inside a text is replaced and counts as damage; a byte-order mark at the start
/// does not (R3).
fn parse<T: DataFile>(bytes: &[u8]) -> Parsed<T> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = String::from_utf8_lossy(bytes);
    let replaced = matches!(text, Cow::Owned(_));
    let Ok(raw) = serde_json::from_str(&text) else {
        return Parsed {
            value: None,
            found: Found::default(),
            games: None,
        };
    };
    let (value, mut found) = T::read(&raw);
    found.bad += usize::from(replaced);
    // counted only when needed: it reads every entry again
    let games = (found.bad > 0)
        .then(|| T::damaged_games(&raw, replaced))
        .flatten();
    Parsed {
        value,
        found,
        games,
    }
}

impl Store for JsonStore {
    fn load_settings(&self) -> Settings {
        self.data.load()
    }
    fn save_settings(&self, settings: &Settings) {
        self.data.save(settings);
    }
    fn load_meta(&self) -> HashMap<String, GameMeta> {
        self.data.load()
    }
    fn save_meta(&self, meta: &HashMap<String, GameMeta>) {
        self.data.save(meta);
    }
    fn load_controls(&self) -> ControlsConfig {
        vuretro_controls::load(&self.paths.controls_file())
    }
    fn save_controls(&self, controls: &ControlsConfig) -> Result<(), String> {
        vuretro_controls::save(&self.paths.controls_file(), controls)
    }
    fn load_macros(&self) -> MacroConfig {
        macros::load(&self.paths.macros_file())
    }
    fn save_macros(&self, config: &MacroConfig) -> Result<(), String> {
        macros::save(&self.paths.macros_file(), config)
    }
    fn load_overrides(&self) -> Overrides {
        vuretro_settings::scoped::load_overrides(&self.paths.overrides_file())
    }
    fn save_overrides(&self, overrides: &Overrides) -> Result<(), String> {
        vuretro_settings::scoped::save_overrides(&self.paths.overrides_file(), overrides)
    }
    fn load_system_controls(&self, system: &str) -> Option<ControlsConfig> {
        let path = self.paths.system_controls_file(system);
        path.is_file().then(|| vuretro_controls::load(&path))
    }
    fn save_system_controls(&self, system: &str, controls: &ControlsConfig) -> Result<(), String> {
        vuretro_controls::save(&self.paths.system_controls_file(system), controls)
    }
    fn load_game_controls(&self, rom: &Path) -> Option<ControlsConfig> {
        let path = self.paths.game_controls_file(rom);
        path.is_file().then(|| vuretro_controls::load(&path))
    }
    fn save_game_controls(&self, rom: &Path, controls: &ControlsConfig) -> Result<(), String> {
        vuretro_controls::save(&self.paths.game_controls_file(rom), controls)
    }
    fn remove_game_controls(&self, rom: &Path) -> Result<(), String> {
        match std::fs::remove_file(self.paths.game_controls_file(rom)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
    fn remove_system_controls(&self, system: &str) -> Result<(), String> {
        match std::fs::remove_file(self.paths.system_controls_file(system)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
    fn load_game_settings(&self) -> GameSettings {
        vuretro_settings::load(&self.paths.game_settings_file())
    }
    fn save_game_settings(&self, settings: &GameSettings) -> Result<(), String> {
        vuretro_settings::save(&self.paths.game_settings_file(), settings)
    }
    fn read_cover(&self, rom: &Path) -> Option<Vec<u8>> {
        std::fs::read(self.paths.art_file(rom))
            .or_else(|_| std::fs::read(self.paths.cover_file(rom)))
            .ok()
    }
    fn cover_exists(&self, rom: &Path) -> bool {
        self.paths.art_file(rom).exists() || self.paths.cover_file(rom).exists()
    }
    fn remove_cover(&self, rom: &Path) {
        let _ = std::fs::remove_file(self.paths.cover_file(rom));
        let _ = std::fs::remove_file(self.paths.art_file(rom));
        // the icon of its program, and a part that a crash left beside it
        let icon = self.paths.icon_file(rom);
        let _ = std::fs::remove_file(&icon);
        let mut part = icon.into_os_string();
        part.push(".tmp");
        let _ = std::fs::remove_file(part);
    }
    fn save_art(&self, rom: &Path, png: &[u8]) -> Result<(), String> {
        let path = self.paths.art_file(rom);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, png).map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
    fn art_exists(&self, rom: &Path) -> bool {
        self.paths.art_file(rom).exists()
    }
    fn import_art(&self, rom: &Path, src: &Path) -> Result<(), String> {
        let bytes =
            std::fs::read(src).map_err(|e| format!("cannot read {}: {e}", src.display()))?;
        if bytes.len() > vuretro_core::model::MAX_ART_BYTES {
            return Err("image is larger than 8 MB".into());
        }
        if vuretro_core::model::image_mime(&bytes).is_none() {
            return Err("not a PNG or JPEG image".into());
        }
        self.save_art(rom, &bytes)
    }
    fn remove_art(&self, rom: &Path) {
        let _ = std::fs::remove_file(self.paths.art_file(rom));
    }
    fn load_cheats(&self, rom: &Path) -> String {
        std::fs::read_to_string(self.paths.cheats_file(rom)).unwrap_or_default()
    }
    fn save_cheats(&self, rom: &Path, text: &str) -> Result<(), String> {
        let path = self.paths.cheats_file(rom);
        if text.trim().is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    Err(format!("cannot remove {}: {e}", path.display()))
                }
                _ => Ok(()),
            };
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
    fn load_core_options(&self, stem: &str) -> BTreeMap<String, String> {
        std::fs::read_to_string(self.paths.core_options_file(stem))
            .map(|t| vuretro_settings::core_options::parse_config(&t))
            .unwrap_or_default()
    }

    fn save_core_options(
        &self,
        stem: &str,
        options: &BTreeMap<String, String>,
    ) -> Result<(), String> {
        let path = self.paths.core_options_file(stem);
        if options.is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    Err(format!("cannot reset {}: {e}", path.display()))
                }
                _ => Ok(()),
            };
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(
            &path,
            vuretro_settings::core_options::render_config(options),
        )
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }

    fn list_slots(&self, rom: &Path) -> Vec<SlotInfo> {
        (1..=SAVE_SLOTS)
            .filter_map(|slot| {
                let modified = std::fs::metadata(self.paths.state_file(rom, slot))
                    .ok()?
                    .modified()
                    .ok()?;
                Some(SlotInfo {
                    slot,
                    saved_at: modified
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0),
                    has_thumb: self.paths.state_thumb(rom, slot).is_file(),
                })
            })
            .collect()
    }

    fn read_slot_thumb(&self, rom: &Path, slot: u8) -> Option<Vec<u8>> {
        if !(1..=SAVE_SLOTS).contains(&slot) {
            return None;
        }
        std::fs::read(self.paths.state_thumb(rom, slot)).ok()
    }

    fn remove_all_previews(&self) -> usize {
        let Some(dir) = self
            .paths
            .cover_file(Path::new("x"))
            .parent()
            .map(Path::to_path_buf)
        else {
            return 0;
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            return 0;
        };
        entries
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
            .filter(|e| std::fs::remove_file(e.path()).is_ok())
            .count()
    }
    fn clear_cover_scratch(&self) {
        let _ = std::fs::remove_dir_all(self.paths.cover_scratch_dir());
    }
    fn ensure_demo_rom(&self) -> Result<PathBuf, String> {
        let rom = self.paths.demo_rom();
        std::fs::create_dir_all(self.paths.data_dir()).map_err(|e| e.to_string())?;
        std::fs::write(&rom, b"test").map_err(|e| e.to_string())?;
        Ok(rom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chosen_images_are_validated_and_win_over_the_screenshot() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStore::new(Paths::new(dir.path().join("data")));
        let rom = Path::new("/roms/a.sfc");
        let good = dir.path().join("pic.jpg");
        std::fs::write(&good, [0xFF, 0xD8, 0xFF, 0xE0, 1, 2]).unwrap();
        let bad = dir.path().join("pic.png");
        std::fs::write(&bad, b"not an image").unwrap();

        assert!(store
            .import_art(rom, &bad)
            .unwrap_err()
            .contains("not a PNG or JPEG"));
        assert!(!store.art_exists(rom));
        store.import_art(rom, &good).unwrap();
        assert!(store.art_exists(rom));
        assert_eq!(store.read_cover(rom).unwrap()[..3], [0xFF, 0xD8, 0xFF]);
        store.remove_art(rom);
        assert!(store.read_cover(rom).is_none());
    }

    fn tmp_of(icon: &Path) -> PathBuf {
        let mut p = icon.as_os_str().to_owned();
        p.push(".tmp");
        PathBuf::from(p)
    }

    /// REQ-PCART-26: no file is left for a game that is not in the library.
    #[test]
    fn forgetting_a_game_removes_its_preview_its_art_and_its_program_icon() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let store = JsonStore::new(paths.clone());
        let (a, b) = (
            Path::new("/roms/pc/A.pcgame"),
            Path::new("/roms/pc/B.pcgame"),
        );
        std::fs::create_dir_all(dir.path().join("data/covers")).unwrap();
        for rom in [a, b] {
            for f in [
                paths.cover_file(rom),
                paths.art_file(rom),
                paths.icon_file(rom),
                tmp_of(&paths.icon_file(rom)),
            ] {
                std::fs::write(f, b"x").unwrap();
            }
        }
        store.remove_cover(a);
        assert!(
            !tmp_of(&paths.icon_file(a)).exists(),
            "the part left by a crash goes too"
        );
        assert!(tmp_of(&paths.icon_file(b)).exists());
        assert!(!paths.cover_file(a).exists());
        assert!(!paths.art_file(a).exists());
        assert!(!paths.icon_file(a).exists());
        assert!(paths.icon_file(b).exists(), "another game's icon stays");
        // the folder holds only what belongs to the other game
        assert_eq!(
            std::fs::read_dir(dir.path().join("data/covers"))
                .unwrap()
                .count(),
            4
        );
    }

    #[test]
    fn making_all_previews_again_keeps_the_program_icons() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let store = JsonStore::new(paths.clone());
        let rom = Path::new("/roms/pc/A.pcgame");
        std::fs::create_dir_all(dir.path().join("data/covers")).unwrap();
        std::fs::write(paths.cover_file(rom), b"x").unwrap();
        std::fs::write(paths.icon_file(rom), b"x").unwrap();
        assert_eq!(store.remove_all_previews(), 1);
        assert!(paths.icon_file(rom).exists());
    }

    #[test]
    fn settings_and_meta_round_trip_and_missing_files_give_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStore::new(Paths::new(dir.path()));
        assert_eq!(store.load_settings(), Settings::default());
        assert!(store.load_meta().is_empty());

        let s = Settings {
            rom_dir: Some("/roms".into()),
            disabled: vec!["psx".into()],
            cores: [("nes".to_string(), "mesen_libretro".to_string())].into(),
            fetch_art: true,
            auto_install_cores: true,
            pc_raw_gamepads: true,
            pc_install_agreed: true,
            hardware_on: vec!["n64".into()],
            screenscraper: Some(vuretro_core::model::ScreenScraperLogin {
                user: "me".into(),
                password: "pw".into(),
            }),
            native_games: vec![vuretro_core::model::NativeGame {
                id: "rr".into(),
                name: "Road Rash".into(),
                exe: "/games/rr-game".into(),
                args: vec!["--assets".into(), "/games/ROADRASH".into()],
                cover: Some("/games/cover.jpg".into()),
            }],
        };
        store.save_settings(&s);
        assert_eq!(store.load_settings(), s);

        let mut m = HashMap::new();
        m.insert(
            "/a".to_string(),
            GameMeta {
                last_played: 1,
                play_secs: 2,
                favorite: true,
                name: Some("Official".into()),
                tags: vec!["Favorites 2".into()],
                core: Some("mame2003_libretro".into()),
                custom_name: Some("Metal Slug \u{2014} my copy".into()),
                added_at: 1_700_000_000,
            },
        );
        store.save_meta(&m);
        assert_eq!(store.load_meta(), m);
    }

    #[test]
    fn a_library_file_from_before_games_could_be_renamed_still_loads() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::create_dir_all(paths.library_file().parent().unwrap()).unwrap();
        // what an older version wrote: no `custom_name`, nor the fields added before it
        std::fs::write(
            paths.library_file(),
            r#"{"/a": {"last_played": 7, "play_secs": 90, "favorite": true}}"#,
        )
        .unwrap();
        let meta = JsonStore::new(paths).load_meta();
        let m = &meta["/a"];
        assert_eq!((m.last_played, m.play_secs, m.favorite), (7, 90, true));
        assert_eq!(m.custom_name, None);
    }

    #[test]
    fn a_library_file_from_before_the_date_added_still_loads_with_no_date() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::create_dir_all(paths.library_file().parent().unwrap()).unwrap();
        std::fs::write(
            paths.library_file(),
            r#"{"/a": {"last_played": 7, "play_secs": 90, "favorite": true, "tags": ["x"]}}"#,
        )
        .unwrap();
        let store = JsonStore::new(paths);
        assert_eq!(store.load_meta()["/a"].added_at, 0);
        // and the date survives a save and a load
        let mut m = store.load_meta();
        m.get_mut("/a").unwrap().added_at = 1_700_000_000;
        store.save_meta(&m);
        assert_eq!(store.load_meta()["/a"].added_at, 1_700_000_000);
    }

    #[test]
    fn broken_json_falls_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::write(paths.settings_file(), "{ not json").unwrap();
        assert_eq!(JsonStore::new(paths).load_settings(), Settings::default());
    }

    fn played(n: usize, secs: u64) -> HashMap<String, GameMeta> {
        (0..n)
            .map(|i| {
                let m = GameMeta {
                    play_secs: secs,
                    ..Default::default()
                };
                (format!("/roms/game-{i}.nes"), m)
            })
            .collect()
    }

    fn log_of(paths: &Paths) -> String {
        std::fs::read_to_string(paths.logs_dir().join("data.log")).unwrap_or_default()
    }

    fn leftovers(dir: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "tmp"))
            .collect()
    }

    /// T11, REQ-DATA-07a, 08a, 09a
    #[test]
    fn a_save_on_a_full_disk_keeps_the_old_file_and_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let store = JsonStore::new(paths.clone());
        store.save_meta(&played(3, 1));
        assert_eq!(log_of(&paths), "", "a good save writes no line");

        store.save_with(&played(3, 2), |f, bytes| {
            f.write_all(&bytes[..bytes.len() / 2])?;
            Err(io::ErrorKind::StorageFull.into())
        });
        assert_eq!(store.load_meta(), played(3, 1));
        assert!(leftovers(dir.path()).is_empty());
        let log = log_of(&paths);
        assert_eq!(log.lines().count(), 1, "{log:?}");
        assert!(
            log.ends_with(" library.json: not saved, StorageFull\n"),
            "{log:?}"
        );
        let time = log.split(" library.json").next().unwrap();
        assert!(httpdate::parse_http_date(time).is_ok(), "{time:?}");

        store.save_meta(&played(3, 3));
        assert_eq!(store.load_meta(), played(3, 3));
        assert_eq!(log_of(&paths), log);
    }

    /// REQ-DATA-09, 11b: the settings are reported under their own name, and nothing of them.
    #[test]
    fn a_failed_save_of_the_settings_is_reported_without_their_content() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::write(paths.settings_file(), "{}").unwrap();
        let mut mode = std::fs::metadata(paths.settings_file())
            .unwrap()
            .permissions();
        mode.set_readonly(true);
        std::fs::set_permissions(paths.settings_file(), mode).unwrap();
        JsonStore::new(paths.clone()).save_settings(&Settings {
            rom_dir: Some("/made-up-folder".into()),
            screenscraper: Some(vuretro_core::model::ScreenScraperLogin {
                user: "made-up-user".into(),
                password: "s3cret-made-up".into(),
            }),
            ..Default::default()
        });
        assert_eq!(
            std::fs::read_to_string(paths.settings_file()).unwrap(),
            "{}"
        );
        let log = log_of(&paths);
        assert!(
            log.contains(" settings.json: not saved, PermissionDenied"),
            "{log:?}"
        );
        assert!(!log.contains("made-up"), "{log:?}");
    }

    /// N3, REQ-DATA-09c
    #[test]
    fn a_log_that_grew_too_large_is_emptied_before_the_next_line() {
        for (size, lines) in [(256 * 1024 + 1, 1), (256 * 1024, 2)] {
            let dir = tempfile::tempdir().unwrap();
            let paths = Paths::new(dir.path());
            std::fs::create_dir_all(paths.logs_dir()).unwrap();
            let mut old = "x".repeat(size - 1);
            old.push('\n');
            std::fs::write(paths.logs_dir().join("data.log"), old).unwrap();
            let store = JsonStore::new(paths.clone());
            store.load_meta(); // no file yet: the only line is that of the save
            std::fs::create_dir(paths.library_file()).unwrap();
            store.save_meta(&played(1, 1));
            let log = log_of(&paths);
            assert_eq!(log.lines().count(), lines, "{size}");
            assert!(log.lines().last().unwrap().contains("not saved"));
        }
    }

    /// T15, REQ-DATA-13
    #[test]
    fn saves_at_the_same_time_leave_one_whole_version() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let stores = [JsonStore::new(paths.clone()), JsonStore::new(paths.clone())];
        // each version has its own number in every entry, and its own length
        let whole = |bytes: &[u8]| {
            let m: HashMap<String, GameMeta> = serde_json::from_slice(bytes).expect("a whole file");
            let secs = m.values().next().unwrap().play_secs;
            assert!(m.values().all(|g| g.play_secs == secs));
            assert_eq!(m.len(), 100 + secs as usize);
        };
        stores[0].save_meta(&played(100, 0));
        let saving = std::sync::atomic::AtomicUsize::new(4);
        std::thread::scope(|s| {
            for t in 0..4usize {
                let (store, saving) = (&stores[t % 2], &saving);
                s.spawn(move || {
                    for i in 0..50 {
                        let n = t * 50 + i;
                        store.save_meta(&played(100 + n, n as u64));
                    }
                    saving.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                });
            }
            s.spawn(|| {
                while saving.load(std::sync::atomic::Ordering::SeqCst) > 0 {
                    whole(&std::fs::read(paths.library_file()).unwrap());
                }
            });
        });
        whole(&std::fs::read(paths.library_file()).unwrap());
        assert!(leftovers(dir.path()).is_empty());
        assert_eq!(log_of(&paths), "");
    }

    /// T17, REQ-DATA-14: for both files, when the app loads.
    #[test]
    fn loading_removes_what_a_stopped_save_left_a_day_ago() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStore::new(Paths::new(dir.path()));
        for name in [
            ".library.json.9-1.tmp",
            ".settings.json.9-2.tmp",
            "library.json.bak",
        ] {
            File::create(dir.path().join(name))
                .unwrap()
                .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(90_000))
                .unwrap();
        }
        std::fs::write(dir.path().join(".library.json.9-3.tmp"), "fresh").unwrap();
        store.load_settings();
        store.load_meta();
        assert_eq!(
            leftovers(dir.path()),
            [dir.path().join(".library.json.9-3.tmp")]
        );
        assert!(dir.path().join("library.json.bak").exists());
    }

    /// N24, R6: a first save that failed is no load: the file that then appears is not ours.
    #[test]
    fn a_first_save_that_failed_does_not_allow_to_write_over_a_file_that_appears() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let store = JsonStore::new(paths.clone());
        store.load_meta();
        store.save_with(&played(1, 1), |_, _| Err(io::ErrorKind::StorageFull.into()));
        std::fs::write(paths.library_file(), "of another program").unwrap();
        store.save_meta(&played(1, 2));
        assert_eq!(
            std::fs::read(paths.library_file()).unwrap(),
            b"of another program"
        );
        std::fs::remove_file(paths.library_file()).unwrap();
        store.save_meta(&played(1, 3));
        store.save_meta(&played(1, 4));
        assert_eq!(store.load_meta(), played(1, 4));
    }
}
