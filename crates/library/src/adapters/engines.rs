//! The Wine builds that can run a game. The app fetches one (the `default`); a person can add
//! others: a folder that holds a Wine (such as the engine of another Wine wrapper) is linked into
//! `<data>/native/engines/<id>`. A game names its engine in its profile.

use super::wine_installer::locate_wine;
use std::path::{Path, PathBuf};
use vuretro_core::paths::Paths;
use vuretro_core::pcprofile::{valid_engine_id, PcEngine};

/// The id of the Wine that the app fetches.
pub const DEFAULT: &str = "default";

/// Where Wine's program may be in the folder of an engine (builds of Wine are laid out in a few
/// ways).
const PROGRAMS: [&str; 8] = [
    "bin/wine",
    "bin/wine64",
    "wine/bin/wine",
    "wine/bin/wine64",
    "wswine.bundle/bin/wine",
    "wswine.bundle/bin/wine64",
    "Contents/Resources/wine/bin/wine",
    "Contents/Resources/wine/bin/wine64",
];

/// The folder that holds the engines the person added.
pub fn engines_dir(paths: &Paths) -> PathBuf {
    paths.native_dir().join("engines")
}

/// Wine's program in a folder: in the usual places of it, then in the folders just under it (an
/// engine often comes inside one folder).
fn program_in(folder: &Path) -> Option<PathBuf> {
    let direct = |dir: &Path| {
        PROGRAMS
            .iter()
            .map(|rel| dir.join(rel))
            .find(|p| p.is_file())
    };
    direct(folder).or_else(|| {
        let mut children: Vec<PathBuf> = std::fs::read_dir(folder)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        children.sort();
        children.iter().find_map(|c| direct(c))
    })
}

/// Every engine: the default one first, then the ones the person added (by name).
pub fn list(paths: &Paths) -> Vec<PcEngine> {
    let mut engines = vec![PcEngine {
        id: DEFAULT.into(),
        name: "Wine (the one the app fetches)".into(),
        path: locate_wine(paths)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default(),
        builtin: true,
    }];
    let mut added: Vec<PcEngine> = std::fs::read_dir(engines_dir(paths))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            if !valid_engine_id(&id) {
                return None;
            }
            Some(PcEngine {
                name: id.clone(),
                path: program_in(&e.path())
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                id,
                builtin: false,
            })
        })
        .collect();
    added.sort_by(|a, b| a.id.cmp(&b.id));
    engines.extend(added);
    engines
}

/// The program of Wine for an engine: the default when none is named.
pub fn locate(paths: &Paths, engine: Option<&str>) -> Result<PathBuf, String> {
    match engine.filter(|e| *e != DEFAULT) {
        None => locate_wine(paths).ok_or_else(|| "Wine is not on this computer".to_string()),
        Some(id) => {
            if !valid_engine_id(id) {
                return Err(format!("\"{id}\" is not the name of an engine"));
            }
            program_in(&engines_dir(paths).join(id))
                .ok_or_else(|| format!("The engine \"{id}\" is not on this computer"))
        }
    }
}

