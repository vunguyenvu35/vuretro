//! Walk a ROM folder and list the games in it (system detection lives in `vuretro_core::detect`).

use std::path::Path;
use vuretro_core::detect::{detect_system, is_bios_file};
pub use vuretro_core::model::GameEntry;
use walkdir::WalkDir;

/// The size of a Windows game that was installed (its `.pcgame` file holds a few bytes, and the
/// size of the game is in it).
fn installed_size(path: &Path) -> Option<u64> {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pcgame"))
    {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<serde_json::Value>(&text)
        .ok()?
        .get("size")?
        .as_u64()
}

pub fn scan(root: &Path) -> Vec<GameEntry> {
    let mut games: Vec<GameEntry> = WalkDir::new(root)
        .follow_links(true)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let path = e.path();
            let name = path.file_name()?.to_str()?;
            if name.starts_with('.') || is_bios_file(name) {
                return None;
            }
            let sys = detect_system(root, path)?;
            Some(GameEntry {
                system: sys.id.to_string(),
                title: path.file_stem()?.to_string_lossy().into_owned(),
                path: path.to_path_buf(),
                size: installed_size(path)
                    .unwrap_or_else(|| e.metadata().map(|m| m.len()).unwrap_or(0)),
            })
        })
        .collect();
    games.sort_by(|a, b| (&a.system, &a.title).cmp(&(&b.system, &b.title)));
    games
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_installed_windows_game_is_as_big_as_the_game_not_as_its_file() {
        let dir = std::env::temp_dir().join(format!("vuretro-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pc = dir.join("pc");
        std::fs::create_dir_all(&pc).unwrap();
        std::fs::write(pc.join("Big.pcgame"), r#"{"id":"big","size":734003200}"#).unwrap();
        // one made before the size was kept in it: the size of the file is all there is
        std::fs::write(pc.join("Old.pcgame"), r#"{"id":"old"}"#).unwrap();
        let games = scan(&dir);
        let size = |t: &str| games.iter().find(|g| g.title == t).unwrap().size;
        assert_eq!(size("Big"), 734_003_200);
        assert_eq!(size("Old"), 12);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
