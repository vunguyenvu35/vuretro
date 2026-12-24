//! DEF-024: what is kept for one game stays with that game when its file name has dots. The real
//! `App`, the real adapters and real files in a temporary folder.
use std::path::Path;
use vuretro_controls::macros::{game_key, load, Kind, Macro, MacroConfig, Profile};
use vuretro_core::{paths::Paths, service::App};
use vuretro_library::adapters::*;

const MARIO: &str = "/roms/Dr. Mario (U).nes";
const ROBOTNIK: &str = "/roms/Dr. Robotnik (U).md";

struct Bed(#[allow(dead_code)] tempfile::TempDir, Paths);
impl Bed {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        let p = Paths::new(d.path());
        Bed(d, p)
    }
    /// A new App each time: a restart.
    fn app(&self) -> App {
        let p = self.1.clone();
        App::new(
            p.clone(),
            Box::new(JsonStore::new(p.clone())),
            Box::new(FsCatalog::new(p.clone())),
            Box::new(FsLocator::new(p.clone())),
            Box::new(ProcessLauncher::new(p)),
        )
    }
    /// What the game window plays: the runner's own two calls (`crates/runner/src/main.rs`).
    fn plays(&self, rom: &str) -> Vec<String> {
        load(&self.1.macros_file())
            .for_rom(Path::new(rom), "")
            .into_iter()
            .map(|m| m.id)
            .collect()
    }
}
fn mac(id: &str) -> Macro {
    Macro {
        id: id.into(),
        enabled: true,
        key: Some("X".into()),
        kind: Kind::Turbo,
        actions: vec!["a".into()],
        ..Default::default()
    }
}
/// Add to a game as the page does: read, put under gameKey(path), send back.
fn add(b: &Bed, rom: &str, id: &str) -> MacroConfig {
    let a = b.app();
    let mut c = a.macros();
    c.games.entry(game_key(rom)).or_default().push(mac(id));
    a.set_macros(c).unwrap()
}
fn ids(c: &MacroConfig, rom: &str) -> Vec<String> {
    c.games
        .get(&game_key(rom))
        .into_iter()
        .flatten()
        .map(|m| m.id.clone())
        .collect()
}
fn prof(id: &str) -> Profile {
    Profile {
        id: id.into(),
        name: id.into(),
        macros: vec![mac(&format!("{id}-macro"))],
    }
}
fn all(b: &Bed) -> Vec<String> {
    let mut v: Vec<_> = b
        .app()
        .macros()
        .games
        .into_values()
        .flatten()
        .map(|m| m.id)
        .collect();
    v.sort();
    v
}

