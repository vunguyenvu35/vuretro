//! Backup and export: what goes into a backup, the rules a backup file must follow to be
//! restored safely, and the library list as CSV. Pure; the zip work is an adapter.

use crate::model::GameView;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

/// The newest backup layout this version reads. A newer one is refused by an older app.
pub const FORMAT: u32 = 2;

/// The layout of a new backup. Only one with a memory card needs an app that knows the cards; any
/// other can still be opened by an older app (ADR-018).
pub fn format_for(cards: bool) -> u32 {
    match cards {
        true => 2,
        false => 1,
    }
}

/// The first line of the message of a backup that has not enough room.
pub const NO_ROOM: &str = "Not enough room for the backup";

/// The message of a restore that could not make its safety copy, for the message `e` of that copy.
pub fn no_safety_copy(e: &str) -> String {
    if e.starts_with(NO_ROOM) {
        "Not enough room for a copy of what you have now\n\
         Nothing was restored. Free some space, then restore again."
    } else if e.starts_with(NOTHING_READ) {
        "Nothing was restored, and nothing was changed\n\
         Vuretro could not read what you have now, so it could not copy it first.\n\
         Check that the Vuretro data folder can be opened, then restore again."
    } else {
        "Vuretro could not make a copy of what you have now\n\
         Nothing was restored. Check that your account can change the “backups” folder, then \
         restore again."
    }
    .to_string()
}

/// The message of a restore that was refused, because it would replace `lost` (one or more) and the
/// safety copy does not hold that.
pub fn not_copied(lost: &[LeftOut]) -> String {
    let (what, last) = match lost {
        [one] => (
            "this first, and the restore would replace it",
            match one.why {
                Why::Unreadable => {
                    "Check that it can be opened, or move it to another folder, then restore again."
                }
                Why::Link | Why::NotFile | Why::Size | Why::Damaged | Why::NotKept => {
                    "Move it to another folder, then restore again."
                }
                Why::Away => {
                    "It leads to a place that is not there. If that is a drive, connect it, then \
                     restore again."
                }
            },
        ),
        _ => (
            "these first, and the restore would replace them",
            "Check these places, or move them to another folder, then restore again.",
        ),
    };
    let shown = if lost.len() > 3 { 2 } else { lost.len() };
    let mut text =
        format!("Nothing was restored, and nothing was changed\nVuretro could not copy {what}:\n");
    for l in &lost[..shown] {
        text += &format!("{}\n", l.place);
    }
    if lost.len() > shown {
        text += &format!("and {} more\n", lost.len() - shown);
    }
    text + last
}

/// Top-level entries of the data folder a backup may hold. Anything else in a backup file
/// is ignored on restore (ROMs, BIOS and cores are never part of one), but for the [`CARDS`]:
/// `system` is not here, because the folders named here are taken whole.
pub const ALLOWED: &[&str] = &[
    "settings.json",
    "library.json",
    "config",
    "dats",
    "saves",
    "covers",
];

/// A console that keeps memory cards of all its games in the `system` folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Console {
    Dreamcast,
    Ps2,
}

/// Whether the games of this system save on memory cards that all of them share.
pub fn has_shared_card(system: &str) -> bool {
    matches!(system, "dreamcast" | "ps2")
}

/// A shared memory card. Of the `system` folder only these go into a backup or out of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub console: Console,
    /// The path in the data folder, with `/`.
    pub rel: &'static str,
}

/// The folders of the cards.
pub const CARD_FOLDERS: [(Console, &str); 2] = [
    (Console::Dreamcast, "system/dc"),
    (Console::Ps2, "system/pcsx2/memcards"),
];

/// No card is larger, in bytes.
pub const LARGEST_CARD: u64 = 64 * 1_081_344;

