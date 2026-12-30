---
id: INTERFACE-SPEC
status: draft
date: 2026-12-28
author-role: ta
sources: src-tauri/src/main.rs, commands/*.rs (incl. steam.rs, steam_play.rs, steam_library.rs), front.rs, gamepad.rs, menu.rs, state.rs; crates/core/src/ports.rs, protocol.rs, service.rs, service/, pcprofile.rs, model.rs, steam.rs, steam_library.rs; crates/play/src/ports.rs; crates/runner/src/main.rs, frontend.rs, core.rs, events.rs; crates/library/src/adapters/launcher.rs, installer.rs, art.rs, screenscraper.rs, native_installer.rs, wine_installer.rs, cabextract.rs, steam/; crates/library/src/archive/*.rs; ui/src/lib/api.js, mock.js, pcarchive.js; src-tauri/tauri.conf.json, capabilities/default.json
links: docs/02-architecture/ARCHITECTURE.md, docs/02-architecture/DATA-DICTIONARY.md, docs/02-architecture/SECURITY-PRIVACY.md, docs/03-design/WIZ-ARCHIVE/tech-design.md, docs/02-architecture/adr/ADR-004-archive-job-and-staging.md, docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md, docs/03-design/PC-QUICKEXIT-1/tech-design.md, docs/02-architecture/adr/ADR-008-steam-shared-setup-and-supervisor.md, docs/02-architecture/adr/ADR-009-steam-installer-fetch.md, docs/02-architecture/adr/ADR-010-steam-games-library-and-play.md, docs/03-design/STEAM-1/tech-design.md, docs/02-architecture/adr/ADR-005-base-failure-record-and-log.md, docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md, docs/03-design/BASE-RETRY/tech-design.md, docs/03-design/STEAM-KEYFOCUS-1/tech-design.md, docs/06-governance/decisions/CD-020.md, docs/04-wbs/backlog.md (DOC-16.7, DOCREF-IFDD-1)
---
Role: ta

# Interface specification

Every interface of vuretro that a second component depends on: the Tauri commands and events between the page and the Rust shell, the JSON-lines protocol and command line of the game runner, the Rust port traits between the core and its adapters, the libretro C API as the runner uses it, and the network and file interfaces. Method (CD-020): tailored-light ISO/IEC/IEEE 29148 (interface requirements) and 42010 (viewpoints); the structure is in [ARCHITECTURE](ARCHITECTURE.md), the stored formats are in [DATA-DICTIONARY](DATA-DICTIONARY.md), the network table and threat model are in [SECURITY-PRIVACY](SECURITY-PRIVACY.md).

How this was made: derived from the code of `main` by reading it (no program was run for this document). First written from commit `61526d7` (2026-12-15); brought up to date on 2026-12-23 at commit `82836a3` (DOCREF-IFDD-1) for the work merged since: BASE-RETRY (ADR-005, `fb41290`), STEAM-1 slices 1 to 3 (ADR-008 to ADR-011) and STEAM-KEYFOCUS-1. Counts were taken again by grep at `82836a3` and cross-checked: 115 `#[tauri::command]` functions, 115 names in `generate_handler!` (`src-tauri/src/main.rs:135`); 21 distinct event names emitted; 12 core port traits with 114 methods. Rows not touched by those merges were not re-read line by line in 2026-12-23. Where a statement cannot be derived from the code it is listed in section 10, "Not verified".

Status words. "As built" is on `main`. **Designed, in test, not merged** is code that exists only in an unmerged branch; since 2026-12-30 nothing in this document is in that state. **Accepted, not built** is a contract the stakeholder accepted in an ADR that has no code yet; since the Steam merges (slice 3 merged at `35150c3`) no contract in this document is in that state. Steam (section 2.8) is as built and counted in sections 1 and 2.

## 1. Interfaces at a glance

![The Svelte UI invokes 118 Tauri commands and listens to 21 of the 22 events. The command layer calls core::App, which uses 12 ports implemented by the vuretro-library adapters. The adapters read and write local files, call external servers over HTTPS and spawn vuretro-runner with the events flag. The runner answers with JSON lines on its standard output, takes one close line on its standard input, and calls the libretro core. A gamepad thread and the menu send events to the UI directly.](../assets/diagrams/interface-command-event-map.svg)

*Figure 1, the interfaces between the page, the shell, the core and the runner. Full size: [interface-command-event-map.svg](../assets/diagrams/interface-command-event-map.svg). Source: `docs/assets/diagrams/interface-command-event-map.mjs`.*

| Id | Interface | Between | Style | Contract in |
|---|---|---|---|---|
| I-1 | Tauri commands | Svelte UI to `src-tauri` | request and reply, JSON over the Tauri IPC, 118 commands | section 2 |
| I-2 | Tauri events | `src-tauri` to the UI | one-way push, 22 event names | section 2.4 |
| I-3 | Runner command line | `ProcessLauncher` to `vuretro-runner` | process arguments | section 3.1 |
| I-4 | Runner event lines, and the close line | `vuretro-runner` to `ProcessLauncher`; the close line the other way | JSON lines on stdout, `vuretro` version 1, 6 event kinds; one command line on stdin | section 3.2 |
| I-5 | Core ports | `vuretro-core` to adapters | Rust traits, 12 | section 4.1 |
| I-6 | Play ports | `vuretro-play` to the runner | Rust traits, 7 | section 4.2 |
| I-7 | libretro C API | `vuretro-runner` to a core library | C ABI, `RETRO_API_VERSION` 1 | section 6.1 |
| I-8 | Files | all components | JSON and other files | section 5 |
| I-9 | Network | adapters and the updater to servers | HTTPS | section 6.2 |
| I-10 | Menu and shortcut | operating system to the shell | native menu item ids, one global shortcut | section 2.7 |
| I-11 | Window activation (macOS) | the shell to AppKit | in-process Rust trait `Activation` over Objective-C messages; no IPC | section 2.9 |

## 2. Commands and events between the page and the shell

### 2.1 Conventions (as built)

- **Transport.** `invoke(name, args)` of `@tauri-apps/api`, wrapped once by `call()` in `ui/src/lib/api.js`; outside Tauri (browser dev, tests) `call()` uses `ui/src/lib/mock.js` instead. Events are subscribed with `listen` through `on()` in the same file. Every command is registered in one list, `generate_handler!` in `src-tauri/src/main.rs`.
- **Argument names.** The Rust parameter `include_off` is `includeOff` in JavaScript (Tauri's default camelCase conversion; confirmed by `api.js`). The tables give the Rust names.
- **Serialisation.** Arguments are `serde::Deserialize`, replies `serde::Serialize`; reply structs are `snake_case` fields unless noted. `Option<T>` is `null`. Images are passed as `data:` URLs (base64 text), never as file paths the page opens.
- **Success and error.** A command returns `T` (cannot fail) or `Result<T, E>`. On `Err` the page's promise rejects with the serialised `E`. Of the 118 commands, 61 return `Result<_, String>` (an English sentence meant to be shown; for `steam_status`, `steam_space`, `steam_sign_shown`, `data_notices` and `discard_pc_archive` only a failed thread join), 46 cannot fail (they return a value or nothing), 4 use structured errors for the archive wizard (section 7): `inspect_pc_archive`, `unpack_pc_archive` and `resolve_pc_archive` (`ArchiveIssue`), `install_pc_archive` (`PcInstallError`), 2 reject with a `BackupError` (section 7): `create_backup` and `restore_backup`, and 5 reject with a `SteamIssue` (section 2.8): `setup_steam`, `open_steam`, `remove_steam`, `play_steam_game`, `steam_uninstall_game`.
- **Threads.** 39 commands are `async fn`; most run their work through `commands::blocking()` (`spawn_blocking`) so the UI thread is not held. 79 are plain `fn`. `generate_covers`, `fetch_art` and `generate_pc_icons` are plain `fn` that start a detached `std::thread` and return at once; their progress is events. Tauri documents plain commands as running on the main thread; I did not re-verify that in the Tauri source (section 10).
- **Where the logic lives.** Command bodies unwrap arguments, call `App` (`vuretro_core::service::App`, in `crates/core/src/service.rs`) and shape the reply. The exceptions are listed in section 9 (observations).
- **Permissions.** `src-tauri/capabilities/default.json` grants the `main` window only `core:default` and `dialog:default`. The app's own commands carry no per-command permission in the repository (no `build.rs` app manifest: `build.rs` only calls `tauri_build::build()`), so any code running in the webview can call all 118. See SECURITY-PRIVACY section 4.
- **One game at a time, one job at a time.** `App` holds the playing slot (`playing`) and a busy set (`installing`). A second `launch_*` fails with a String; a second PC prepare, installer or archive job fails with `PC_BUSY` (String) or `ArchiveIssue::Busy`.

In the tables: "App::x" is a method of `vuretro_core::service::App`; "(Port)" names the port that does the I/O (section 4); "shell" means the logic is in the command file itself; "async" means `async fn`. DD = DATA-DICTIONARY.

### 2.2 Commands as built (118)

The 9 Steam commands (`commands/steam.rs` 7, `commands/steam_play.rs` 1, `commands/steam_library.rs` 1) are as built and counted here; their contract is in section 2.8.

#### Library (`commands/library.rs`, 23)

| Command | Arguments | Returns (error) | Implemented by | Notes and side effects |
|---|---|---|---|---|
| `get_overview` | none | `Overview` (join error `String`) | App::overview (Store, Catalog, Machine) | async. The one call that fills the Home screen: systems, games, settings flags, machine. `Overview` fields in `model.rs`. `playing: {title: string, key: string \| null, open: boolean} \| null` (PLAY-LOCK-01, additive): the game in the one playing slot, `open: false` while it starts or, for a Windows game, is set up for Play; `key` is the one the page plays it by (path, `steam:<appid>`, `native:<id>`; `null` for the demo), `title` is the name in the refusal "<title> is already open", not a name the person gave the game |
| `import_roms` | `paths: Vec<String>`, `system: Option<String>` | `Vec<Outcome>` (join error) | App::import_roms (Catalog) | async. Copies ROMs into the library, installs BIOS files found; `Outcome {source, ok, message}` per item |
| `apply_patch` | `rom`, `patch: String` | `Outcome` (join error) | App::apply_patch (Catalog) | async. Writes a patched copy (IPS, UPS, BPS); the original is never changed |
| `import_bios` | `paths: Vec<String>` | `Vec<Outcome>` | App::import_bios (Catalog) | copies into `system/` |
| `remove_rom` | `path` | `()` (`String`) | App::remove_rom (Catalog) | deletes a ROM from the library only, never outside it |
| `remove_roms` | `paths: Vec<String>` | `Vec<Outcome>` | App::remove_roms | bulk form |
| `set_rom_dir` | `path: Option<String>` | `()` | App::set_rom_dir | saves `settings.json` (DD section 2) |
| `set_system_enabled` | `id: String`, `enabled: bool` | `()` | App::set_system_enabled | saves settings |
| `set_system_core` | `id`, `core: String` | `()` (`String`) | App::set_system_core | saves settings |
| `toggle_favorite` | `path` | `bool` (new state) | App::toggle_favorite | saves `library.json` |
| `reveal_path` | `path` | `()` | shell: `platform::reveal` | spawns `open -R`, `explorer /select,` or `xdg-open` on the parent; errors ignored |
| `get_save_slots` | `path` | `Vec<SlotInfo>` | App::save_slots (Store) | `SlotInfo {slot, saved_at, has_thumb}` |
| `get_slot_thumbnail` | `path`, `slot: u8` | `Option<String>` (data URL) | App::slot_thumbnail (Store) | PNG as base64 |
| `import_dats` | `paths: Vec<String>` | `Vec<Outcome>` | App::import_dats (Catalog) | adds DAT files |
| `identify_games` | none | `usize` (join error) | App::identify_games (Catalog) | async; names games from the DATs; returns how many were named |
| `rename_game` | `path`, `name: Option<String>` | `Option<String>` (`String`) | App::rename_game | `None` or empty: original name again |
| `clear_recent` | none | `usize` | App::clear_recent | returns how many were on the list |
| `set_tags` | `path`, `tags: Vec<String>` | `Vec<String>` | App::set_tags | returns the cleaned list |
| `set_game_core` | `path`, `core: Option<String>` | `()` (`String`) | App::set_game_core | `None`: the system's core |
| `reset_mame_inputs` | `path` | `usize` (`String`) | shell (uses `core::mamecfg::without_input`) | reads and rewrites `saves/<core>/cfg/<stem>.cfg`, copies the old file to `.bak-before-reset`; returns how many files changed |
| `get_cheats` | `path` | `String` | App::cheats (Store) | cheat text |
| `set_cheats` | `path`, `text: String` | `()` (`String`) | App::set_cheats (Store) | |
| `open_url` | `url: String` | `()` (`String`) | shell: `core::links::url_allowed`, `platform::open_external` | refuses anything not on the project's allow-list with `"this link is not allowed"` |

#### Launch, native games and Windows games' run side (`commands/launch.rs`, 19)

| Command | Arguments | Returns (error) | Implemented by | Notes and side effects |
|---|---|---|---|---|
| `launch_game` | `path: String`, `slot: Option<u8>` | `()` (`String`) | App::core_to_install, install_core, prepare_pc, launch_game (Locator, Launcher, CoreInstaller, NativeInstaller) | async, long. May download a core, may set up a Windows game (minutes). Emits `core-downloading`, `core-progress`, `pc-preparing`, `pc-prepared` (`{baseStep}`), then via the watcher thread `game-event` and `game-exited` (figure 2). A `steam:` path is refused with `"A Steam game is played through Steam, not started from its file."` by `App::launch_game` (`service.rs`), its first check but the last step of the command: `core_to_install`, `pc-preparing` (`"Starting"`), `prepare_pc` and `pc-prepared` (`baseStep: false`) come first. They find no system for such a key, so nothing is downloaded, set up or yielded (the page routes these keys to `play_steam_game`). For a Windows game made ready, yields the front to Wine on macOS 14+ before the game starts (section 2.9). Registers the global shortcut `CommandOrControl+Alt+Q` while the game is open. On macOS raises the Wine game's window and may ask for the accessibility permission once |
| `launch_demo` | none | `()` (`String`) | App::launch_demo (Store, Launcher) | async. Runs the fake core on a generated demo ROM; same watcher |
| `launch_native` | `id: String` | `()` (`String`) | App::launch_native (Launcher.spawn_native) | async. Starts a native program with no protocol; same watcher |
| `stop_game` | none | `bool` | App::stop_game | `false` when no game is open; the watcher thread does the stop within about 100 ms |
| `run_pc_installer` | `path: String` | `String` (name of the program the installer left; `String` error) | App::run_pc_installer (NativeInstaller) | async, as long as the installer. Emits `pc-preparing` lines then `pc-prepared` (`baseStep: false`). One at a time per game (`PC_BUSY`) |
| `retry_pc_base` | `path: String` | `()` (`String`) | App::retry_pc_base (NativeInstaller.retry_pc_base) | async, long (BASE-RETRY, ADR-005). Tries again now the base Windows components of the game that failed, only those; the game is not started. Emits `pc-preparing` lines as a launch does (no `Starting` line; the retry says `Trying the Windows components again`) then `pc-prepared` with `baseStep: true` when something was retried, `false` when nothing had failed. Refused with `PC_BUSY`, and no event, while a game is open or this game is being set up; `"this is not a Windows game"` for any other path |
| `pc_base_status` | `path: String` | `PcBaseStatus {failed: [{verb, cause}], log: bool}` | App::pc_base_status (NativeInstaller.pc_base_status) | read only, from the game's `ready` marks (DD section 12.3); `cause` is `tool-download`, `tool-refused`, `verb` or `timeout`; `log` is true when something failed and `winetricks.out` exists; empty for a game that is not a Windows game |
| `run_pc_tool` | `path`, `tool: String` | `()` (`String`) | App::run_pc_tool (NativeInstaller) | opens a Wine tool (`registry`, `config`, `console`, `tasks`) in its own window |
| `pc_drives` | `path` | `Vec<String>` | App::pc_drives | lower-case drive letters besides `C:` |
| `open_pc_folder` | `path`, `which: String` | `()` (`String`) | shell + App::pc_folder, `platform::open_external` | `which`: `c-drive`, `game`, `data`; error text when the folder is not there |
| `list_native_games` | none | `Vec<NativeGameView>` | App::native_games_view | `NativeGame` plus `last_played`, `play_secs` |
| `add_native_game` | `name`, `exe: String`, `args: Vec<String>`, `cover: Option<String>` | `NativeGame` (`String`) | App::add_native_game_with | |
| `remove_native_game` | `id` | `()` | App::remove_native_game | |
| `found_native_games` | none | `Vec<NativeGame>` | App::found_native_games | |
| `programs_in_folder` | `dir` | `Vec<NativeGame>` (`String`) | App::programs_in_folder | |
| `native_tools_missing` | none | `Vec<String>` (`String`) | App::native_tools_missing (NativeInstaller) | |
| `install_native_tools` | none | `()` (`String`) | App::install_native_tools | async, long. Emits `native-install-log` per line |
| `install_road_rash` | `disc: String` | `NativeGame` (`String`) | App::install_road_rash | async, long; git, cmake and brew run. Emits `native-install-log` |
| `native_covers` | none | `HashMap<String, String>` (id to data URL) | App::native_games, native_cover | reads every native cover on each call |

#### Windows-game wizard and settings of a game (`commands/pc.rs`, 23)

| Command | Arguments | Returns (error) | Implemented by | Notes and side effects |
|---|---|---|---|---|
| `pc_options` | none | `PcOptions` | App::pc_options | lists the wizard offers; `archive_formats` is filled by `App::pc_options` from `Installer::pc_archive_formats` (`native_installer.rs`, switch `ARCHIVE_FORMATS_VISIBLE = true` since WIZ-ARCHIVE 5a); `PcWizard.svelte` reads it to offer archives |
| `get_pc_profile` | `path` | `Option<PcProfile>` | App::pc_profile (NativeInstaller) | `PcProfile`: DD section 12.5 |
| `set_pc_profile` | `path`, `profile: PcProfile` | `()` (`String`) | App::set_pc_profile | validated; applied at the next start |
| `pc_programs` | `path` | `Vec<PcProgram>` | App::pc_programs | likeliest first |
| `pc_program_from_file` | `path`, `file: String` | `String` (`String`) | App::pc_program_from_file | Windows path of a picked file |
| `pc_folder_path` | `path`, `which: String` | `Option<String>` | App::pc_folder | for a file dialog to start in |
| `pc_engines` | none | `Vec<PcEngine>` | App::pc_engines | |
| `add_pc_engine` | `folder: String` | `PcEngine` (`String`) | App::add_pc_engine | |
| `import_gptk` | `source: String` | `String` (`String`) | App::import_gptk | async; mounts a `.dmg` and copies; the person's own Game Porting Toolkit only |
| `auto_import_gptk` | none | `Option<String>` (`String`) | App::auto_import_gptk | async; looks in the usual places; `None`: nothing to do |
| `remove_pc_engine` | `id` | `()` (`String`) | App::remove_pc_engine | the folder stays |
| `set_pc_install_agreed` | `agreed: bool` | `()` | App::set_pc_install_agreed | saves settings; install commands refuse without it |
| `inspect_pc_installer` | `file` | `PcInstallerInfo` (`String`) | App::inspect_pc_installer | reads, never runs |
| `install_pc_game` | `file: String`, `profile: PcProfile` | `PcInstalled` (`String`) | App::install_pc_game (NativeInstaller) | async, long. Emits `pc-install-log`. Needs the agreement flag, else `"Agree to the risk of running an installer first"`; one at a time (`PC_BUSY`); fetches Wine first when missing |
| `cancel_pc_install` | `name: String` | `()` | App::cancel_pc_install | ends the installer of the game named `name` |
| `inspect_pc_archive` | `file: String` | `ArchivePlan` (`ArchiveIssue`) | App::inspect_pc_archive (NativeInstaller, library::archive) | async, short; reads only the file list, no events |
| `unpack_pc_archive` | `file`, `name: String` | `ArchiveOutcome` (`ArchiveIssue`) | App::unpack_pc_archive (library::archive::staging, unpack) | async, long (minutes). Claims the one job slot (`ArchiveIssue::Busy` if taken). Emits `pc-archive-progress`, at most 4 per second. When it is not clear what the game is, the outcome is `ask {job, choices: [{rel, size, what, preselected}]}`, at most 5 rows; never a wait |
| `resolve_pc_archive` | `job: String`, `choice: String` (the `rel` of a row of `ask`) | `ArchiveOutcome`, never `ask` (`ArchiveIssue`) | App::resolve_pc_archive (library::archive::job) | async, short (reads one file). `choice` is compared with the rows, never used as a path. `Busy` while an unpack or an install runs: the question stays open. Every other error ends the job and removes its staging |
| `cancel_pc_archive` | none | `()` | App::cancel_pc_archive | sets the cancel flag of the running job (no argument: one job) |
| `discard_pc_archive` | `job: String` | `()` (`String`, only a failed thread join) | App::discard_pc_archive | async: may delete many GB. Deletes the staging of a job or of an open question; idempotent. The page waits for the last one before the next `inspect_pc_archive` |
| `install_pc_archive` | `job`, `pick: String`, `profile: PcProfile` | `PcInstalled` (`PcInstallError`) | App::install_pc_archive | async, long. Emits `pc-install-log`; always removes the staging at the end (also on a refused agreement or invalid profile; not when the claim fails with `PC_BUSY`) |
| `storage_report` | none | `StorageReport` (join error) | App::storage_report | async; `{total, items:[{group, label, bytes, clean}]}` |
| `clean_storage` | `name: String` | `u64` (`String`) | App::clean_storage | async; bytes given back |

#### Controls, macros and settings (`commands/config.rs`, 20)

| Command | Arguments | Returns (error) | Implemented by | Notes |
|---|---|---|---|---|
| `get_controls` | none | `ControlsView {config, pads}` | App::controls + shell pad list | pads carry the user's names |
| `set_controls` | `config: ControlsConfig` | `ControlsConfig` (`String`) | App::set_controls (Store) | DD section 6 |
| `default_controls` | none | `ControlsConfig` | App::default_controls | |
| `compile_move` | `notation: String`, `mirror: bool` | `CompiledMove {steps, total_ms}` (`String`: what is wrong with the notation) | App::compile_move | pure |
| `set_macro_profile` | `game: String`, `profile: Option<String>` | `MacroConfig` (`String`) | App::set_active_macro_profile | DD section 7 |
| `get_macros` | none | `MacroConfig` | App::macros | |
| `set_macros` | `config: MacroConfig` | `MacroConfig` (`String`) | App::set_macros | |
| `get_game_settings` | none | `GameSettings` | App::game_settings | DD section 4 |
| `set_game_settings` | `settings: GameSettings` | `GameSettings` (`String`) | App::set_game_settings | the runner reads the same file |
| `get_controls_for` | `system: Option<String>` | `ScopedControlsView` (`String`) | App::controls_for | empty or `None`: general bindings |
| `set_controls_for` | `system: String`, `config: ControlsConfig` | `ScopedControlsView` (`String`) | App::set_controls_for | |
| `reset_controls_for` | `system: String` | `ScopedControlsView` (`String`) | App::reset_controls_for | |
| `get_scoped_settings` | `system: Option<String>` | `ScopedSettings` (`String`) | App::scoped_settings | `{effective, recommended, inherited, overridden}` |
| `set_system_override` | `system: String`, `overrides: Override` | `ScopedSettings` (`String`) | App::set_system_override | DD section 5 |
| `get_game_override` | `path` | `ScopedSettings` | App::game_override | |
| `set_game_override` | `path`, `overrides: Override` | `ScopedSettings` (`String`) | App::set_game_override | |
| `get_controls_for_game` | `path` | `ScopedControlsView` | App::controls_for_game | own, else system's, else general |
| `set_controls_for_game` | `path`, `config` | `ScopedControlsView` (`String`) | App::set_controls_for_game | |
| `reset_controls_for_game` | `path` | `ScopedControlsView` (`String`) | App::reset_controls_for_game | |
| `rename_pad` | `id`, `name: String` | `Vec<PadInfo>` (`String`) | shell: `controls::padnames` | writes `config/pad_names.json`; emits `pads-changed` |

`ScopedControlsView = {config, custom, pads, dongle_waiting}`; `PadInfo = {id, name}`.

#### Cores (`commands/cores.rs`, 7)

| Command | Arguments | Returns (error) | Implemented by | Notes and side effects |
|---|---|---|---|---|
| `install_core` | `core: String` | `()` (`String`) | App::install_core (CoreInstaller) | async, long. Downloads from the libretro buildbot; emits `core-progress {core, percent}` (percent 0 to 100) |
| `set_auto_install_cores` | `enabled: bool` | `()` | App::set_auto_install_cores | default off |
| `set_pc_raw_gamepads` | `raw: bool` | `()` | App::set_pc_raw_gamepads | next Windows game start |
| `missing_cores` | `include_off: bool` | `Vec<String>` | App::missing_cores | `wine` stands for the Windows runtime |
| `core_updates` | none | `Vec<String>` (`String`) | App::core_updates (CoreInstaller.update_available) | async; asks the server (HEAD requests); the error is "could not ask" |
| `get_core_options` | `core: String` | `Vec<CoreOptionView>` (`String`) | App::core_options (Launcher.list_core_options) | async; starts `vuretro-runner --options-json`; refused while a backup or a restore works |
| `set_core_options` | `core: String`, `overrides: BTreeMap<String,String>` | `()` (`String`) | App::set_core_options (Store) | `key = value` file shared with the runner |

#### Covers and art (`commands/covers.rs`, 10)

| Command | Arguments | Returns (error) | Implemented by | Notes and side effects |
|---|---|---|---|---|
| `get_covers` | `paths: Vec<String>` | `HashMap<path, data URL>` | App::covers (Store) | only those that exist |
| `generate_covers` | `games: Vec<{path, system}>` | `()` | App::request_covers, run_covers (Launcher.capture_cover) | starts a thread; a new request replaces the one waiting; runs the runner headless for 1500 frames per game. Emits `covers-updated` per image and `covers-done` |
| `set_fetch_art` | `enabled: bool` | `()` | App::set_fetch_art | default off (sends game names) |
| `fetch_art` | none | `()` | App::fetch_art (ArtSource) | starts a thread; emits `covers-updated` per game |
| `set_custom_art` | `path`, `image: String` | `()` (`String`) | App::set_custom_art (Store.import_art) | image validated as PNG or JPEG |
| `clear_art` | `path` | `()` | App::clear_art | |
| `set_screenscraper` | `user`, `password: String` | `()` | App::set_screenscraper | empty user forgets the login |
| `regenerate_previews` | none | `usize` | App::regenerate_previews | deletes screenshot previews; returns how many |
| `get_pc_icons` | `paths: Vec<String>` | `HashMap<path, Option<data URL>>` | App::pc_icons (PcArt.kept) | never reads a program; `null` value: no usable icon; key absent: not known yet; called from `store.svelte.js:178` |
| `generate_pc_icons` | `games: Vec<String>` | `()` | App::request_pc_icons, run_pc_icons (PcArt.make) | starts a thread; emits `icons-updated` (path) per game and `icons-done`. UI-PCART; the page calls it from `store.svelte.js:253` (the games not yet known, after `get_pc_icons`) |

#### Backup (`commands/backup.rs`, 4) and update (`commands/update.rs`, 2)

| Command | Arguments | Returns (error) | Implemented by | Notes and side effects |
|---|---|---|---|---|
| `create_backup` | `dest: String`, `saves: bool`, `covers: bool` | `BackupSummary {path, files, bytes, older_kept, left_out, left_out_more, cards_kept}` (`BackupError`) | App::create_backup (Archive) | async; zip, format DD section 14. `saves` takes the memory cards too. Refused while a game is open, starting or being set up. `path` is the name that was used: an incomplete backup goes beside an older one (`older_kept`) |
| `inspect_backup` | `src: String` | `BackupContents {format, app_version, created, includes, cards, missing, missing_more}` (`String`) | App::inspect_backup | async; restores nothing. `cards`: the consoles of the good cards in the zip. `missing` empty with `missing_more` 1: the list cannot be read |
| `restore_backup` | `src: String` | `BackupSummary` (`BackupError`) | App::restore_backup | async; a safety copy first; writes only safe, allowed entries into the data folder. Refused as `create_backup`, and when it would replace something that the safety copy lacks. `cards_kept`: old cards put aside in `backups/` |
| `export_library` | `dest: String` | `usize` (`String`) | App::export_library | async; CSV; returns the rows written |
| `check_update` | none | `Option<UpdateInfo {version, current, notes}>` (`String`) | shell: `tauri_plugin_updater` | async; HTTPS to the GitHub release `latest.json`; `None`: up to date |
| `install_update` | none | `()` (`String`) | shell: `tauri_plugin_updater` | async, long; refused before anything is downloaded while an archive is being unpacked; checks again, downloads, verifies the package signature against the public key in `tauri.conf.json`, installs, restarts the app. Emits `update-progress {done, total}` |

#### Data files (`commands/data.rs`, 1; SEC-AUDIT-1.3, ADR-014, Proposed)

| Command | Arguments | Returns (error) | Implemented by | Notes and side effects |
|---|---|---|---|---|
| `data_notices` | none | `DataNotices {seq, start, unsaved}` (`String`) | shell: `DataHealth::notices` (`crates/library/src/adapters/data_health.rs`), not through `App` | async; reads only. Which of `library.json` and `settings.json` was damaged or could not be opened, and which is not saved; always the whole state. Values are camelCase. Every field: [design 14.4](../03-design/SEC-AUDIT-1.3/tech-design.md); an example that both sides test: `ui/src/lib/dataNotices.contract.json` |

Totals: library 23, pc 23, config 20, launch 19, covers 10, cores 7, steam 7, backup 4, update 2, steam_play 1, steam_library 1, data 1 = 118 (the Steam commands are in section 2.8).

### 2.3 Designed and not built (WIZ-ARCHIVE)

`resolve_pc_archive` was here until it was merged (2026-12-30, section 2.2). The other two of `docs/03-design/WIZ-ARCHIVE/tech-design.md` section 6 are **not** built and not planned:

| Name | Why not |
|---|---|
| command `pc_archive_status` | the close guard asks `App::archive_job_running()` in the same process; the page does not need it |
| event `pc-archive-close-asked` | the question at quitting is the system's dialog (tech design 11g, option A; for the final review), so the page is not asked |

The lock file and the sweep of leftover staging folders at the start have no command: DD section 13.2.

### 2.4 Events (22 as built)

All are emitted with `AppHandle::emit` (broadcast to every window; there is one). The three Steam events (`steam-setup-progress`, `steam-state`, `steam-games-changed`) are as built and counted here; their payloads are in section 2.8. Payload types are serialised as JSON. The page subscribes in `api.js` (`on(...)`), except where noted.

| Event | Payload | Emitted by (when) | Throttling and ordering | Page listener |
|---|---|---|---|---|
| `core-downloading` | `string`: core stem | `launch_game`, before downloading a missing core | once per launch | yes |
| `core-progress` | `{core: string, percent: u8}` | `install_core`; `launch_game` during its download | whenever the installer reports (about 0, 50, a few steps up to 95, 100); not rate limited | yes |
| `pc-preparing` | `string`: a line of progress, trimmed; for `launch_game` and `run_pc_installer` the first line is `"Starting"` | `launch_game` and `run_pc_installer` (around `prepare_pc` and the installer), `retry_pc_base` (around the retry), `play_steam_game` (the waits for Steam, section 2.8) | one per log line; sent for **every** `launch_game`, also console games (`prepare_pc` then returns at once) | yes |
| `pc-prepared` | `Prepared {baseStep: boolean}` (struct `Prepared`, `src-tauri/src/commands/launch.rs:11-17`, camelCase; ADR-005). `baseStep` is true when a base step (the Windows runtimes) was tried in this run: for `launch_game` when a `pc-preparing` line was a base-step line (`is_base_step_line`: `Adding the Windows runtimes the game needs`, `Trying the Windows components again`, or a line starting `Skipping the Windows components`); for `retry_pc_base` when something was retried; always false for `run_pc_installer` and `play_steam_game`. The page shows the base-failure notice only when it is true; a listener that ignores the payload keeps working | the same four commands, when the work ended | once per command. `launch_game`, `run_pc_installer` and `retry_pc_base`: not sent when the result is `PC_BUSY` (an earlier press is still setting the game up). `play_steam_game` differs: sent on every way out, a failure, a cancel or `busy` included (`steam_play.rs:32`) | yes (`App.svelte:54`, `api.onPcPrepared`) |
| `game-event` | a runner `Event` object (section 3.2) without the `vuretro` field, e.g. `{"event":"state","action":"saved","slot":1}` | the watcher thread of `launch_game`, `launch_demo`, `launch_native` | forwards every runner event in order; first the ones seen during the 1.5 s start-up watch (`pending`), then every 100 ms poll. Native programs send none | yes |
| `game-exited` | as built (ADR-007, PC-QUICKEXIT-1, merge 8cb013c; struct `Exited` in `src-tauri/src/commands/launch.rs`, built from `core::service::Ended`): `{quickExit: null \| {game: string, runSecs: integer 0..14, cause: "onlineFix" \| "steamClient" \| "unknown", files: string[], log: string, logShown: string}}` (`files` is empty unless `cause` is `"onlineFix"`; `logShown` is `log` with the home folder written `~`); the key `quickExit` is always present, `null` for every libretro, native and demo game and for a Windows game that ran 15 s or more or was stopped by the person; no exit code and no log line is ever in it. Field meanings: PC-QUICKEXIT-1 tech design section 4 | the watcher thread, after the process ended and play time was stored (for a quick exit also after the `[vuretro]` line was appended to `native.log`) | once per game | yes (`App.svelte`; reads `payload?.quickExit`) |
| `native-install-log` | `string`: one line of the installer or build | `install_native_tools`, `install_road_rash` | per line, unthrottled | yes |
| `pc-install-log` | `string`: one trimmed line | `install_pc_game`, `install_pc_archive` | per line, unthrottled | yes |
| `pc-archive-progress` | `ArchiveProgress {job: string or null, phase: "unpacking" or "checking", files_done, files_total, bytes_done, bytes_total: number or null}` | `unpack_pc_archive` | at most 4 per second: the emitter keeps the latest snapshot, a 250 ms ticker sends pending ones, the first and the last report always go out. `job` is `null` while unpacking (known only when the unpack returns) | yes |
| `covers-updated` | `string`: the game's path | `generate_covers`, `fetch_art`, once per image made or downloaded | unthrottled | yes |
| `covers-done` | `()` | `generate_covers`, at the end of the batch | once per request that was started | yes |
| `icons-updated` | `string`: the game's path | `generate_pc_icons`, after each icon | unthrottled | yes (`App.svelte:47`, reloads that one icon) |
| `icons-done` | `()` | `generate_pc_icons`, at the end | once | **no**: `api.onIconsDone` exists in `api.js` but nothing subscribes to it |
| `update-progress` | `{done: u64, total: u64 or null}` | `install_update`, per downloaded chunk | per chunk | yes |
| `pads-changed` | `Vec<PadInfo>` (`{id, name}`) with the user's names applied | gamepad thread when a pad connects or disconnects; `rename_pad` | on change | yes |
| `pad-button` | `{id, name, button}` where `button` is the `gilrs` button name (`"South"`, `"DPadUp"`...) | gamepad thread, for each new press | loop of 8 ms; presses only, no repeats | yes |
| `dongle-waiting` | `bool` | gamepad thread, when a 2.4 GHz receiver with no awake pad appears or goes | on change | yes |
| `menu` | `string`: the menu item id | the shell for every menu item not handled natively | per click; ids in section 2.7 | yes |
| `steam-setup-progress` | `SetupProgress {step, percent}` (section 2.8) | `setup_steam`, at the start of each step | at most 4 per second (`ProgressGate`) | yes (`lib/steam.svelte.js:40`) |
| `steam-state` | `SteamStatus` (section 2.8) | the Steam supervisor thread (`commands/steam.rs`, `watch`) when the state changed | on change only | yes (`lib/steam.svelte.js:36`) |
| `steam-games-changed` | `null` | the Steam supervisor thread, when Steam's manifests changed | on change only | yes (`App.svelte:56`) |
| `data-notice` | `DataNotices`, the same as the reply of `data_notices` (section 2.2) | `commands/data.rs`, `watch`: the thread whose load or save changed the state | on change only; one can come after a newer one, so the page keeps the highest `seq`. The page subscribes first, then asks | yes (`lib/dataNotices.svelte.js`) |


### 2.5 The launch event flow

![api.launchGame sends a steam: key to play_steam_game and every other path to launch_game. launch_game emits core-downloading and core-progress when the core, or Wine for a Windows game, is missing; always emits pc-preparing Starting, forwards the lines of prepare_pc, and emits pc-prepared with baseStep unless the error is PC_BUSY. On an error it rejects and nothing starts. For a Windows game it yields the front to Wine (macOS 14 and later, at most 250 ms), then App starts vuretro-runner with --events or the Wine program; the command takes the stop keys, starts the watcher thread and a thread that raises the Wine window, and resolves. play_steam_game tells the Steam waits as pc-preparing, yields once when the game was seen running, emits pc-prepared with baseStep false and resolves or rejects with a SteamIssue. The watcher thread then forwards runner events as game-event and finally emits game-exited with quickExit, null unless a Windows or Steam game closed by itself within 15 s.](../assets/diagrams/seq-interface-launch-events.svg)

*Figure 2, events of `launch_game` and of `play_steam_game` (the yield of section 2.9, the `pc-prepared` payload of section 2.4, the quick exit of ADR-007), as built at `f115e30`. Full size: [seq-interface-launch-events.svg](../assets/diagrams/seq-interface-launch-events.svg). Source: `docs/assets/diagrams/seq-interface-launch-events.mjs`.*

Contract points the page relies on:

1. `launch_game` resolves only after the runner said `ready` or after the grace period (1.5 s for a runner, 0.6 s for a native program) passed with nothing said; a process that ends inside that time makes it reject with the runner's reported `error` message or the tail of the log.
2. After it resolves, `game-event` and `game-exited` come from a different thread; the page must not assume they arrive before the promise settles. `game-exited` is sent exactly once per started game. Since ADR-007 (built in 8cb013c) its payload says whether a Windows game closed by itself within 15 s (a quick exit) and why; a listener that ignores the payload keeps working, and the page must treat `null`, a missing payload and `{quickExit: null}` alike (no message).
3. When another game is open the command rejects with `"<name> is already open. Close it before you open another game."`; the page does not parse it.
4. The stop shortcut and `stop_game` both set a flag that the watcher reads every 100 ms.

### 2.6 Payload types in one place

`Outcome {source, ok, message}`, `SlotInfo`, `NativeGame {id, name, exe, args, cover}`, `CoreOptionView {key, description, values, default, value}` and the other reply types are defined in `crates/core/src/model.rs`; the archive types (`ArchivePlan`, `ArchiveOutcome`, `ArchiveProgress`, `ArchiveIssue`, `PcInstalled`, `PcInstallerInfo`, `PcProfile`, `PcOptions`, `PcEngine`, `PcProgram`) in `crates/core/src/pcprofile.rs`. Stored forms: DATA-DICTIONARY (settings section 2, library 3, game settings 4, overrides 5, controls 6, macros 7, profile 12.5). The archive types are quoted in `docs/03-design/WIZ-ARCHIVE/tech-design.md` section 6 and are not repeated here.

`ArchiveOutcome` is tagged: `{"kind": "installer"|"game"|"disc"|"ask", "job": ..., ...}`. `PcInstallError` is untagged: the page receives either an object with `kind` (an `ArchiveIssue`) or a plain string.

Steam types (as built, section 2.8): `SteamStatus`, `SteamIssue`, `SetupProgress` in `crates/core/src/steam.rs`; the `GameView` fields `source` and `steam` (`SteamEntry`, `crates/core/src/steam_library.rs`) in `model.rs`. BASE-RETRY: `PcBaseStatus`, `BaseFailure` in `pcprofile.rs`; `Prepared` (the `pc-prepared` payload) in `src-tauri/src/commands/launch.rs`.

### 2.7 Menu and shortcut

The native menu is built in `menu.rs`. Ids handled in the shell (not sent to the page): `open-data`, `open-bios`, `help-docs`, `help-issue`. Every other id is sent as the `menu` event: `view-settings`, `import-roms`, `import-folder`, `import-bios`, `link-folder`, `unlink-folder`, `run-demo`, `find`, `view-home`, `view-library`, `view-recent`, `view-favorites`, `view-cores`, `view-controls`, `refresh`, `help-about`, `help-support`. The Edit and Window submenus are the platform's own. A unit test (`menu.rs`) checks that no two accelerators collide and that Home is not `Cmd+H`.

The global shortcut `CommandOrControl+Alt+Q` (`STOP_KEYS` in `launch.rs`) is registered while a game is open and calls `App::stop_game`; if another program holds the keys the registration fails silently and the Stop button remains.

### 2.8 Steam (macOS; ADR-008, ADR-009, ADR-010, ADR-011, ADR-013; as built)

Contract from `docs/03-design/STEAM-1/tech-design.md` section 7; the strings the page shows for each state and `SteamIssue.kind` are the Designer's (`docs/03-design/STEAM-1/screen-spec.md`). As built on `main` (slices 1 and 2 merged into slice 3, merged at `35150c3`, recorded at `6e20cfb`): `src-tauri/src/commands/steam.rs` (7 commands, the supervisor thread `watch`; the decision at quitting is `on_exit` in `closeguard.rs`), `commands/steam_play.rs` (`play_steam_game`), `commands/steam_library.rs` (`steam_uninstall_game`, the event name `GAMES_CHANGED`); the rules in `crates/core/src/steam.rs`, `steam_library.rs`, `steam_play.rs` and `crates/core/src/service/`; the adapter `SteamAdapter` in `crates/library/src/adapters/steam/`. Counted in sections 1 and 2. Every command exists on every build and answers `available: false` / `notMac` off macOS (`SteamAdapter` is wired in `main.rs` only on macOS). Points that depended on gate G-1 are marked **[G-1]**; process detection follows ADR-011 (the prefix's Wine server directory), which amends the `WINEPREFIX` probe of ADR-008.

Commands (9; `launch_game` keeps its signature and payload, and refuses a `steam:` path with a plain error, after its preparation events (section 2.2) and before the game's own detection and start, since a Steam game is played only through `play_steam_game`; TA-REVIEW-STEAM-1-S3, M4; as built in `App::launch_game`, `crates/core/src/service.rs`):

| Command | Arguments | Returns | Notes |
|---|---|---|---|
| `steam_status` | none | `SteamStatus` (`String` only when the worker thread fails to join) | async; fast: one process probe, no Wine process started |
| `setup_steam` | none | `SteamStatus`, error `SteamIssue` | long, off the UI thread; emits `steam-setup-progress`; resumes from the marks of a failed run; a second call while one runs gets `busy`; resolves after the first start with state `signedOut` (or `ready` if a login was already saved) |
| `cancel_steam_setup` | none | `()` | returns at once; the running `setup_steam` then rejects `cancelled` (never a download kind): ≤ 1 s inside a download or an unpack (checked per chunk), ≤ 2 s inside the `windows10` and `install` Wine steps (the Steam prefix's `wineserver -k`) and in the first-start wait, and when the `prefix` step returns (that step is not cut midway); nothing partial is left; what was done stays (tech-design 3.1, revision 2026-12-22 D1) |
| `open_steam` | none | `()`, error `SteamIssue` | starts Steam (main window), or asks the running one to show it; no keystroke or Accessibility call. On macOS 14+ it yields the front to Wine first and, once Steam was started or asked, keeps the yield on offer (section 2.9; STEAM-DOCK-2, merged `cdc92fc`) |
| `steam_sign_shown` | `sign: "notice" \| "failure"`, `id: number \| null` | `()` (`String` only on a failed join) | ADR-013. The page drew the notice (`id` is `null` and not read), or its failure card was closed or replaced (`id` is `openEnd.id`). A sign that does not stand, or another id, changes nothing |
| `steam_space` | none | `{bytes: number}` (`String` only on a failed join) | walks the folder: on a thread |
| `remove_steam` | none | `{freed: number}`, error `SteamIssue` | refused (`busy`) while setup runs or a Steam game is starting or running; deletes the client, its saved login, every Steam game and the saves kept in the prefix; play time stays |
| `play_steam_game` | `key: string` (`steam:<appid>`) | `()`, error `SteamIssue` | the page never calls it directly: `api.launchGame(path)` routes a `steam:` path to it, so every Play button works unchanged. Takes the playing slot at once (including the wait for Steam); then the same flow as a Windows game: `pc-preparing` lines, `pc-prepared`, `game-exited` (unchanged payload, ADR-007). Launch by `-applaunch <appid>` **[G-1 item 4]** |
| `steam_uninstall_game` | `key: string` | `()`, error `SteamIssue` | starts Steam if needed and hands `steam://uninstall/<appid>` to it; Steam asks the person (D-Q04). Refused, before anything starts: `busy` while the Steam setup runs or this game is starting or running; `notSetUp` when Steam is not set up or its setup is incomplete; `notInstalled` when Steam no longer lists the game; `steamDidNotStart` (with the log) when Steam could not be started (TA-REVIEW-STEAM-1-S3, r6) |

Events (3; counted in section 2.4):

| Event | Payload | When | Throttling |
|---|---|---|---|
| `steam-setup-progress` | `{step: "space" \| "engine" \| "prefix" \| "windows10" \| "download" \| "install" \| "firstStart", percent: number \| null}` | at the start of each setup step; `percent` only for the two downloads | at most 4 per second (ADR-004 pattern) |
| `steam-state` | `SteamStatus` | the supervisor thread saw the state change; and (ADR-013) at once when `opening`, `openEnd` or `engineNotice` changed: by a press before Steam is asked, by a look during an opening, by `steam_sign_shown` | on change only, `seq` alone is no change (probe every 10 s while Steam or setup runs, 60 s otherwise; during an opening a look every 500 ms) |
| `steam-games-changed` | `null` | the Steam manifests changed (count or newest modification time); the page calls `get_overview` again | on change only |

The supervisor (`watch` in `commands/steam.rs`) is started only when the build has Steam; it is woken by `setup_steam`, `open_steam`, `play_steam_game` and `steam_uninstall_game` so the next look comes within 10 s. On quit, when a process of the Steam prefix runs, the app hides its windows, closes Steam on a thread and then quits (`closeguard::on_exit`, `on_run_event` in `main.rs`); no event is sent for it.

Reused for Play: `pc-preparing` with three new constant lines (Steam starting, sign in in Steam's window, launching; text is the Designer's), `pc-prepared` (always `baseStep: false`), `game-exited`. A Steam game's quick exit has `game = "steam:<appid>"`. When the game was seen running, `play_steam_game` yields the front to Wine on macOS 14+ before it sends `pc-prepared` (section 2.9).

Payload types (camelCase, like `Exited` and `Prepared`):

```ts
type SteamStatus = {
  available: boolean;                // false on Windows and Linux builds
  state: "unavailable" | "notSetUp" | "incomplete" | "settingUp" | "stopped"
       | "starting" | "signedOut" | "ready" | "stopping";
  games: number;                     // installed Steam games found
  // ADR-013 (STEAM-STARTING-1, DEF-034 slice B); in memory only. Off macOS: null, null, "none"
  seq: number;                       // grows with every status made, answer or event; the page drops a smaller one than its last
  opening: null | { id: number; action: "open" | "uninstall"; stage: "quiet" | "opening" | "slow" };
  openEnd: null | {                  // until the next opening, or until steam_sign_shown("failure", id)
    id: number;
    result: "window" | "unknown" | "closed" | "noWindow";   // the last two are failures
    log: string | null; logShown: string | null;            // only with a failure
  };
  engineNotice: "none" | "leftover" | "other" | "shown";    // Steam runs without the Dock and menu bar fix; none: also while held
};
type SteamIssue = {
  kind: "notMac" | "busy" | "notSetUp" | "noSpace" | "engineDownload" | "installerDownload"
      | "installerUnverified" | "installFailed" | "steamDidNotStart" | "noWindow"
      | "notReady" | "notSignedIn" | "notInstalled" | "gameDidNotStart" | "cancelled" | "other";
  needed?: number; free?: number;    // bytes, only for "noSpace"
  log: string | null;                // full path of steam.log or steam-setup.log, when there is one
  logShown: string | null;           // the same with the home folder written "~"
};
```

The status in every stage, as the real app writes it, is in `ui/src/lib/steamOpening.contract.json`; a Rust test and a page test both hold to that file. (The ADR-013 parts of this section were added by the Engineer and checked against the code by the TA, 2026-12-28.)

No raw Wine, Steam or MoltenVK line, exit code, hash or account value is ever in a payload; details go to the logs. `cancelled` means the person stopped it (the page shows nothing). `noWindow` means only "Steam's UI process did not start in time": vuretro cannot tell a black window from a drawn one.

`GameView` (in `get_overview`) gains two additive fields, snake_case like the rest of `GameView`: `source: "steam" | null` and `steam: {app_id: number, playable: boolean} | null`. A Steam game has `system: "windows"`, `path: "steam:<appid>"`, title from Steam's manifest (or the person's custom name), `size` from the manifest, `imported: false`. A game still downloading for the first time is not listed; an installed game Steam is updating has `playable: false` and must not start. Listeners and code that ignore the fields keep working; code that opens `path` as a file must skip `steam:` keys.

Mock routes as built in `ui/src/lib/mock.js` (they differ from the list first proposed in tech-design section 10): `#steam=notSetUp|signedOut|ready|failed-<kind>|incomplete|stopped|working|engine40|nonmac` (the Steam status and what "Set up Steam" does), `#steamgames` (Steam set up with two sample games), `#steamplay=w1|w2|w3|fast|issue-<kind>` (the waits and the answer of Play on a sample Steam game) and `#quickexit=steamgame`, following the `#quickexit=` precedent of section 8.

### 2.9 Window activation: yielding the front to Wine (macOS 14+; STEAM-KEYFOCUS-1, as built)

Shell-only platform glue in `src-tauri/src/front.rs`, merged with STEAM-KEYFOCUS-1 (`02ae336`). No command, event, payload, stored file or setting is added (tech design STEAM-KEYFOCUS-1 section 3: no ADR, no contract between modules changes); it is listed here because it is a new in-process seam of the shell that the launch commands depend on.

| Element | Contract |
|---|---|
| `trait Activation` (`front.rs:26-33`) | `supported() -> bool` (this macOS has the cooperative yield, macOS 14 and later); `we_are_active() -> bool` (the app is the active one now); `yield_to(bundle: &str)` (let the app of that bundle id take the front when it asks). Real implementation `AppKitActivation` (macOS only, Objective-C messages `respondsToSelector:`, `isActive`, `yieldActivationToApplicationWithBundleIdentifier:`); tests use fakes on every OS |
| `yield_to_wine(&dyn Activation) -> bool` (`front.rs:39-46`) | yields to `WINE_BUNDLE_ID` = `org.winehq.wine` only when `supported()` and `we_are_active()`; returns whether it did. If the person moved to another app, nothing is taken from them |
| `keep_yielding_to_wine(AppHandle)` (`front.rs:212`; STEAM-DOCK-2, merged `cdc92fc`) | macOS: on a thread, renews the yield every 500 ms, at most 120 times (one minute); ends at the first answer that the app did not yield (Steam took the front, the person went to another app, or the macOS has no yield); a late answer does not end it. Activates and moves nothing. Off macOS: does nothing |
| `yield_to_wine_now(&AppHandle)` (`front.rs:152`) | macOS: runs the yield on the main thread (`run_on_main_thread`, inside an autorelease pool) and waits for it at most 250 ms; Play goes on without it after that. Must not be called from the main thread. Off macOS: does nothing |
| Callers | `launch_game`: after `pc-prepared`, only when `prepare_pc` returned `Ok(true)` (a Windows game made ready), before the game starts (`launch_after_prepare`); then once more as the renewal given to `raise_wine_game` for a Windows game (`renewal_for`). `play_steam_game`: once, only when the game was seen running (`yield_if_seen`, `Ok(Some(_))`), before `pc-prepared`; never during Steam's own waits, on a failure or on a cancel. `open_steam` (`open_in_front`, `commands/steam.rs`): `yield_to_wine_now` before Steam is started or asked, then `keep_yielding_to_wine` when that worked. `setup_steam` and `steam_uninstall_game` do not yield (STEAM-FRONT-1). Never for console, native or demo games |

Not observable by the page; a failure or a timeout of the yield is silent (debug builds print the time taken). Verified on a real Mac only as far as the STEAM-KEYFOCUS-1 records state.

## 3. The game runner

### 3.1 Command line (`crates/runner/src/main.rs`)

`vuretro-runner` is a separate process (a crashing core never takes the UI down). The app finds it through `Locator::runner()`; the environment variable `VURETRO_RUNNER` overrides the search. Arguments (clap): 16 flags in 14 rows (`--settings`, `--controls` and `--options` share one row):

| Flag | Type | Meaning | Passed by the app |
|---|---|---|---|
| `--core` | path, required | the libretro library | always |
| `--rom` | path | the game; required unless `--options-json` | always (play), with `--options-json` only when a sample ROM is given |
| `--system-dir` | path | BIOS folder (default `<data>/system`) | always |
| `--save-dir` | path | SRAM and states (default `<data>/saves`) | cover runs (a scratch folder) |
| `--system` | id | picks the system's overrides and key bindings | play |
| `--load-slot` | 1 to 10 | load this slot after start | play, when a slot was chosen |
| `--events` | flag | write JSON lines on stdout (section 3.2) | play |
| `--headless-frames` | N | run N frames with no window or audio, then exit | cover runs, N = 1500 |
| `--cover` | file | save the best frame as a PNG | cover runs |
| `--options-json` | flag | print the core's options as JSON and exit | `get_core_options` |
| `--scale` | 1 to 8 | window scale | never (settings file decides) |
| `--settings`, `--controls`, `--options` | file | override the settings, controls and core-options files | never (defaults from `Paths`) |
| `--screenshot` | file | with `--headless-frames`, write the last frame as `.ppm` | tests and CI |
| `--list-options` | flag | print a config template for the core and exit | by hand |

Two first-argument modes exist for diagnostics only: `--window-selftest` and `--hw-selftest <core> <rom>`.

Environment read: `VURETRO_RUNNER`, `VURETRO_CORES_DIR`, `VURETRO_CORES_OFFLINE` (app side), `VURETRO_WINDOW=minifb` (forces the fallback window), `RUST_LOG` (log filter, default `info`). Standard error goes to `<data>/logs/runner.log` (native programs: `native.log`); standard input is closed.

Exit: code 0 for a normal end; a failure returns an error, prints an `error` event first (when `--events`) and exits non-zero. `Runner::poll` turns that into `Exit {success, detail}` where `detail` is the reported `error` message, else the last four lines of the log, else `"runner exited with <status>"`.

### 3.2 Event lines on stdout (`crates/core/src/protocol.rs`)

One JSON object per line, preceded by a line break so that a core's unfinished output cannot spoil it. A reader takes only lines that start with `{`, parse, and have `"vuretro":1`; everything else (core output, blank lines, a newer version, an unknown event, a known event missing a field) is skipped, never an error. Extra fields on a known event are ignored. The version `VERSION = 1` is shared code, so writer and reader cannot drift; a change that a reader of version 1 cannot read must raise it.

| `event` | Fields | When | Notes |
|---|---|---|---|
| `ready` | `core`, `core_version`, `width`, `height`, `fps` (f64), `window` (`opengl` or `basic`), `hardware_render` (bool) | the game is loaded and its window is open | from here on the game counts as started |
| `progress` | `played_secs` (u64) | every 30 seconds of unpaused play | the game's own clock; the app adds it to play time even after a crash |
| `state` | `action` (`saved` or `loaded`), `slot` (u8) | a save slot was written or read | |
| `screenshot` | `path` | a screenshot was saved | |
| `error` | `message` | the runner cannot go on | text for the player; sent before a non-zero exit |
| `exit` | `played_secs` | normal end | |

Example: `{"vuretro":1,"event":"state","action":"saved","slot":1}`. The app reads them on a thread of its own so the runner never waits for the app; if the app is gone, write errors are ignored.

**The other way, on standard input (ADR-016):** one line, `{"vuretro":1,"command":"close"}`. `App::stop_game` sends it to a console game; the runner then closes as if its window was closed. `exit` must come within 3 s and the end of the process within 10 s, else the app kills it. A second Stop changes nothing. Lines the runner does not know are skipped, and the end of standard input means nothing.

### 3.3 Other output

`--options-json` prints one line, a JSON array of `{key, description, values: [string], frontend_default?: string}`; the first value is the core's default, `frontend_default` is what the runner sets unless the user chose otherwise. The app takes the last output line that starts with `[`, so a core's own prints do not matter. `--list-options` prints a template; `--screenshot` writes a `.ppm`; `--cover` writes a PNG.

### 3.4 Native programs and Wine games

A Windows or native game is not started through the runner: `Launcher::spawn_native(NativeSpec {exe, args, cwd, env, stop, zoom})` starts the program directly. It speaks no protocol (the reader channel is empty); its stdout and stderr go to `native.log`. `NativeSpec.stop`, when set, is a command run with the same environment after the program ends or is stopped, to end Wine's server and anything else it left. `zoom` asks the shell to enlarge the game window afterwards (`front.rs`, macOS accessibility permission, asked once).

## 4. Ports (Rust traits)

All ports are synchronous, return `String` errors (except the archive ones) and are `Send + Sync` (except `GameProcess: Send`). Methods with a default body are optional; a build or adapter that omits them gives "this build cannot ...". Fakes of every core port are in `crates/core/tests/service.rs`.

### 4.1 Core ports (`crates/core/src/ports.rs`, 12 traits, 114 methods)

| Port | Methods | Real implementation (in `vuretro-library`) | Purpose |
|---|---|---|---|
| `Store` | 34 | `JsonStore` (`adapters/store.rs`) | settings, library meta, controls, macros, overrides, game settings, save slots, cover and art files, cheats, core options, demo ROM |
| `Catalog` | 12 | `FsCatalog` (`adapters/catalog.rs`) | scan, BIOS status and import, ROM import and removal, patching, DAT identify |
| `Locator` | 3 | `FsLocator` (`adapters/locator.rs`) | where the runner, a core and the test core are (`VURETRO_RUNNER`, `VURETRO_CORES_DIR`) |
| `GameProcess` | 5 (`poll`, `wait`, `stop`, `events`, `ran_for`) | `Runner` (private, `adapters/launcher.rs`); the Steam game process of `adapters/steam/play.rs` | a running game or program |
| `Launcher` | 4 (`spawn`, `spawn_native`, `capture_cover`, `list_core_options`) | `ProcessLauncher` | starts runner processes and native programs |
| `PcArt` | 2 (`kept`, `make`) | `PcArtFiles` (`adapters/pc_art.rs`) | the icon of a Windows game's program |
| `NativeInstaller` | 33 (incl. `retry_pc_base`, `pc_base_status`, BASE-RETRY, both with a default body) | `RoadRashInstaller` (`adapters/native_installer.rs`, which delegates to `wine_installer.rs`, `engines.rs`, `gptk.rs`, `pc_profile.rs` and the archive module) | Road Rash build, Wine runtime, Windows game prepare, install, profile, engines, archive wizard, storage |
| `Machine` | 1 (`info`) | `SysMachine` | measures the computer |
| `ArtSource` | 2 (`id`, `boxart`) | `ThumbnailsArt`, `ScreenScraperArt` | box art download |
| `CoreInstaller` | 2 (`install`, `update_available`) | `BuildbotInstaller` (`adapters/installer.rs`) | core download and update check |
| `Archive` | 4 | `ZipBackup` (`adapters/archive.rs`) | backup zip, manifest, restore, CSV text |
| `SteamHost` | 12 (`status`, `setup`, `open`, `space`, `remove`, `shutdown`, `has_processes`, `games`, `games_stamp`, `uninstall`, `signed_in`, `launch`) | `SteamAdapter` (`adapters/steam/mod.rs`, macOS only) | Steam's setup, state, library and Play (ADR-008, ADR-010, ADR-011) |

`SteamHost` (as built): every method has a default "this build has no Steam" body; it is wired with `App::with_steam` in `main.rs` on macOS only. The as-built trait has two methods more than the list of tech-design STEAM-1 section 7.3 (`has_processes`, used by the quit hook, and `signed_in`); `ports.rs` is the contract. `GameProcess::ran_for(&self) -> Option<Duration>` (default `None`): when a process returns `Some`, `App::watch` uses it for the quick-exit run time and `finish` for play time; every other process keeps `started.elapsed()`. Neither is IPC.

Wiring: `build_app()` in `src-tauri/src/main.rs` boxes each adapter into `App` with `with_*` builders; `ScreenScraperArt` is added only when `VURETRO_SS_DEVID` and `VURETRO_SS_DEVPASSWORD` are set at run time (the developer credentials issued to the project), otherwise only `ThumbnailsArt` is there. Method lists are in `ports.rs`; they are not repeated here because that file is the contract and is documented method by method.

Contracts worth stating once:

- `Store::save_*` of a file shared with the runner (`game.json`, controls, core options) must leave a file the runner can read at its next start; a missing or broken file loads as the default (never an error).
- `Launcher::spawn` returns once the process started; "started" is decided by `App` from the first `ready` event or the grace period.
- `NativeInstaller::unpack_pc_archive` takes a `&AtomicBool` cancel flag and a `&(dyn Fn(&ArchiveProgress) + Sync)`; the caller rate-limits (`ProgressEmitter`), the port does not.
- `NativeInstaller::install_pc_archive` removes the staging when it ends, whatever the result.

### 4.2 Play ports (`crates/play/src/ports.rs`, 7 traits)

The game loop (`session.rs`) is free of window, audio, pad and FFI; the runner implements these.

| Port | Implementations in `vuretro-runner` | Purpose |
|---|---|---|
| `Keyboard` | `input::Keys` (test), `MiniFbScreen`, `GlScreen` | key state |
| `Screen` (extends `Keyboard`) | `GlScreen` (`gl_screen.rs`, OpenGL), `MiniFbScreen` (`screen.rs`, fallback) | window, menu, picture presentation, reopen, GPU look |
| `Emulator` | `core::Core` (`real.rs`) | run, reset, save and load state, SRAM, next disc |
| `Controller` | `input::Input` | keyboard and gamepad to the game's buttons; gamepad hotkeys |
| `FrameSource` | `CoreFrames` (`real.rs`) | the latest video frame |
| `Events` | `RunnerEvents` (`events.rs`); `NoEvents` in `play` | the protocol of section 3.2 |
| `Files` | `DiskFiles` (`files.rs`) | save states, PNG pictures |

### 4.3 Library seams (`crates/library/src/archive/`)

Small traits that make the archive logic testable without a disk: `Clock` (`SystemClock`), `Names` (`LibraryNames` in `native_installer.rs`), `FreeSpace` (`SysinfoFreeSpace`), `Volumes` (`RealVolumes`). They are internal to `vuretro-library`; none crosses a crate boundary.

## 5. File formats exchanged between components

Not repeated here; see [DATA-DICTIONARY](DATA-DICTIONARY.md). The files that two components both touch are the interface that matters:

| File | Writer | Reader | DD section |
|---|---|---|---|
| `config/game.json`, `overrides.json`, `controls*.json`, `macros.json`, `<core>.cfg` | the shell (`App` through `Store`) | `vuretro-runner` at its start | 4, 5, 6, 7, 8 |
| `library.json`, `settings.json` | `App` | `App` | 2, 3 |
| `saves/`, states, SRAM, screenshots | `vuretro-runner` | the runner; `App` lists slots | 11 |
| covers, `.icon` files | `App` (runs the runner headless; adapters) | the page via `get_covers`, `get_pc_icons` | 10 |
| `native/pc/<id>/`, `.pcgame`, `profile.json`, `ready` | `NativeInstaller` | `NativeInstaller`, `App` | 12 |
| `native/steam/state.json` (v1; ADR-008, as built); Steam's `steamapps/libraryfolders.vdf` and `appmanifest_*.acf` (written by Steam, read only) | `SteamAdapter` (state); the Steam client (manifests) | `SteamAdapter` | 12.6 |
| `native/pc/<id>/ready` failure marks `winetricks-failed:...` and `native/pc/<id>/winetricks.out` (ADR-005, as built) | `NativeInstaller` (`wine_installer.rs`) | `NativeInstaller`; the page through `pc_base_status` | 12.2, 12.3 |
| `native/pc/.arc-<job>/marker.json` (staging) | `library::archive::staging` | the same, and the sweep at the start (`library::archive::sweep`) | 13 |
| backup zip | `ZipBackup` | `ZipBackup` | 14 |
| `systems.json`, `pc_games.json`, `game_fixes.json`, `game_windows.json`, `game_desktops.json` | shipped in the app | `App`, adapters | 15 to 17 |
| runner stdout (not a file) | runner | `ProcessLauncher` | section 3.2 of this document |

The IPC payloads carry no version number; they change together with the UI in one release. The runner line format has `vuretro: 1`. Stored files follow the compatibility rules in DATA-DICTIONARY (`serde` defaults for added fields, a file that fails to parse loads as the default).

## 6. External interfaces

### 6.1 libretro API (`crates/runner/src/core.rs`, `frontend.rs`, `crates/libretro-sys`)

The runner loads a core with `dlopen`/`LoadLibrary` and requires `retro_api_version() == RETRO_API_VERSION` (1); otherwise it fails with `unsupported libretro API version`.

Functions looked up in the core (all required unless noted): `retro_api_version`, `retro_set_environment`, `retro_set_video_refresh`, `retro_set_audio_sample`, `retro_set_audio_sample_batch`, `retro_set_input_poll`, `retro_set_input_state`, `retro_get_system_info`, `retro_init`, `retro_deinit`, `retro_run`, `retro_reset`, `retro_load_game`, `retro_unload_game`, `retro_get_system_av_info`, `retro_serialize_size`, `retro_serialize`, `retro_unserialize`, `retro_set_controller_port_device`, `retro_get_memory_data`, `retro_get_memory_size`; optional: `retro_cheat_reset`, `retro_cheat_set`. Not used: `retro_load_game_special`, `retro_get_region`.

Callbacks given to the core: `environment_cb`, `video_cb` (pixel formats `0RGB1555` default, `XRGB8888`, `RGB565`; converted to 0RGB `u32`; rotation applied), `audio_sample_cb`, `audio_batch_cb`, `input_poll_cb`, `input_state_cb` (joypad device only, up to `PLAYERS` = 4 ports), a log callback and a rumble callback (through the environment).

Environment commands (the `match` in `environment_cb`):

| Answer | Commands |
|---|---|
| Handled, returns true (26) | `GET_CAN_DUPE` (true), `SET_PIXEL_FORMAT` (only formats up to RGB565), `GET_SYSTEM_DIRECTORY`, `GET_CORE_ASSETS_DIRECTORY` (both the system folder), `GET_SAVE_DIRECTORY`, `GET_VARIABLE` (false when the user has no value: the core uses its default), `SET_VARIABLES` (records definitions; the first value becomes the default so cores like MAME 2003-Plus get a sound rate), `SET_VARIABLE` (an existing key only), `GET_VARIABLE_UPDATE` (always false), `GET_LOG_INTERFACE`, `GET_RUMBLE_INTERFACE`, `SET_DISK_CONTROL_INTERFACE` (null: the game has no discs to change), `SET_INPUT_DESCRIPTORS` (logged), `SET_PERFORMANCE_LEVEL`, `SET_ROTATION` (0 to 3, else false), `GET_OVERSCAN` (true: show everything), `SHUTDOWN`, `SET_MESSAGE`, `SET_MESSAGE_EXT`, `GET_MESSAGE_INTERFACE_VERSION` (1), `GET_LANGUAGE` (English), `GET_USERNAME` (`vuretro`), `GET_INPUT_DEVICE_CAPABILITIES` (joypad), `GET_INPUT_MAX_USERS` (4), `GET_AUDIO_VIDEO_ENABLE` (both), `GET_PREFERRED_HW_RENDER` (OpenGL core) |
| Acknowledged, ignored (6) | `SET_GEOMETRY`, `SET_SUPPORT_NO_GAME`, `SET_CONTROLLER_INFO`, `SET_SUBSYSTEM_INFO`, `SET_MEMORY_MAPS`, `SET_SERIALIZATION_QUIRKS` |
| Conditional | `SET_HW_RENDER`: true only for an OpenGL request when the run has a window that may use the GPU (`hw_allowed`); Vulkan, other APIs and headless runs get false |
| Refused (false) | `SET_HW_SHARED_CONTEXT`, `SET_SYSTEM_AV_INFO` (a core changing its timing is logged; the old timing is kept), and every command not listed (they reach the default branch and log at trace level) |

Consequences: cores that need only the legacy `SET_VARIABLES` options, joypad input, XRGB/RGB565 video and the log interface work; cores that require the newer core-options commands, the VFS interface, a Vulkan or D3D renderer, or a changed AV timing at run time do not get them. 3D systems are currently held off by `HARDWARE_RENDERER = false` in `service.rs` ("3D not supported yet" in the UI). The command names above are the code's; what a given number means in the libretro header is not re-read here.

### 6.2 Network interfaces

Hosts, integrity checks and when each runs are in [SECURITY-PRIVACY](SECURITY-PRIVACY.md) section 5 (the table is verified against the constants listed there). The interface view, by port:

| Caller | Port or plugin | Request | Response handling |
|---|---|---|---|
| core download | `CoreInstaller` / `BuildbotInstaller` | GET `https://buildbot.libretro.com/nightly/...` (a zip per core, plus `assets/system` data zips for cores that need them); HEAD for the update check | accepts only a zip with the expected native library; size cap 800 MB (cores), 300 MB (support data); no hash exists on the server |
| box art | `ArtSource` / `ThumbnailsArt` | GET `https://thumbnails.libretro.com/<system folder>/Named_Boxarts/<name>.png` | PNG or JPEG bytes; `Ok(None)` when absent |
| box art | `ArtSource` / `ScreenScraperArt` | GET `https://api.screenscraper.fr/api2/jeuInfos.php` with the project's developer id and password (environment) and the user's own login | 8 MB cap per image; active only when the developer credentials are present |
| app update | Tauri updater plugin through `check_update`, `install_update` | GET `https://github.com/vunguyenvu35/vuretro/releases/latest/download/latest.json`, then the package | signature checked against the public key in `tauri.conf.json` |
| Windows runtime | `NativeInstaller` / `wine_installer.rs`, `engines.rs` | GitHub releases (Wine, DXVK, DXMT, cnc-ddraw, engines), winetricks script | SHA-256 pinned, size caps |
| `cabextract` for winetricks (macOS; ADR-006, as built, merged `fb41290`) | `NativeInstaller` / `adapters/cabextract.rs` | GET the project's own release asset `github.com/vunguyenvu35/vuretro/releases/download/tools-cabextract-1.12/cabextract-1.12-macos-universal` (`CABEXTRACT_PIN`), once per `winetricks` pass, before its verbs run, when the pinned file is not already in `native/wine/tools/bin` | SHA-256 pinned, cap 512 KiB (never above 4 MiB); a mismatch is refused and nothing is kept; when the fetch fails and the computer has its own `cabextract`, that one is used (not pinned) |
| Road Rash | `NativeInstaller` / `native_installer.rs` | `git` clone from GitHub, `cmake`, `brew` | no pin |
| Steam installer (ADR-009, as built) | `SteamHost` / `adapters/steam/setup.rs` (the URL, the cap and the pinned list are constants in `adapters/steam/mod.rs`: `INSTALLER_URL`, `INSTALLER_MAX`, `INSTALLER_PINS`) | GET `https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe`, only when the person sets Steam up | size cap 8 MiB; run only if the SHA-256 is on the pinned list; a mismatch is `installerUnverified` and nothing runs. The Steam client's own traffic to Valve is not vuretro's interface |

Cover-art downloads and the update check are the two requests the user can see as settings; the page controls them with `set_fetch_art` (default off) and the update setting (SECURITY-PRIVACY section 5). A torrent interface does not exist (ADR-003 is Proposed). Nothing in play needs the network.

## 7. Error model

1. **Plain text.** The default. A command returns `Err(String)`, one English sentence; the page shows it (a toast or a line in the screen). The page does not branch on the text. Where the backend compares text it is a private constant: `PC_BUSY` (`"this game is already being set up: wait for it to finish"`) is compared in `launch.rs` to decide whether to send `pc-prepared`. A command that cannot fail returns its value only.
2. **Outcome lists.** Bulk commands return one `Outcome {source, ok, message}` per item instead of failing as a whole (`import_roms`, `import_bios`, `import_dats`, `remove_roms`, `apply_patch`).
3. **Structured, for the archive wizard.** `inspect_pc_archive` and `unpack_pc_archive` reject with an `ArchiveIssue`; `install_pc_archive` rejects with a `PcInstallError` (an `ArchiveIssue` or the plain text of an older install failure, `untagged`). `ArchiveIssue` is `{"kind": "<snake_case>", ...fields}`; the page maps `kind` to its words in `ui/src/lib/pcarchive.js` (`issueText`), and a plain string becomes the body of a generic notice. A task that fails to join (a panic) reaches the page as `{"kind":"io","detail":...}`.

| `kind` | Extra fields | Raised when (summary) | UI reading |
|---|---|---|---|
| `not_readable` | `format` | the file cannot be read as an archive | notice |
| `corrupt` | `detail` (log only) | unpacking failed on damaged data | same words as `not_readable` |
| `protected` | `format` | password-protected | notice |
| `split` | none | several-part archive | notice |
| `nested` | none | an archive inside an archive | notice |
| `no_windows_program` | `console_hint` | no `.exe` or `.msi` in it | notice, hint for console games |
| `name_in_use` | `name` | a game of that name exists | notice |
| `not_enough_space` | `needed`, `free`, `volume` | the disk check failed | notice with figures |
| `too_many_entries` | `count` | over 500,000 entries | notice |
| `unsupported_format` | `format` | the build cannot read it (rar without the `rar` feature) | notice |
| `no_game_program` | `only_helpers` | unpacked, but no game program | notice |
| `unsupported_disc` | `ext` | a disc image other than `.iso` | notice with a hint |
| `larger_than_declared` | none | the archive lies about its size | notice |
| `disk_full` | none | write failed, storage full | notice |
| `unsafe_name` | `name` | a path that would leave the folder | notice |
| `name_collision` | `name` | two files differ only by letter case | notice |
| `cannot_move` | none | staging cannot be renamed into the library's disk | notice |
| `busy` | none | another job holds the slot | notice |
| `cancelled` | none | the person pressed Cancel | not shown as an error (`issueText` returns `null`) |
| `io` | `detail` (log only) | any other disk or task failure | generic disk-problem notice |

Twenty kinds; the page handles all of them (`not_readable` and `corrupt` share text). Adding a kind is additive for the page only when `issueText` has a default branch, which it has (`GENERIC`); the Display strings in `pcprofile.rs` are for logs and for callers that still want a string.

4. **Runner and process errors.** A game that fails to start rejects `launch_game` with the runner's `error` event message, else the log tail (section 3.1). A game that ends later does not reject anything: the page gets `game-event` then `game-exited`.
5. **Structured, for a backup and a restore.** `BackupError {code: "gameOpen" | "working" | "failed", game, text, cards_kept, left_out}`; `text` is ready to show. Every field: [design, section 3](../03-design/BACKUP-SYSTEM-1/tech-design.md). While one of them works, `launch_game`, `launch_demo` and `launch_native` refuse with a text, and `play_steam_game` with the kind `busy`.
6. **Not an error.** `stop_game` returns `false` when nothing is open; `Option` replies mean "none yet" (`get_pc_icons` uses `null` for "known, no icon" and an absent key for "not known").

## 8. Compatibility and change rules

- The runner line format is versioned (`vuretro: 1`); a reader ignores what it does not know. Add an event or a field freely; change the meaning of an existing one only with a new version.
- The IPC is not versioned: the page and the shell ship together. A change to a command's arguments or reply, or to an event payload, needs the UI and its mock (`ui/src/lib/mock.js`) updated in the same change, and an ADR when it changes a contract between modules (process.md).
- Mock routes for event payloads: outside Tauri `api.js` uses the mock for an event only where `mock.js` exports a listener for it (precedent `onPcArchiveProgress`). `game-exited` (PC-QUICKEXIT-1): `onGameExited` calls `mockGameExitedListen` outside Tauri; the page hash `#quickexit=onlinefix|steam|unknown|long` sends one `{quickExit: {...}}` 600 ms after the page subscribed (`onlinefix`: two OnlineFix files; `steam`: `steamClient`; `unknown`: no cause; `long`: three files, a long log path and the Windows game given a 95-character title); `logShown` is derived as the shell does (`/Users/me/` written `~/`). Without the hash the mock sends no `game-exited`. The payloads are `MOCK_QUICK_EXITS` in `mock.js`; the ui-shots scenarios of `scripts/ui-shots.quickexit.mjs` use these routes. Inside Tauri the call is unchanged (`on('game-exited', fn)`).
- Mock routes for Steam (STEAM-1, as built): `#steam=...`, `#steamgames`, `#steamplay=...` as in section 2.8; `onSteamState` and `onSteamSetupProgress` follow the `onGameExited` pattern (mock listener outside Tauri only); `onSteamGamesChanged` subscribes with `on()` directly. `onPcPrepared` has a mock listener too (`mockPreparedListen`).
- A port change is a compile-time break for every adapter and fake; give new methods a default body when an adapter should be allowed to lack them (as `NativeInstaller` does).
- The three diagrams and this file are documentation of `main`; a new command, event, port method or `ArchiveIssue` kind updates the counts in section 1 and section 2.

## 9. Observations from the reading (for the PM; not decisions)

| # | Observation | Why it matters | Suggested owner |
|---|---|---|---|
| O-1 | `pc-preparing "Starting"` and `pc-prepared` are emitted on every `launch_game`, also for console games, where `prepare_pc` returns `Ok(false)` at once | the page gets two events per launch that mean nothing for a console game; a listener must not assume a Windows game | Engineer (low); document only if kept |
| O-2 | The event `icons-done` has no subscriber in `ui/src` (`api.onIconsDone` is defined, never called); `get_pc_icons`, `generate_pc_icons` and `icons-updated` are used since UI-PCART step 6 | the page needs no end signal: it reloads each icon on `icons-updated`; harmless | none |
| O-3 | `reset_mame_inputs` does file I/O in the command file (one of several commands with logic in the command file, see the `shell` rows); `native_covers`, `get_covers` and `get_pc_icons` read and base64-encode images in plain `fn` commands | breaks "no rules in `commands/`" (`commands/mod.rs` header) and may run on the main thread | Engineer, backlog candidate |
| O-4 | 80 commands are plain `fn`; Tauri runs them on the main thread, and some do disk work (`set_*` writes, `remove_roms`, `get_covers`) | a slow disk can stall the UI thread; not measured | TA to measure if a freeze is reported |
| O-5 | Closed 2026-12-30: `ArchiveOutcome::Ask` is returned by the unpack and `archive_job_running()` is asked by the close guard | none | none |
| O-6 | No per-command permission: all 118 commands are callable by any script in the webview (`"csp": null`) | consistent with SECURITY-PRIVACY Q3 and Q5; the page loads only bundled files | TA, with SECURITY-PRIVACY Q3 |
| O-7 | The menu event is an untyped string id with no list shared between `menu.rs` and the page | a renamed id is silently ignored by the page | Engineer (low) |

## 10. Not verified

- No program was run: no command was invoked, no event observed, no runner started. Everything is from reading the source of `main`; the tables can be wrong where the code has a branch that was not followed to its end (for example which message `App` returns for a given failure).
- Per-command "Notes and side effects" follow the doc comments and the `App` method names; adapter internals (what exactly `import_roms` copies, what `get_overview` scans) were not traced method by method.
- Payload fields of `Overview`, `GameView`, `SystemView`, `PcInstalled`, `StorageReport` were taken from a sample of the type definitions; the authoritative list is the `serde` types themselves.
- That Tauri runs a plain `fn` command on the main thread is from the Tauri documentation as I know it, not read in the Tauri source in this repository.
- The meaning of libretro environment command numbers and the existence of commands not listed (VFS, core options v2) are from my knowledge of the libretro header; the table lists only what `environment_cb` names.
- `handleMenu` is in `ui/src/lib/store.svelte.js` (App.svelte only registers it with `api.onMenu`); it acts on every id the shell sends as the `menu` event (section 2.7).
- The count of port methods (114 at `82836a3`; 99 at `61526d7`) was made by counting `fn` declarations at the trait's indentation; it includes default-bodied methods.
- The 2026-12-23 update (DOCREF-IFDD-1) re-read only the BASE-RETRY, Steam and STEAM-KEYFOCUS-1 parts and the counts; the other rows are as of `61526d7` and were not re-read line by line. Figure 1 was regenerated with the new counts. Figure 2 (the launch flow) was redrawn by DOCREF-IFDD-2 against the code at `f115e30` (launch and Steam play paths, the yield, the `pc-prepared` payload, the quick exit); it was checked by eye on a rendered image, not against a running app.
- On 2026-12-28 (DOCREF-IFDD-2, at `eb94386`) only the `launch_game` row, the `pc-preparing` and `pc-prepared` rows, the `open_steam` row and section 2.9 were read again; no command or event was added since `82836a3` (115 commands counted again).
- On 2026-12-28 (STEAM-STARTING-1, at `b87774e`) the counts, section 2.8 and the close line of section 3.2 were read against the code: 116 commands, 36 of them `async`. Figure 1 was regenerated.
- On 2026-12-29 (SEC-AUDIT-1.3 step 2, at `3d42bfeb`) only `data_notices`, `data-notice` and the number of registered commands were read against the code (117); the other counts are the earlier ones plus this step. Figure 1 was regenerated.
- On 2026-12-30 (BACKUP-SYSTEM-1, at `55496c0c`) only the backup rows, `get_core_options` and point 5 of section 7 were read against the code; no command or event was added.
- On 2026-12-30 (WIZ-ARCHIVE 3b, 4b, 5b, at `3c44373c`) the archive rows, section 2.3 and the counts of commands (118, 39 of them `async`) were read against the code. Figure 1 was regenerated.
- The yield of section 2.9 and the Steam commands were not run for this document; what was seen on a real Mac is in the STEAM-1 and STEAM-KEYFOCUS-1 test reports, not re-checked here.
- Windows and Linux behaviour of the interfaces (the menu, `reveal`, the shortcut, the runner window) was not examined beyond the `cfg` branches visible in `platform.rs`.