#[test]
fn macros_are_found_again_after_a_save() {
    let b = Bed::new();
    let c = add(&b, MARIO, "m");
    assert_eq!(ids(&c, MARIO), ["m"], "the reply the page shows");
    assert_eq!(ids(&b.app().macros(), MARIO), ["m"], "after a restart");
    assert_eq!(b.plays(MARIO), ["m"]);
}
#[test]
fn a_second_macro_of_the_same_game_keeps_the_first() {
    let b = Bed::new();
    add(&b, MARIO, "one");
    add(&b, MARIO, "two");
    assert_eq!(all(&b), ["one", "two"]);
}
#[test]
fn two_games_do_not_overwrite_each_other() {
    let b = Bed::new();
    add(&b, MARIO, "mario");
    add(&b, ROBOTNIK, "robotnik");
    assert_eq!(all(&b), ["mario", "robotnik"]);
}
#[test]
fn a_game_plays_only_its_own_macros() {
    let b = Bed::new();
    add(&b, "/roms/Super Mario Bros.nes", "smb");
    assert_eq!(b.plays("/roms/Super Mario Bros.nes"), ["smb"]);
    assert_eq!(
        b.plays("/roms/Super Mario Bros. 3 (U).nes"),
        Vec::<String>::new()
    );
}
#[test]
fn a_good_entry_survives_an_edit_of_a_dotted_game() {
    let b = Bed::new();
    add(&b, "/roms/Super Mario Bros.nes", "smb");
    add(&b, "/roms/Super Mario Bros. 3 (U).nes", "smb3");
    assert_eq!(
        ids(&b.app().macros(), "/roms/Super Mario Bros.nes"),
        ["smb"]
    );
}
#[test]
fn saving_many_times_changes_nothing_with_several_dots() {
    let b = Bed::new();
    let rom = "/roms/S.T.U.N. Runner (U) (v1.1).lnx";
    let mut c = add(&b, rom, "s");
    c.profiles.insert(game_key(rom), vec![prof("p")]);
    c.active.insert(game_key(rom), "p".into());
    b.app().set_macros(c).unwrap();
    let first = std::fs::read_to_string(b.1.macros_file()).unwrap();
    for _ in 0..4 {
        let a = b.app();
        a.set_macros(a.macros()).unwrap();
        assert_eq!(std::fs::read_to_string(b.1.macros_file()).unwrap(), first);
    }
    assert_eq!(b.plays(rom), ["s", "p-macro"]);
}
#[test]
fn profiles_and_the_active_one_are_kept() {
    let b = Bed::new();
    let a = b.app();
    let mut c = a.macros();
    let k = game_key(MARIO);
    c.profiles.insert(k.clone(), vec![prof("p")]);
    c.active.insert(k.clone(), "p".into());
    a.set_macros(c).unwrap();
    let c = b.app().macros();
    assert!(c.profiles.contains_key(&k));
    assert_eq!(c.active.get(&k).map(String::as_str), Some("p"));
}
#[test]
fn the_profile_of_a_dotted_game_can_be_chosen() {
    let b = Bed::new();
    let a = b.app();
    let mut c = a.macros();
    c.profiles.insert(game_key(MARIO), vec![prof("p")]);
    a.set_macros(c).unwrap();
    assert_eq!(
        a.set_active_macro_profile(MARIO, Some("p".into()))
            .map(|_| ()),
        Ok(())
    );
}
#[test]
fn a_name_without_dots_works() {
    let b = Bed::new();
    let c = add(&b, "/roms/mslug2.zip", "m");
    assert_eq!(ids(&c, "/roms/mslug2.zip"), ["m"]);
    assert_eq!(b.plays("/roms/mslug2.zip"), ["m"]);
}
// AC-04
#[test]
fn renaming_or_deleting_in_one_game_leaves_the_other_alone() {
    let b = Bed::new();
    add(&b, MARIO, "mario");
    add(&b, ROBOTNIK, "robotnik");
    let edit = |change: &dyn Fn(&mut MacroConfig)| {
        let a = b.app();
        let mut c = a.macros();
        change(&mut c);
        a.set_macros(c).unwrap();
        b.app().macros()
    };
    let (m, r) = (game_key(MARIO), game_key(ROBOTNIK));
    let c = edit(&|c| {
        for (k, id) in [(&m, "pm"), (&r, "pr")] {
            c.profiles.insert(k.clone(), vec![prof(id)]);
        }
    });
    let (games, profiles) = (c.games.get(&r).cloned(), c.profiles.get(&r).cloned());
    assert!(games.is_some() && profiles.is_some());
    let c = edit(&|c| {
        c.games.get_mut(&m).unwrap()[0].name = "Renamed".into();
        c.profiles.get_mut(&m).unwrap()[0].name = "Renamed".into();
    });
    assert_eq!(c.games[&m][0].name, "Renamed");
    assert_eq!(c.profiles[&m][0].name, "Renamed");
    assert_eq!(
        (c.games.get(&r), c.profiles.get(&r)),
        (games.as_ref(), profiles.as_ref())
    );
    let c = edit(&|c| {
        c.games.remove(&m);
        c.profiles.remove(&m);
    });
    assert!(!c.games.contains_key(&m) && !c.profiles.contains_key(&m));
    assert_eq!(
        (c.games.get(&r), c.profiles.get(&r)),
        (games.as_ref(), profiles.as_ref())
    );
}

