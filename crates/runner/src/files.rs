//! The session's files on the real disk, and PNG encoding.

use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;
use vuretro_library::safe_file;
use vuretro_play::ports::Files;

pub struct DiskFiles;

impl Files for DiskFiles {
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        std::fs::read(path)
    }
    fn write(&self, path: &Path, data: &[u8]) -> std::io::Result<()> {
        safe_file::sweep_tmp(path);
        safe_file::replace(path, |f| f.write_all(data))
    }
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }
    fn modified(&self, path: &Path) -> Option<std::time::SystemTime> {
        std::fs::metadata(path).ok()?.modified().ok()
    }
    fn write_png(&self, path: &Path, buf: &[u32], w: usize, h: usize) -> Result<()> {
        write_png(path, buf, w, h)
    }
}

/// Write 0RGB pixels as an 8-bit RGB PNG, creating the folder if needed.
pub fn write_png(path: &Path, buf: &[u32], w: usize, h: usize) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = std::fs::File::create(path).with_context(|| path.display().to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header()?;
    let rgb: Vec<u8> = buf
        .iter()
        .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8])
        .collect();
    writer.write_image_data(&rgb)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_png_and_makes_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b.png");
        write_png(&path, &[0x00ff00; 4], 2, 2).unwrap();
        assert_eq!(&std::fs::read(&path).unwrap()[1..4], b"PNG");
    }

    // B11 (06a): a state made by an earlier version is a file with the core's bytes and nothing
    // else, and so is a new one
    #[test]
    fn a_state_is_exactly_the_bytes_of_the_core() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.state1");
        let state: Vec<u8> = (0..100_000u32).map(|i| (i * 7 % 256) as u8).collect();
        std::fs::write(&path, &state).unwrap();
        assert!(DiskFiles.read(&path).unwrap() == state);
        for new in [&state[1..], &[], &[0; 10]] {
            DiskFiles.write(&path, new).unwrap();
            assert!(std::fs::read(&path).unwrap() == new);
        }
        assert_eq!(crate::battery::tests::names(dir.path()), ["game.state1"]);
    }

    // S1: what a save that was killed left behind goes with a later save of the same state
    #[test]
    fn an_old_leftover_of_a_killed_save_goes_with_the_next_one() {
        let dir = tempfile::tempdir().unwrap();
        let old = std::fs::File::create(dir.path().join(".game.state1.12-3.tmp")).unwrap();
        let days = std::time::Duration::from_secs(48 * 3600);
        old.set_modified(std::time::SystemTime::now() - days)
            .unwrap();
        DiskFiles
            .write(&dir.path().join("game.state1"), b"state")
            .unwrap();
        assert_eq!(crate::battery::tests::names(dir.path()), ["game.state1"]);
    }
}