/// Add the Wine in `source` (a folder) as an engine named after the folder. It is linked, not
/// copied: the folder must stay where it is.
pub fn add(paths: &Paths, source: &Path) -> Result<PcEngine, String> {
    if !source.is_dir() {
        return Err("choose the folder of an engine".into());
    }
    let program = program_in(source).ok_or("There is no Wine in that folder")?;
    let id: String = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "_.-".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    let id = id.trim_start_matches('.').to_string();
    if id.is_empty() || id == DEFAULT || !valid_engine_id(&id) {
        return Err("that folder cannot be given a name as an engine".into());
    }
    let dir = engines_dir(paths);
    let link = dir.join(&id);
    if link.symlink_metadata().is_ok() {
        return Err(format!("An engine named \"{id}\" is there already"));
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    link_dir(source, &link)?;
    Ok(PcEngine {
        id: id.clone(),
        name: id,
        path: program.to_string_lossy().into_owned(),
        builtin: false,
    })
}

#[cfg(unix)]
pub(super) fn link_dir(source: &Path, link: &Path) -> Result<(), String> {
    std::os::unix::fs::symlink(source, link).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub(super) fn link_dir(_source: &Path, _link: &Path) -> Result<(), String> {
    Err("Engines are only for the Wine of macOS and Linux".into())
}

/// Take an engine away: the link only, never the folder it points to. An engine that is a real
/// folder of the app is left for the person to delete.
pub fn remove(paths: &Paths, id: &str) -> Result<(), String> {
    if !valid_engine_id(id) || id == DEFAULT {
        return Err(format!("\"{id}\" cannot be taken away"));
    }
    let link = engines_dir(paths).join(id);
    let meta = link
        .symlink_metadata()
        .map_err(|_| format!("There is no engine \"{id}\""))?;
    if !meta.file_type().is_symlink() {
        return Err(format!(
            "\"{id}\" is a folder of the app: delete {} yourself",
            link.display()
        ));
    }
    std::fs::remove_file(&link).map_err(|e| e.to_string())
}

/// The variables an engine needs to find its libraries, when it brings them (the engines of
/// wrappers do; the one the app fetches does not need them).
pub fn env_for(paths: &Paths, wine: &Path) -> Vec<(String, String)> {
    let Some(base) = wine.parent().and_then(|bin| bin.parent()) else {
        return Vec::new();
    };
    let own = paths.native_dir().join("wine");
    let external = base.join("lib").join("external");
    if wine.starts_with(&own) || !external.is_dir() {
        return Vec::new();
    }
    vec![(
        "DYLD_FALLBACK_LIBRARY_PATH".into(),
        format!(
            "{}:{}:/usr/lib",
            base.join("lib").display(),
            external.display()
        ),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-engines-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn fake_engine(at: &Path, rel: &str) {
        let p = at.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "x").unwrap();
    }

    #[test]
    fn the_program_of_wine_is_found_in_the_usual_layouts_and_one_folder_down() {
        let dir = temp("layout");
        fake_engine(&dir.join("a"), "bin/wine");
        fake_engine(&dir.join("b"), "wswine.bundle/bin/wine64");
        fake_engine(&dir.join("c/Engine 1.0"), "wine/bin/wine64");
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        assert_eq!(program_in(&dir.join("a")), Some(dir.join("a/bin/wine")));
        assert!(program_in(&dir.join("b")).unwrap().ends_with("wine64"));
        assert!(program_in(&dir.join("c"))
            .unwrap()
            .ends_with("Engine 1.0/wine/bin/wine64"));
        assert!(program_in(&dir.join("empty")).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_engine_is_added_as_a_link_listed_found_and_taken_away() {
        let dir = temp("add");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let src = dir.join("My Engine 10.0");
        fake_engine(&src, "bin/wine64");

        assert!(add(&paths, &dir.join("nothing")).is_err());
        let e = add(&paths, &src).unwrap();
        assert_eq!(e.id, "My-Engine-10.0");
        assert!(!e.builtin && e.path.ends_with("bin/wine64"));
        assert!(add(&paths, &src).is_err(), "not twice");

        let all = list(&paths);
        assert_eq!(all[0].id, DEFAULT, "the default engine is first");
        assert!(all
            .iter()
            .any(|x| x.id == "My-Engine-10.0" && !x.path.is_empty()));
        assert!(locate(&paths, Some("My-Engine-10.0"))
            .unwrap()
            .ends_with("bin/wine64"));
        assert!(locate(&paths, Some("missing"))
            .unwrap_err()
            .contains("not on this computer"));
        assert!(locate(&paths, Some("../x")).is_err());

        // taking it away leaves the folder it pointed to
        remove(&paths, "My-Engine-10.0").unwrap();
        assert!(src.join("bin/wine64").is_file());
        assert!(remove(&paths, "My-Engine-10.0").is_err());
        assert!(remove(&paths, DEFAULT).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_engine_with_its_own_libraries_gets_the_path_to_them() {
        let dir = temp("env");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let wine = dir.join("eng/bin/wine64");
        fake_engine(&dir.join("eng"), "bin/wine64");
        assert!(env_for(&paths, &wine).is_empty(), "no libraries of its own");
        std::fs::create_dir_all(dir.join("eng/lib/external")).unwrap();
        let env = env_for(&paths, &wine);
        assert_eq!(env[0].0, "DYLD_FALLBACK_LIBRARY_PATH");
        // built the way the code builds it, one part at a time: on Windows the separators of
        // a string typed with `/` are not the ones that `join` makes
        let external = dir.join("eng").join("lib").join("external");
        assert!(env[0].1.contains(&external.display().to_string()));
        // the Wine of the app is left alone
        let own = paths.native_dir().join("wine/x/bin/wine");
        fake_engine(&paths.native_dir().join("wine/x"), "bin/wine");
        std::fs::create_dir_all(paths.native_dir().join("wine/x/lib/external")).unwrap();
        assert!(env_for(&paths, &own).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
