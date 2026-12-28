//! The libraries of a renderer in the Windows of a game: putting them in, and putting Wine's own
//! back (REN-04). Knows nothing of games: the folders, the record and where known libraries are
//! come in as arguments.
//!
//! **Only the bytes prove whose a file is.** A library that is not proved to be of a renderer or of
//! Wine is never removed, and never replaced before a copy of it is beside it.

use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// What a line of the record starts with, in the file `ready` of a game.
const RECORD: &str = "lib:";
/// The copy of a library of someone else, beside the one that took its name.
const KEPT: &str = "vuretro-kept";
/// A library that is being copied: it takes its real name when it is whole.
const NEW: &str = "vuretro-new";

/// One folder of libraries of a Windows, and where the same kind (64-bit or 32-bit) of known
/// libraries is. The two kinds are never mixed.
pub(super) struct Folder {
    /// `system32` or `syswow64`: how the record calls it.
    pub name: &'static str,
    /// The folder in the game's Windows.
    pub target: PathBuf,
    /// Wine's own libraries of this kind, in the engine the game is about to use. Never those of
    /// DXMT's copy of an engine. When it is not there, nothing is put back.
    pub engine: PathBuf,
    /// More folders with libraries that are known: the releases on this disk.
    pub known: Vec<PathBuf>,
}

/// The SHA-256 of the libraries that were put in: lines `lib:system32/dxgi.dll=<sha256>`.
#[derive(Default)]
pub(super) struct Record(Vec<(String, String)>);

impl Record {
    /// The record in the lines of `ready`; the other lines are not looked at.
    pub fn of(lines: &[String]) -> Record {
        Record(
            lines
                .iter()
                .filter_map(|l| l.strip_prefix(RECORD)?.split_once('='))
                .map(|(file, sha)| (file.to_string(), sha.to_string()))
                .collect(),
        )
    }

    /// Whether `line` of `ready` is a line of the record about one of these files
    /// (`system32/dxgi.dll`).
    pub fn is_about(line: &str, files: &[String]) -> bool {
        line.strip_prefix(RECORD)
            .and_then(|l| l.split_once('='))
            .is_some_and(|(file, _)| files.iter().any(|f| f == file))
    }

    fn has(&self, folder: &str, name: &str, bytes: &[u8]) -> bool {
        let file = format!("{folder}/{name}");
        let mut lines = self.0.iter().filter(|(f, _)| *f == file).peekable();
        lines.peek().is_some() && {
            let sha = sha256(bytes);
            lines.any(|(_, s)| *s == sha)
        }
    }
}

/// Why a library was left (`What::Left`): something that is no plain file has its name.
pub(super) const NOT_A_FILE: &str = "a link or a folder";

/// What was done with one library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum What {
    /// It was right already, or there was nothing to do.
    Nothing,
    /// Wine's own took the place.
    PutBack,
    /// The renderer's took the place.
    PutIn,
    /// It was the renderer's, and Wine has none of this name.
    Removed,
    /// It stays on purpose: trying again would change nothing.
    Left(&'static str),
    /// It is as it was; to be tried again.
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Outcome {
    pub folder: &'static str,
    pub name: String,
    pub what: What,
    /// The name of the copy that holds the library of someone else that was there.
    pub kept: Option<String>,
}

/// The first failure of `outcomes`, in words.
pub(super) fn failure(outcomes: &[Outcome]) -> Option<String> {
    outcomes.iter().find_map(|o| match &o.what {
        What::Failed(e) => Some(format!("{}/{}: {e}", o.folder, o.name)),
        _ => None,
    })
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The lines of the record for the libraries `names` of the folder `from`: they are written before
/// the libraries are put in the folder `folder` of a Windows.
pub(super) fn record_lines(
    folder: &str,
    from: &Path,
    names: &[&str],
) -> Result<Vec<String>, String> {
    names
        .iter()
        .map(|name| {
            let bytes = fs::read(from.join(name)).map_err(|e| format!("{name}: {e}"))?;
            Ok(format!("{RECORD}{folder}/{name}={}", sha256(&bytes)))
        })
        .collect()
}

/// Put Wine's own libraries back under `names`. One that Wine does not have is removed when it is
/// known, and left when it is not.
pub(super) fn put_back(folder: &Folder, names: &[&str], record: &Record) -> Vec<Outcome> {
    // without the engine's folder nothing says which names Wine has
    let engine = folder.engine.is_dir();
    each(folder, names, |path, name| {
        if !engine {
            return Err("the engine has no folder of libraries".into());
        }
        let own = match fs::read(folder.engine.join(name)) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("the engine's own cannot be read: {e}")),
        };
        match (look(folder, name, record)?, own) {
            (Now::NotAFile, _) => Ok((What::Left(NOT_A_FILE), None)),
            (Now::Absent, None) => Ok((What::Nothing, None)),
            (Now::Foreign(_), None) => Ok((What::Left("not a library of vuretro"), None)),
            (Now::Known(_), None) => {
                fs::remove_file(path).map_err(|e| e.to_string())?;
                Ok((What::Removed, None))
            }
            (now, Some(own)) => take_place(path, now, &own, &folder.engine.join(name))
                .map(|(new, kept)| (if new { What::PutBack } else { What::Nothing }, kept)),
        }
    })
}

