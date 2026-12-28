//! `logs/renderer.log`: what a change of a game's renderer did to its libraries (REN-04). It is for
//! finding out afterwards; the person is told what matters to them on the page.

use super::renderer_files::{Outcome, What};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::time::SystemTime;
use vuretro_core::paths::Paths;

/// The log is emptied before the next lines when it is larger than this.
const LIMIT: u64 = 256 * 1024;

/// Add one change of the renderer of `game` (the name of its folder) to the log: `change` says from
/// which to which and how it ended; then a line for each library that something was done to. A log
/// that cannot be written stops nothing.
pub(super) fn add(paths: &Paths, game: &str, change: &str, outcomes: &[Outcome]) {
    let time = httpdate::fmt_http_date(SystemTime::now());
    let libraries = outcomes.iter().filter_map(|o| {
        let what = match &o.what {
            What::Nothing => return None,
            What::PutBack => "Wine's own put back".to_string(),
            What::PutIn => "the renderer's put in".to_string(),
            What::Removed => "removed".to_string(),
            What::Left(why) => format!("left as it is: {why}"),
            What::Failed(why) => format!("failed: {why}"),
        };
        let kept = match &o.kept {
            Some(name) => format!("; what was there is kept as {name}"),
            None => String::new(),
        };
        Some(format!("{}/{}: {what}{kept}", o.folder, o.name))
    });
    let text: String = std::iter::once(change.to_string())
        .chain(libraries)
        .map(|l| format!("{time} {game}: {}\n", l.replace(['\n', '\r'], " ")))
        .collect();
    let _ = write(paths, &text);
}

fn write(paths: &Paths, text: &str) -> io::Result<()> {
    std::fs::create_dir_all(paths.logs_dir())?;
    let mut log = OpenOptions::new()
        .append(true)
        .create(true)
        .open(paths.logs_dir().join("renderer.log"))?;
    if log.metadata()?.len() > LIMIT {
        log.set_len(0)?;
    }
    log.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(name: &str, what: What, kept: Option<&str>) -> Outcome {
        Outcome {
            folder: "system32",
            name: name.into(),
            what,
            kept: kept.map(String::from),
        }
    }

    /// The lines of the log without their time, which has to be one.
    fn lines(paths: &Paths) -> Vec<String> {
        let text = std::fs::read_to_string(paths.logs_dir().join("renderer.log")).unwrap();
        text.lines()
            .map(|l| {
                let (time, rest) = l.split_once(" GMT ").expect("a time");
                assert!(httpdate::parse_http_date(&format!("{time} GMT")).is_ok());
                rest.to_string()
            })
            .collect()
    }

    /// 06b
    #[test]
    fn a_change_is_told_with_every_library_it_did_something_to() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        add(
            &paths,
            "my-game",
            "DXMT -> DXVK: not finished: two\nlines",
            &[
                outcome("a.dll", What::PutBack, Some("a.dll.vuretro-kept")),
                outcome("b.dll", What::Removed, None),
                outcome("c.dll", What::Nothing, None),
                outcome("d.dll", What::PutIn, None),
                outcome("e.dll", What::Left("a link or a folder"), None),
                outcome("f.dll", What::Failed("no room".into()), None),
            ],
        );
        assert_eq!(
            lines(&paths),
            [
                "my-game: DXMT -> DXVK: not finished: two lines",
                "my-game: system32/a.dll: Wine's own put back; what was there is kept as a.dll.vuretro-kept",
                "my-game: system32/b.dll: removed",
                "my-game: system32/d.dll: the renderer's put in",
                "my-game: system32/e.dll: left as it is: a link or a folder",
                "my-game: system32/f.dll: failed: no room",
            ]
        );
    }

    /// R17
    #[test]
    fn a_log_over_256_kib_is_emptied_before_the_next_line() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let file = paths.logs_dir().join("renderer.log");
        std::fs::create_dir_all(paths.logs_dir()).unwrap();
        for (size, stays) in [(256 * 1024, true), (256 * 1024 + 1, false)] {
            std::fs::write(&file, vec![b'x'; size]).unwrap();
            add(&paths, "g", "Wine's own -> DXVK: done", &[]);
            let text = std::fs::read_to_string(&file).unwrap();
            assert!(text.ends_with(" GMT g: Wine's own -> DXVK: done\n"));
            assert_eq!(text.starts_with('x'), stays, "{size}");
            assert_eq!(text.len() > size, stays, "{size}");
        }
    }
}
