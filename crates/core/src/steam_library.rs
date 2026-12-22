//! Steam games in the library (STEAM-1 slice 2, ADR-010, tech design 5): the rules that need no
//! disk. The key `steam:<appid>`, which manifests are listed and playable (`StateFlags`), which
//! apps are not games, and the library rows of the Steam games. The adapter
//! (`vuretro-library::adapters::steam::library`) reads Steam's files.
//!
//! The `StateFlags` bits and the not-a-game rule are documentation (Domain expert Q-21), to be
//! confirmed on real manifests at gate G-1 (B0).

use crate::model::{GameMeta, GameView, SystemView};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The start of a Steam game's key (`steam:1234560`): its path in the library, the key of its
/// play time in `library.json` and the name of its cover (`covers/steam_1234560.png`).
pub const KEY_PREFIX: &str = "steam:";
/// `GameView.source` of a Steam game.
pub const SOURCE: &str = "steam";
/// The system Steam games are listed under.
pub const SYSTEM: &str = "windows";

/// `StateFlags` bit: Steam has the game fully installed (DE Q-21).
pub const FULLY_INSTALLED: u32 = 4;
/// `StateFlags` bits of an update or a download at work (update required, running, paused,
/// started; downloading, staging, committing): the game is installed but not playable now.
pub const UPDATE_BITS: u32 = 2 | 256 | 512 | 1024 | 1_048_576 | 2_097_152 | 4_194_304;

/// The key of a Steam game.
pub fn key(app_id: u32) -> String {
    format!("{KEY_PREFIX}{app_id}")
}

/// The app ID of a Steam key: decimal, `1..=u32::MAX`, no sign, space or leading zero.
pub fn parse_key(key: &str) -> Option<u32> {
    let digits = key.strip_prefix(KEY_PREFIX)?;
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Whether a library path is a Steam key (not a file).
pub fn is_key(path: &str) -> bool {
    path.starts_with(KEY_PREFIX)
}

/// What a manifest's `StateFlags` mean for the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// Not installed yet (a first download): not listed.
    Hidden,
    /// Installed, nothing at work: listed and playable.
    Playable,
    /// Installed, an update at work: listed, not playable.
    Updating,
}

/// The listing of a manifest from its `StateFlags`.
pub fn listing(state_flags: u32) -> Listing {
    if state_flags & FULLY_INSTALLED == 0 {
        Listing::Hidden
    } else if state_flags & UPDATE_BITS != 0 {
        Listing::Updating
    } else {
        Listing::Playable
    }
}

/// Whether an app Steam installed is not a game (redistributables, SteamVR, runtimes, tools,
/// servers): its ID is in `hidden_ids` (`steam_hidden.json`), or its name says
/// "Redistributable", "Dedicated Server" or the word "SDK" (any case).
pub fn is_not_a_game(app_id: u32, name: &str, hidden_ids: &[u32]) -> bool {
    if hidden_ids.contains(&app_id) {
        return true;
    }
    let lower = name.to_lowercase();
    lower.contains("redistributable")
        || lower.contains("dedicated server")
        || lower
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == "sdk")
}

/// A game Steam has installed, as the adapter read it from its manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamGame {
    pub app_id: u32,
    /// The title Steam gives it.
    pub name: String,
    /// `<library>/steamapps/common/<installdir>`, always inside the Steam prefix.
    pub install_dir: PathBuf,
    /// `SizeOnDisk`, bytes.
    pub size: u64,
    /// Steam has finished installing it and is not updating it: it can be played.
    pub installed: bool,
}

/// `GameView.steam`: the app ID and whether the game can be played now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SteamEntry {
    pub app_id: u32,
    pub playable: bool,
}