/// Put the libraries `names` of `from`, a folder of a renderer, in the Windows.
pub(super) fn put_in(
    folder: &Folder,
    from: &Path,
    names: &[&str],
    record: &Record,
) -> Vec<Outcome> {
    each(folder, names, |path, name| {
        let source = from.join(name);
        let wanted = fs::read(&source).map_err(|e| format!("the renderer's: {e}"))?;
        match look(folder, name, record)? {
            Now::NotAFile => Ok((What::Left(NOT_A_FILE), None)),
            now => take_place(path, now, &wanted, &source)
                .map(|(new, kept)| (if new { What::PutIn } else { What::Nothing }, kept)),
        }
    })
}

/// What a step did, and the copy it made of a library of someone else.
type Step = Result<(What, Option<String>), String>;

fn each(folder: &Folder, names: &[&str], step: impl Fn(&Path, &str) -> Step) -> Vec<Outcome> {
    names
        .iter()
        .map(|name| {
            let (what, kept) =
                step(&folder.target.join(name), name).unwrap_or_else(|e| (What::Failed(e), None));
            Outcome {
                folder: folder.name,
                name: name.to_string(),
                what,
                kept,
            }
        })
        .collect()
}

/// The file that has the name of a library now.
enum Now {
    Absent,
    /// Its bytes are those of a library that was put in, of a release, or of the engine.
    Known(Vec<u8>),
    Foreign(Vec<u8>),
    /// A link, a folder, or anything else that is no plain file. It is not opened.
    NotAFile,
}

/// Whether something that is no plain file, as a link or a folder, has this name.
pub(super) fn is_not_a_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.is_file())
}

fn look(folder: &Folder, name: &str, record: &Record) -> Result<Now, String> {
    let path = folder.target.join(name);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Now::Absent),
        Err(e) => return Err(e.to_string()),
        Ok(m) if !m.is_file() => return Ok(Now::NotAFile),
        Ok(_) => {}
    }
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    let same = |dir: &PathBuf| fs::read(dir.join(name)).is_ok_and(|b| b == bytes);
    let known = same(&folder.engine)
        || folder.known.iter().any(same)
        || record.has(folder.name, name, &bytes);
    Ok(if known {
        Now::Known(bytes)
    } else {
        Now::Foreign(bytes)
    })
}

/// Make `path` hold `wanted`, the bytes of `source`. A library of someone else is kept beside
/// first; without that copy nothing is changed. Whether something was written, and the copy.
fn take_place(
    path: &Path,
    now: Now,
    wanted: &[u8],
    source: &Path,
) -> Result<(bool, Option<String>), String> {
    let kept = match &now {
        Now::Known(there) | Now::Foreign(there) if there == wanted => return Ok((false, None)),
        Now::Foreign(there) => {
            Some(keep(path, there).map_err(|e| format!("it could not be kept beside: {e}"))?)
        }
        _ => None,
    };
    replace(path, wanted, source).map_err(|e| e.to_string())?;
    Ok((true, kept))
}

/// `<file>.<end>` beside `path`, then `-2`, `-3`.
fn beside(path: &Path, end: &str, n: u32) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{end}"));
    if n > 1 {
        name.push(format!("-{n}"));
    }
    path.with_file_name(name)
}

/// Write `bytes` to the first free name `<file>.vuretro-new` beside `path`, and give it. What has
/// a name already is not touched, whatever it is.
fn write_beside(path: &Path, bytes: &[u8], mode: Option<&fs::Permissions>) -> io::Result<PathBuf> {
    let mut n = 1;
    loop {
        let file = beside(path, NEW, n);
        n += 1;
        match fs::symlink_metadata(&file) {
            Ok(_) => continue,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        match write_new(&file, bytes, mode) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            written => return written.map(|()| file),
        }
    }
}

/// Copy `bytes`, the content of `path`, beside it, and give the name of the copy. A copy that is
/// there is never written over; one with the same bytes is enough (a step that fails after the
/// copy and is tried at every start must not make a new one each time).
///
/// A copy that is cut never has the name of a kept one: it gets it when it is whole. By a link and
/// not by `rename`, which would write over what took the name meanwhile.
fn keep(path: &Path, bytes: &[u8]) -> io::Result<String> {
    keep_with(path, bytes, |new, kept| fs::hard_link(new, kept))
}

