//! Disc images that come inside an archive (`Game (Japan).7z` holding a `.cue` and a `.bin`):
//! look inside without unpacking, unpack, and mend a `.cue` that names its `.bin` differently
//! from the file that was packed (a very common mismatch in shared dumps).

use std::path::{Path, PathBuf};

use crate::archive::extract::{
    self as ex, classify_io, copy_limited, is_7z_link, is_safe_name, is_split_name, map_7z_error,
    map_zip_error, open_new, sweep_links, Counters, Guard,
};
pub use crate::archive::extract::{Control, ExtractError, Extracted, Progress, ReportPolicy};

/// The archive formats this build reads (`rar` is the Cargo feature of the same name, LIC-UNRAR).
pub const SUPPORTED: &[&str] = if cfg!(feature = "rar") {
    &["zip", "7z", "rar"]
} else {
    &["zip", "7z"]
};

/// Extensions of disc images (and the lists that go with them).
const DISC_EXTS: [&str; 9] = [
    "cue", "chd", "pbp", "iso", "img", "m3u", "ccd", "mds", "gdi",
];

fn ext_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn is_archive(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("zip" | "7z" | "rar")
    )
}

/// The files of a `.rar` with their sizes, without unpacking anything.
#[cfg(feature = "rar")]
fn rar_list(archive: &Path) -> Result<Vec<ListEntry>, String> {
    let list = unrar::Archive::new(archive)
        .open_for_listing()
        .map_err(|e| format!("cannot read the rar: {e}"))?;
    let mut out = Vec::new();
    for entry in list {
        let entry = entry.map_err(|e| format!("cannot read the rar: {e}"))?;
        if !entry.is_directory() {
            out.push(ListEntry {
                name: entry.filename.to_string_lossy().into_owned(),
                size: Some(entry.unpacked_size),
            });
        }
    }
    Ok(out)
}

#[cfg(not(feature = "rar"))]
fn rar_list(_archive: &Path) -> Result<Vec<ListEntry>, String> {
    Err("rar archives are not supported in this build".into())
}

/// One file of an archive as its list tells it. `size` is the unpacked size, `None` when the
/// reader cannot tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListEntry {
    pub name: String,
    pub size: Option<u64>,
}

/// The files of an archive with their unpacked sizes, read from its list: nothing is unpacked and
/// nothing is written. Directories are not listed.
pub fn list(archive: &Path) -> Result<Vec<ListEntry>, String> {
    if ext_of(&archive.to_string_lossy()) == "rar" {
        return rar_list(archive);
    }
    let file = std::fs::File::open(archive).map_err(|e| format!("cannot open it: {e}"))?;
    if ext_of(&archive.to_string_lossy()) == "7z" {
        let reader = sevenz_rust2::ArchiveReader::new(file, sevenz_rust2::Password::empty())
            .map_err(|e| format!("cannot read the 7z archive: {e}"))?;
        Ok(reader
            .archive()
            .files
            .iter()
            .filter(|f| !f.is_directory())
            .map(|f| ListEntry {
                name: f.name().to_string(),
                size: Some(f.size()),
            })
            .collect())
    } else {
        let mut zip =
            zip::ZipArchive::new(file).map_err(|e| format!("cannot read the zip: {e}"))?;
        let mut out = Vec::with_capacity(zip.len());
        for i in 0..zip.len() {
            // the raw entry: its header only, so a protected entry is listed too
            let entry = zip
                .by_index_raw(i)
                .map_err(|e| format!("cannot read the zip: {e}"))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry
                .name()
                .map_err(|e| format!("cannot read the zip: {e}"))?
                .into_owned();
            out.push(ListEntry {
                name,
                size: Some(entry.size()),
            });
        }
        Ok(out)
    }
}

/// The names of the files in a `.zip`, `.7z` or `.rar`, without unpacking anything.
pub fn names(archive: &Path) -> Result<Vec<String>, String> {
    Ok(list(archive)?.into_iter().map(|e| e.name).collect())
}

/// Does the archive hold a disc image (and so has to be unpacked to be played)?
pub fn holds_disc(names: &[String]) -> bool {
    names
        .iter()
        .any(|n| DISC_EXTS.contains(&ext_of(n).as_str()))
}

/// What is looked at before anything is opened or made: a name that says "several parts", a
/// format this build does not read.
pub fn precheck(archive: &Path) -> Result<(), ExtractError> {
    let name = archive
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if is_split_name(&name) {
        return Err(ExtractError::Split);
    }
    if ext_of(&name) == "rar" && !cfg!(feature = "rar") {
        return Err(ExtractError::UnsupportedFormat("rar".into()));
    }
    Ok(())
}

/// Unpack everything into `dest` with a stop flag, progress and limits (see `Control`), and the
/// write guard of `archive::extract`: no link is written or created, no file is overwritten, no
/// name leaves `dest`. The files of a stopped or failed unpack stay where they are: the caller
/// removes the folder.
pub fn extract_with(archive: &Path, dest: &Path, ctl: &Control) -> Result<Extracted, ExtractError> {
    precheck(archive)?;
    std::fs::create_dir_all(dest).map_err(|e| classify_io(&e))?;
    let mut done = match ext_of(&archive.to_string_lossy()).as_str() {
        "rar" => rar_extract(archive, dest, ctl)?,
        "7z" => seven_extract(archive, dest, ctl)?,
        _ => zip_extract(archive, dest, ctl)?,
    };
    done.links_removed = sweep_links(dest);
    Ok(done)
}

fn open_archive(archive: &Path) -> Result<std::fs::File, ExtractError> {
    std::fs::File::open(archive).map_err(|e| match classify_io(&e) {
        ExtractError::Io(d) => ExtractError::Io(format!("cannot open it: {d}")),
        other => other,
    })
}

/// Is a zip entry a link (so that it is skipped)?
fn zip_is_link<R: std::io::Read>(e: &zip::read::ZipFile<'_, R>) -> bool {
    e.is_symlink() || e.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000)
}

