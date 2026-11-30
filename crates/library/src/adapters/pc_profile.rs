//! The profile of a Windows game (what the person chose, see `vuretro_core::pcprofile`) as a
//! file beside the game, and the recipe it is put on top of.

use super::pc_recipes::Recipe;
use std::path::Path;
use vuretro_core::pcprofile::{dependency_verbs, PcProfile};

/// The name of the file in the folder of a game (`<data>/native/pc/<id>/`).
pub const FILE: &str = "profile.json";

/// The profile of the game whose folder is `root`. A file that is not a profile, or that holds
/// what a profile may not, is as if there were none: a game is never stopped by it.
pub fn read(root: &Path) -> Option<PcProfile> {
    let text = std::fs::read_to_string(root.join(FILE)).ok()?;
    let profile: PcProfile = serde_json::from_str(&text).ok()?;
    profile.validate().ok()?;
    Some(profile)
}

/// Keep a profile in the folder of the game (made when it is not there). The file is written
/// whole or not at all.
pub fn write(root: &Path, profile: &PcProfile) -> Result<(), String> {
    profile.validate()?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?;
    let tmp = root.join(format!("{FILE}.part"));
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, root.join(FILE)).map_err(|e| e.to_string())
}

/// A recipe with the choices of the person on top: what they set wins, lists are added to.
pub fn over(recipe: &Recipe, profile: &PcProfile) -> Recipe {
    let mut r = recipe.clone();
    if let Some(window) = &profile.window {
        r.window = window.clone();
    }
    if let Some(renderer) = &profile.renderer {
        r.renderer = renderer.clone();
    }
    for o in &profile.overrides {
        if !r.overrides.contains(o) {
            r.overrides.push(o.clone());
        }
    }
    for (k, v) in &profile.env {
        r.env.insert(k.clone(), v.clone());
    }
    for verb in dependency_verbs(&profile.dependencies) {
        if !r.winetricks.iter().any(|v| v == verb) {
            r.winetricks.push(verb.to_string());
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::pc_recipes;

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-profile-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_profile_is_kept_in_the_folder_of_the_game_and_read_back() {
        let dir = temp("rw");
        assert!(read(&dir).is_none(), "no file, no profile");
        let p = PcProfile {
            name: "Game".into(),
            windows: Some("winxp".into()),
            dependencies: vec!["openal".into()],
            ..PcProfile::default()
        };
        write(&dir.join("pc/game"), &p).unwrap();
        assert_eq!(read(&dir.join("pc/game")), Some(p));
        assert!(
            !dir.join("pc/game").join("profile.json.part").exists(),
            "the file is written whole"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_bad_profile_is_not_written_and_a_bad_file_is_not_read() {
        let dir = temp("bad");
        let p = PcProfile {
            windows: Some("windows xp".into()),
            ..PcProfile::default()
        };
        assert!(write(&dir, &p).is_err());
        assert!(!dir.join(FILE).exists());
        std::fs::write(dir.join(FILE), "not json").unwrap();
        assert!(read(&dir).is_none());
        std::fs::write(dir.join(FILE), r#"{"renderer":"metal"}"#).unwrap();
        assert!(read(&dir).is_none(), "a value a profile may not hold");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_choices_of_the_person_go_over_the_recipe() {
        let recipe = pc_recipes::by_id("road-rash");
        let p = PcProfile {
            window: Some("zoom".into()),
            renderer: Some("dxvk".into()),
            overrides: vec!["quartz=n,b".into()],
            dependencies: vec!["openal".into(), "vcrun2015".into()],
            env: [("WINEMSYNC".to_string(), "1".to_string())].into(),
            ..PcProfile::default()
        };
        let r = over(recipe, &p);
        assert_eq!((r.window.as_str(), r.renderer.as_str()), ("zoom", "dxvk"));
        assert!(r.overrides.contains(&"quartz=n,b".to_string()));
        assert_eq!(r.env["WINEMSYNC"], "1");
        assert!(r.winetricks.contains(&"openal".to_string()));
        // the recipe itself is not touched, and what it has is kept
        assert_ne!(recipe.window, "zoom");
        assert_eq!(r.id, recipe.id);
        assert_eq!(r.registry, recipe.registry);
        // a profile with nothing in it changes nothing
        assert_eq!(over(recipe, &PcProfile::default()), *recipe);
    }
}
