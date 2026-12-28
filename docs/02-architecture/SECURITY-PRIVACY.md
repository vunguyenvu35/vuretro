---
id: SECURITY-PRIVACY
status: draft
date: 2026-12-28
author-role: engineer
sources: crates/library/src/{adapters/installer.rs,adapters/wine_installer.rs,adapters/cabextract.rs,adapters/steam/{mod,setup,real,log,client}.rs,adapters/engines.rs,adapters/native_installer.rs,adapters/screenscraper.rs,adapters/art.rs,adapters/gptk.rs,archive/extract.rs,archive/staging.rs,archive/plan.rs,unpack.rs}; crates/core/src/{model.rs,service.rs,backup.rs,links.rs}; crates/runner/src/core.rs; src-tauri/{tauri.conf.json,capabilities/default.json,src/commands/update.rs,src/commands/steam.rs,src/commands/steam_play.rs,src/commands/steam_library.rs}; ui/src/lib/update.svelte.js; crates/library/src/adapters/steam/{engine_copy,command}.rs and vendor/wine-winemac/SOURCE.md (STEAM-TRAY-1, 2026-12-23); SECURITY.md
links: SECURITY.md, THIRD-PARTY-NOTICES.md, docs/02-architecture/adr/ADR-005-base-failure-record-and-log.md, docs/02-architecture/adr/ADR-006-cabextract-provisioning.md, docs/02-architecture/adr/ADR-008-steam-shared-setup-and-supervisor.md, docs/02-architecture/adr/ADR-009-steam-installer-fetch.md, docs/03-design/STEAM-1/tech-design.md (Steam parts added by the TA on 2026-12-21; their status and the cabextract rows brought up to `main` by the TA on 2026-12-23, DOCREF-IFDD-1), docs/02-architecture/ARCHITECTURE.md, docs/02-architecture/DATA-DICTIONARY.md, docs/04-wbs/backlog.md (DOC-16.9, DOCREF-IFDD-1), docs/06-governance/PENDING-DECISIONS.md (P-15)
---
Role: engineer

# Security and privacy

> **Status: draft. Needs stakeholder approval before it is published or linked from the README.** The privacy and ROM/BIOS wording below is a statement of what the code does, written by an engineer. It is not legal advice and has not been reviewed by a lawyer. Evidence is `file:line` in the tree of 2026-12-15 (paths under `crates/library/src/` are shortened to `lib/`); anything I could not confirm is in "Open questions" at the end. Update 2026-12-23 (by the TA, DOCREF-IFDD-1, facts only, nothing in the wording to approve was changed): the Steam parts are marked as built and the cabextract rows added, checked against `main` at `82836a3`; line numbers in those new rows are of that commit, the older evidence lines were not re-checked and may have moved.

## 1. Threat model in short

vuretro is a local desktop app with no server of its own and no account. What can go wrong comes from four sources:

| Source | What can happen | Main defences (section) |
|---|---|---|
| Files the user gives it (ROMs, archives, `.exe` installers) | a hostile archive writes outside its folder or fills the disk; a hostile Windows program runs | archive path-safety, size caps, staging (3); programs run only in Wine after a one-time agreement (3) |
| Files it downloads (cores, Wine, renderers, helpers, updates) | a tampered download runs on the user's machine | HTTPS, SHA-256 pins for most Windows-game components, signed app updates; **not** for cores (5) |
| The user's own data at rest | a stored password is read by another program or ends up in a backup | stored in plain text, stated honestly (6) |
| The web view | a page script calls the app | small capability set; no CSP (4, open question Q3) |

Out of scope: vulnerabilities inside a libretro core, Wine or the OS (SECURITY.md, "Out of scope").

