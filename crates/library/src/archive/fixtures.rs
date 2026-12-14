//! Archives built inside the tests (no game data is checked in) and small helpers to compare
//! folders. Only compiled for tests.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

pub(crate) fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for b in data {
        crc ^= *b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// A zstd frame holding `data` in one raw block (valid zstd, no compressor needed).
pub(crate) fn zstd_frame(data: &[u8]) -> Vec<u8> {
    let mut frame = vec![0x28, 0xB5, 0x2F, 0xFD, 0x20, data.len() as u8];
    let block = ((data.len() as u32) << 3) | 1; // last block, raw
    frame.extend_from_slice(&block.to_le_bytes()[..3]);
    frame.extend_from_slice(data);
    frame
}

pub(crate) fn zip_with(path: &Path, files: &[(&str, &str)]) {
    let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, data) in files {
        w.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        w.write_all(data.as_bytes()).unwrap();
    }
    w.finish().unwrap();
}

/// One entry written by hand: (name, zip method, bytes as stored, the file's real content).
pub(crate) type RawEntry<'a> = (&'a str, u16, Vec<u8>, &'a [u8]);

/// A zip written by hand, so that any method can be put in it: the `zip` writer cannot make
/// zstd entries. Repackers of big PC games (BlazBlue Centralfiction, 17 GB) mix zstd and
/// stored entries in one archive.
pub(crate) fn raw_zip(path: &Path, entries: &[RawEntry]) {
    raw_zip_flags(path, entries, 0);
}

/// `raw_zip` with the general-purpose flag word set on every entry (bit 0 = encrypted).
pub(crate) fn raw_zip_flags(path: &Path, entries: &[RawEntry], flags: u16) {
    let mut z = Vec::new();
    let mut central = Vec::new();
    for (name, method, stored, content) in entries {
        let n = name.as_bytes();
        let mut common = Vec::new();
        common.extend_from_slice(&20u16.to_le_bytes()); // version needed
        common.extend_from_slice(&flags.to_le_bytes());
        common.extend_from_slice(&method.to_le_bytes());
        common.extend_from_slice(&[0, 0, 0x21, 0]); // time, date
        common.extend_from_slice(&crc32(content).to_le_bytes());
        common.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        common.extend_from_slice(&(content.len() as u32).to_le_bytes());
        common.extend_from_slice(&(n.len() as u16).to_le_bytes());
        common.extend_from_slice(&0u16.to_le_bytes()); // extra
        let offset = z.len() as u32;
        z.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        z.extend_from_slice(&common);
        z.extend_from_slice(n);
        z.extend_from_slice(stored);
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&common);
        central.extend_from_slice(&[0; 6]); // comment, disk, internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(n);
    }
    let cd = z.len() as u32;
    z.extend_from_slice(&central);
    z.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    z.extend_from_slice(&[0, 0, 0, 0]);
    z.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    z.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    z.extend_from_slice(&(central.len() as u32).to_le_bytes());
    z.extend_from_slice(&cd.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    std::fs::write(path, z).unwrap();
}

/// A zip with one deflated entry of `len` zero bytes, whose headers (local and central) say that
/// the file is only `declared` bytes: it holds more than it says.
pub(crate) fn lying_zip(path: &Path, name: &str, len: usize, declared: u32) {
    let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    w.start_file(name, opts).unwrap();
    let block = vec![0u8; 64 * 1024];
    let mut left = len;
    while left > 0 {
        let n = left.min(block.len());
        w.write_all(&block[..n]).unwrap();
        left -= n;
    }
    w.finish().unwrap();
    let mut bytes = std::fs::read(path).unwrap();
    let real = (len as u32).to_le_bytes();
    let said = declared.to_le_bytes();
    // the uncompressed size is at +22 of a local header and at +24 of a central one
    let local = [0x50, 0x4b, 0x03, 0x04];
    let central = [0x50, 0x4b, 0x01, 0x02];
    let mut patched = 0;
    for i in 0..bytes.len().saturating_sub(30) {
        if bytes[i..i + 4] == local && bytes[i + 22..i + 26] == real {
            bytes[i + 22..i + 26].copy_from_slice(&said);
            patched += 1;
        } else if bytes[i..i + 4] == central && bytes[i + 24..i + 28] == real {
            bytes[i + 24..i + 28].copy_from_slice(&said);
            patched += 1;
        }
    }
    assert_eq!(patched, 2, "the local and the central header were patched");
    std::fs::write(path, bytes).unwrap();
}

/// A 7z with the given files; the third value is the entry's attribute word when it has one.
pub(crate) fn seven_with(path: &Path, files: &[(&str, &[u8], Option<u32>)]) {
    let mut w = sevenz_rust2::ArchiveWriter::create(path).unwrap();
    for (name, data, attr) in files {
        let mut entry = sevenz_rust2::ArchiveEntry::new_file(name);
        if let Some(a) = attr {
            entry.has_windows_attributes = true;
            entry.windows_attributes = *a;
        }
        w.push_archive_entry(entry, Some(*data)).unwrap();
    }
    w.finish().unwrap();
}

/// A zip of `n` small files `G/d<k>/f<i>.txt`.
pub(crate) fn many_zip(path: &Path, n: usize) {
    let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let opts =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for i in 0..n {
        w.start_file(format!("G/d{}/f{i}.txt", i % 20), opts)
            .unwrap();
        w.write_all(format!("file {i}").as_bytes()).unwrap();
    }
    w.finish().unwrap();
}

/// A 7z of `n` small files `d<k>/f<i>.txt`, made from a folder.
pub(crate) fn many_seven(path: &Path, n: usize) {
    let src = path.with_extension("src");
    for i in 0..n {
        let d = src.join(format!("d{}", i % 20));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(format!("f{i}.txt")), format!("file {i}")).unwrap();
    }
    sevenz_rust2::compress_to_path(&src, path).unwrap();
    std::fs::remove_dir_all(&src).unwrap();
}

/// Every file under `dir` (relative path with `/`) and its bytes.
pub(crate) fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    walkdir::WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| {
            let rel = e
                .path()
                .strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (rel, std::fs::read(e.path()).unwrap())
        })
        .collect()
}

/// Every path under `dir` (files, folders and links, not followed), sorted: a listing to compare
/// before and after.
pub(crate) fn listing(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = walkdir::WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .flatten()
        .map(|e| e.path().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Is the volume of `dir` case-insensitive (the default of macOS and Windows)?
pub(crate) fn case_insensitive(dir: &Path) -> bool {
    let probe = dir.join("CaseProbe.tmp");
    std::fs::write(&probe, b"x").unwrap();
    let same = dir.join("caseprobe.tmp").exists();
    std::fs::remove_file(&probe).unwrap();
    same
}

pub(crate) fn size_and_mtime(p: &Path) -> (u64, std::time::SystemTime) {
    let m = std::fs::metadata(p).unwrap();
    (m.len(), m.modified().unwrap())
}