/// The library rows of the Steam games: listed under the Windows system only when it is in
/// `systems` (switched on), each app once, with the person's name for it when there is one and
/// the play time kept under its key.
pub fn steam_views(
    games: &[SteamGame],
    systems: &[SystemView],
    meta: &HashMap<String, GameMeta>,
) -> Vec<GameView> {
    let Some(sys) = systems.iter().find(|s| s.id == SYSTEM) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    games
        .iter()
        .filter(|g| seen.insert(g.app_id))
        .map(|g| {
            let path = key(g.app_id);
            let m = meta.get(&path).cloned().unwrap_or_default();
            let custom = m.custom_name.clone().filter(|n| *n != g.name);
            GameView {
                system: SYSTEM.to_string(),
                renamed: custom.is_some(),
                title: custom.unwrap_or_else(|| g.name.clone()),
                original_title: g.name.clone(),
                path,
                size: g.size,
                last_played: m.last_played,
                play_secs: m.play_secs,
                favorite: m.favorite,
                blocked: sys.blocked_reason(),
                imported: false,
                identified: false,
                duplicate: false,
                tags: m.tags,
                core: None,
                added_at: m.added_at,
                source: Some(SOURCE),
                steam: Some(SteamEntry {
                    app_id: g.app_id,
                    playable: g.installed,
                }),
            }
        })
        .collect()
}

/// SEAM (slice 1): the closed kinds `steam_uninstall_game` can fail with. They have the names
/// and the wire form of slice 1's `crate::steam::IssueKind`; when slice 1 lands this type and
/// [`UninstallIssue`] are replaced by `crate::steam::SteamIssue`, with no change for the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UninstallKind {
    NotMac,
    NotSetUp,
    NotInstalled,
    SteamDidNotStart,
    Other,
}

/// SEAM (slice 1): a failed "Uninstall in Steam…", in the wire form of `SteamIssue`
/// (`{kind, log, logShown}`, INTERFACE-SPEC 2.8). Never a raw Wine or Steam line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallIssue {
    pub kind: UninstallKind,
    pub log: Option<String>,
    pub log_shown: Option<String>,
}