Steam (STEAM-1, ADR-008/009/010/011, as built on `main` since the slice 3 merge `35150c3`; added by the TA): the Steam client is a fifth source. It is a third-party Windows program that vuretro installs (from a pinned installer) and starts inside Wine, that then updates itself from Valve with Valve's own checks, and that holds the person's Steam login in its own files. Defences: the installer is checked against a pinned SHA-256 list before it runs (sections 5, 8); the client runs only in its own prefix without a `z:` drive (section 2); vuretro never handles or reads a Steam credential (section 7).

## 2. Trust boundaries

1. **Everything the user imports or downloads is data, not instructions.** Archives, ROMs, `.exe` files, download bodies and file names are validated before use (section 3).
2. **Native code that does run.** libretro cores are native libraries loaded into the separate `vuretro-runner` process with the user's full permissions (`crates/runner/src/core.rs:4`, `:75`; SECURITY.md "Things to know"). A crash stays in the runner process. A core is trusted code once installed.
3. **Windows programs run only inside Wine**, started by the launcher (`lib/adapters/launcher.rs:196`, `lib/adapters/windows_pc.rs:169`). Wine is not a sandbox: a Windows program has the user's file access. Before the first installer runs, the person has to read the risk and agree (`pc_install_agreed`, `crates/core/src/model.rs:26-29`, set at `crates/core/src/service.rs:451-452`). Nothing from Apple's GPTK image is run (`lib/adapters/gptk.rs:14`).
4. **Exceptions to "downloaded programs only run in Wine", stated plainly:**
   - the `winetricks` shell script is downloaded (SHA-256 pinned) and executed natively on the host to prepare a game's Windows folder; the user's own `winetricks` is used first when one is on the PATH and is not pinned (`lib/adapters/wine_installer.rs:2196-2203`, `:2180-2185`);
   - `cabextract` (macOS; ADR-006, merged `fb41290`), the program `winetricks` runs to unpack Microsoft cabinets, is a native executable downloaded from the project's own GitHub release (`tools-cabextract-1.12`, built by the project from the upstream source), SHA-256 pinned, and **run natively on the host** by `winetricks`: it is put in `<data>/native/wine/tools/bin`, which is first on the `PATH` of the `winetricks` child only, never installed system-wide (`lib/adapters/cabextract.rs:1-5`, `:24-29`, `:85-120`; `wine_installer.rs:2579-2591`). When the download fails and the computer has its own `cabextract`, that one is used, not pinned (`cabextract.rs:105`, `:137-141`);
   - the Road Rash native port is cloned from GitHub (shallow clone of the default branch, later `git pull --ff-only`, **no commit pin, no hash**) and **built and run natively** with git, cmake and a compiler (`lib/adapters/native_installer.rs:10`, `:484-499`). This is the weakest trust point in the app (open question Q1).
5. **Opening links.** The UI can open only the project's GitHub and Ko-fi addresses and paths below them (`crates/core/src/links.rs:7-21`, used at `src-tauri/src/commands/library.rs:185-191`).
6. **Steam client (macOS; as built).** Valve's `SteamSetup.exe` runs only inside Wine, in the Steam prefix `<data>/native/steam/prefix`, after its SHA-256 matched the pinned list (ADR-009). The client and its games run in that prefix, which has no `z:` drive (`sandbox_prefix`); Wine is still not a sandbox, so they keep the user's file access through Unix paths. Steam updates itself from Valve after installation; those updates are under Valve's checks, not vuretro's. vuretro starts Steam processes only through one command builder with the engine's absolute `bin/wine` and a closed set of arguments; it never sends keystrokes, clicks or Accessibility calls to Steam's window.
   Steam's engine (STEAM-TRAY-1, ADR-012, CD-038; built, on `main` since cdc92fc, 2026-12-24, driver build r3.1; not released; checked against the code at `eb94386`, 2026-12-28): the processes of the Steam prefix run on vuretro's own copy of the Sikarugir engine, `<data>/native/steam-engine/sikarugir-10.0-<first 12 hex of the patched build>/`, an APFS clone (`clonefile(2)`, links not followed) of the pinned, SHA-checked engine in which only `winemac.so` is replaced by the patched Wine Mac driver embedded in the app (section 8). The copy is made without the network and only while no process of the Steam prefix runs; when it cannot be made or checked, Steam runs on the stock engine. The stock engine is never written. A link in place of `native/steam-engine` is not followed (`engine_copy.rs`, `dir_is_own`). Before each cold start of Steam, vuretro writes three Mac Driver values into the Steam prefix's registry with `wine reg add` (closed arguments, section 6).
