---
id: DATA-DICTIONARY
status: draft
date: 2026-12-21
author-role: ta
sources: crates/core/src/paths.rs, model.rs, pcprofile.rs, registry.rs, backup.rs; crates/settings/src/lib.rs, scoped.rs; crates/controls/src/lib.rs, macros.rs; crates/library/src/adapters/{store,dirs,pc_profile,pc_recipes,game_fixes,pc_art,wine_installer}.rs, scan.rs, archive/staging.rs; crates/runner/src/main.rs; crates/play/src/session.rs; crates/library/data/*.json; crates/core/data/systems.json
links: docs/02-architecture/ARCHITECTURE.md, docs/03-design/WIZ-ARCHIVE/tech-design.md, docs/03-design/STEAM-1/tech-design.md, docs/02-architecture/adr/ADR-008-steam-shared-setup-and-supervisor.md, docs/02-architecture/adr/ADR-010-steam-games-library-and-play.md, docs/02-architecture/adr/ADR-004-archive-job-and-staging.md, docs/04-wbs/backlog.md (DOC-16.6)
---
Role: ta

# Data dictionary

What vuretro writes to disk and reads from disk: where, in what format, who owns it, every field. Derived from the serde types and the path builders in the code (read-only, on the date above), not from memory. Paths are built in one place, `Paths` (`crates/core/src/paths.rs`); the adapters create the folders. Anything not derivable from the code is an open question in section 19.

Conventions. "Required" for a JSON field means serde fails without it; a file that fails to parse is treated as absent (the loader returns the default) unless stated. "Default" is what serde or the loader supplies. All examples are synthetic.

## 1. Data directory (per OS)

Resolved by `system_paths()` (`crates/library/src/adapters/dirs.rs`): `ProjectDirs::from("dev", "vuvn", "vuretro").data_dir()`.

| OS | Data dir (`<data>`) |
|---|---|
| macOS | `~/Library/Application Support/dev.vuvn.vuretro` |
| Windows | `%APPDATA%\vuvn\vuretro\data` |
| Linux | `~/.local/share/vuretro` (or `$XDG_DATA_HOME/vuretro`) |

Not the same folder on Linux and Windows: the Tauri `app_data_dir()` (identifier `dev.vuvn.vuretro`) is used for one file, `accessibility-asked` (an empty marker, macOS only: the person was asked for the permission to move a window; `src-tauri/src/commands/launch.rs`). On macOS the two folders are the same; on Linux it is `~/.local/share/dev.vuvn.vuretro`, on Windows `%APPDATA%\dev.vuvn.vuretro` (derived from the Tauri convention, not run, see Q-1).

Layout (builders in `Paths` unless noted):

```
<data>/
  settings.json            app settings (section 2)
  library.json             per-game bookkeeping (section 3)
  config/
    game.json              general game settings (section 4)
    overrides.json         per-system and per-game overrides (section 5)
    controls.json          general key bindings (section 6)
    controls/<system>.json per-system key bindings
    controls/games/<rom stem>.json   per-game key bindings
    macros.json            macros and macro profiles (section 7)
    <core stem>.cfg        core options of one core (section 8)
    cheats/<rom stem>.cht  cheat codes of one game (section 8)
  saves/                   save RAM and states (section 11)
  covers/                  preview, art and icon caches (section 10)
  cover-scratch/           temporary, cleared by the app
  screenshots/             screenshots (format: PNG; naming not derived, Q-6)
  roms/                    ROMs the user imported; roms/pc/<name>.pcgame entries (section 12)
  system/                  BIOS files (user-supplied)
  cores/                   libretro cores installed by the user or fetched
  dats/                    DAT files the user added
  native/
    pc/<id>/               one Windows game (section 12)
    pc/.arc-<job>/ .del-<job>/ .iso-<id>/   temporary (section 13)
    pc/.staging.lock       designed, not yet in the code (section 13)
    engines/ engine-copies/ wine/   Wine engines (section 12.4)
    road-rash/ road-rash-src/       native Road Rash build (not documented here, Q-7)
    steam/                 shared Steam setup, macOS only (section 12.6; ADR-008, accepted 2026-12-21, not built)
      state.json           setup marks, version 1
      prefix/              Steam's Wine prefix (client, its saved login, Steam games, their saves)
    .steam-del-<time>/     temporary, while Remove Steam deletes (12.6)
  runner/Vuretro.app       macOS bundle the runner starts from (generated, section 9)
  logs/runner.log logs/native.log
  logs/steam.log logs/steam-setup.log   Steam client output and setup lines, capped (12.6; accepted 2026-12-21, not built)
  demo.test                demo ROM made on demand
```

Read-only data embedded in the binary (`include_str!`, not in the data dir): `systems.json`, `pc_games.json`, `game_fixes.json`, `game_windows.json`, `game_desktops.json` (sections 15 to 17). Accepted, not built (STEAM-1 slice 2): `steam_hidden.json`, a list of Steam app IDs that are not games (redistributables, SteamVR, runtimes), contents from the Domain expert's answer Q-21, to be confirmed on real manifests at G-1.

## 2. `settings.json`

| | |
|---|---|
| Location | `<data>/settings.json` |
| Format | JSON object, pretty-printed UTF-8 |
| Owner | `vuretro_core::model::Settings` (`crates/core/src/model.rs`); written by `JsonStore::save_settings` (`crates/library/src/adapters/store.rs`) |
| Writers / readers | the app (`Service`) via the `Store` port; UI edits through Tauri commands |
| Versioning | none. Unknown keys are ignored; missing keys take the default; an unparsable file gives the all-default `Settings` (the next save overwrites it). The write is `fs::write`, not atomic (see Q-2) |

| Field | Type | Req. | Default | Meaning / allowed values |
|---|---|---|---|---|
| `rom_dir` | string or null | opt | null | ROM folder the user linked (read in place, never copied) |
| `disabled` | string[] | opt | `[]` | system ids switched off (ids of section 15) |
| `fetch_art` | bool | opt | false | download cover art (sends game names to libretro-thumbnails) |
| `auto_install_cores` | bool | opt | false | download cores of enabled systems at start |
| `pc_raw_gamepads` | bool | opt | false | Windows games read pads as raw HID, not SDL |
| `pc_install_agreed` | bool | opt | false | the person accepted the installer-risk notice (once per computer) |
| `screenscraper` | object or null | opt | null | `{user: string, password: string}`, both required inside; stored as plain text (known, noted in the field's doc comment; see Q-3) |
| `hardware_on` | string[] | opt | `[]` | 3D system ids switched on |
| `cores` | map string to string | opt | `{}` | system id to core stem; only values in the registry (`core` or `alt_cores`) count |
| `native_games` | NativeGame[] | opt | `[]` | programs added as they are |

`NativeGame`: `id` (string, required, stable, made from the name), `name` (string, required), `exe` (string, required, path to start), `args` (string[], default `[]`), `cover` (string or null, default null; path of a PNG/JPEG).

```json
{
  "rom_dir": "/home/alex/roms",
  "disabled": ["psp"],
  "fetch_art": true,
  "auto_install_cores": false,
  "pc_raw_gamepads": false,
  "pc_install_agreed": true,
  "screenscraper": null,
  "hardware_on": [],
  "cores": { "psx": "swanstation_libretro" },
  "native_games": [{ "id": "demo-game", "name": "Demo Game", "exe": "/opt/demo/demo", "args": ["--windowed"], "cover": null }]
}
```

## 3. `library.json` (library entries)

| | |
|---|---|
| Location | `<data>/library.json` |
| Format | one JSON object: key (string) to `GameMeta` |
| Owner | `GameMeta` (`model.rs`); `JsonStore::load_meta` / `save_meta` |
| Key | the game's path as a string (`path.to_string_lossy()`), or `native:<NativeGame.id>` for a native game, or (ADR-010, accepted 2026-12-21, not built) `steam:<appid>` for a game installed through Steam (app ID in decimal, `1..=u32::MAX`, no leading zero or space; the record stays when the game is removed in Steam or Steam is removed, so play time is kept). No migration: the key is a new meaning of the existing string key. ROM entries are files; a Windows game's key is the path of its `.pcgame` entry |
| Versioning | none. Missing optional fields default; a test keeps files from before `custom_name` loading. The three base fields have no serde default (an entry without them fails the whole file, which then reads as empty: Q-4). Not atomic |
| Who | the app writes (on play, favorite, rename, tag, import); read to build the library view. The library list itself (which games exist) is not stored: it is found by scanning the ROM folders (`scan.rs`), so this file is bookkeeping only |

| Field | Type | Req. | Default | Meaning |
|---|---|---|---|---|
| `last_played` | u64 | yes | (0 on `or_default`) | unix seconds; 0 never |
| `play_secs` | u64 | yes | | wall-clock seconds played |
| `favorite` | bool | yes | | |
| `name` | string or null | opt | null | official name from DAT hashing |
| `tags` | string[] | opt | `[]` | collections |
| `core` | string or null | opt | null | core stem used for this game instead of the system's |
| `custom_name` | string or null | opt | null | the person's name for the game |
| `added_at` | u64 | opt | 0 | unix seconds at import; 0 unknown (never "new") |

```json
{
  "/home/alex/roms/snes/Demo Quest (U).sfc": {
    "last_played": 1765000000, "play_secs": 5400, "favorite": true,
    "name": null, "tags": ["rpg"], "core": null, "custom_name": null, "added_at": 1764000000
  }
}
```

## 4. `config/game.json` (general game settings)

Location `<data>/config/game.json`; JSON; owner `vuretro_settings::GameSettings` (`crates/settings/src/lib.rs`), shared by the app (edits) and the runner (applies at start). The struct is `#[serde(default)]`: any missing key takes its default; an unparsable file gives all defaults; load and save both call `sanitized()` (clamps). No version field. Written by `fs::write` (not atomic).

| Field | Type | Default | Allowed / meaning |
|---|---|---|---|
| `window_scale` | u8 | 2 | 1..=8 (clamped) |
| `sound` | bool | true | |
| `volume` | u8 | 100 | 0..=100 (clamped) |
| `sync_display` | bool | true | video at display refresh |
| `pause_on_blur` | bool | false | |
| `crt` | bool | false | scanline look |
| `rewind` | bool | false | |
| `fast_forward` | u8 | 4 | one of 2, 3, 4, 8 (snapped down) |
| `ff_sound` | bool | false | |
| `resume` | bool | false | save on close, continue next time (uses `.stateauto`, section 11) |
| `lcd` | bool | false | CRT wins when both on |
| `scale2x` | bool | false | |
| `integer_scale` | bool | false | |
| `smooth` | bool | false | |
| `fullscreen` | bool | false | |
| `rumble` | bool | true | |
| `auto_coin` | bool | false | arcade systems only |

```json
{ "window_scale": 3, "sound": true, "volume": 80, "crt": true, "fast_forward": 4, "rumble": true }
```

## 5. `config/overrides.json`

Location `<data>/config/overrides.json`; JSON; owner `vuretro_settings::scoped::Overrides` (`#[serde(default)]`). Layers: general (section 4), then system, then game.

| Field | Type | Meaning |
|---|---|---|
| `systems` | map system id to `Override` | per-system layer |
| `games` | map game key to `Override` | per-game layer. The key is the ROM file stem without extension (`Service::game_key`, `service.rs`); the runner passes `rom_name`, the same stem |

`Override` (`#[serde(default)]`): each field is `null`/absent (inherit) or a value, same type and range as the same-named field of section 4: `window_scale`, `crt`, `rewind`, `fast_forward`, `lcd`, `scale2x`, `integer_scale`, `smooth`, `sound`, `resume`, `auto_coin`. An empty `Override` is removed from its map (`set_system`, `set_game`), and when the whole file is empty it is deleted (`save_overrides`); values are clamped by `sanitized()`. Versioning: none; unknown keys ignored.

```json
{ "systems": { "gba": { "lcd": true } }, "games": { "Demo Quest (U)": { "window_scale": 4 } } }
```

## 6. Key bindings (`config/controls.json`, `controls/<system>.json`, `controls/games/<stem>.json`)

Owner `vuretro_controls::ControlsConfig` (`crates/controls/src/lib.rs`); `vuretro_controls::load` / `save`. Most specific wins: game, then system, then general. System file name: id reduced to `[A-Za-z0-9_]`. Game file name: the ROM file stem with characters outside alphanumeric and ` .-_()` replaced by `_`. No version field (load behaviour on error: see Q-8).

| Field | Type | Req. | Meaning |
|---|---|---|---|
| `players` | PlayerConfig[] | yes | one per player |

`PlayerConfig`: `device` (required; tagged object `{"kind": "auto" | "keyboard" | "none"}` or `{"kind": "gamepad", "id": string}`), `keyboard` (map action to key-name[], required), `gamepad` (map action to button-name[], required), `deadzone` (f32, required, 0.05..=0.9), `stick_as_dpad` (bool, required). Action names come from the `ACTIONS` list in `controls/src/lib.rs`.

```json
{ "players": [ { "device": { "kind": "auto" }, "keyboard": { "a": ["KeyX"] }, "gamepad": { "a": ["South"] }, "deadzone": 0.25, "stick_as_dpad": true } ] }
```

## 7. `config/macros.json`

Owner `vuretro_controls::macros::MacroConfig` (`#[serde(default)]`); `macros::load` / `save`. Keys for games: `game_key()` = file name without extension, lower case.

| Field | Type | Meaning |
|---|---|---|
| `global` | Macro[] | all games |
| `systems` | map system id to Macro[] | |
| `games` | map game key to Macro[] | |
| `profiles` | map game key to Profile[] | named macro sets per game; `Profile` = `{id, name, macros: Macro[]}` |
| `active` | map game key to profile id | chosen profile per game |

`Macro` (`#[serde(default)]`): `id`, `name` (strings), `enabled` (bool), `player` (usize), `key`, `pad` (string or null: trigger), `kind` (enum, snake_case, values in `macros.rs` line 20 region), `actions` (string[]), `rate_hz` (u32), `steps` (`{actions: string[], ms: u32}[]`), `repeat` (bool), `notation` (string or null), `mirror`, `auto_facing` (bool). Defaults come from `impl Default for Macro` (values not listed here: Q-9). Cleaned on save: unknown actions dropped, duplicates removed. Documented for users in `docs/09-user-guide/MACROS.md`.

## 8. Core options and cheats

- `config/<core stem>.cfg`: text, one `key = value` line per option (written without quotes by `render_config`; the parser also accepts a quoted value, so `key = "value"` written by hand or by another tool still reads), parsed and rendered by `vuretro_settings::core_options::{parse_config, render_config}` (the libretro-style cfg). Written only when at least one option differs; saving an empty map deletes the file. Read by the runner and the app.
- `config/cheats/<rom stem>.cht`: text in the cheat-file format read by `vuretro_settings::cheats::active`; saving blank text deletes the file. The stem is the ROM file stem, unsanitised (the stem of a ROM name is a file name already).

Neither has a version. Field-level grammar is in `crates/settings/src/{core_options,cheats}.rs` (not expanded here, Q-10).

## 9. Generated, not user data

`runner/Vuretro.app` (macOS only: `bundle.rs` writes `Contents/Info.plist` and `Contents/Resources/icon.icns` from the embedded PNG); `logs/*.log` (text); `demo.test`. All can be deleted; the app makes them again.

## 10. Covers cache and `.icon` files

All under `<data>/covers/`, named from the ROM or entry file name with every character outside alphanumeric and `.-_` replaced by `_` (`Paths::cover_file`). A native game uses the pseudo path `native:<id>` as the key; a Steam game (ADR-010, accepted 2026-12-21, not built) uses `steam:<appid>`, giving `covers/steam_<appid>.png` (`:` maps to `_`; `.art` and `.icon` follow; Steam games get no exe icon). A ROM literally named `steam_<digits>` would share the files.

| File | Builder | Content | Written by / read by |
|---|---|---|---|
| `<name>.png` | `cover_file` | preview: a screenshot of the game (PNG) | covers generator (`Service::run_covers`); read by `get_covers`; deleted by "make all previews again" (`remove_all_previews` removes `*.png`) |
| `<name>.png.art` | `art_file` | box art, downloaded or chosen by the person: PNG or JPEG bytes, at most 8 MB (`MAX_ART_BYTES`), detected by content (`image_mime`), not by extension | `fetch_art`, `import_art`; wins over the preview when reading (`read_cover`) |
| `<name>.png.icon` | `icon_file` | the icon of a Windows game's own exe, a PNG at the icon's own size; a file of 0 bytes means "this program has no usable icon" (do not read again). Not `.png` on purpose, so the preview clean does not delete it. A file is valid only if it starts with the PNG signature and ends with the PNG `IEND` chunk; otherwise it is read as absent | `pc_art.rs` (writes via `<file>.tmp` then rename, atomic); read for the tile |

No versioning. All are caches, except `.art` files chosen by the person (those are user data; they are in backups when "covers" is on). Example name: entry `/x/My Game.pcgame` gives `covers/My_Game.pcgame.png`, `covers/My_Game.pcgame.png.art`, `covers/My_Game.pcgame.png.icon`. Collision risk: two entries whose names differ only in replaced characters share a file (inherent in the naming).

## 11. Saves, states, SRAM

All under `<data>/saves/` (the runner may be started with `--save-dir`, which replaces this folder; `runner/src/main.rs`). `<stem>` is the ROM file stem (name without the last extension), not sanitised.

| File | Writer | Content |
|---|---|---|
| `<stem>.srm` | runner (`core.load_sram` reads at start; written when the game ends or saves) | the core's save RAM, raw bytes, core-specific |
| `<stem>.state<N>` | runner/`play::session` | save state of slot N (1 to `SAVE_SLOTS`); raw core serialisation, core- and version-specific |
| `<stem>.state<N>.png` | same | picture taken when saving the slot |
| `<stem>.stateauto` | `play::session` | the resume state ("resume" setting) |

The app (`Paths::state_file`, `state_thumb`, `JsonStore::list_slots`) lists slots from the files' modification times (`saved_at`). There is no index file. Not portable across cores or core versions (core's own format). Two ROMs with the same stem share saves (Q-11). Backups include `saves` when chosen.

## 12. Windows games (Wine)

### 12.1 Library entry `<name>.pcgame`

Location: in an entry folder, by default `<data>/roms/pc/` (`native_installer.rs`), or any folder under a linked ROM folder. Format: JSON object on one line plus newline, written by `wine_installer.rs` (line near 3430): `{"id": <game id>, "size": <bytes>}`. `size` is read by `scan.rs` (`installed_size`) so the library shows the size of the game, not of the file; an old entry without `size` (or `{}`) is allowed and falls back to the file size. Extra keys ignored. No version.

```json
{"id":"demo-game","size":734003200}
```

The id is `game_id(entry)`: the entry file stem lower-cased, runs of non-`[a-z0-9]` replaced by one `-`, empty gives `game`. It is the folder name under `native/pc/` and must match `[a-z0-9-]+` (`is_game_id`).

### 12.2 Game folder (the "prefix directory") `<data>/native/pc/<id>/`

| Item | Meaning |
|---|---|
| `prefix/` | the game's own Wine prefix (its Windows): `drive_c/`, `dosdevices/` (`c:` links to `../drive_c`; `z:` removed unless `host_access`), `*.reg` |
| `game/` | copy of the game's files (games with a recipe, or unpacked archives) |
| `ready` | text marker (section 12.3) |
| `profile.json` | the person's choices (section 12.5) |
| `calls.log` | present in tests only; not a stable file (Q-12) |

One folder per game; a game is never shared. Deleting the entry does not delete the folder: the storage cleaner removes leftovers (`storage.rs`, `clean_leftover`: only direct children whose name passes `is_game_id`, not used by any library game).

### 12.3 `ready`

Plain text, lines (`Ready` in `wine_installer.rs`): 1 program (a path on `C:` or the CD drive), 2 screen size `WxH`, 3 mode (`framed` or `desktop`; may be absent), 4 and later marks, one per line: `recipe:<recipe id>`, `rev-<n>` (recipe revision it was set up with), legacy `patched-3` (Road Rash revision 3), plus fix marks (ids of `game_fixes.json`) and others not enumerated (Q-13). Versioning: the marks `rev-<n>` against `Recipe.revision`: a game set up with an older revision is set up again where it matters. Read with `Ready::read` (needs lines 1 and 2, else absent).

```
C:\Program Files\Demo\demo.exe
800x600
desktop
recipe:road-rash
rev-3
```

### 12.4 Engines

`native/engines/` (engines added or fetched; one folder each, the id is the folder name), `native/engine-copies/`, `native/wine/` (the Wine fetched when the computer has none, pinned by version and SHA-256 in `wine_installer.rs`). Format: a Wine tree; an engine is recognised by a `bin/wine` or `bin/wine64` (also under `wswine.bundle/`, `wine/`), see `engines.rs`. `.sikarugir-work/` is temporary.

### 12.5 `profile.json` (what a person chose for a game)

| | |
|---|---|
| Location | `<data>/native/pc/<id>/profile.json` |
| Format | JSON object, pretty-printed |
| Owner | `vuretro_core::pcprofile::PcProfile`; `vuretro_library::adapters::pc_profile::{read, write}` |
| Write | whole or not at all: `profile.json.part` then rename. `validate()` runs before writing |
| Read | a file that does not parse or fails `validate()` is as if there were none: a game is never stopped by it. Unknown keys ignored |
| Versioning | none. All fields have `#[serde(default)]`, so older files load and new fields default; the recipe (section 16) sits underneath and the profile wins where set (`pc_profile::over`: scalar fields replace; `overrides`, `dependencies` are appended; `env` merged) |

| Field | Type | Default | Allowed values / meaning |
|---|---|---|---|
| `name` | string | `""` | name shown in the library; max 120 chars, no `\0 \r \n` |
| `windows` | string or null | null | Windows version Wine reports: `win11 win10 win81 win8 win7 win2008r2 win2008 vista win2003 winxp win2k winme win98 nt40 win95 win31 win30 win20` |
| `window` | string or null | null | `frame`, `desktop`, `zoom`; app picks when null |
| `renderer` | string or null | null | `wined3d`, `dxvk`, `dxvk9`, `dxmt`, `d3dmetal` |
| `dependencies` | string[] | `[]` | ids: `vcrun2015`, `directx9`, `openal`, `lavfilters` (verbs: `vcrun2015`, `d3dx9`, `openal`, `lavfilters`) |
| `overrides` | string[] | `[]` | `WINEDLLOVERRIDES` entries, `name=mode[,mode]` |
| `env` | map string to string | `{}` | extra environment; name `[A-Z0-9_]`, value one line |
| `engine` | string or null | null | id of an engine (section 12.4); null is the default engine |
| `size` | string or null | null | `WxH`, each 320 to 7680 |
| `keep_aspect` | bool or null | null | null means yes |
| `scaling` | string or null | null | `smooth` or `basic` |
| `host_access` | bool | false | game may see the person's files (`Z:`, user folders) |
| `preinstalled` | bool or null | null (omitted when null) | what the person said the chosen file is: true a game already there, false an installer; only read at install |
| `installer` | `{file: string, kind: string}` or null | null | the installer used; `kind`: `setupfactory installshield inno nsis msi unknown` (both fields required inside, `InstallerInfo`) |
| `program` | string or null | null | program Play starts, a path on `C:`; no `\0 \r \n` |
| `notes` | string | `""` | max 4000 chars |

```json
{
  "name": "Demo Racer",
  "windows": "winxp",
  "window": "desktop",
  "renderer": "dxvk",
  "dependencies": ["openal"],
  "overrides": ["quartz=n,b"],
  "env": { "WINEMSYNC": "1" },
  "engine": null,
  "size": "1024x768",
  "keep_aspect": true,
  "scaling": "smooth",
  "host_access": false,
  "installer": { "file": "/home/alex/Downloads/setup.exe", "kind": "inno" },
  "program": "C:\\Program Files\\Demo\\racer.exe",
  "notes": ""
}
```

(The other types in `pcprofile.rs`, `PcInstalled`, `ArchivePlan`, `ArchiveOutcome`, `ArchiveProgress`, are IPC shapes, not stored; `ArchiveIssue` derives `Deserialize` but is not persisted.)

### 12.6 Steam setup `<data>/native/steam/` (macOS only; ADR-008, accepted 2026-12-21, not built)

One shared setup per Mac user, outside `native/pc/` so no per-game rule, leftover sweep or storage "leftover" detection applies to it. The storage view lists it as one item, group `steam`, not cleanable (removal is `remove_steam`).

| Item | Meaning |
|---|---|
| `state.json` | the setup marks (below); its presence marks the folder as vuretro's, and removal refuses a folder without it |
| `prefix/` | Steam's Wine prefix on the Sikarugir 10.0 engine, Windows 10: `dosdevices/` with `c:` only (no `z:`), `drive_c/Program Files (x86)/Steam/` (the client, its config with Steam's saved login, logs, appcache), `.../Steam/steamapps/` (`libraryfolders.vdf`, `appmanifest_<appid>.acf`, `common/<installdir>/`: every Steam game), `drive_c/users/<user>/` (real folders: games' saves) |

`state.json`:

| | |
|---|---|
| Owner | `adapters/steam/setup.rs` (planned) |
| Format | one JSON object, written to `.tmp` then renamed (atomic) |
| Versioning | `version` (1). A missing or unreadable file reads as "not set up". A `version` other than 1 is never deleted or rewritten; the setup reports `incomplete`, so an older app does not destroy a newer app's setup. Unknown fields are ignored |

| Field | Type | Req. | Default | Meaning |
|---|---|---|---|---|
| `version` | u32 | yes | | 1 |
| `engine` | string | yes | | the engine the prefix was made with (`sikarugir-10.0`); a later pinned engine reuses the prefix (Wine updates it at start) |
| `done` | string[] | yes | `[]` | setup steps completed, in order: `engine`, `prefix`, `windows10`, `installer`, `client`; also `winetricks:<verb>` only if G-1 shows a verb is needed (none planned) |
| `installer_sha256` | string or null | opt | null | the pinned value the installer matched (ADR-009), lower-case hex |
| `created` | u64 | opt | 0 | unix seconds when the setup started |

```json
{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10","installer","client"],"installer_sha256":"7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb","created":1797800000}
```

Never stored by vuretro, here or anywhere: a Steam credential, account name, Steam ID or the `ActiveUser` value. Files of Steam that vuretro reads: `steamapps/libraryfolders.vdf`, `steamapps/appmanifest_*.acf` (fields `appid`, `name`, `installdir`, `StateFlags`, `SizeOnDisk`, `BytesToDownload`, `BytesDownloaded`; text KeyValues, at most 64 levels and 1 MiB per file, malformed files skipped; format from documentation, confirmed on real files at G-1 B0) and one line of `prefix/system.reg` at setup. Files it never opens: everything under `Steam/config/`, `Steam/userdata/`, `ssfn*`, Steam's `logs/`.

Logs: `logs/steam.log` (truncated when Steam starts, capped at 1 MiB), `logs/steam-setup.log` (capped at 256 KiB, as `winetricks.out`). Removal: the folder is renamed to `native/.steam-del-<unix time>` and deleted on a thread; a leftover from a crash is deleted at the next removal or setup. `library.json` is not touched.

## 13. Archive staging (temporary)

Under `<parent>/` where `<parent>` is `<data>/native/pc/`, or beside the destination when that is on another volume (`staging_parent`).

### 13.1 `.arc-<job>/marker.json`

Folder `.arc-<job>/` holds `marker.json` and `content/` (the unpacked files). `<job>` is 16 lowercase hex characters (clock, process id, counter, random hasher keys). Owner `Marker` in `crates/library/src/archive/staging.rs`; written once at creation, `fs::write` (not atomic), before `content/` is made.

| Field | Type | Req. | Meaning |
|---|---|---|---|
| `v` | u32 | yes | format version, currently 1; a reader meeting an unknown `v` leaves the folder alone and logs (rule in the WIZ-ARCHIVE design; the sweep that applies it is step 3b, not in the committed code, see Q-14) |
| `job` | string | yes | the job id, equal to the folder suffix |
| `started` | u64 | yes | unix seconds |
| `archive` | string | yes | path of the archive being unpacked |
| `app` | string | yes | app version that made it |

```json
{"v":1,"job":"0123456789abcdef","started":1765000000,"archive":"/home/alex/Downloads/game.zip","app":"0.9.0"}
```

Life: removed with the folder on failure (`remove_now`), on cancel renamed `.del-<job>` and deleted on a thread (`retire`), on success the game folder is moved out by rename (`move_dir`, never a copy). Leftovers after a crash are not yet swept in committed code.

### 13.2 `.ptr`, `.staging.lock` (designed, not in the code)

Both are specified in `docs/03-design/WIZ-ARCHIVE/tech-design.md` and ARCHITECTURE.md but a search of `crates/` and `src-tauri/` on the date above finds neither (step 3b is not committed). Recorded here as the design says, to be re-verified when 3b lands (Q-14):

| File | Location | Content | Purpose |
|---|---|---|---|
| `.staging.lock` | `<data>/native/pc/.staging.lock` | empty; the lock is the OS advisory lock (`File::try_lock`), held for the life of the process | tells the start-up sweep whether another app instance is alive |
| `.arc-<job>.ptr` | `<data>/native/pc/` | one line: absolute path of a staging folder that is on another volume | lets the sweep find and remove a staging that sits outside `native/pc` |

`.del-<job>/` (retired staging) and `.iso-<id>/` (disc staging; format not derived, Q-14) are plain folders, deleted after use.

## 14. Backup file

`vuretro_core::backup` (`crates/core/src/backup.rs`). A zip whose first entry is a manifest; entries are under `data/`. `BackupManifest`: `format` (u32, current `FORMAT` = 1; a newer one is refused by an older app), `app_version` (string), `created` (unix seconds), `includes` (string[]). Allowed top-level entries (`ALLOWED`): `settings.json library.json config dats saves covers`. ROMs, BIOS and cores are never included. `restore_target` rejects `..`, absolute, drive, `\`, `:` and `\0`. `BackupOptions`: `saves` (default true), `covers` (default false). The manifest's file name inside the zip is not derived (Q-15). Not included: `native/` (Windows games, profiles, prefixes): see Q-16.

## 15. `systems.json` (known systems)

Location `crates/core/data/systems.json`, embedded at build time (`registry.rs`, `include_str!`); read-only at run time; changed by editing the file and rebuilding. JSON array of objects (32 entries at the date above). `parse_systems` errors: duplicate `id`; empty `extensions`. A bad file stops the app at first use (`expect`), guarded by a test. No version field; a change in meaning needs a code change.

| Field | Type | Req. | Default | Meaning |
|---|---|---|---|---|
| `id` | string | yes | | unique, stable; used as key in settings, overrides, macros, file names |
| `name` | string | yes | | shown name |
| `core` | string | yes | | default libretro core stem; platform suffix added at run time (`.dylib`, `.dll`, `.so`) |
| `alt_cores` | string[] | opt | `[]` | other usable cores |
| `thumbnails` | string | opt | `""` | folder in libretro-thumbnails; empty no art source |
| `screenscraper` | u32 | opt | 0 | ScreenScraper `systemeid`; 0 not listed |
| `folder_only` | bool | opt | false | extension shared with other systems: counts only inside one of `folders` |
| `look` | string | opt | `""` | `crt`, `lcd`, `none`, or empty (no recommendation; the code does not enforce the set) |
| `hardware` | bool | opt | false | 3D, needs GPU, off until switched on |
| `coin_op` | bool | opt | false | arcade, needs a coin |
| `runtime` | string | opt | `""` | `wine` for Windows games, empty for core-run systems |
| `min_ram_gb`, `min_cores` | u32 | opt | 0 | below these the system is unlikely to run |
| `extensions` | string[] | yes | | accepted file extensions, non-empty |
| `folders` | string[] | opt | `[]` | folder names under the ROM root that force this system |
| `bios` | object[] | opt | `[]` | `{file: string (req), md5: string[] (default [], lower-case; empty means presence only), required: bool (false), note: string ("")}` |
| `enabled` | bool | opt | true | on at first start |

```json
{ "id": "psx", "name": "PlayStation", "core": "pcsx_rearmed_libretro", "alt_cores": ["swanstation_libretro"],
  "thumbnails": "Sony - PlayStation", "screenscraper": 57, "look": "crt",
  "extensions": ["chd", "cue"], "folders": ["psx"],
  "bios": [{ "file": "scph5501.bin", "md5": ["490f666e1afb15b7362b406ed1cea246"], "note": "NTSC-U" }] }
```

## 16. `pc_games.json` (recipes)

Location `crates/library/data/pc_games.json`, embedded (`pc_recipes.rs`); a JSON array of `Recipe` (2 entries at the date above). To know a game: add an entry, no code change. `parse` validation: unique `id`; non-empty `detect`; registry hives `HKCU`/`HKLM`; value types `REG_SZ`/`REG_DWORD`; stub kind `aweman32`; `setup` paths non-empty without `..`; `winetricks` verbs and override names `[A-Za-z0-9_.-]`; `window` in `frame desktop zoom`; `renderer` in the `RENDERERS` list (section 12.5); `env` names `[A-Z0-9_]`, not `WINEPREFIX` or `WINEDLLOVERRIDES`, values one line; a `title` must fit the Windows code page 1252.

| Field | Type | Req. | Default | Meaning |
|---|---|---|---|---|
| `id` | string | yes | | unique |
| `name` | string | yes | | |
| `revision` | u32 | opt | 0 | bumped when what is done to the game changes; stored in the game's `ready` as `rev-<n>` |
| `detect` | string[] | opt, but must be non-empty | `[]` | disc files, any of which identifies the game |
| `root` | string or null | opt | null | folder of the disc holding the game |
| `drive_folder` | string or null | opt | null | name under which `root` shows on the CD drive |
| `label` | string or null | opt | null | CD volume label |
| `install_dir` | string or null | opt | null (the id) | folder on `C:` the game says it is installed in |
| `program` | string or null | opt | null | program to start, a path on the CD drive; found on disc if null |
| `screen` | string | opt | `800x600` | screen size the game asks for |
| `stubs` | `{file, kind}`[] | opt | `[]` | stand-in files; `kind`: `aweman32` |
| `registry` | RegKey[] | opt | `[]` | `{key, hives[HKCU/HKLM], view32 (false), values[{name, type REG_SZ/REG_DWORD, data}]}`; `{install}` in `data` is the install folder |
| `title` | `{from, to}` or null | opt | null | window title rewrite (CP1252) |
| `setup` | string[] | opt | `[]` | programs of the game's files run once before first start |
| `installer` | string or null | opt | null | installer on the CD drive; found by name if null |
| `winetricks` | string[] | opt | `[]` | verbs to install in the game's Windows |
| `overrides` | string[] | opt | `[]` | `WINEDLLOVERRIDES` entries |
| `window` | string | opt | `frame` | `frame`, `desktop`, `zoom` |
| `renderer` | string | opt | `wined3d` | see `RENDERERS` |
| `env` | map | opt | `{}` | extra environment |

```json
{ "id": "demo-game", "name": "Demo Game (1998)", "revision": 1, "detect": ["DEMO/DEMO.EXE"], "root": "DEMO",
  "screen": "640x480", "window": "desktop", "renderer": "wined3d",
  "registry": [{ "key": "Software\\Demo\\Game", "hives": ["HKCU"], "values": [{ "name": "Path", "type": "REG_SZ", "data": "{install}" }] }] }
```

## 17. `game_fixes.json`, `game_windows.json`, `game_desktops.json`

All three in `crates/library/data/`, embedded, JSON arrays, read-only, loaded by `game_fixes.rs`; no version.

`game_fixes.json` (`Fix`, all fields required): `id` (unique, also the mark kept in `ready`, e.g. `fix:nfs13-reverb`), `game`, `program` (file name, any case), `file` (relative to a Windows `Documents` folder, any case), `section`, `key`, `value` (the setting to set in an ini-like file), `why`. `program`, `file`, `section`, `key` must be non-blank; duplicate `id` is an error. Done once per game, so the person can turn the setting back on.

```json
{ "id": "fix:demo-reverb", "game": "Demo Game", "program": "demo.exe", "file": "Demo Studio/config.ini", "section": "Sound", "key": "Reverb", "value": "0", "why": "stutters under Rosetta" }
```

`game_windows.json` and `game_desktops.json` (`OwnWindow`): `game` (string, req.), `program` (string, req., non-blank, file name any case), `args` (string[], default `[]`; used in `game_windows.json`), `why` (string, req.). `game_windows.json`: the game starts in a window of its own and the app fits it. `game_desktops.json`: the game must run on the Wine virtual desktop even if it was set up framed.

## 18. Entity relationships

Read each relation from the first entity to the second (the arrowhead points to the second); the figures at the ends are the counts (`1`, `0..1`, `0..*`). Three pictures keep each under 12 entities.

![SETTINGS lists native games and refers to systems by id. A SYSTEM, embedded in the binary, has BIOS specs, detects library entries by extension and folder, and can have a system override and system controls. A library entry is remembered by one GAME_META keyed by its path; a native game is remembered by one GAME_META keyed native:id.](../assets/diagrams/er-data-dictionary-library.svg)

*Figure 18.1, settings, systems and the library. Source: `docs/assets/diagrams/er-data-dictionary-library.mjs`.*

![One library entry can have a game override (overrides.json, key is the file stem), game controls (controls/games/stem.json), a macro set (macros.json, key is the lower-case stem), save files (saves/stem.srm, .stateN, .stateauto), cover files (covers/name.png, .art, .icon) and a core cheats file (cheats/stem.cht).](../assets/diagrams/er-data-dictionary-game-files.svg)

*Figure 18.2, the files kept for one game. Source: `docs/assets/diagrams/er-data-dictionary-game-files.mjs`.*

![A PCGAME_ENTRY is a library entry and has one game folder named by its id. The game folder has an optional profile.json, a ready file and a Wine prefix. The ready file names a recipe; the profile names an engine; a recipe is marked by fixes by program. An archive staging folder has one marker.json and is moved by rename into a game folder on success.](../assets/diagrams/er-data-dictionary-windows.svg)

*Figure 18.3, Windows games and archive staging (the sweep and lock of staging are designed, not merged: section 13.2). Source: `docs/assets/diagrams/er-data-dictionary-windows.mjs`.*

Embedded read-only entities (`SYSTEM`, `BIOS_SPEC`, `RECIPE`, `FIX`) live in the binary; `LIBRARY_ENTRY` is found by scanning the ROM folders; `ENGINE` is a downloaded Wine build; the rest is stored on disk under `<data>`.

## 19. Open questions (not derived from the code)

| # | Question |
|---|---|
| Q-1 | Windows and Linux paths of the data dir and of the Tauri `app_data_dir()` come from the `directories` and Tauri conventions (and the SAD table), not from a run on those OSes. |
| Q-2 | `settings.json`, `library.json`, `game.json`, `overrides.json`, `marker.json` are written with a plain `fs::write` (not tmp plus rename; `profile.json` and `.icon` are atomic). A crash during a write can leave a torn file, which then reads as default. Also, `write_json` in `crates/library/src/adapters/store.rs` swallows its errors (`let _ =` on `create_dir_all` and `fs::write`, and a failed serialisation writes nothing), so a failed save of `settings.json` or `library.json` is silent to the user. Is that accepted? (a design question for a later ADR, not decided here.) |
| Q-3 | The ScreenScraper password is stored as plain text in `settings.json` (stated in the code comment). Not a data-dictionary matter, but it is a stored secret; confirm how it is treated in the charter/risks. |
| Q-4 | `GameMeta`'s first three fields (`last_played`, `play_secs`, `favorite`) have no serde default; an entry lacking them makes the whole `library.json` read as empty. Confirm whether this is intended. |
| Q-6 | Naming and format of `screenshots/` files (written by the runner/play crates; not traced). |
| Q-7 | `native/road-rash*` and its `game.json` manifest (`native_installer.rs`) not documented. |
| Q-8 | Behaviour of `vuretro_controls::load` and `macros::load` on a bad file, and the full `ACTIONS` and `Kind` value lists, not expanded. |
| Q-9 | Defaults of `Macro` (`impl Default`) not listed. |
| Q-10 | Grammar of `.cfg` and `.cht` files not expanded. |
| Q-11 | Two ROMs with the same stem in different folders share one save, state and override. Intended? |
| Q-12 | `calls.log` appeared only in tests; confirm it is not written in production. |
| Q-13 | The full set of marks that can appear in `ready` lines 4+ (fix marks, others) is not enumerated. |
| Q-14 | `.arc-<job>.ptr`, `.staging.lock`, the sweep and the `.iso-<id>` staging are designed (WIZ-ARCHIVE, ADR-004) but not found in the committed code (step 3b). Re-verify after 3b. |
| Q-15 | Name of the manifest file inside the backup zip, and whether `native/` should ever be backed up. |
| Q-16 | Not listed under `native/`: other installer work folders (`.sikarugir-work`, caches of `winetricks`, downloaded Wine tarballs), `gptk` import folders, `installer.rs` offline dirs. |
| Q-17 | Tauri/UI-side stored data (window state, UI preferences in browser storage, updater state in `src-tauri/src/commands/update.rs`, `gamepad.rs` mappings): not derived; the `Serialize` types there are IPC shapes as far as read. |