// AC-05, AC-07
#[test]
fn the_profile_in_use_of_a_dotted_game_plays_and_can_be_set_back_to_none() {
    let b = Bed::new();
    let mut c = add(&b, MARIO, "own");
    c.profiles.insert(game_key(MARIO), vec![prof("p")]);
    b.app().set_macros(c).unwrap();
    let choose = |id: Option<&str>| {
        b.app()
            .set_active_macro_profile(MARIO, id.map(String::from))
            .map(|_| ())
    };
    assert_eq!(choose(Some("p")), Ok(()));
    assert_eq!(b.plays(MARIO), ["own", "p-macro"]);
    assert_eq!(b.plays(ROBOTNIK), Vec::<String>::new());
    assert_eq!(choose(None), Ok(()));
    assert!(b.app().macros().active.is_empty());
    assert_eq!(b.plays(MARIO), ["own"]);
}

// DEF-025 (REQ-MACROKEY-07): the page has always stored these under "pokémon"
#[test]
fn macros_already_saved_for_an_accented_name_are_found_again() {
    let b = Bed::new();
    let rom = "/roms/POKÉMON.gb";
    std::fs::create_dir_all(b.1.macros_file().parent().unwrap()).unwrap();
    let mut old = MacroConfig::default();
    old.games.insert("pokémon".into(), vec![mac("own")]);
    old.profiles.insert("pokémon".into(), vec![prof("p")]);
    std::fs::write(b.1.macros_file(), serde_json::to_string(&old).unwrap()).unwrap();
    assert_eq!(b.plays(rom), ["own"]);
    let chosen = b.app().set_active_macro_profile(rom, Some("p".into()));
    assert_eq!(chosen.map(|_| ()), Ok(()));
    assert_eq!(b.plays(rom), ["own", "p-macro"]);
}

// ---- what is stored per game elsewhere never had the fault: pinned ----
#[test]
fn key_bindings_of_dotted_games_are_kept_apart() {
    let b = Bed::new();
    let c = b.app().default_controls();
    b.app().set_controls_for_game(MARIO, c).unwrap();
    assert!(b.app().controls_for_game(MARIO).custom);
    assert!(!b.app().controls_for_game(ROBOTNIK).custom);
}
#[test]
fn cheats_of_dotted_games_are_kept_apart() {
    let b = Bed::new();
    b.app().set_cheats(MARIO, "AAAA").unwrap();
    b.app().set_cheats(ROBOTNIK, "BBBB").unwrap();
    assert_eq!(
        (
            b.app().cheats(MARIO).trim(),
            b.app().cheats(ROBOTNIK).trim()
        ),
        ("AAAA", "BBBB")
    );
}
#[test]
fn settings_of_dotted_games_are_kept_apart_and_reach_the_runner() {
    let b = Bed::new();
    let ov = |v| vuretro_settings::scoped::Override {
        window_scale: Some(v),
        ..Default::default()
    };
    b.app().set_game_override(MARIO, ov(3)).unwrap();
    b.app().set_game_override(ROBOTNIK, ov(4)).unwrap();
    assert_eq!(b.app().game_override(MARIO).effective.window_scale, 3);
    assert_eq!(b.app().game_override(ROBOTNIK).effective.window_scale, 4);
    let o = vuretro_settings::scoped::load_overrides(&b.1.overrides_file());
    let s = o.resolve(
        &Default::default(),
        vuretro_settings::scoped::Scope {
            system: "nes",
            game: "Dr. Mario (U)",
        },
    );
    assert_eq!(s.window_scale, 3);
}

// an old file: entries under a cut name are not deleted by later edits
#[test]
fn an_old_entry_under_a_cut_name_stays_in_the_file() {
    let b = Bed::new();
    std::fs::create_dir_all(b.1.macros_file().parent().unwrap()).unwrap();
    let mut old = MacroConfig::default();
    old.games.insert("dr".into(), vec![mac("old")]);
    old.games.insert("mslug2".into(), vec![mac("slug")]);
    std::fs::write(b.1.macros_file(), serde_json::to_string(&old).unwrap()).unwrap();
    add(&b, MARIO, "new");
    add(&b, ROBOTNIK, "other");
    assert_eq!(all(&b), ["new", "old", "other", "slug"]);
    assert_eq!(b.plays(MARIO), ["new"]);
    assert_eq!(b.plays(ROBOTNIK), ["other"]);
    assert_eq!(b.plays("/roms/mslug2.zip"), ["slug"]);
}