7. **Environment overrides.** `VURETRO_RUNNER` and `VURETRO_CORES_DIR` choose which executable and cores start; treat them like `PATH` (SECURITY.md). `VURETRO_STEAM_ENGINE=stock` (support only; `steam/real.rs`) makes Steam run on the stock engine instead of the patched copy; it cannot name another engine. `VURETRO_SS_DEVID` / `VURETRO_SS_DEVPASSWORD` supply ScreenScraper developer credentials at run time and are not stored (`lib/adapters/screenscraper.rs:24-35`).

## 3. Untrusted archives: path-safety, caps, staging

Applies to the wizard's zip, 7z and rar unpacking (`lib/unpack.rs`, `lib/archive/`). Each rule is enforced in code and has unit tests in the same files.

| Rule | Evidence |
|---|---|
| A name must have normal path parts only: `..`, absolute paths, `C:\x`, `\x` and backslashes are refused (the whole archive is refused for a rooted name) | `lib/archive/extract.rs:471-476` (`is_rooted_name`), `:522-528` (`is_safe_name`); zip: `lib/unpack.rs:187` (`enclosed_name`); 7z: `:245`; rar: `:343` and `extract.rs:537` |
| Folders are created one by one under the destination; a symbolic link where a folder is needed, or a file where a folder is needed, is refused | `extract.rs:322-390` (`Guard::ensure_dir`) |
| A file is opened only if nothing is there (links included): no overwrite, a case-insensitive twin is a name collision | `extract.rs:392-404` (`open_new`, `create_new(true)`) |
| Link entries are skipped (7z, rar, zip) and any link that still appears is removed after unpacking | `extract.rs:456-468`, `:407-425` (`sweep_links`); `lib/unpack.rs:160`, `:173`, `:248`, `:270` |
| At most 500,000 entries | `extract.rs:15`, `:306-312`; `lib/archive/job.rs:108`; `lib/unpack.rs:178`, `:241`, `:340` |
| Bytes are counted while copying: an entry that gives more than it declared, or a total beyond the declared total plus a margin, stops the unpack and nothing further is written | `extract.rs:265-304` (`copy_limited`); rar decides from the header before each entry (`:533-563`) |
| Disk-space check before unpacking: needs the unpacked size plus the larger of 5 % and 500 MB | `lib/archive/plan.rs:9-34`, `:68-82` |
| Password-protected and split archives are refused, not guessed | `extract.rs:540-544`, `:428` |
| Unpacking goes to a **staging folder** first (next to the destination on the same volume when possible); on success it is renamed into place and the staging folder is retired and deleted in the background; on failure or cancel it is removed | `lib/archive/staging.rs:114-132`, `:162`, `:217-244`, `:270-300` |
| The core download (zip from the buildbot) is read in memory with a cap of 800 MB (data zips: 300 MB), the wanted file must be inside the zip by exact name, and must be a native library of this OS (Mach-O / PE `MZ` / ELF magic) | `lib/adapters/installer.rs:14`, `:17`, `:189-203`, `:206-219` |

Not verified on a real archive: the rar symbolic-link rule (the code says so at `extract.rs:464`).

## 4. The Tauri shell