/// All cards there are: a table and not a pattern, because everything else beside them (BIOS,
/// flash memory, cheats) stays out.
pub const CARDS: [Card; 16] = [
    dreamcast("system/dc/vmu_save_A1.bin"),
    dreamcast("system/dc/vmu_save_A2.bin"),
    dreamcast("system/dc/vmu_save_B1.bin"),
    dreamcast("system/dc/vmu_save_B2.bin"),
    dreamcast("system/dc/vmu_save_C1.bin"),
    dreamcast("system/dc/vmu_save_C2.bin"),
    dreamcast("system/dc/vmu_save_D1.bin"),
    dreamcast("system/dc/vmu_save_D2.bin"),
    ps2("system/pcsx2/memcards/Mcd001.ps2"),
    ps2("system/pcsx2/memcards/Mcd002.ps2"),
    ps2("system/pcsx2/memcards/Mcd-Multitap1-Slot02.ps2"),
    ps2("system/pcsx2/memcards/Mcd-Multitap1-Slot03.ps2"),
    ps2("system/pcsx2/memcards/Mcd-Multitap1-Slot04.ps2"),
    ps2("system/pcsx2/memcards/Mcd-Multitap2-Slot02.ps2"),
    ps2("system/pcsx2/memcards/Mcd-Multitap2-Slot03.ps2"),
    ps2("system/pcsx2/memcards/Mcd-Multitap2-Slot04.ps2"),
];

const fn dreamcast(rel: &'static str) -> Card {
    let console = Console::Dreamcast;
    Card { console, rel }
}

const fn ps2(rel: &'static str) -> Card {
    let console = Console::Ps2;
    Card { console, rel }
}

/// The card with exactly this path in the data folder.
pub fn card(rel: &str) -> Option<Card> {
    CARDS.into_iter().find(|card| card.rel == rel)
}

impl Card {
    pub fn file(&self) -> &'static str {
        self.rel.rsplit('/').next().unwrap_or(self.rel)
    }

    /// Only a file of such a size is a whole card. A PS2 card is one of a PS1, or has 8 MB or
    /// more, with the check data of each page.
    pub fn good_size(&self, size: u64) -> bool {
        const MB: u64 = LARGEST_CARD / 64;
        match (self.console, size) {
            (_, 131_072) => true,
            (Console::Dreamcast, _) => false,
            (Console::Ps2, _) => size.is_multiple_of(MB) && (8 * MB..=LARGEST_CARD).contains(&size),
        }
    }
}

/// What the user chose to include.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default)]
pub struct BackupOptions {
    /// Save RAM, save states and slot pictures.
    pub saves: bool,
    /// Preview pictures and downloaded or chosen cover art (large, and the previews can be
    /// made again, so off by default).
    pub covers: bool,
}

impl Default for BackupOptions {
    fn default() -> Self {
        BackupOptions {
            saves: true,
            covers: false,
        }
    }
}

impl BackupOptions {
    /// The data-folder entries these options put in a backup.
    pub fn includes(&self) -> Vec<&'static str> {
        let mut v = vec!["settings.json", "library.json", "config", "dats"];
        if self.saves {
            v.push("saves");
        }
        if self.covers {
            v.push("covers");
        }
        v
    }
}

/// First file of every backup: says what it is, so a wrong file is refused early.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackupManifest {
    pub format: u32,
    pub app_version: String,
    /// Unix seconds.
    pub created: u64,
    pub includes: Vec<String>,
}

/// The covered places, as a backup names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Area {
    Settings,
    Library,
    Config,
    Dats,
    Saves,
    Covers,
    /// A shared memory card.
    Card,
}

/// Why something is not in a backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    Unreadable,
    /// A link inside a covered folder: it is not followed.
    Link,
    /// The place leads to a drive or folder that is not there.
    Away,
    /// No file, folder or link.
    NotFile,
    /// A memory card that is not whole.
    Size,
    /// The memory card in the backup is not whole or not readable.
    Damaged,
    /// The old memory card could not be put aside, so it was not replaced.
    NotKept,
}

/// Something of a covered place that a backup does not hold.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LeftOut {
    pub area: Area,
    /// The path in the data folder, with `/`; also of a card.
    #[serde(skip)]
    pub path: String,
    /// Of a memory card only.
    pub console: Option<Console>,
    /// The path in the data folder; of a card the file name, and none for the folder of the cards.
    pub file: Option<String>,
    pub folder: bool,
    /// The full path, to show it in its folder; none for what a backup file lists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
    /// For reading: `Game saves (saves/snes/Zelda.srm)`, `PS2 memory card (Mcd001.ps2)`.
    pub place: String,
    pub why: Why,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BackupSummary {
    /// The name that was used.
    pub path: String,
    pub files: usize,
    pub bytes: u64,
    /// The backup is not complete, so it was put beside the file of the chosen name.
    pub older_kept: bool,
    pub left_out: Vec<LeftOut>,
    /// So many more than `left_out` lists.
    pub left_out_more: usize,
    /// Old memory cards that a restore put aside, because the safety copy could not hold them.
    pub cards_kept: Vec<CardKept>,
}