impl UninstallIssue {
    pub fn new(kind: UninstallKind) -> UninstallIssue {
        UninstallIssue {
            kind,
            log: None,
            log_shown: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Settings;
    use crate::registry;

    #[test]
    fn a_key_round_trips_and_bad_keys_are_refused() {
        assert_eq!(key(1_234_560), "steam:1234560");
        assert_eq!(parse_key("steam:1234560"), Some(1_234_560));
        assert_eq!(parse_key(&key(u32::MAX)), Some(u32::MAX));
        assert_eq!(parse_key("steam:1"), Some(1));
        for bad in [
            "steam:",
            "steam:0",
            "steam:abc",
            "steam:99999999999",
            "steam: 1",
            "steam:1 ",
            "steam:+1",
            "steam:-1",
            "steam:01",
            "steam:1.0",
            "Steam:1",
            "native:1",
            "/roms/steam:1",
            "",
        ] {
            assert_eq!(parse_key(bad), None, "{bad:?}");
        }
        assert!(is_key("steam:1") && !is_key("/games/a.pcgame"));
    }

    #[test]
    fn state_flags_decide_listed_playable_or_updating() {
        assert_eq!(listing(4), Listing::Playable);
        assert_eq!(
            listing(4 | 64),
            Listing::Playable,
            "running is still installed"
        );
        assert_eq!(listing(0), Listing::Hidden);
        assert_eq!(listing(1), Listing::Hidden, "uninstalled");
        assert_eq!(
            listing(1_048_576 | 1024),
            Listing::Hidden,
            "a first download"
        );
        assert_eq!(
            listing(2),
            Listing::Hidden,
            "update required, not installed"
        );
        for bit in [2, 256, 512, 1024, 1_048_576, 2_097_152, 4_194_304] {
            assert_eq!(listing(4 | bit), Listing::Updating, "bit {bit}");
        }
        assert_eq!(listing(u32::MAX), Listing::Updating);
    }

    #[test]
    fn tools_redistributables_and_servers_are_not_games() {
        let ids = [228_980, 250_820];
        assert!(is_not_a_game(
            228_980,
            "Steamworks Common Redistributables",
            &ids
        ));
        assert!(is_not_a_game(250_820, "SteamVR", &ids));
        assert!(is_not_a_game(1, "Some Game Dedicated Server", &ids));
        assert!(is_not_a_game(2, "Visual C++ redistributable", &ids));
        assert!(is_not_a_game(3, "Source SDK Base 2013", &ids));
        assert!(is_not_a_game(4, "Game sdk", &ids));
        assert!(!is_not_a_game(5, "Portal 2", &ids));
        assert!(
            !is_not_a_game(6, "SDKiller: The Game", &ids),
            "SDK only as a word"
        );
        assert!(!is_not_a_game(7, "Dedicated", &ids));
    }

    fn windows(on: bool) -> Vec<SystemView> {
        let sys = registry::by_id("windows").unwrap();
        let settings = Settings {
            disabled: if on { vec![] } else { vec!["windows".into()] },
            ..Default::default()
        };
        vec![SystemView::new(
            sys,
            &settings,
            true,
            Vec::new(),
            Vec::new(),
            0,
        )]
    }

    fn game(id: u32, name: &str, installed: bool) -> SteamGame {
        SteamGame {
            app_id: id,
            name: name.into(),
            install_dir: PathBuf::from(format!("/steam/steamapps/common/{name}")),
            size: 1000 + id as u64,
            installed,
        }
    }

    #[test]
    fn steam_games_become_windows_rows_with_their_keys_names_and_play_time() {
        let mut meta = HashMap::new();
        meta.insert(
            "steam:20".to_string(),
            GameMeta {
                play_secs: 600,
                last_played: 77,
                favorite: true,
                custom_name: Some("My Name".into()),
                tags: vec!["RPG".into()],
                added_at: 5,
                ..Default::default()
            },
        );
        let games = [
            game(10, "Portal 2", true),
            game(20, "Hades", false),
            game(10, "Portal 2", true),
        ];
        let v = steam_views(&games, &windows(true), &meta);
        assert_eq!(v.len(), 2, "an app seen twice is listed once");
        let p = v.iter().find(|g| g.path == "steam:10").unwrap();
        assert_eq!(p.system, "windows");
        assert_eq!(p.title, "Portal 2");
        assert_eq!(p.original_title, "Portal 2");
        assert_eq!(p.size, 1010);
        assert_eq!(p.source, Some("steam"));
        assert_eq!(
            p.steam,
            Some(SteamEntry {
                app_id: 10,
                playable: true
            })
        );
        assert!(!p.imported && !p.identified && !p.renamed && !p.duplicate);
        assert_eq!(p.blocked, None);
        let h = v.iter().find(|g| g.path == "steam:20").unwrap();
        assert_eq!(h.title, "My Name");
        assert_eq!(h.original_title, "Hades");
        assert!(h.renamed && h.favorite);
        assert_eq!((h.play_secs, h.last_played, h.added_at), (600, 77, 5));
        assert_eq!(h.tags, vec!["RPG".to_string()]);
        assert_eq!(
            h.steam,
            Some(SteamEntry {
                app_id: 20,
                playable: false
            })
        );
    }

    #[test]
    fn steam_rows_follow_the_windows_system() {
        let games = [game(10, "Portal 2", true)];
        // not offered by this build: no rows
        assert!(steam_views(&games, &[], &HashMap::new()).is_empty());
        // switched off by the person: locked like every other Windows game
        let v = steam_views(&games, &windows(false), &HashMap::new());
        assert_eq!(v.len(), 1);
        assert!(v[0].blocked.as_deref().unwrap().contains("switched off"));
    }

    #[test]
    fn an_uninstall_issue_has_the_wire_form_of_a_steam_issue() {
        let v = serde_json::to_value(UninstallIssue::new(UninstallKind::SteamDidNotStart)).unwrap();
        assert_eq!(v["kind"], "steamDidNotStart");
        assert!(v["log"].is_null() && v["logShown"].is_null());
        let v = serde_json::to_value(UninstallIssue::new(UninstallKind::NotInstalled)).unwrap();
        assert_eq!(v["kind"], "notInstalled");
    }
}