- Capability file `default.json` grants the main window only `core:default` and `dialog:default` (`src-tauri/capabilities/default.json:6`); the plugins `updater`, `dialog` and `global-shortcut` are registered (`src-tauri/Cargo.toml:22-34`).
- **`"csp": null` in `tauri.conf.json:25`: no Content-Security-Policy is set.** The page is local and loads only bundled files, but a policy would be a defence in depth. Open question Q3 for the TA.
- The app's own commands are the real attack surface: 115 commands at `82836a3`, all in `src-tauri/src/commands/`, in 11 files: `library`, `cores`, `pc`, `config`, `launch`, `covers`, `backup`, `update`, and the three Steam files `steam` (6 commands), `steam_play` (1, `play_steam_game`) and `steam_library` (1, `steam_uninstall_game`); the list and contracts are in INTERFACE-SPEC section 2. The two Steam commands that take an argument take a `steam:<appid>` key, parsed strictly (`crates/core/src/steam_library.rs`, `parse_key`) and never used as a path. Input checks per command were not audited here (Q5).

## 5. Network use

Copied from the TA's verified table in [ARCHITECTURE.md](ARCHITECTURE.md) (section 2 "Context", the table under "Network use", re-checked against the code constants listed in the last column). Everything is HTTPS by constant URLs; TLS in the lockfile is `rustls` (no `native-tls`: `Cargo.lock:2537`).