fn zip_extract(archive: &Path, dest: &Path, ctl: &Control) -> Result<Extracted, ExtractError> {
    let mut zip = zip::ZipArchive::new(open_archive(archive)?).map_err(|e| map_zip_error(&e))?;
    ex::check_entry_count(zip.len() as u64)?;
    // the list first: protected, unsafe names and the count of files, before anything is written
    let mut files_total = 0u64;
    for i in 0..zip.len() {
        let e = zip.by_index_raw(i).map_err(|e| map_zip_error(&e))?;
        if e.encrypted() {
            return Err(ExtractError::Protected("zip".into()));
        }
        let name = e.name().map_err(|e| map_zip_error(&e))?.into_owned();
        if ex::is_rooted_name(&name) || e.enclosed_name().is_none() {
            return Err(ExtractError::UnsafeName(name));
        }
        if !e.is_dir() && !zip_is_link(&e) {
            files_total += 1;
        }
    }
    let mut guard = Guard::new(dest);
    let mut c = Counters::new(files_total);
    let mut out = Extracted::default();
    for i in 0..zip.len() {
        if ctl.cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(ExtractError::Cancelled);
        }
        let mut entry = zip.by_index(i).map_err(|e| map_zip_error(&e))?;
        let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
        let rel = entry
            .enclosed_name()
            .ok_or_else(|| ExtractError::UnsafeName(name.clone()))?;
        if entry.is_dir() {
            guard.make_dir(&rel)?;
            continue;
        }
        if zip_is_link(&entry) {
            out.links_skipped += 1;
            continue;
        }
        let path = guard.file_path(&rel)?;
        let mut file = open_new(&path, &rel.to_string_lossy().replace('\\', "/"))?;
        let declared = entry.size();
        copy_limited(&mut entry, &mut file, Some(declared), &mut c, ctl).map_err(|e| match e {
            // the zip reader itself notices an entry that holds more than its header says
            ExtractError::Corrupt(d) if d.contains("larger than its declared") => {
                ExtractError::LargerThanDeclared
            }
            other => other,
        })?;
        c.file_done(ctl);
        out.files += 1;
    }
    c.finish(ctl);
    out.bytes = c.bytes_done;
    Ok(out)
}

fn seven_extract(archive: &Path, dest: &Path, ctl: &Control) -> Result<Extracted, ExtractError> {
    let mut files_total = 0u64;
    {
        let reader = sevenz_rust2::ArchiveReader::new(
            open_archive(archive)?,
            sevenz_rust2::Password::empty(),
        )
        .map_err(|e| map_7z_error(&e))?;
        let files = &reader.archive().files;
        ex::check_entry_count(files.len() as u64)?;
        for f in files {
            let name = f.name().replace('\\', "/");
            if !is_safe_name(&name) {
                return Err(ExtractError::UnsafeName(f.name().to_string()));
            }
            if !f.is_directory()
                && !(f.has_windows_attributes && is_7z_link(f.windows_attributes()))
            {
                files_total += 1;
            }
        }
    }
    let mut guard = Guard::new(dest);
    let mut c = Counters::new(files_total);
    let mut out = Extracted::default();
    let mut failure: Option<ExtractError> = None;
    let result =
        sevenz_rust2::decompress_file_with_extract_fn(archive, dest, |entry, reader, path| {
            let mut step = || -> Result<(), ExtractError> {
                if ctl.cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    return Err(ExtractError::Cancelled);
                }
                let rel = path
                    .strip_prefix(dest)
                    .map_err(|_| ExtractError::UnsafeName(entry.name().to_string()))?;
                if entry.is_directory() {
                    return guard.make_dir(rel);
                }
                if entry.has_windows_attributes && is_7z_link(entry.windows_attributes()) {
                    out.links_skipped += 1;
                    return Ok(());
                }
                let file_path = guard.file_path(rel)?;
                let mut file = open_new(&file_path, &rel.to_string_lossy().replace('\\', "/"))?;
                copy_limited(reader, &mut file, Some(entry.size()), &mut c, ctl)?;
                c.file_done(ctl);
                out.files += 1;
                Ok(())
            };
            match step() {
                Ok(()) => Ok(true),
                Err(e) => {
                    failure = Some(e);
                    Err(sevenz_rust2::Error::Other("stopped".into()))
                }
            }
        });
    if let Some(f) = failure {
        return Err(f);
    }
    result.map_err(|e| map_7z_error(&e))?;
    c.finish(ctl);
    out.bytes = c.bytes_done;
    Ok(out)
}

#[cfg(feature = "rar")]
fn rar_error(e: &unrar::error::UnrarError) -> ExtractError {
    use unrar::error::Code;
    match e.code {
        Code::MissingPassword | Code::BadPassword => ExtractError::Protected("rar".into()),
        Code::BadData | Code::BadArchive | Code::UnknownFormat => {
            ExtractError::Corrupt(e.to_string())
        }
        _ => ExtractError::Io(e.to_string()),
    }
}

#[cfg(feature = "rar")]
fn rar_facts(e: &unrar::FileHeader) -> ex::RarFacts {
    ex::RarFacts {
        name: e.filename.to_string_lossy().into_owned(),
        is_dir: e.is_directory(),
        is_encrypted: e.is_encrypted(),
        is_split: e.is_split(),
        unpacked_size: e.unpacked_size,
        file_attr: e.file_attr,
    }
}

/// rar: the crate unpacks one whole entry per call and has no stop callback, so the stop flag is
/// looked at between entries only (REQ-WIZA-41, the accepted limit). Not run on a real rar: no
/// rar file or writer exists in the project (only the pure `rar_before` is tested).
#[cfg(feature = "rar")]
fn rar_extract(archive: &Path, dest: &Path, ctl: &Control) -> Result<Extracted, ExtractError> {
    use std::path::Path as P;
    if unrar::Archive::new(archive).is_multipart() {
        return Err(ExtractError::Split);
    }
    // the headers first: protected, split, unsafe names, the count and the files to unpack
    let mut files_total = 0u64;
    let mut count = 0u64;
    let list = unrar::Archive::new(archive)
        .open_for_listing()
        .map_err(|e| rar_error(&e))?;
    for entry in list {
        let entry = entry.map_err(|e| rar_error(&e))?;
        count += 1;
        ex::check_entry_count(count)?;
        let name = entry.filename.to_string_lossy().into_owned();
        if !is_safe_name(&name) {
            return Err(ExtractError::UnsafeName(name));
        }
        if entry.is_encrypted() {
            return Err(ExtractError::Protected("rar".into()));
        }
        if entry.is_split() {
            return Err(ExtractError::Split);
        }
        if !entry.is_directory() && !ex::is_rar_link(entry.file_attr) {
            files_total += 1;
        }
    }
    let mut guard = Guard::new(dest);
    let mut c = Counters::new(files_total);
    let mut out = Extracted::default();
    let mut open = unrar::Archive::new(archive)
        .open_for_processing()
        .map_err(|e| rar_error(&e))?;
    while let Some(header) = open.read_header().map_err(|e| rar_error(&e))? {
        let facts = rar_facts(header.entry());
        let rel = P::new(&facts.name);
        open = match ex::rar_before(ctl, c.bytes_done, &facts)? {
            ex::RarAction::MakeDir => {
                guard.make_dir(rel)?;
                header.skip().map_err(|e| rar_error(&e))?
            }
            ex::RarAction::SkipLink => {
                out.links_skipped += 1;
                header.skip().map_err(|e| rar_error(&e))?
            }
            ex::RarAction::Extract => {
                // the crate writes the file itself: look first that nothing is there (a link
                // included) and that no folder on the way is a link
                let path = guard.file_path(rel)?;
                if std::fs::symlink_metadata(&path).is_ok() {
                    return Err(ExtractError::NameCollision(facts.name.clone()));
                }
                let next = header.extract_with_base(dest).map_err(|e| rar_error(&e))?;
                c.add_bytes(facts.unpacked_size, ctl);
                c.file_done(ctl);
                out.files += 1;
                next
            }
        };
    }
    c.finish(ctl);
    out.bytes = c.bytes_done;
    Ok(out)
}