/// `keep`, with the call that gives the whole copy a second name.
fn keep_with(
    path: &Path,
    bytes: &[u8],
    link: impl Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<String> {
    let named = |file: &Path| {
        let name = file.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    };
    for file in (1..).map(|n| beside(path, KEPT, n)) {
        match fs::symlink_metadata(&file) {
            Ok(m) if m.is_file() && fs::read(&file).is_ok_and(|b| b == bytes) => {
                return Ok(named(&file));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => return Err(e),
        }
    }
    let new = write_beside(path, bytes, None)?;
    let linked = first_free(path, |file| link(&new, file));
    let _ = fs::remove_file(&new);
    if let Ok(file) = linked {
        return Ok(named(&file));
    }
    // a disk without links (exFAT): a copy under the name itself. One that is cut there is not
    // taken for a kept one later, because its bytes are not the same
    let file = first_free(path, |file| write_new(file, bytes, None))?;
    if fs::read(&file)? != bytes {
        return Err(io::Error::other("the copy is not the same"));
    }
    Ok(named(&file))
}

/// Give what `make` makes the first free name of a kept copy of `path`. `make` refuses a name that
/// is taken.
fn first_free(path: &Path, make: impl Fn(&Path) -> io::Result<()>) -> io::Result<PathBuf> {
    let mut n = 1;
    loop {
        let file = beside(path, KEPT, n);
        match make(&file) {
            Ok(()) => return Ok(file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Give `path` the content `bytes` in one step, with the mode of `source`: a copy that is cut
/// never has the real name. What a cut one left is not taken away: its name does not prove that it
/// is ours.
fn replace(path: &Path, bytes: &[u8], source: &Path) -> io::Result<()> {
    let mode = fs::metadata(source)?.permissions();
    let new = write_beside(path, bytes, Some(&mode))?;
    fs::rename(&new, path).inspect_err(|_| {
        let _ = fs::remove_file(&new);
    })
}

/// Write a file that is not there yet, whole and on the disk, or not at all.
fn write_new(path: &Path, bytes: &[u8], mode: Option<&fs::Permissions>) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| mode.map_or(Ok(()), |m| file.set_permissions(m.clone())))
        .and_then(|()| file.sync_all());
    drop(file);
    written.inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const DXVK: [&str; 3] = ["d3d10core.dll", "d3d11.dll", "dxgi.dll"];
    const DXMT: [&str; 4] = ["d3d10core.dll", "d3d11.dll", "dxgi.dll", "winemetal.dll"];
    const D3DMETAL: [&str; 4] = ["d3d11.dll", "d3d12.dll", "atidxx64.dll", "nvapi64.dll"];

    /// A made-up engine, releases and Windows. Every file holds a text that says whose it is.
    struct Pc {
        dir: TempDir,
        x64: Folder,
        x32: Folder,
    }

    fn fill(dir: &Path, names: &[&str], text: &str) {
        fs::create_dir_all(dir).unwrap();
        for name in names {
            fs::write(dir.join(name), format!("{text} {name}")).unwrap();
        }
    }

    impl Pc {
        fn new() -> Pc {
            let dir = tempfile::tempdir().unwrap();
            let at = |p: &str| dir.path().join(p);
            let wine = ["d3d10core.dll", "d3d11.dll", "d3d12.dll", "dxgi.dll"];
            for bits in ["64", "32"] {
                fill(
                    &at(&format!("engine/{bits}")),
                    &wine,
                    &format!("wine{bits}"),
                );
                fill(
                    &at(&format!("windows/{bits}")),
                    &wine,
                    &format!("wine{bits}"),
                );
                fill(&at(&format!("dxvk/{bits}")), &DXVK, &format!("dxvk{bits}"));
                fill(&at(&format!("dxmt/{bits}")), &DXMT, &format!("dxmt{bits}"));
            }
            fill(&at("gptk/64"), &D3DMETAL, "apple64");
            let folder = |name, bits: &str| Folder {
                name,
                target: at(&format!("windows/{bits}")),
                engine: at(&format!("engine/{bits}")),
                known: ["dxvk", "dxmt", "gptk"]
                    .map(|r| at(&format!("{r}/{bits}")))
                    .to_vec(),
            };
            let (x64, x32) = (folder("system32", "64"), folder("syswow64", "32"));
            Pc { dir, x64, x32 }
        }

        fn at(&self, p: &str) -> PathBuf {
            self.dir.path().join(p)
        }

        /// The content of a file of `system32`.
        fn text(&self, name: &str) -> Option<String> {
            fs::read_to_string(self.x64.target.join(name)).ok()
        }

        fn write(&self, name: &str, text: &str) {
            fs::write(self.x64.target.join(name), text).unwrap();
        }

        /// The renderer is put in as it will be: the record first, then the libraries.
        fn put_in(&self, release: &str, names: &[&str]) -> Record {
            let from = self.at(release);
            let record = Record::of(&record_lines("system32", &from, names).unwrap());
            let done = put_in(&self.x64, &from, names, &record);
            assert_eq!(failure(&done), None);
            record
        }

        /// Every name in `system32`, sorted.
        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(&self.x64.target)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    fn of<'a>(done: &'a [Outcome], name: &str) -> &'a Outcome {
        done.iter().find(|o| o.name == name).expect(name)
    }

    #[test]
    fn wines_own_libraries_come_back_and_a_known_one_it_lacks_goes() {
        let pc = Pc::new();
        pc.put_in("dxmt/64", &DXMT);
        assert_eq!(pc.text("winemetal.dll").unwrap(), "dxmt64 winemetal.dll");
        let done = put_back(&pc.x64, &DXMT, &Record::default());
        assert_eq!(pc.text("d3d11.dll").unwrap(), "wine64 d3d11.dll");
        assert_eq!(pc.text("dxgi.dll").unwrap(), "wine64 dxgi.dll");
        assert_eq!(pc.text("winemetal.dll"), None);
        assert_eq!(of(&done, "d3d11.dll").what, What::PutBack);
        assert_eq!(of(&done, "winemetal.dll").what, What::Removed);
        // nothing is left of the work, and nothing was kept
        assert_eq!(
            pc.names(),
            ["d3d10core.dll", "d3d11.dll", "d3d12.dll", "dxgi.dll"]
        );
        // R5, the files: again, and nothing is written
        let done = put_back(&pc.x64, &DXMT, &Record::default());
        assert!(done.iter().all(|o| o.what == What::Nothing), "{done:?}");
    }

    #[test]
    fn a_library_that_is_not_there_is_put_back_only_when_wine_has_it() {
        let pc = Pc::new();
        fs::remove_file(pc.x64.target.join("dxgi.dll")).unwrap();
        let done = put_back(&pc.x64, &DXMT, &Record::default());
        assert_eq!(pc.text("dxgi.dll").unwrap(), "wine64 dxgi.dll");
        assert_eq!(of(&done, "winemetal.dll").what, What::Nothing);
    }

    /// R3
    #[test]
    fn nothing_of_d3dmetal_is_left_for_dxvk() {
        let pc = Pc::new();
        let record = pc.put_in("gptk/64", &D3DMETAL);
        put_back(&pc.x64, &D3DMETAL, &record);
        pc.put_in("dxvk/64", &DXVK);
        assert_eq!(pc.text("nvapi64.dll"), None);
        assert_eq!(pc.text("atidxx64.dll"), None);
        assert_eq!(pc.text("d3d12.dll").unwrap(), "wine64 d3d12.dll");
        assert_eq!(pc.text("d3d11.dll").unwrap(), "dxvk64 d3d11.dll");
    }

    /// P3 (a), (b), (c)
    #[test]
    fn a_library_of_someone_else_is_never_lost_when_wines_own_come_back() {
        let pc = Pc::new();
        let record = pc.put_in("dxmt/64", &DXMT);
        pc.write("winemetal.dll", "mine a");
        pc.write("nvapi64.dll", "mine b");
        pc.write("d3d11.dll", "mine c");
        let done = put_back(&pc.x64, &[&DXMT[..], &["nvapi64.dll"]].concat(), &record);
        assert_eq!(pc.text("winemetal.dll").unwrap(), "mine a");
        assert_eq!(pc.text("nvapi64.dll").unwrap(), "mine b");
        assert_eq!(pc.text("d3d11.dll.vuretro-kept").unwrap(), "mine c");
        assert_eq!(pc.text("d3d11.dll").unwrap(), "wine64 d3d11.dll");
        for name in ["winemetal.dll", "nvapi64.dll"] {
            assert!(matches!(of(&done, name).what, What::Left(_)), "{done:?}");
        }
        assert_eq!(
            of(&done, "d3d11.dll").kept.as_deref(),
            Some("d3d11.dll.vuretro-kept")
        );
        assert_eq!(failure(&done), None, "left on purpose is done");
    }

    /// P3 (d)
    #[test]
    fn a_library_of_someone_else_is_kept_before_a_first_renderer() {
        let pc = Pc::new();
        pc.write("d3d11.dll", "mine");
        pc.put_in("dxvk/64", &DXVK);
        assert_eq!(pc.text("d3d11.dll.vuretro-kept").unwrap(), "mine");
        assert_eq!(pc.text("d3d11.dll").unwrap(), "dxvk64 d3d11.dll");
        assert_eq!(
            pc.text("dxgi.dll.vuretro-kept"),
            None,
            "Wine's own is known"
        );
    }

    /// P7, the files
    #[cfg(unix)]
    #[test]
    fn a_link_and_a_folder_are_left_as_they_are() {
        let pc = Pc::new();
        let outside = pc.at("outside.dll");
        fs::write(&outside, "outside").unwrap();
        let (link, folder) = (
            pc.x64.target.join("d3d11.dll"),
            pc.x64.target.join("dxgi.dll"),
        );
        fs::remove_file(&link).unwrap();
        fs::remove_file(&folder).unwrap();
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("inside"), "inside").unwrap();
        for done in [
            put_in(&pc.x64, &pc.at("dxvk/64"), &DXVK, &Record::default()),
            put_back(&pc.x64, &DXVK, &Record::default()),
        ] {
            for name in ["d3d11.dll", "dxgi.dll"] {
                assert!(matches!(of(&done, name).what, What::Left(_)), "{done:?}");
            }
            assert_eq!(failure(&done), None);
        }
        assert_eq!(fs::read_link(&link).unwrap(), outside);
        assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
        assert_eq!(fs::read_to_string(folder.join("inside")).unwrap(), "inside");
        assert_eq!(
            pc.names(),
            ["d3d10core.dll", "d3d11.dll", "d3d12.dll", "dxgi.dll"]
        );
    }

    /// R10, in the folder
    #[test]
    fn a_library_of_another_name_is_not_touched() {
        let pc = Pc::new();
        pc.write("d3d9.dll", "mine");
        pc.write("game.dll", "dxmt64 game.dll");
        let record = pc.put_in("dxmt/64", &DXMT);
        put_back(&pc.x64, &DXMT, &record);
        assert_eq!(pc.text("d3d9.dll").unwrap(), "mine");
        assert_eq!(pc.text("game.dll").unwrap(), "dxmt64 game.dll");
    }

    /// The part of R12 that is about files: the record alone proves them.
    #[test]
    fn the_record_knows_a_library_whose_release_is_gone() {
        let pc = Pc::new();
        let record = pc.put_in("dxmt/64", &DXMT);
        fs::remove_dir_all(pc.at("dxmt")).unwrap();
        let done = put_back(&pc.x64, &DXMT, &record);
        assert_eq!(of(&done, "winemetal.dll").what, What::Removed);
        assert!(done.iter().all(|o| o.kept.is_none()), "{done:?}");
        assert_eq!(
            pc.names(),
            ["d3d10core.dll", "d3d11.dll", "d3d12.dll", "dxgi.dll"]
        );
    }

    /// The record is of a name in a folder: the same bytes under another name are not known.
    #[test]
    fn the_record_is_read_for_its_own_name_and_folder() {
        let pc = Pc::new();
        let other = |file: &str| {
            Record::of(&[
                "dxmt".to_string(),
                format!("lib:{file}={}", sha256(b"mine")),
            ])
        };
        pc.write("winemetal.dll", "mine");
        for file in ["system32/dxgi.dll", "syswow64/winemetal.dll"] {
            put_back(&pc.x64, &DXMT, &other(file));
            assert_eq!(pc.text("winemetal.dll").as_deref(), Some("mine"), "{file}");
        }
        put_back(&pc.x64, &DXMT, &other("system32/winemetal.dll"));
        assert_eq!(pc.text("winemetal.dll"), None);
    }

    /// R13, the files: no record, no release.
    #[test]
    fn with_no_proof_the_old_ones_are_beside_or_stay() {
        let pc = Pc::new();
        pc.put_in("dxmt/64", &DXMT);
        fs::remove_dir_all(pc.at("dxmt")).unwrap();
        let done = put_back(&pc.x64, &DXMT, &Record::default());
        assert_eq!(pc.text("d3d11.dll").unwrap(), "wine64 d3d11.dll");
        assert_eq!(
            pc.text("d3d11.dll.vuretro-kept").unwrap(),
            "dxmt64 d3d11.dll"
        );
        assert_eq!(pc.text("winemetal.dll").unwrap(), "dxmt64 winemetal.dll");
        assert!(matches!(of(&done, "winemetal.dll").what, What::Left(_)));
    }

    /// R14: an earlier copy is never written over.
    #[test]
    fn a_second_library_of_someone_else_has_its_own_copy() {
        let pc = Pc::new();
        for text in ["mine 1", "mine 2", "mine 1"] {
            pc.write("d3d11.dll", text);
            put_back(&pc.x64, &["d3d11.dll"], &Record::default());
        }
        assert_eq!(pc.text("d3d11.dll.vuretro-kept").unwrap(), "mine 1");
        assert_eq!(pc.text("d3d11.dll.vuretro-kept-2").unwrap(), "mine 2");
        assert_eq!(pc.text("d3d11.dll.vuretro-kept-3"), None, "the same bytes");
    }

    /// R14: the copy beside cannot be made (the folder may not be written).
    #[cfg(unix)]
    #[test]
    fn without_a_copy_beside_the_library_is_not_changed() {
        use std::os::unix::fs::PermissionsExt;
        let pc = Pc::new();
        pc.write("d3d11.dll", "mine");
        let mode = |m| fs::set_permissions(&pc.x64.target, fs::Permissions::from_mode(m)).unwrap();
        mode(0o555);
        let back = put_back(&pc.x64, &["d3d11.dll"], &Record::default());
        let new = put_in(
            &pc.x64,
            &pc.at("dxvk/64"),
            &["d3d11.dll"],
            &Record::default(),
        );
        mode(0o755);
        for done in [back, new] {
            assert!(failure(&done).unwrap().contains("kept beside"), "{done:?}");
        }
        assert_eq!(pc.text("d3d11.dll").unwrap(), "mine");
    }

    /// R15
    #[test]
    fn a_32_bit_library_is_not_known_among_the_64_bit_ones() {
        let pc = Pc::new();
        fs::copy(
            pc.at("dxmt/32/winemetal.dll"),
            pc.x64.target.join("winemetal.dll"),
        )
        .unwrap();
        put_back(&pc.x64, &DXMT, &Record::default());
        assert_eq!(pc.text("winemetal.dll").unwrap(), "dxmt32 winemetal.dll");
        // where it belongs it is known
        fill(&pc.x32.target, &["winemetal.dll"], "dxmt32");
        put_back(&pc.x32, &DXMT, &Record::default());
        assert!(!pc.x32.target.join("winemetal.dll").exists());
    }

    /// The files of R8: with no engine to take them from, nothing is changed.
    #[test]
    fn without_the_engines_folder_nothing_is_changed() {
        let pc = Pc::new();
        let record = pc.put_in("dxmt/64", &DXMT);
        fs::remove_dir_all(&pc.x64.engine).unwrap();
        let done = put_back(&pc.x64, &DXMT, &record);
        assert_eq!(done.len(), DXMT.len());
        assert!(done.iter().all(|o| matches!(o.what, What::Failed(_))));
        for name in DXMT {
            assert_eq!(pc.text(name).unwrap(), format!("dxmt64 {name}"));
        }
    }

    /// A library of the engine that is there but cannot be read is not "Wine has none".
    #[test]
    fn an_engine_library_that_cannot_be_read_is_a_failure_and_removes_nothing() {
        let pc = Pc::new();
        let record = pc.put_in("dxmt/64", &DXMT);
        fs::create_dir(pc.x64.engine.join("winemetal.dll")).unwrap();
        let done = put_back(&pc.x64, &DXMT, &record);
        assert!(matches!(of(&done, "winemetal.dll").what, What::Failed(_)));
        assert_eq!(pc.text("winemetal.dll").unwrap(), "dxmt64 winemetal.dll");
    }

    /// P2: the folder may not be written.
    #[cfg(unix)]
    #[test]
    fn a_copy_that_fails_leaves_the_library_whole() {
        use std::os::unix::fs::PermissionsExt;
        let pc = Pc::new();
        pc.put_in("dxmt/64", &DXMT);
        let mode = |m| fs::set_permissions(&pc.x64.target, fs::Permissions::from_mode(m)).unwrap();
        mode(0o555);
        let back = put_back(&pc.x64, &DXMT, &Record::default());
        let new = put_in(&pc.x64, &pc.at("dxvk/64"), &DXVK, &Record::default());
        mode(0o755);
        for done in [back, new] {
            assert!(done.iter().all(|o| matches!(o.what, What::Failed(_))));
        }
        for name in DXMT {
            assert_eq!(pc.text(name).unwrap(), format!("dxmt64 {name}"));
        }
        assert_eq!(pc.names().len(), 5, "nothing is left of the try");
    }

    #[test]
    fn one_library_that_fails_does_not_stop_the_others() {
        let pc = Pc::new();
        fs::remove_file(pc.at("dxvk/64/d3d11.dll")).unwrap();
        let done = put_in(&pc.x64, &pc.at("dxvk/64"), &DXVK, &Record::default());
        assert!(failure(&done).unwrap().starts_with("system32/d3d11.dll: "));
        assert_eq!(pc.text("d3d11.dll").unwrap(), "wine64 d3d11.dll");
        assert_eq!(pc.text("dxgi.dll").unwrap(), "dxvk64 dxgi.dll");
    }

    /// R18: a name is no proof, also not the name of an unfinished copy.
    #[cfg(unix)]
    #[test]
    fn what_has_the_name_of_an_unfinished_copy_is_not_touched() {
        let pc = Pc::new();
        let at = |name: &str| pc.x64.target.join(name);
        let outside = pc.at("outside.dll");
        fs::write(&outside, "outside").unwrap();
        pc.write("d3d11.dll.vuretro-new", "mine");
        pc.write("d3d11.dll.vuretro-new-2", "mine too");
        std::os::unix::fs::symlink(&outside, at("dxgi.dll.vuretro-new")).unwrap();
        std::os::unix::fs::symlink(pc.at("nowhere"), at("dxgi.dll.vuretro-new-2")).unwrap();
        fs::create_dir(at("d3d10core.dll.vuretro-new")).unwrap();
        let before = pc.names();
        pc.put_in("dxvk/64", &DXVK);
        for name in DXVK {
            assert_eq!(pc.text(name).unwrap(), format!("dxvk64 {name}"));
        }
        assert_eq!(failure(&put_back(&pc.x64, &DXVK, &Record::default())), None);
        for name in DXVK {
            assert_eq!(pc.text(name).unwrap(), format!("wine64 {name}"));
        }
        assert_eq!(pc.names(), before);
        assert_eq!(pc.text("d3d11.dll.vuretro-new").unwrap(), "mine");
        assert_eq!(pc.text("d3d11.dll.vuretro-new-2").unwrap(), "mine too");
        assert_eq!(fs::read_link(at("dxgi.dll.vuretro-new")).unwrap(), outside);
        assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
        assert!(!pc.at("nowhere").exists());
        assert!(at("d3d10core.dll.vuretro-new").is_dir());
    }

    /// The two contents that the copy which is killed goes between.
    #[cfg(unix)]
    fn big(kind: u8) -> Vec<u8> {
        vec![kind; 24 << 20]
    }

    #[cfg(unix)]
    fn big_pc(dir: &Path) -> Folder {
        Folder {
            name: "system32",
            target: dir.join("windows"),
            engine: dir.join("a"),
            known: vec![dir.join("b")],
        }
    }

    /// Not a test by itself: the process that the next test kills. It copies for ever.
    #[cfg(unix)]
    #[test]
    #[ignore = "started by a_copy_that_is_killed_leaves_the_library_whole"]
    fn copies_until_it_is_killed() {
        let Some(dir) = std::env::var_os("VURETRO_TEST_KILLED_COPY").map(PathBuf::from) else {
            return;
        };
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < end {
            put_in(
                &big_pc(&dir),
                &dir.join("b"),
                &["x.dll"],
                &Record::default(),
            );
            put_back(&big_pc(&dir), &["x.dll"], &Record::default());
        }
    }

    /// D3 of the first test: a disk without hard links (exFAT) can keep a library beside too. An
    /// empty file that a cut copy left does not count, and no taken name is written over.
    #[test]
    fn a_disk_without_hard_links_keeps_a_library_beside_too() {
        let pc = Pc::new();
        let path = pc.x64.target.join("d3d11.dll");
        let no_links = |_: &Path, _: &Path| Err(io::ErrorKind::Unsupported.into());
        pc.write("d3d11.dll.vuretro-kept", "");
        pc.write("d3d11.dll.vuretro-kept-2", "theirs");
        let before = pc.names();
        for _ in 0..2 {
            let kept = keep_with(&path, b"mine", no_links).unwrap();
            assert_eq!(kept, "d3d11.dll.vuretro-kept-3");
            assert_eq!(pc.text(&kept).unwrap(), "mine");
            assert_eq!(
                pc.names().len(),
                before.len() + 1,
                "one copy, no other file"
            );
        }
        assert_eq!(pc.text("d3d11.dll.vuretro-kept").unwrap(), "");
        assert_eq!(pc.text("d3d11.dll.vuretro-kept-2").unwrap(), "theirs");
    }

    /// Not a test by itself: the process that the next test kills. A library of someone else is
    /// kept beside for ever: its copies are taken away, so that each round makes one.
    #[cfg(unix)]
    #[test]
    #[ignore = "started by a_kept_copy_that_is_killed_has_no_name_of_a_kept_one"]
    fn keeps_until_it_is_killed() {
        let Some(dir) = std::env::var_os("VURETRO_TEST_KILLED_KEEP").map(PathBuf::from) else {
            return;
        };
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < end {
            fs::copy(dir.join("mine"), dir.join("mine.next")).unwrap();
            fs::rename(dir.join("mine.next"), dir.join("windows/x.dll")).unwrap();
            put_back(&big_pc(&dir), &["x.dll"], &Record::default());
            fs::remove_file(dir.join("windows/x.dll.vuretro-kept")).unwrap();
        }
    }

    /// R35: what has the name of a kept copy is whole, also when the copying was killed.
    #[cfg(unix)]
    #[test]
    fn a_kept_copy_that_is_killed_has_no_name_of_a_kept_one() {
        let dir = tempfile::tempdir().unwrap();
        let at = |p: &str| dir.path().join(p);
        for (folder, kind) in [("a", b'a'), ("b", b'b')] {
            fs::create_dir(at(folder)).unwrap();
            fs::write(at(folder).join("x.dll"), big(kind)).unwrap();
        }
        fs::write(at("mine"), big(b'm')).unwrap();
        let beside = || -> Vec<PathBuf> {
            fs::read_dir(at("windows"))
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| !p.ends_with("x.dll"))
                .collect()
        };
        // killed as soon as a file beside is seen; again when that one was finished by then
        let mut cut = false;
        for _ in 0..50 {
            let _ = fs::remove_dir_all(at("windows"));
            fs::create_dir(at("windows")).unwrap();
            let mut keeper = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact"])
                .arg("adapters::renderer_files::tests::keeps_until_it_is_killed")
                .env("VURETRO_TEST_KILLED_KEEP", dir.path())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap();
            while beside().is_empty() {
                let ended = keeper.try_wait().unwrap();
                assert_eq!(ended, None, "it ended, and no copy beside was seen");
                std::thread::yield_now();
            }
            keeper.kill().unwrap();
            keeper.wait().unwrap();
            let there = fs::read(at("windows/x.dll")).unwrap();
            assert!(there == big(b'm') || there == big(b'a'), "half a library");
            for file in beside() {
                let bytes = fs::read(&file).unwrap();
                let name = file.file_name().unwrap().to_string_lossy();
                if name.contains(".vuretro-kept") {
                    assert!(bytes == big(b'm'), "{name}: {} bytes", bytes.len());
                }
                cut |= bytes.len() < big(b'm').len();
            }
            if cut {
                break;
            }
        }
        assert!(cut, "no copy was cut");
    }

    /// R35: a name of a kept copy that is taken is not touched, whatever has it.
    #[cfg(unix)]
    #[test]
    fn a_taken_name_of_a_kept_copy_stays_and_the_next_one_is_used() {
        let pc = Pc::new();
        let at = |name: &str| pc.x64.target.join(name);
        let outside = pc.at("outside.dll");
        fs::write(&outside, "outside").unwrap();
        pc.write("d3d11.dll.vuretro-kept", "");
        std::os::unix::fs::symlink(&outside, at("d3d11.dll.vuretro-kept-2")).unwrap();
        std::os::unix::fs::symlink(pc.at("nowhere"), at("d3d11.dll.vuretro-kept-3")).unwrap();
        fs::create_dir(at("d3d11.dll.vuretro-kept-4")).unwrap();
        pc.write("d3d11.dll.vuretro-new", "theirs");
        pc.write("d3d11.dll", "mine");
        let before = pc.names();
        let done = put_back(&pc.x64, &["d3d11.dll"], &Record::default());
        assert_eq!(done[0].kept.as_deref(), Some("d3d11.dll.vuretro-kept-5"));
        assert_eq!(pc.text("d3d11.dll.vuretro-kept-5").unwrap(), "mine");
        assert_eq!(pc.text("d3d11.dll").unwrap(), "wine64 d3d11.dll");
        assert_eq!(pc.text("d3d11.dll.vuretro-kept").unwrap(), "");
        assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
        assert!(!pc.at("nowhere").exists());
        assert!(at("d3d11.dll.vuretro-kept-4").is_dir());
        assert_eq!(pc.text("d3d11.dll.vuretro-new").unwrap(), "theirs");
        assert_eq!(pc.names().len(), before.len() + 1, "one file more");
    }

    /// R18, the cause of such names: a copy is killed in the middle.
    #[cfg(unix)]
    #[test]
    fn a_copy_that_is_killed_leaves_the_library_whole() {
        let dir = tempfile::tempdir().unwrap();
        let at = |p: &str| dir.path().join(p);
        for (folder, kind) in [("a", b'a'), ("b", b'b'), ("windows", b'a')] {
            fs::create_dir(at(folder)).unwrap();
            fs::write(at(folder).join("x.dll"), big(kind)).unwrap();
        }
        let left = || -> Vec<PathBuf> {
            fs::read_dir(at("windows"))
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| !p.ends_with("x.dll"))
                .collect()
        };
        // killed as soon as an unfinished copy is seen; again when it was finished by then
        for _ in 0..50 {
            let mut copier = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact"])
                .arg("adapters::renderer_files::tests::copies_until_it_is_killed")
                .env("VURETRO_TEST_KILLED_COPY", dir.path())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap();
            while left().is_empty() {
                let ended = copier.try_wait().unwrap();
                assert_eq!(ended, None, "it ended, and no unfinished copy was seen");
                std::thread::yield_now();
            }
            copier.kill().unwrap();
            copier.wait().unwrap();
            let there = fs::read(at("windows/x.dll")).unwrap();
            assert!(there == big(b'a') || there == big(b'b'), "half a library");
            if !left().is_empty() {
                break;
            }
        }
        let cut = left();
        assert_eq!(cut.len(), 1, "no copy was cut");
        let bytes = fs::read(&cut[0]).unwrap();
        // the next start works beside it
        let done = put_in(
            &big_pc(dir.path()),
            &at("b"),
            &["x.dll"],
            &Record::default(),
        );
        assert_eq!(failure(&done), None);
        assert_eq!(fs::read(at("windows/x.dll")).unwrap(), big(b'b'));
        assert_eq!(left(), cut);
        assert_eq!(fs::read(&cut[0]).unwrap(), bytes);
    }
}