/// A memory card that was put aside before another one took its place.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CardKept {
    pub console: Console,
    /// The name of the card.
    pub file: String,
    /// The name it has now, in the `backups` folder.
    pub kept: String,
    /// The full path of it.
    pub show: String,
}

/// A restore that stopped.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RestoreFailed {
    pub text: String,
    /// What had been put aside by then: the person must be told where it is.
    pub cards_kept: Vec<CardKept>,
    /// Of a refusal: what would have been replaced and is not in the safety copy.
    pub left_out: Vec<LeftOut>,
}

impl From<String> for RestoreFailed {
    fn from(text: String) -> Self {
        RestoreFailed {
            text,
            ..Default::default()
        }
    }
}

/// Why a backup or a restore did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BackupErrorCode {
    /// A game is open, starting or being set up.
    GameOpen,
    /// Another backup or restore works.
    Working,
    Failed,
}

/// The answer to the page when a backup or a restore did not happen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BackupError {
    pub code: BackupErrorCode,
    /// The title of the game that is in the way, if it has one.
    pub game: Option<String>,
    /// The whole message.
    pub text: String,
    /// Old memory cards that a restore had put aside before it stopped.
    pub cards_kept: Vec<CardKept>,
    /// What a refused restore would have replaced without a copy of it.
    pub left_out: Vec<LeftOut>,
}

impl From<RestoreFailed> for BackupError {
    fn from(failed: RestoreFailed) -> Self {
        BackupError {
            code: BackupErrorCode::Failed,
            game: None,
            text: failed.text,
            cards_kept: failed.cards_kept,
            left_out: failed.left_out,
        }
    }
}

impl From<String> for BackupError {
    fn from(text: String) -> Self {
        RestoreFailed::from(text).into()
    }
}

/// What a backup file says about itself.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BackupContents {
    #[serde(flatten)]
    pub manifest: BackupManifest,
    /// The consoles whose good cards are in the file, whatever the manifest says.
    pub cards: Vec<Console>,
    /// What was left out when it was made.
    pub missing: Vec<LeftOut>,
    /// So many more. With an empty `missing`: something is missing, and the list cannot be read.
    pub missing_more: usize,
}

/// The entry of a backup that lists what it does not hold; only there when something is missing.
pub const MISSING: &str = "missing.json";

/// The first line of the message of a backup for which nothing could be read.
pub const NOTHING_READ: &str = "No backup was made: nothing could be read";

impl LeftOut {
    /// `file`: the path in the data folder, with `/`. None when it is in no covered place.
    pub fn new(file: &str, folder: bool, why: Why) -> Option<LeftOut> {
        let folder_of_cards = || {
            CARD_FOLDERS
                .iter()
                .find(|(_, path)| folder && *path == file)
        };
        let of_card = match (card(file), folder_of_cards()) {
            (Some(card), _) => Some((card.console, Some(card.file().to_string()))),
            (None, Some((console, _))) => Some((*console, None)),
            (None, None) => None,
        };
        if let Some((console, name)) = of_card {
            let on = match console {
                Console::Dreamcast => "Dreamcast",
                Console::Ps2 => "PS2",
            };
            let place = match &name {
                Some(card) => format!("{on} memory card ({card})"),
                None => {
                    let folder = file.rsplit('/').next().unwrap_or(file);
                    format!("{on} memory cards (folder {folder})")
                }
            };
            return Some(LeftOut {
                area: Area::Card,
                path: file.to_string(),
                console: Some(console),
                file: name,
                folder,
                show: None,
                place,
                why,
            });
        }
        let top = file.split('/').next()?;
        let (area, name) = match top {
            "settings.json" => (Area::Settings, "Settings"),
            "library.json" => (Area::Library, "Library"),
            "config" => (Area::Config, "Controls"),
            "dats" => (Area::Dats, "Game names"),
            "saves" => (Area::Saves, "Game saves"),
            "covers" => (Area::Covers, "Cover pictures"),
            _ => return None,
        };
        // a single file is there or not; a folder can go away halfway
        let single = matches!(area, Area::Settings | Area::Library);
        let place = if why == Why::Away && !single {
            format!("{name}, all or in part")
        } else if file == top {
            name.to_string()
        } else {
            let kind = if folder { "folder " } else { "" };
            format!("{name} ({kind}{})", short(file))
        };
        Some(LeftOut {
            area,
            path: file.to_string(),
            console: None,
            file: Some(file.to_string()),
            folder,
            show: None,
            place,
            why,
        })
    }
}