| Use | Host | Code | When | Integrity |
|---|---|---|---|---|
| Core download | `buildbot.libretro.com` (nightly, assets/system) | `adapters/installer.rs:7`, `:9` | the user installs a core, or turns on `auto_install_cores` (default off, `model.rs:19-21`) | **no hash** ("The buildbot publishes no checksums", `installer.rs:26-28`); HTTPS, a size cap and the native-library check only |
| Cover art | `thumbnails.libretro.com`, `api.screenscraper.fr` | `adapters/art.rs:4`, `screenscraper.rs:6` | the user turns on `fetch_art` (default off, "sends game names", `model.rs:16-18`) | images, 8 MB cap per image (`screenscraper.rs:8`, `:133-142`) |
| App update | `github.com/vunguyenvu35/vuretro/releases/latest/download/latest.json` | `src-tauri/src/commands/update.rs`, `tauri.conf.json:38-45` | **a check runs a few seconds after start unless the user switched it off** (default on); install only on request | package signature checked against the public key in `tauri.conf.json:41` (`update.rs:1-5`) |
| Wine (macOS) | GitHub releases, Gcenx | `adapters/wine_installer.rs:32-33` | the user presses Play on a Windows game and Wine is not set up | SHA-256 pinned (`:396-399`) |
| DXVK, DXMT | GitHub releases, Gcenx and 3Shain | `wine_installer.rs:700-702`, `:731-733`, `:649-675` | same | SHA-256 pinned, size cap (`download_checked`) |
| cnc-ddraw | GitHub releases, FunkyFr3sh | `wine_installer.rs:39-40`, `:948` | a game that needs it is set up | SHA-256 pinned, 8 MB cap |
| winetricks | `raw.githubusercontent.com` at tag 20240105 | `wine_installer.rs:2184-2216` | a game is set up and no winetricks is on the machine | SHA-256 pinned, 2 MB cap; the libraries it then fetches (fonts, VC++ runtime) come from Microsoft hosts under winetricks' own checks, not vuretro's; they are kept in `<data>/native/wine/winetricks-cache` (`W_CACHE`, ADR-005) |
| cabextract (macOS; ADR-006, as built) | `github.com/vunguyenvu35/vuretro/releases/download/tools-cabextract-1.12/` (the project's own release) | `adapters/cabextract.rs:24-29` (`CABEXTRACT_PIN`), `:66` (`http_fetch`), `:85-120` | a `winetricks` pass is about to run verbs and the pinned file is not already in `native/wine/tools/bin` | SHA-256 pinned, cap 512 KiB (never above 4 MiB); a mismatch is refused and nothing is kept |
| Engines (Sikarugir Wine, Wineskin libraries) | GitHub releases | `adapters/engines.rs` (`SIKARUGIR_URL`, `FRAMEWORKS_URL`) | a game asks for that engine | SHA-256 pinned (`SIKARUGIR_SHA256`, `FRAMEWORKS_SHA256`) |
| Road Rash native port | `github.com/arkits/road-rash` via `git`, then `cmake`, `brew` | `adapters/native_installer.rs:10`, `:484-499`, `:239` | the user installs that game | **none** (no pin, no hash) |
| Steam installer (macOS; ADR-009, as built) | `cdn.cloudflare.steamstatic.com` (`/client/installer/SteamSetup.exe` only) | `adapters/steam/mod.rs` (`INSTALLER_URL`, `INSTALLER_MAX`, `INSTALLER_PINS`), `adapters/steam/setup.rs` (`download`, the check) | the person chooses "Set up Steam" | SHA-256 against a pinned list in the code, 8 MiB cap; a mismatch is refused and nothing runs. After that the Steam client talks to Valve's servers itself, started by the person's use of Steam; that traffic is Steam's, not vuretro's |

No other host is requested by the Rust or UI sources (searched again for `https://` in `crates/`, `src-tauri/src/`, `ui/src/` at `82836a3`: the only others are the project's own GitHub and Ko-fi links in `crates/core/src/links.rs:4-5`, opened in the browser on request, `https://brew.sh` inside an error message (`native_installer.rs:239`), and test-only addresses). No torrent code exists (ARCHITECTURE.md section 2 "Context", last paragraph; ADR-003 is Proposed). Playing an installed game never needs the network.

Correction to flag: `SECURITY.md` says "vuretro makes no network requests of its own; the app opens links only when you pick Help items". The table above is the code's real behaviour. SECURITY.md is not rewritten here (Q2).

## 6. What is stored locally, and what leaves the machine

All data is in the per-user data folder (macOS `~/Library/Application Support/dev.vuvn.vuretro`, Windows `%APPDATA%\vuvn\vuretro\data`, Linux `~/.local/share/vuretro`, README). Files and fields are in [DATA-DICTIONARY.md](DATA-DICTIONARY.md).

| Stored locally | Notes |
|---|---|
| `settings.json`, `library.json`, controls, macros, cheats, saves, covers, DAT files, imported ROMs/BIOS paths | plain files; nothing is encrypted |
| downloaded cores, Wine, engines, renderers, `winetricks`, `cabextract`, what `winetricks` downloads | under the data folder (`<data>/cores`, `<data>/native`; `native/wine/tools/bin`, `native/wine/winetricks-cache`) |
| per-game `winetricks.out` (ADR-005) | `native/pc/<id>/winetricks.out`, mode `0600`, at most 256 KiB, with the home folder written `~` and the data folder `<data>` (`wine_installer.rs:2595-2625`, `:2674-2711`) |
| the ScreenScraper user name and password | `settings.json`, plain text (section 7) |
| backups | a zip the user asks for; includes `settings.json` and so the password (`crates/core/src/backup.rs:14-21`, `:45`) |
| the update-check preference | browser `localStorage` key `vuretro.checkUpdates` (`ui/src/lib/update.svelte.js:6`) |
| Steam setup (macOS; as built) | `native/steam/state.json` holds only setup marks and the installer hash; `logs/steam.log` (and the run before in `steam.log.1`) holds the app's Steam lines and the standard output and error of the Steam processes it starts; `logs/steam-setup.log` the setup's steps. Steam's own files in `native/steam/prefix` hold the person's saved Steam login, written by Steam, never read by vuretro; "Remove Steam" deletes them with the client, the Steam games and the saves kept in the prefix |
| Steam's engine copy (macOS; STEAM-TRAY-1) | `native/steam-engine/sikarugir-10.0-<sha12>/`: an APFS clone of the engine (it shares the stock engine's disk blocks) with the patched `winemac.so` and an empty mark file `.winemac-<SHA-256>`. In the Steam prefix's registry, under `HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver`, two values `ShowInDock` = `n` and `ShowTrayIcon` = `n`, and under `AppDefaults\steamwebhelper.exe\Mac Driver` one value `DockWhileWindow` = `y` (STEAM-DOCK-2), all written before each cold start of Steam. Nothing else: no account data, no network, no file outside the data folder; `user.reg` is changed only through `wine reg add`, never opened by vuretro (section 7). "Remove Steam" deletes the copy with the prefix; the stock engine is not touched |

What leaves the machine, and only through the table in section 5:

- a request to a download host reveals the machine's IP address and the file asked for (any HTTPS download does);
- cover art: **game names** to libretro-thumbnails and ScreenScraper (opt-in; `model.rs:16`), and the user's ScreenScraper name and password to `api.screenscraper.fr` as query parameters of an HTTPS request (`screenscraper.rs:102-103`);
- update check: a request for `latest.json` (a standard GitHub request; the app sends no identifier of its own in the code I read, see Q4);
- Steam (as built): vuretro itself sends only the installer download above (the engine copy and the Mac Driver values of STEAM-TRAY-1 need no network and send nothing). The Steam client, once the person uses it, talks to Valve (login, store, downloads, cloud saves) as Steam does on any computer; vuretro adds nothing to that traffic and reads none of it;
- nothing else. ROMs, BIOS files, saves, library contents and play history are never uploaded (no upload code was found: all network calls are `GET` by `ureq::get` or `git clone`).

## 7. Credentials

- The ScreenScraper user name and password are saved in `settings.json` **in plain text** (`crates/core/src/model.rs:30`, `:72-76`; saved at `crates/core/src/service.rs:436-440`). The user interface is only told the user name, never the password (`model.rs:510`). No file permission restriction is set on the file (no `0o600` or `set_permissions` on it was found). The same password is copied into any backup that includes settings (section 6). DATA-DICTIONARY Q-3 raises the same point; a decision on keychain storage is not made.
- The ScreenScraper developer id and password for vuretro itself come from environment variables at run time, are not stored and are not in the repository (`screenscraper.rs:24-35`). A packaged build that wants covers from ScreenScraper must supply them somehow; how is not decided here.
- No other credentials exist: no account, no API key, no token in the repository or the config files read.
- Steam (ADR-008, as built): **vuretro handles no Steam credential.** The person signs in in Steam's own window. No command line vuretro builds can carry `-login` (closed argument set, tested). vuretro never opens anything under `Steam/config/` (`loginusers.vdf`, `config.vdf`, `local.vdf`), `Steam/userdata/`, `ssfn*` or Steam's `logs/`; it reads only `steamapps/libraryfolders.vdf`, `steamapps/appmanifest_*.acf` and one line of `system.reg`. "Signed in" is read from `HKCU\Software\Valve\Steam\ActiveProcess\ActiveUser` through `wine reg query` only while a launch waits; the value (the account's ID) is compared with 0 in memory and never logged, stored or sent. Process data (ADR-011, accepted 2026-12-22): to find Steam's and the game's processes, vuretro reads, for this user's processes only, their command line and, for Wine programs, the **paths** of their open descriptors (`proc_pidinfo`, macOS), compared with the Steam prefix's Wine server directory; it never reads a process's environment or a file's content through them, and keeps none of it (only a per-PID yes/no and the program path). `user.reg` is never opened (it holds `AutoLoginUser`, the account name), and `LastOwner` in manifests is never logged or stored (RULE-WINE-44). A sentinel test checks that no credential string reaches `steam.log`, `steam-setup.log`, `library.json`, `settings.json` or `state.json`. As built, the standard output and error of the Steam processes the app starts go to `steam.log` (`adapters/steam/real.rs`, `start`); they are not discarded. The Tester's STEAM-1 slice 3 run r9 (2026-12-23, one Mac) found no Steam ID or account name in any of the app's logs; the fallback of the tech design (discard Steam's output if a name is seen) is not built.
- The updater's **public** key is in `tauri.conf.json:41`; the private signing key is not in the repository.

## 8. Integrity of downloads (SHA-256)

Verified in code, one by one:

| Component | Pinned and checked | Where |
|---|---|---|
| Wine 11.21 | yes, streamed hash, file deleted on mismatch | `wine_installer.rs:33`, `:396-399` |
| DXVK v1.10.3 (both D3D9 and D3D10/11 entries) | yes | `:701-702`, `:713-714`, `:668-672` |
| DXMT v0.80 | yes | `:732-733` |
| cnc-ddraw 7.1.0.0 | yes | `:40`, `:948` |
| winetricks 20240105 | yes; an existing local copy is reused only if its hash matches | `:2185`, `:2208` |
| cabextract 1.12, universal macOS executable (ADR-006; macOS only, nothing pinned elsewhere) | yes, against one pinned value (`6eae609f414527523dd9f151df9ae01e45013ee245eb4c78eee08af6fa94093c`, file of 220,384 bytes, cap 512 KiB); an existing copy is reused only if its hash matches, else deleted and fetched again; a mismatched download is refused and not written. Fallback, not pinned: the computer's own `cabextract` when the download fails | `adapters/cabextract.rs:24-29`, `:96-119` (at `82836a3`) |
| Sikarugir engine, Wineskin libraries | yes, file deleted on mismatch | `engines.rs` (`SIKARUGIR_SHA256`, `FRAMEWORKS_SHA256`) |
| libretro cores | **no** (the buildbot gives none); structural check only | `installer.rs:26-28`, `:189-203` |
| libretro system data (blueMSX) | **no** | `installer.rs:223-262` |
| Road Rash port source | **no** | `native_installer.rs:484-499` |
| Valve `SteamSetup.exe` (ADR-009, as built) | yes, against a list of pinned values (one at `82836a3`: 2,380,800 bytes, `7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb`, Valve Corp. signature checked off-line by the Domain expert); a new value is pinned only after its signature is checked off-line; a mismatch is `installerUnverified`, the hash goes to the log only, nothing runs | `adapters/steam/mod.rs:88-91` (`INSTALLER_PINS`), `adapters/steam/setup.rs:188-199` (at `82836a3`) |
| Patched Wine Mac driver `winemac.so` for Steam's engine copy (STEAM-TRAY-1, STEAM-DOCK-2, ADR-012) | not downloaded: embedded in the macOS app from `vendor/wine-winemac/` (SHA-256 `84012d627121…3983`, source and rebuild check in `vendor/wine-winemac/SOURCE.md`). The copy is used only when the stock engine's `winemac.so` matches the paired stock SHA-256 and the written file matches the patched SHA-256; otherwise Steam runs on the stock engine | `adapters/steam/engine_copy.rs`, `adapters/engines.rs` (`STEAM_WINEMAC`) |
| Steam client updates | **not vuretro's**: the client updates itself under Valve's checks | n/a |
| App updates | not SHA-256: a minisign-style signature against the key in `tauri.conf.json` | `update.rs:1-5` |

Offline copies made by the scripts in `cores/` are matched by SHA-256 (`wine_installer.rs:640-646`, `cores/fetch-downloads.sh:27-32`); `cores/SHA256SUMS` records the core zips fetched by the script, and only the script compares them (`cores/fetch-offline.sh:64-77`), not the app.

## 9. Privacy statement (draft wording, needs approval)

- vuretro has no account, no sign-in and no server of its own.
- **No telemetry, analytics or crash reporting is present in the code.** I searched `crates/`, `src-tauri/`, `ui/src` and `package.json` for telemetry, analytics, sentry, mixpanel, posthog and beacon: the only hits are the words "crash reporter" in a list of helper programs to skip when picking a game's main file (`lib/archive/rank.rs:44`, `:98`, `:115`). Dependencies were not audited for their own network calls (Q4).
- Network requests happen only for the purposes in section 5. Cover art and automatic core downloads are off until the user turns them on. The update check is on by default and can be turned off in About ("Check for updates when Vuretro starts", `ui/src/components/AboutDialog.svelte:46`).
- Your library, saves and settings stay on your computer.

## 10. ROM, BIOS and Apple GPTK policy

- vuretro does **not** ship ROMs, BIOS files or Apple's Game Porting Toolkit (README: "vuretro does **not** ship ROMs or BIOS files. You provide them from copies you own."; AGENT.md "Non-negotiable").
- It does **not** download ROMs or BIOS files (SECURITY.md; no download of game or BIOS content was found in section 5: the only game-related downloads are Wine and its helpers, libretro cores and their system data, and one open-source port).
- It does not download GPTK either: Apple's licence does not allow it, so the user points to their own copy and the app copies the files it needs (`lib/adapters/gptk.rs:1-12`).
- Backups never contain ROMs, BIOS files or cores (`crates/core/src/backup.rs:11-12`).
- Users are responsible for owning what they import. The repository's test core is synthetic (`crates/test-core`).

## 11. Reporting a vulnerability

See [SECURITY.md](../../SECURITY.md): report privately through the repository's Security tab ("Report a vulnerability"); do not open a public issue; answer within about a week; only the latest `main` is supported. That file is not changed by this document.

## Open questions

Re-checked by the TA on 2026-12-23 at `82836a3` (DOCREF-IFDD-1): none of Q1 to Q9 is answered by the code merged since. Q1 (Road Rash still cloned unpinned, `native_installer.rs:497-503`), Q3 (`"csp": null` still at `tauri.conf.json:25`) and the SECURITY.md sentence of Q2 (`SECURITY.md:32`) are unchanged; the others need an audit or a decision, not a code reading. Approval of this document still waits for the stakeholder (PENDING-DECISIONS P-15).

| Id | Question | Who |
|---|---|---|
| Q1 | The Road Rash native port is cloned from an unpinned default branch and built and run natively. Pin a commit and hash, or call out the risk to the user, or drop auto-build? (affects "downloaded programs only run in Wine") | TA, stakeholder |
| Q2 | SECURITY.md says the app makes no network requests of its own; the code makes the requests in section 5, including an update check at start that is on by default. ARCHITECTURE.md now says the same as the code (the check runs about 4 s after start while "Check for updates when Vuretro starts" is on, which is the default; installing is on request). Whether on by default is intended is the stakeholder's decision (backlog SEC-AUDIT-1.4); SECURITY.md wording still to fix. | PM, TA |
| Q3 | `"csp": null` (`tauri.conf.json:25`). Intended? A CSP would be a cheap hardening. | TA |
| Q4 | Not audited: whether Tauri, `tauri-plugin-updater` or any dependency sends extra data (headers, versions) on its own; whether `ureq` follows an HTTPS to HTTP redirect. | TA |
| Q5 | Per-command input validation of the Tauri commands was not audited. SECURITY.md promises that removing a game never reaches outside the library folder; I did not verify that here. | Tester / TA |
| Q6 | ScreenScraper password in plain text and copied into backups: keep, move to the OS keychain, or warn on backup? (DATA-DICTIONARY Q-3). Stakeholder decision. | stakeholder |
| Q7 | Core downloads have no integrity check beyond HTTPS: add pins per release is not possible with a nightly feed; accept the risk and say so to users, or switch source? Stakeholder and TA. | stakeholder, TA |
| Q8 | Legal wording of sections 9 and 10, and the licence notes in THIRD-PARTY-NOTICES.md (including UnRAR, LIC-UNRAR) need the stakeholder's approval; none of it is legal advice. | stakeholder |
| Q9 | The rar symbolic-link rule was not verified on a real archive (`extract.rs:464`). | Tester |