#[cfg(not(feature = "rar"))]
fn rar_extract(_archive: &Path, _dest: &Path, _ctl: &Control) -> Result<Extracted, ExtractError> {
    Err(ExtractError::UnsupportedFormat("rar".into()))
}

/// Unpack everything into `dest`: no stop, no progress, no limits (the library import). Same
/// text errors as before; names that would leave `dest` are refused.
pub fn extract(archive: &Path, dest: &Path) -> Result<(), String> {
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let ctl = Control::new(&cancel, &|_: &Progress| {});
    extract_with(archive, dest, &ctl)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Every file under `dir`, in a stable order.
pub fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = walkdir::WalkDir::new(dir)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .collect();
    out.sort();
    out
}

/// The `FILE "name"` entries of a cue sheet, in order.
fn cue_files(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("FILE"))
        .filter_map(|r| r.split('"').nth(1))
        .map(str::to_string)
        .collect()
}

/// Make each `.cue` under `dir` point at files that exist. When the names it uses are not
/// there, and the files nothing refers to are as many as the missing ones, they are the
/// same files under other names: the sheet is rewritten to use them, in order.
pub fn mend_cues(dir: &Path) {
    let all = files_under(dir);
    let cues: Vec<&PathBuf> = all
        .iter()
        .filter(|p| ext_of(&p.to_string_lossy()) == "cue")
        .collect();
    let name_of = |p: &Path| {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let mut referenced: Vec<String> = Vec::new();
    for c in &cues {
        if let Ok(t) = std::fs::read_to_string(c) {
            referenced.extend(cue_files(&t));
        }
    }
    let loose: Vec<String> = all
        .iter()
        .filter(|p| {
            !["cue", "m3u", "html", "txt", "nfo"].contains(&ext_of(&p.to_string_lossy()).as_str())
        })
        .map(|p| name_of(p))
        .filter(|n| !referenced.iter().any(|r| r.eq_ignore_ascii_case(n)))
        .collect();
    for c in cues {
        let Ok(text) = std::fs::read_to_string(c) else {
            continue;
        };
        let folder = c.parent().unwrap_or(dir);
        let missing: Vec<String> = cue_files(&text)
            .into_iter()
            .filter(|n| !folder.join(n).is_file())
            .collect();
        if missing.is_empty() || missing.len() != loose.len() {
            continue;
        }
        let mut fixed = text.clone();
        for (old, new) in missing.iter().zip(&loose) {
            fixed = fixed.replace(&format!("\"{old}\""), &format!("\"{new}\""));
        }
        let _ = std::fs::write(c, fixed);
    }
}

/// The files to import from an unpacked archive: an `.m3u` when there is one (a multi-disc
/// game), else every `.cue`, else the disc images that need nothing beside them.
pub fn entry_points(dir: &Path) -> Vec<PathBuf> {
    let all = files_under(dir);
    for set in [
        &["m3u"][..],
        &["cue"],
        &["chd", "pbp", "iso", "img", "ccd", "mds", "gdi"],
    ] {
        let found: Vec<PathBuf> = all
            .iter()
            .filter(|p| set.contains(&ext_of(&p.to_string_lossy()).as_str()))
            .cloned()
            .collect();
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::fixtures::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    #[test]
    fn a_zip_with_zstd_entries_unpacks() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("Game.zip");
        let data: &[u8] = b"hello zstd";
        raw_zip(&z, &[("Game/data.pac", 93, zstd_frame(data), data)]);
        let out = dir.path().join("out");
        extract(&z, &out).expect("a zstd entry (zip method 93) must unpack");
        assert_eq!(std::fs::read(out.join("Game/data.pac")).unwrap(), data);
    }

    /// Fixed bytes of a zip with one zstd entry (`Game/data.pac` = "hello zstd"), 143 bytes.
    /// Origin: written once by a small script (Python `struct` + `zlib.crc32`, not by the code
    /// under test) as a zip with method 93 and a one-raw-block zstd frame. It proves the reader
    /// and does not depend on which zstd backend is built.
    const ZSTD_ZIP: [u8; 143] = [
        0x50, 0x4b, 0x03, 0x04, 0x14, 0x00, 0x00, 0x00, 0x5d, 0x00, 0x00, 0x00, 0x21, 0x00, 0xb5,
        0x66, 0xc6, 0x97, 0x13, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x00, 0x00, 0x00,
        0x47, 0x61, 0x6d, 0x65, 0x2f, 0x64, 0x61, 0x74, 0x61, 0x2e, 0x70, 0x61, 0x63, 0x28, 0xb5,
        0x2f, 0xfd, 0x20, 0x0a, 0x51, 0x00, 0x00, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x20, 0x7a, 0x73,
        0x74, 0x64, 0x50, 0x4b, 0x01, 0x02, 0x14, 0x00, 0x14, 0x00, 0x00, 0x00, 0x5d, 0x00, 0x00,
        0x00, 0x21, 0x00, 0xb5, 0x66, 0xc6, 0x97, 0x13, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00,
        0x0d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x47, 0x61, 0x6d, 0x65, 0x2f, 0x64, 0x61, 0x74, 0x61, 0x2e, 0x70, 0x61,
        0x63, 0x50, 0x4b, 0x05, 0x06, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x3b, 0x00,
        0x00, 0x00, 0x3e, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];

    #[test]
    fn a_checked_in_zip_with_a_zstd_entry_unpacks() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("fixed.zip");
        std::fs::write(&z, ZSTD_ZIP).unwrap();
        let out = dir.path().join("out");
        extract(&z, &out).expect("a zstd entry (zip method 93) must unpack");
        assert_eq!(
            std::fs::read(out.join("Game/data.pac")).unwrap(),
            b"hello zstd"
        );
    }

    #[test]
    fn a_zip_mixing_stored_and_zstd_entries_unpacks_both() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("mixed.zip");
        let (a, b): (&[u8], &[u8]) = (b"plain bytes", b"zstd bytes");
        raw_zip(
            &z,
            &[
                ("G/a.dat", 0, a.to_vec(), a),
                ("G/b.pac", 93, zstd_frame(b), b),
                ("G/c.dat", 0, a.to_vec(), a),
            ],
        );
        let out = dir.path().join("out");
        extract(&z, &out).expect("mixed methods must unpack");
        assert_eq!(std::fs::read(out.join("G/a.dat")).unwrap(), a);
        assert_eq!(std::fs::read(out.join("G/b.pac")).unwrap(), b);
        assert_eq!(std::fs::read(out.join("G/c.dat")).unwrap(), a);
    }

    #[test]
    fn a_corrupt_zstd_entry_is_a_text_error_not_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("bad.zip");
        let data: &[u8] = b"hello zstd";
        let mut frame = zstd_frame(data);
        frame[..4].copy_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]); // not a zstd frame any more
        raw_zip(&z, &[("G/b.pac", 93, frame, data)]);
        let err = extract(&z, &dir.path().join("out")).unwrap_err();
        assert!(!err.is_empty(), "{err}");
        let mut cut = zstd_frame(data);
        cut.truncate(8); // a frame cut short
        raw_zip(&z, &[("G/b.pac", 93, cut, data)]);
        assert!(extract(&z, &dir.path().join("out2")).is_err());
    }

    #[test]
    fn an_archive_with_a_disc_is_told_from_one_with_a_rom_set() {
        let dir = tempfile::tempdir().unwrap();
        let disc = dir.path().join("g.zip");
        zip_with(
            &disc,
            &[("g.cue", "x"), ("g.bin", "y"), ("readme.html", "z")],
        );
        assert!(holds_disc(&names(&disc).unwrap()));
        let rom = dir.path().join("mslug.zip");
        zip_with(&rom, &[("201-p1.p1", "x"), ("201-c1.c1", "y")]);
        assert!(!holds_disc(&names(&rom).unwrap()));
        assert!(names(&dir.path().join("none.zip")).is_err());
    }

    #[test]
    fn a_7z_is_listed_and_unpacked_too() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("g.cue"), "FILE \"g.bin\" BINARY\n").unwrap();
        std::fs::write(src.join("g.bin"), "data").unwrap();
        let archive = dir.path().join("g.7z");
        sevenz_rust2::compress_to_path(&src, &archive).unwrap();
        let list = names(&archive).unwrap();
        assert!(holds_disc(&list), "{list:?}");
        let out = dir.path().join("out");
        extract(&archive, &out).unwrap();
        assert_eq!(std::fs::read_to_string(out.join("g.bin")).unwrap(), "data");
    }

    #[test]
    fn a_cue_that_names_another_file_is_mended_and_a_right_one_is_left() {
        let dir = tempfile::tempdir().unwrap();
        let wrong =
            "FILE \"Game [SLPS-1].bin\" BINARY\n  TRACK 01 MODE2/2352\n    INDEX 01 00:00:00\n";
        std::fs::write(dir.path().join("Game.cue"), wrong).unwrap();
        std::fs::write(dir.path().join("Game.bin"), "d").unwrap();
        std::fs::write(dir.path().join("readme.html"), "r").unwrap();
        mend_cues(dir.path());
        let fixed = std::fs::read_to_string(dir.path().join("Game.cue")).unwrap();
        assert!(fixed.contains("FILE \"Game.bin\""), "{fixed}");
        // already right: untouched
        mend_cues(dir.path());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("Game.cue")).unwrap(),
            fixed
        );
        // two files and one name: cannot tell which, so it is left for the import to refuse
        std::fs::write(dir.path().join("Other.bin"), "d").unwrap();
        std::fs::write(dir.path().join("Game.cue"), wrong).unwrap();
        mend_cues(dir.path());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("Game.cue")).unwrap(),
            wrong
        );
    }

    #[test]
    fn entry_points_prefer_the_playlist_then_the_cues() {
        let dir = tempfile::tempdir().unwrap();
        for f in ["a.cue", "a.bin", "b.cue", "b.bin"] {
            std::fs::write(dir.path().join(f), "x").unwrap();
        }
        assert_eq!(entry_points(dir.path()).len(), 2);
        std::fs::write(dir.path().join("all.m3u"), "a.cue\nb.cue\n").unwrap();
        let one = entry_points(dir.path());
        assert_eq!(one.len(), 1);
        assert!(one[0].ends_with("all.m3u"));
        assert!(entry_points(&dir.path().join("nothing")).is_empty());
    }

    /// Written by Python's zipfile, not by the zip crate this program uses.
    const PYTHON_ZIP: &[u8] = &[
        80, 75, 3, 4, 20, 0, 0, 0, 8, 0, 0, 0, 33, 80, 227, 81, 61, 141, 10, 0, 0, 0, 23, 0, 0, 0,
        5, 0, 0, 0, 97, 46, 98, 105, 110, 203, 72, 205, 201, 201, 87, 200, 64, 39, 1, 80, 75, 3, 4,
        20, 0, 0, 0, 8, 0, 0, 0, 33, 80, 105, 17, 31, 182, 8, 0, 0, 0, 6, 0, 0, 0, 9, 0, 0, 0, 100,
        105, 114, 47, 98, 46, 116, 120, 116, 43, 78, 77, 206, 207, 75, 1, 0, 80, 75, 1, 2, 20, 3,
        20, 0, 0, 0, 8, 0, 0, 0, 33, 80, 227, 81, 61, 141, 10, 0, 0, 0, 23, 0, 0, 0, 5, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 128, 1, 0, 0, 0, 0, 97, 46, 98, 105, 110, 80, 75, 1, 2, 20, 3, 20, 0,
        0, 0, 8, 0, 0, 0, 33, 80, 105, 17, 31, 182, 8, 0, 0, 0, 6, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 128, 1, 45, 0, 0, 0, 100, 105, 114, 47, 98, 46, 116, 120, 116, 80, 75, 5, 6, 0,
        0, 0, 0, 2, 0, 2, 0, 106, 0, 0, 0, 92, 0, 0, 0, 0, 0,
    ];

    /// Written by Python's zipfile, not by the zip crate this program uses.
    const PYTHON_ZIP_WITH_AN_ESCAPING_NAME: &[u8] = &[
        80, 75, 3, 4, 20, 0, 0, 0, 8, 0, 0, 0, 33, 80, 146, 84, 169, 190, 6, 0, 0, 0, 4, 0, 0, 0,
        8, 0, 0, 0, 103, 111, 111, 100, 46, 116, 120, 116, 75, 203, 204, 75, 5, 0, 80, 75, 3, 4,
        20, 0, 0, 0, 8, 0, 0, 0, 33, 80, 91, 12, 248, 146, 9, 0, 0, 0, 7, 0, 0, 0, 11, 0, 0, 0, 46,
        46, 47, 101, 118, 105, 108, 46, 116, 120, 116, 75, 45, 78, 78, 44, 72, 77, 1, 0, 80, 75, 1,
        2, 20, 3, 20, 0, 0, 0, 8, 0, 0, 0, 33, 80, 146, 84, 169, 190, 6, 0, 0, 0, 4, 0, 0, 0, 8, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 1, 0, 0, 0, 0, 103, 111, 111, 100, 46, 116, 120, 116,
        80, 75, 1, 2, 20, 3, 20, 0, 0, 0, 8, 0, 0, 0, 33, 80, 91, 12, 248, 146, 9, 0, 0, 0, 7, 0,
        0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 1, 44, 0, 0, 0, 46, 46, 47, 101, 118, 105,
        108, 46, 116, 120, 116, 80, 75, 5, 6, 0, 0, 0, 0, 2, 0, 2, 0, 111, 0, 0, 0, 94, 0, 0, 0, 0,
        0,
    ];

    #[test]
    fn a_zip_written_by_another_program_is_listed_and_unpacked() {
        let dir = tempfile::tempdir().unwrap();
        let zip = dir.path().join("python.zip");
        std::fs::write(&zip, PYTHON_ZIP).unwrap();
        let mut names = names(&zip).unwrap();
        names.sort();
        assert_eq!(names, ["a.bin", "dir/b.txt"]);
        let out = dir.path().join("out");
        extract(&zip, &out).unwrap();
        assert_eq!(
            std::fs::read(out.join("a.bin")).unwrap(),
            b"hello hello hello hello"
        );
        assert_eq!(std::fs::read(out.join("dir/b.txt")).unwrap(), b"second");
    }

    #[test]
    fn a_name_that_leaves_the_folder_is_refused_and_nothing_escapes() {
        let dir = tempfile::tempdir().unwrap();
        let zip = dir.path().join("evil.zip");
        std::fs::write(&zip, PYTHON_ZIP_WITH_AN_ESCAPING_NAME).unwrap();
        let out = dir.path().join("inner").join("out");
        let err = extract(&zip, &out).unwrap_err();
        assert!(err.contains("unsafe file name"), "{err}");
        assert!(err.contains("evil.txt"), "{err}");
        // not beside the folder, nor anywhere above it
        assert!(!out.parent().unwrap().join("evil.txt").exists());
        assert!(!dir.path().join("evil.txt").exists());
    }

    #[test]
    fn a_rar_is_an_archive_and_a_broken_one_says_so() {
        assert!(is_archive(Path::new("g.rar")) && is_archive(Path::new("G.RAR")));
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("bad.rar");
        std::fs::write(&bad, "this is not a rar").unwrap();
        assert!(names(&bad).is_err());
        assert!(extract(&bad, &dir.path().join("out")).is_err());
    }

    #[test]
    fn names_that_leave_the_folder_are_unsafe() {
        assert!(is_safe_name("game.cue") && is_safe_name("disc/game.cue"));
        assert!(
            !is_safe_name("../evil.bin")
                && !is_safe_name("/etc/passwd")
                && !is_safe_name("a/../../b")
        );
    }

    #[test]
    fn the_list_of_a_zip_and_a_7z_gives_every_file_with_its_unpacked_size() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("g.zip");
        zip_with(&z, &[("G/a.bin", "12345"), ("G/sub/b.txt", "xy")]);
        let mut got = list(&z).unwrap();
        got.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(
            got,
            [
                ListEntry {
                    name: "G/a.bin".into(),
                    size: Some(5)
                },
                ListEntry {
                    name: "G/sub/b.txt".into(),
                    size: Some(2)
                }
            ]
        );
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.join("d")).unwrap();
        std::fs::write(src.join("d/x.dat"), "abcdefg").unwrap();
        let seven = dir.path().join("g.7z");
        sevenz_rust2::compress_to_path(&src, &seven).unwrap();
        let got = list(&seven).unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].name.ends_with("x.dat"));
        assert_eq!(got[0].size, Some(7));
        // names() is the same list without the sizes
        assert_eq!(
            names(&seven).unwrap(),
            got.iter().map(|e| e.name.clone()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn listing_does_not_write_anything_and_a_broken_archive_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("g.zip");
        zip_with(&z, &[("a", "1")]);
        let before: Vec<_> = std::fs::read_dir(dir.path()).unwrap().flatten().collect();
        list(&z).unwrap();
        assert_eq!(
            std::fs::read_dir(dir.path()).unwrap().flatten().count(),
            before.len()
        );
        let bad = dir.path().join("bad.zip");
        std::fs::write(&bad, "not a zip").unwrap();
        assert!(list(&bad).is_err());
        let bad_rar = dir.path().join("bad.rar");
        std::fs::write(&bad_rar, "not a rar").unwrap();
        assert!(list(&bad_rar).is_err());
    }

    // --- extract_with (step 3a) -----------------------------------------------------------------

    fn go(archive: &Path, out: &Path) -> Result<Extracted, ExtractError> {
        let cancel = AtomicBool::new(false);
        extract_with(archive, out, &Control::new(&cancel, &|_: &Progress| {}))
    }

    fn bytes(s: &str) -> Vec<u8> {
        s.as_bytes().to_vec()
    }

    fn expect(files: &[(&str, &str)]) -> std::collections::BTreeMap<String, Vec<u8>> {
        files
            .iter()
            .map(|(k, v)| (k.to_string(), bytes(v)))
            .collect()
    }

    #[test]
    fn a_zip_of_stored_deflated_and_zstd_entries_gives_the_same_tree() {
        let dir = tempfile::tempdir().unwrap();
        // stored and deflated through the writer
        let z = dir.path().join("a.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&z).unwrap());
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let deflated = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        w.start_file("G/stored.dat", stored).unwrap();
        w.write_all(b"stored bytes").unwrap();
        w.start_file("G/sub/deflated.dat", deflated).unwrap();
        w.write_all(&b"abc".repeat(1000)).unwrap();
        w.add_directory("G/empty/", stored).unwrap();
        w.finish().unwrap();
        let out = dir.path().join("out");
        let got = go(&z, &out).unwrap();
        assert_eq!(got.files, 2);
        let mut want = expect(&[("G/stored.dat", "stored bytes")]);
        want.insert("G/sub/deflated.dat".into(), b"abc".repeat(1000));
        assert_eq!(tree(&out), want);
        assert!(out.join("G/empty").is_dir(), "an empty folder is kept");
        // stored and zstd together (the BlazBlue mix)
        let m = dir.path().join("mix.zip");
        let (a, b): (&[u8], &[u8]) = (b"plain bytes", b"zstd bytes");
        raw_zip(
            &m,
            &[
                ("G/a.dat", 0, a.to_vec(), a),
                ("G/b.pac", 93, zstd_frame(b), b),
            ],
        );
        let out = dir.path().join("out2");
        go(&m, &out).unwrap();
        assert_eq!(
            tree(&out),
            expect(&[("G/a.dat", "plain bytes"), ("G/b.pac", "zstd bytes")])
        );
    }

    #[test]
    fn a_7z_gives_the_same_tree() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("a.7z");
        seven_with(
            &z,
            &[
                ("G/a.dat", b"first", None),
                ("G/sub/b.dat", b"second", None),
            ],
        );
        let out = dir.path().join("out");
        let got = go(&z, &out).unwrap();
        assert_eq!(got.files, 2);
        assert_eq!(
            tree(&out),
            expect(&[("G/a.dat", "first"), ("G/sub/b.dat", "second")])
        );
    }

    #[test]
    fn the_reports_of_a_zip_and_a_7z_end_at_the_totals() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("a.zip");
        zip_with(&z, &[("G/a", "12345"), ("G/b", "123")]);
        let s = dir.path().join("a.7z");
        seven_with(&s, &[("G/a", b"12345", None), ("G/b", b"123", None)]);
        for (i, archive) in [z, s].iter().enumerate() {
            let cancel = AtomicBool::new(false);
            let seen = Mutex::new(Vec::new());
            let rec = |p: &Progress| seen.lock().unwrap().push(p.clone());
            let mut ctl = Control::new(&cancel, &rec);
            ctl.declared_total = Some(8);
            extract_with(archive, &dir.path().join(format!("out{i}")), &ctl).unwrap();
            let seen = seen.lock().unwrap();
            let last = seen.last().expect("at least the last report");
            assert_eq!(
                (
                    last.files_done,
                    last.files_total,
                    last.bytes_done,
                    last.bytes_total
                ),
                (2, 2, 8, Some(8)),
                "{archive:?}"
            );
            assert!(seen.windows(2).all(|w| w[0].bytes_done <= w[1].bytes_done));
        }
    }

    #[test]
    fn a_zip_that_holds_more_than_its_headers_say_is_stopped() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("lie.zip");
        lying_zip(&z, "G/big.dat", 10 << 20, 1024); // says 1 KB, holds 10 MB
        let out = dir.path().join("out");
        let cancel = AtomicBool::new(false);
        let mut ctl = Control::new(&cancel, &|_: &Progress| {});
        ctl.declared_total = Some(1024);
        ctl.margin = 1_000_000 - 1024; // total + margin = 1 MB
        let err = extract_with(&z, &out, &ctl).unwrap_err();
        assert_eq!(err, ExtractError::LargerThanDeclared);
        let written: u64 = tree(&out).values().map(|v| v.len() as u64).sum();
        assert!(written <= 1_000_000, "{written}");
    }

    #[test]
    fn an_honest_zip_is_stopped_when_the_total_passes_the_list_plus_the_margin() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("a.zip");
        let big = vec![7u8; 3 << 20];
        let name = "G/big.dat";
        raw_zip(&z, &[(name, 0, big.clone(), &big)]);
        let cancel = AtomicBool::new(false);
        let mut ctl = Control::new(&cancel, &|_: &Progress| {});
        ctl.declared_total = Some(1000); // the list said 1000 bytes in all
        ctl.margin = 1_000_000;
        assert_eq!(
            go_with(&z, &dir.path().join("out"), &ctl),
            Err(ExtractError::LargerThanDeclared)
        );
        // with the true total the same archive unpacks
        ctl.declared_total = Some(3 << 20);
        go_with(&z, &dir.path().join("out2"), &ctl).unwrap();
    }

    fn go_with(archive: &Path, out: &Path, ctl: &Control) -> Result<Extracted, ExtractError> {
        extract_with(archive, out, ctl)
    }

    #[test]
    fn an_encrypted_zip_is_protected_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("p.zip");
        let data: &[u8] = b"secret";
        raw_zip_flags(&z, &[("G/a.dat", 0, data.to_vec(), data)], 1);
        let out = dir.path().join("out");
        assert_eq!(go(&z, &out), Err(ExtractError::Protected("zip".into())));
        assert!(
            !out.exists() || listing(&out).len() <= 1,
            "{:?}",
            listing(&out)
        );
        assert!(tree(&out).is_empty());
    }

    #[test]
    fn names_that_leave_the_folder_are_refused_before_anything_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let data: &[u8] = b"x";
        for bad in [
            "../evil.exe",
            "/abs/evil.exe",
            "..\\evil.exe",
            "a/../../evil.exe",
        ] {
            let z = dir.path().join("evil.zip");
            raw_zip(
                &z,
                &[
                    ("G/good.txt", 0, data.to_vec(), data),
                    (bad, 0, data.to_vec(), data),
                ],
            );
            let out = dir.path().join("inner").join("out");
            let _ = std::fs::remove_dir_all(dir.path().join("inner"));
            let err = go(&z, &out).unwrap_err();
            assert!(matches!(err, ExtractError::UnsafeName(_)), "{bad}: {err:?}");
            assert!(
                tree(&out).is_empty(),
                "{bad}: nothing is written, not even the good file"
            );
            assert!(!dir.path().join("evil.exe").exists(), "{bad}");
            assert!(!dir.path().join("inner/evil.exe").exists(), "{bad}");
        }
    }

    #[test]
    fn a_7z_name_that_leaves_the_folder_is_refused_before_anything_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("evil.7z");
        seven_with(
            &z,
            &[("G/good.txt", b"x", None), ("../evil.txt", b"x", None)],
        );
        let out = dir.path().join("inner").join("out");
        let err = go(&z, &out).unwrap_err();
        assert!(matches!(err, ExtractError::UnsafeName(_)), "{err:?}");
        assert!(tree(&out).is_empty());
        assert!(!dir.path().join("inner/evil.txt").exists());
        assert!(!dir.path().join("evil.txt").exists());
    }

    #[test]
    fn a_link_entry_in_a_zip_is_skipped_and_counted() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("l.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&z).unwrap());
        w.start_file("G/real.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        w.write_all(b"real").unwrap();
        w.add_symlink("G/link", "/etc", zip::write::SimpleFileOptions::default())
            .unwrap();
        w.add_symlink("G/up", "../..", zip::write::SimpleFileOptions::default())
            .unwrap();
        w.finish().unwrap();
        let out = dir.path().join("out");
        let got = go(&z, &out).unwrap();
        assert_eq!(got.links_skipped, 2);
        assert_eq!(got.files, 1);
        assert!(std::fs::symlink_metadata(out.join("G/link")).is_err());
        assert!(std::fs::symlink_metadata(out.join("G/up")).is_err());
        assert_eq!(tree(&out), expect(&[("G/real.txt", "real")]));
    }

    #[test]
    fn a_link_entry_in_a_7z_is_skipped_by_its_attribute_word() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("l.7z");
        let link_attr = 0x8000 | (0o120777u32 << 16);
        let file_attr = 0x8000 | (0o100644u32 << 16);
        seven_with(
            &z,
            &[
                ("G/real.txt", b"real", Some(file_attr)),
                ("G/link", b"/etc", Some(link_attr)),
            ],
        );
        let out = dir.path().join("out");
        let got = go(&z, &out).unwrap();
        assert_eq!(got.links_skipped, 1);
        assert!(std::fs::symlink_metadata(out.join("G/link")).is_err());
        assert_eq!(tree(&out), expect(&[("G/real.txt", "real")]));
    }

    #[cfg(unix)]
    #[test]
    fn nothing_is_written_through_a_link_that_is_already_there() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        let z = dir.path().join("a.zip");
        zip_with(&z, &[("evil/x.txt", "pwned")]);
        let s = dir.path().join("a.7z");
        seven_with(&s, &[("evil/x.txt", b"pwned", None)]);
        for archive in [&z, &s] {
            let out = dir.path().join("out");
            let _ = std::fs::remove_dir_all(&out);
            std::fs::create_dir_all(&out).unwrap();
            std::os::unix::fs::symlink(&outside, out.join("evil")).unwrap();
            let err = go(archive, &out).unwrap_err();
            assert!(
                matches!(err, ExtractError::UnsafeName(_)),
                "{archive:?}: {err:?}"
            );
            assert_eq!(
                std::fs::read_dir(&outside).unwrap().count(),
                0,
                "{archive:?}"
            );
        }
        // a file that is a link: not written through either
        let target = dir.path().join("target.txt");
        std::fs::write(&target, "mine").unwrap();
        let out = dir.path().join("out2");
        std::fs::create_dir_all(&out).unwrap();
        std::os::unix::fs::symlink(&target, out.join("x.txt")).unwrap();
        let z2 = dir.path().join("b.zip");
        zip_with(&z2, &[("x.txt", "pwned")]);
        assert!(go(&z2, &out).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"mine");
    }

    #[test]
    fn two_files_that_differ_only_in_case_are_an_error_on_a_case_insensitive_disk() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("c.zip");
        zip_with(&z, &[("Data/x.txt", "upper"), ("data/x.txt", "lower")]);
        let out = dir.path().join("out");
        std::fs::create_dir_all(&out).unwrap();
        let insensitive = case_insensitive(dir.path());
        let got = go(&z, &out);
        if insensitive {
            assert!(
                matches!(&got, Err(ExtractError::NameCollision(n)) if n.eq_ignore_ascii_case("data/x.txt")),
                "{got:?}"
            );
            // the first file was not overwritten
            assert_eq!(std::fs::read(out.join("Data/x.txt")).unwrap(), b"upper");
        } else {
            // a case-sensitive disk keeps both (REQ-WIZA-56)
            got.unwrap();
            assert_eq!(std::fs::read(out.join("Data/x.txt")).unwrap(), b"upper");
            assert_eq!(std::fs::read(out.join("data/x.txt")).unwrap(), b"lower");
        }
        eprintln!("case-insensitive volume: {insensitive}");
    }

    #[test]
    fn the_same_name_twice_is_never_an_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b): (&[u8], &[u8]) = (b"one", b"two");
        // 7z keeps both entries: the second is a collision, the first is not overwritten
        let s = dir.path().join("d.7z");
        seven_with(&s, &[("a.txt", a, None), ("a.txt", b, None)]);
        let out = dir.path().join("out");
        let got = go(&s, &out);
        assert!(
            matches!(got, Err(ExtractError::NameCollision(_))),
            "{got:?}"
        );
        assert_eq!(std::fs::read(out.join("a.txt")).unwrap(), b"one");
        // the zip reader merges two entries of one name into one before we see them: whichever
        // it keeps, the file is written once
        let z = dir.path().join("d.zip");
        raw_zip(
            &z,
            &[("a.txt", 0, a.to_vec(), a), ("a.txt", 0, b.to_vec(), b)],
        );
        let out = dir.path().join("out2");
        match go(&z, &out) {
            Ok(done) => assert_eq!(done.files, 1),
            Err(e) => assert!(matches!(e, ExtractError::NameCollision(_)), "{e:?}"),
        }
        assert_eq!(tree(&out).len(), 1);
    }

    #[test]
    fn an_archive_inside_the_archive_stays_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let inner = dir.path().join("inner.zip");
        zip_with(&inner, &[("deep/secret.txt", "inside")]);
        let z = dir.path().join("outer.zip");
        let inner_bytes = std::fs::read(&inner).unwrap();
        raw_zip(&z, &[("inner.zip", 0, inner_bytes.clone(), &inner_bytes)]);
        let out = dir.path().join("out");
        go(&z, &out).unwrap();
        assert_eq!(std::fs::read(out.join("inner.zip")).unwrap(), inner_bytes);
        assert!(!out.join("deep").exists() && !out.join("inner").exists());
    }

    #[test]
    fn a_split_archive_is_named_before_anything_is_opened_or_made() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.part1.rar", "a.7z.001", "a.z01"] {
            let f = dir.path().join(name);
            std::fs::write(&f, "a few bytes").unwrap();
            let out = dir.path().join(format!("out-{name}"));
            assert_eq!(go(&f, &out), Err(ExtractError::Split), "{name}");
            assert!(!out.exists(), "{name}: no folder was made");
        }
    }

    #[test]
    fn a_file_that_is_not_an_archive_is_corrupt_and_makes_no_files() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("x.zip");
        std::fs::write(&f, "this is not a zip at all").unwrap();
        let out = dir.path().join("out");
        assert!(matches!(go(&f, &out), Err(ExtractError::Corrupt(_))));
        assert!(tree(&out).is_empty());
        let s = dir.path().join("x.7z");
        std::fs::write(&s, "this is not a 7z at all").unwrap();
        assert!(matches!(go(&s, &out), Err(ExtractError::Corrupt(_))));
    }

    #[test]
    fn a_zip_and_a_7z_of_2000_entries_stop_within_five_seconds_of_the_press() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("many.zip");
        many_zip(&z, 2000);
        let s = dir.path().join("many.7z");
        many_seven(&s, 2000);
        for archive in [&z, &s] {
            let out = dir.path().join("out");
            let _ = std::fs::remove_dir_all(&out);
            let cancel = AtomicBool::new(false);
            // the person presses Cancel once 100 files are written
            let press = |p: &Progress| {
                if p.files_done >= 100 {
                    cancel.store(true, Ordering::SeqCst);
                }
            };
            let mut ctl = Control::new(&cancel, &press);
            ctl.report.min_gap = std::time::Duration::ZERO; // a report for every file
            let pressed = std::time::Instant::now();
            let got = extract_with(archive, &out, &ctl);
            assert_eq!(got, Err(ExtractError::Cancelled), "{archive:?}");
            assert!(
                pressed.elapsed() < std::time::Duration::from_secs(5),
                "{archive:?}: {:?}",
                pressed.elapsed()
            );
            let written = tree(&out).len();
            assert!((100..2000).contains(&written), "{archive:?}: {written}");
        }
    }

    #[test]
    fn the_archive_itself_is_never_changed() {
        let dir = tempfile::tempdir().unwrap();
        let ok = dir.path().join("ok.zip");
        zip_with(&ok, &[("G/a", "1")]);
        let many = dir.path().join("many.zip");
        many_zip(&many, 300);
        let lie = dir.path().join("lie.zip");
        lying_zip(&lie, "G/big.dat", 4 << 20, 100);
        let bad = dir.path().join("bad.zip");
        std::fs::write(&bad, "nope").unwrap();
        let before: Vec<_> = [&ok, &many, &lie, &bad]
            .iter()
            .map(|p| size_and_mtime(p))
            .collect();
        go(&ok, &dir.path().join("o1")).unwrap();
        let cancel = AtomicBool::new(true);
        assert_eq!(
            extract_with(
                &many,
                &dir.path().join("o2"),
                &Control::new(&cancel, &|_: &Progress| {})
            ),
            Err(ExtractError::Cancelled)
        );
        let cancel = AtomicBool::new(false);
        let mut ctl = Control::new(&cancel, &|_: &Progress| {});
        ctl.declared_total = Some(100);
        ctl.margin = 0;
        assert!(extract_with(&lie, &dir.path().join("o3"), &ctl).is_err());
        assert!(go(&bad, &dir.path().join("o4")).is_err());
        let after: Vec<_> = [&ok, &many, &lie, &bad]
            .iter()
            .map(|p| size_and_mtime(p))
            .collect();
        assert_eq!(before, after);
    }

    #[test]
    fn the_wrapper_keeps_the_old_signature_and_texts() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("a.zip");
        zip_with(&z, &[("a.bin", "x")]);
        let out = dir.path().join("out");
        let r: Result<(), String> = extract(&z, &out);
        r.unwrap();
        assert_eq!(std::fs::read(out.join("a.bin")).unwrap(), b"x");
        let bad = dir.path().join("bad.zip");
        std::fs::write(&bad, "x").unwrap();
        let e: String = extract(&bad, &dir.path().join("o2")).unwrap_err();
        assert!(!e.is_empty());
    }

    #[test]
    fn the_formats_of_this_build_are_listed() {
        assert!(SUPPORTED.contains(&"zip") && SUPPORTED.contains(&"7z"));
        assert_eq!(SUPPORTED.contains(&"rar"), cfg!(feature = "rar"));
    }

    #[cfg(not(feature = "rar"))]
    #[test]
    fn without_the_rar_feature_a_rar_is_an_unsupported_format() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("a.rar");
        std::fs::write(&f, "x").unwrap();
        assert_eq!(
            go(&f, &dir.path().join("out")),
            Err(ExtractError::UnsupportedFormat("rar".into()))
        );
        assert!(extract(&f, &dir.path().join("out")).is_err());
    }

    /// A measurement, not a check (run with `--ignored --nocapture`): the speed of the copy loop
    /// on this machine's temp disk, and the largest memory added is one 1 MiB buffer.
    #[test]
    #[ignore = "a measurement of speed, takes a few seconds"]
    fn measure_the_speed_of_a_big_stored_zip() {
        let dir = tempfile::tempdir().unwrap();
        let z = dir.path().join("big.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&z).unwrap());
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored)
            .large_file(true);
        w.start_file("G/big.dat", opts).unwrap();
        let block: Vec<u8> = (0..1 << 20).map(|i| (i * 7 % 251) as u8).collect();
        for _ in 0..1024 {
            w.write_all(&block).unwrap();
        }
        w.finish().unwrap();
        let cancel = AtomicBool::new(false);
        let reports = std::sync::atomic::AtomicU64::new(0);
        let rec = |_: &Progress| {
            reports.fetch_add(1, Ordering::Relaxed);
        };
        let ctl = Control::new(&cancel, &rec);
        let started = std::time::Instant::now();
        let got = extract_with(&z, &dir.path().join("out"), &ctl).unwrap();
        let took = started.elapsed();
        eprintln!(
            "unpacked {} MiB in {took:?}: {:.0} MB/s, {} reports",
            got.bytes >> 20,
            got.bytes as f64 / 1e6 / took.as_secs_f64(),
            reports.load(Ordering::Relaxed)
        );
    }
}