/// A path for reading: one line, at most 60 characters, with its end, where the file name is.
fn short(path: &str) -> String {
    let line = |c: char| match c {
        // these can also start a line, or turn the reading order
        '\u{2028}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => '\u{FFFD}',
        c if c.is_control() => '\u{FFFD}',
        c => c,
    };
    let path: Vec<char> = path.chars().map(line).collect();
    match path.len() {
        0..=60 => path.iter().collect(),
        n => path[..20]
            .iter()
            .chain(&['…'])
            .chain(&path[n - 39..])
            .collect(),
    }
}

/// So many places are listed; the others are counted.
pub const LISTED: usize = 200;
/// The list in a backup is never longer, in bytes.
pub const LONGEST_LIST: usize = 256 * 1024;

#[derive(Serialize, Deserialize)]
struct MissingEntry {
    area: Area,
    file: String,
    folder: bool,
    why: Why,
}

#[derive(Serialize, Deserialize)]
struct MissingList {
    left_out: Vec<MissingEntry>,
    more: usize,
}

/// The content of [`MISSING`] for `left_out` and `more` others. What makes it too long is only
/// counted.
pub fn missing_list(left_out: &[LeftOut], more: usize) -> Result<String, serde_json::Error> {
    let mut entries = Vec::new();
    let mut room = LONGEST_LIST - 100; // for what is around the entries
    for l in left_out {
        let entry = MissingEntry {
            area: l.area,
            file: l.path.clone(),
            folder: l.folder,
            why: l.why,
        };
        let size = serde_json::to_string(&entry)?.len() + 1;
        if size > room {
            break;
        }
        room -= size;
        entries.push(entry);
    }
    let more = more + (left_out.len() - entries.len());
    serde_json::to_string(&MissingList {
        left_out: entries,
        more,
    })
}

/// The places in the content of [`MISSING`], and how many more. `(empty, 1)` when it is not
/// understood as a whole or names nothing: then something is missing, and nobody knows what.
pub fn read_missing_list(text: &[u8]) -> (Vec<LeftOut>, usize) {
    let read = || {
        let list: MissingList = serde_json::from_slice(text).ok()?;
        let of = |e: &MissingEntry| {
            // the words are made here, never taken from the file
            LeftOut::new(&e.file, e.folder, e.why).filter(|l| l.area == e.area)
        };
        let mut all: Vec<LeftOut> = list.left_out.iter().map(of).collect::<Option<_>>()?;
        let over = all.len().saturating_sub(LISTED);
        all.truncate(LISTED);
        (!all.is_empty()).then(|| (all, list.more.saturating_add(over)))
    };
    match text.len() {
        0..=LONGEST_LIST => read().unwrap_or((Vec::new(), 1)),
        _ => (Vec::new(), 1),
    }
}

/// The path of a backup entry inside the data folder, if it is safe to write there: it must
/// start with `data/`, stay inside it (no `..`, no absolute or drive paths, no backslash
/// tricks) and begin with one of the [`ALLOWED`] entries, or be a memory card.
pub fn restore_target(entry: &str) -> Option<PathBuf> {
    let rel = entry.strip_prefix("data/")?;
    if rel.is_empty() || rel.contains('\\') || rel.contains('\0') || rel.contains(':') {
        return None;
    }
    let path = Path::new(rel);
    let mut parts = path.components();
    let first = match parts.next()? {
        Component::Normal(p) => p.to_str()?,
        _ => return None,
    };
    if card(rel).is_some() {
        return Some(path.to_path_buf());
    }
    if !ALLOWED.contains(&first) || !parts.all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    Some(path.to_path_buf())
}

/// Refuse a manifest this version cannot restore.
pub fn check_manifest(m: &BackupManifest) -> Result<(), String> {
    if m.format > FORMAT {
        return Err(format!(
            "this backup was made by a newer Vuretro (backup format {}); update the app to restore it",
            m.format
        ));
    }
    Ok(())
}

fn csv_field(s: &str) -> String {
    // Spreadsheets run text that starts with = + - @ as a formula: defuse it.
    let s = if s.starts_with(['=', '+', '-', '@']) {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

/// The library as a spreadsheet: one row per game.
pub fn library_csv(games: &[GameView], system_name: impl Fn(&str) -> String) -> String {
    let mut out = String::from(
        "title,system,file,size_bytes,play_minutes,last_played_unix,favorite,duplicate,collections\n",
    );
    for g in games {
        let cells = [
            csv_field(&g.title),
            csv_field(&system_name(&g.system)),
            csv_field(&g.path),
            g.size.to_string(),
            (g.play_secs / 60).to_string(),
            g.last_played.to_string(),
            g.favorite.to_string(),
            g.duplicate.to_string(),
            csv_field(&g.tags.join("; ")),
        ];
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_choose_what_goes_in() {
        assert_eq!(
            BackupOptions::default().includes(),
            ["settings.json", "library.json", "config", "dats", "saves"]
        );
        let all = BackupOptions {
            saves: true,
            covers: true,
        };
        assert!(all.includes().contains(&"covers"));
        let min = BackupOptions {
            saves: false,
            covers: false,
        };
        assert_eq!(
            min.includes(),
            ["settings.json", "library.json", "config", "dats"]
        );
        assert!(all.includes().iter().all(|i| ALLOWED.contains(i)));
    }

    #[test]
    fn only_safe_entries_inside_the_data_folder_are_restored() {
        let ok = |e: &str| restore_target(e).map(|p| p.to_string_lossy().into_owned());
        assert_eq!(ok("data/settings.json").as_deref(), Some("settings.json"));
        assert_eq!(
            ok("data/config/controls/games/a b.json").as_deref(),
            Some("config/controls/games/a b.json")
        );
        assert_eq!(
            ok("data/saves/mslug.srm").as_deref(),
            Some("saves/mslug.srm")
        );
        for bad in [
            "manifest.json",          // not under data/
            "missing.json",           // the list of what is missing
            "data/",                  // nothing
            "data/../etc/passwd",     // escapes
            "data/config/../../x",    // escapes
            "/data/settings.json",    // absolute
            "data//etc/x",            // empty component becomes absolute-ish
            "data/roms/game.zip",     // ROMs are never in a backup
            "data/system/neogeo.zip", // neither is BIOS
            "data/cores/x.dylib",     // nor cores
            "data/config\\..\\x",     // backslash tricks
            "data/C:/Windows/x",      // drive paths
            "data/settings.json\0.png",
        ] {
            assert_eq!(ok(bad), None, "{bad}");
        }
    }

    /// The 16 names of REQ-BACKUP-01.
    fn card_names() -> Vec<(Console, String)> {
        let vmu = ["A1", "A2", "B1", "B2", "C1", "C2", "D1", "D2"]
            .map(|p| (Console::Dreamcast, format!("system/dc/vmu_save_{p}.bin")));
        let slots = [
            "001",
            "002",
            "-Multitap1-Slot02",
            "-Multitap1-Slot03",
            "-Multitap1-Slot04",
            "-Multitap2-Slot02",
            "-Multitap2-Slot03",
            "-Multitap2-Slot04",
        ];
        let mcd = slots.map(|s| (Console::Ps2, format!("system/pcsx2/memcards/Mcd{s}.ps2")));
        vmu.into_iter().chain(mcd).collect()
    }

    /// C1: 01, 01f
    #[test]
    fn of_the_system_folder_only_the_sixteen_cards_are_known() {
        for (console, name) in card_names() {
            let found = card(&name).expect(&name);
            assert_eq!((found.console, found.rel), (console, name.as_str()));
            assert_eq!(Some(found.file()), name.rsplit('/').next());
            let folder = CARD_FOLDERS.iter().find(|(c, _)| *c == console).unwrap().1;
            assert_eq!(format!("{folder}/{}", found.file()), name);
            let target = restore_target(&format!("data/{name}"));
            assert_eq!(target, Some(PathBuf::from(&name)));
        }
        for bad in [
            "system/dc/dc_boot.bin",
            "system/dc/dc_flash.bin",
            "system/dc/dc_bios.bin",
            "system/dc/dc_nvmem.bin",
            "system/vmu_save_A1.bin",
            "system/dc/vmu_save_E1.bin",
            "system/dc/vmu_save_A3.bin",
            "system/dc/VMU_SAVE_A1.BIN",
            "system/dc/vmu_save_A1.bin.bak",
            "system/dc/data/x.bin",
            "system/pcsx2/bios/x.bin",
            "system/pcsx2/bios/x.nvm",
            "system/pcsx2/memcards/bios.bin",
            "system/pcsx2/memcards/Mcd001.id",
            "system/pcsx2/memcards/Mcd003.ps2",
            "system/pcsx2/memcards/x/Mcd001.ps2",
            "system/pcsx2/cheats/x.pnach",
            "system/neogeo.zip",
            // other spellings of a card
            "System/dc/vmu_save_A1.bin",
            "system//dc/vmu_save_A1.bin",
            "system/./dc/vmu_save_A1.bin",
            "system/dc/../dc/vmu_save_A1.bin",
            "system/dc/vmu_save_A1.bin/",
            "system/dc/vmu_save_A1.bin/x",
            "system\\dc\\vmu_save_A1.bin",
            "/system/dc/vmu_save_A1.bin",
            "system/dc",
            "system",
        ] {
            assert_eq!(card(bad), None, "{bad}");
            assert_eq!(restore_target(&format!("data/{bad}")), None, "{bad}");
        }
        assert!(!ALLOWED.contains(&"system"), "it would be walked");
    }

    /// C2: 01d, 01e
    #[test]
    fn only_a_whole_card_has_a_good_size() {
        for (console, name) in card_names() {
            let card = card(&name).expect(&name);
            let sizes = [
                (0, false, false),
                (131_071, false, false),
                (131_072, true, true),
                (131_073, false, false),
                (1_081_344, false, false),
                (4_194_304, false, false),
                (7_569_408, false, false),
                (8_388_608, false, false),
                (8_650_752, false, true),
                (8_650_753, false, false),
                (17_301_504, false, true),
                (69_206_016, false, true),
                (70_287_360, false, false),
                (u64::MAX, false, false),
            ];
            for (size, dreamcast, ps2) in sizes {
                let good = match console {
                    Console::Dreamcast => dreamcast,
                    Console::Ps2 => ps2,
                };
                assert_eq!(card.good_size(size), good, "{name}: {size}");
            }
        }
        assert_eq!(LARGEST_CARD, 69_206_016);
    }

    /// C5: 03a, 03b; the list in the backup names a card by its path
    #[test]
    fn a_card_that_was_left_out_is_named_and_read_back() {
        let of = |path: &str, folder, why| LeftOut::new(path, folder, why).expect(path);
        let all = [
            of("system/dc/vmu_save_A1.bin", false, Why::Size),
            of("system/pcsx2/memcards/Mcd002.ps2", true, Why::NotFile),
            of("system/pcsx2/memcards", true, Why::Unreadable),
        ];
        let seen = all.each_ref().map(|l| (l.area, l.console, l.file.clone()));
        assert_eq!(
            seen,
            [
                (
                    Area::Card,
                    Some(Console::Dreamcast),
                    Some("vmu_save_A1.bin".into())
                ),
                (
                    Area::Card,
                    Some(Console::Ps2),
                    Some("Mcd002.ps2".to_string())
                ),
                (Area::Card, Some(Console::Ps2), None),
            ]
        );
        let list = missing_list(&all, 0).unwrap();
        assert_eq!(read_missing_list(list.as_bytes()), (all.to_vec(), 0));
        // nothing else of that folder can be named
        assert_eq!(
            LeftOut::new("system/neogeo.zip", false, Why::Unreadable),
            None
        );
        assert_eq!(LeftOut::new("system/dc", false, Why::Unreadable), None);
        // a file of a covered place has no console
        let save = of("saves/a.srm", false, Why::Link);
        assert_eq!(
            (save.console, save.file.as_deref()),
            (None, Some("saves/a.srm"))
        );
    }

    /// C6: ADR-018
    #[test]
    fn only_a_card_asks_for_the_newer_format() {
        assert_eq!((format_for(false), format_for(true)), (1, 2));
        assert_eq!(FORMAT, 2);
    }

    /// S14; screen spec, 3c
    #[test]
    fn a_place_is_named_for_reading() {
        let place = |f: &str, folder, why| LeftOut::new(f, folder, why).unwrap().place;
        let file = |f: &str| place(f, false, Why::Unreadable);
        let n40 = "n".repeat(40);
        for (path, told) in [
            ("settings.json", "Settings".to_string()),
            ("library.json", "Library".into()),
            ("saves", "Game saves".into()),
            ("config/a.json", "Controls (config/a.json)".into()),
            ("dats/a.dat", "Game names (dats/a.dat)".into()),
            (
                "saves/snes/Zelda.srm",
                "Game saves (saves/snes/Zelda.srm)".into(),
            ),
            ("covers/z.png", "Cover pictures (covers/z.png)".into()),
            (
                &format!("saves/0123456789{n40}.srm"),
                format!("Game saves (saves/0123456789{n40}.srm)"),
            ),
            (
                &format!("saves/0123456789{n40}x.srm"),
                format!("Game saves (saves/0123456789nnnn…{}x.srm)", "n".repeat(34)),
            ),
            (
                &format!("saves/{}é.srm", "日".repeat(49)),
                format!("Game saves (saves/{}é.srm)", "日".repeat(49)),
            ),
            (
                &format!("saves/{}é.srm", "日".repeat(50)),
                format!(
                    "Game saves (saves/{}…{}é.srm)",
                    "日".repeat(14),
                    "日".repeat(34)
                ),
            ),
            (
                "saves/a\nb\r\u{2028}c\u{202e}.srm",
                "Game saves (saves/a\u{FFFD}b\u{FFFD}\u{FFFD}c\u{FFFD}.srm)".into(),
            ),
        ] {
            assert_eq!(file(path), told);
        }
        assert_eq!(
            place("saves/snes", true, Why::Unreadable),
            "Game saves (folder saves/snes)"
        );
        assert_eq!(place("saves", true, Why::Unreadable), "Game saves");
        assert_eq!(
            place("saves", true, Why::Away),
            "Game saves, all or in part"
        );
        // a single file is there or not
        for (file, name) in [("settings.json", "Settings"), ("library.json", "Library")] {
            assert_eq!(place(file, false, Why::Away), name);
        }
        // a card, never by its bare path
        for (path, folder, told) in [
            (
                "system/dc/vmu_save_A1.bin",
                false,
                "Dreamcast memory card (vmu_save_A1.bin)",
            ),
            (
                "system/pcsx2/memcards/Mcd001.ps2",
                false,
                "PS2 memory card (Mcd001.ps2)",
            ),
            ("system/dc", true, "Dreamcast memory cards (folder dc)"),
            (
                "system/pcsx2/memcards",
                true,
                "PS2 memory cards (folder memcards)",
            ),
        ] {
            assert_eq!(place(path, folder, Why::Link), told);
        }
        // a folder in the place of a card
        let in_place = place("system/dc/vmu_save_A1.bin", true, Why::NotFile);
        assert_eq!(in_place, "Dreamcast memory card (vmu_save_A1.bin)");
        for other in ["system/a.bin", "", "savesx/a", "../saves/a"] {
            assert_eq!(LeftOut::new(other, false, Why::Link), None, "{other}");
        }
    }

    #[test]
    fn a_backup_from_a_newer_format_is_refused_with_a_reason() {
        let m = |format| BackupManifest {
            format,
            app_version: "9".into(),
            created: 0,
            includes: vec![],
        };
        assert!(check_manifest(&m(FORMAT)).is_ok());
        assert!(check_manifest(&m(FORMAT + 1))
            .unwrap_err()
            .contains("newer Vuretro"));
    }

    fn game(title: &str, tags: &[&str]) -> GameView {
        GameView {
            system: "snes".into(),
            title: title.into(),
            original_title: title.into(),
            renamed: false,
            path: "/roms/snes/a.sfc".into(),
            size: 1000,
            last_played: 5,
            play_secs: 190,
            favorite: true,
            blocked: None,
            imported: true,
            identified: false,
            duplicate: false,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            core: None,
            added_at: 0,
            source: None,
            steam: None,
        }
    }

    #[test]
    fn the_library_csv_quotes_commas_and_defuses_formulas() {
        let csv = library_csv(
            &[
                game("Zelda, the \"Link\"", &["RPG", "Co-op"]),
                game("=HYPERLINK(\"x\")", &[]),
            ],
            |id| {
                if id == "snes" {
                    "Super Nintendo".into()
                } else {
                    id.into()
                }
            },
        );
        let lines: Vec<&str> = csv.lines().collect();
        assert!(lines[0].starts_with("title,system,file"));
        assert_eq!(lines[1], "\"Zelda, the \"\"Link\"\"\",Super Nintendo,/roms/snes/a.sfc,1000,3,5,true,false,RPG; Co-op");
        assert!(
            lines[2].starts_with("\"'=HYPERLINK(\"\"x\"\")\","),
            "{}",
            lines[2]
        );
    }
}
