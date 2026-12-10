---
id: DE-2026-12-10-torrent-handover
status: draft
date: 2026-12-10
author-role: domain-expert
sources: docs/04-wbs/backlog.md (TOR-39), docs/06-governance/decisions/CD-012.md, docs/09-user-guide/PC-INSTALL.md, crates/library/src/{roms,unpack,scan,iso}.rs, crates/library/src/adapters/{wine_installer,installer_kind,pe_info,catalog}.rs, crates/core/data/systems.json, crates/core/src/detect.rs
links: docs/01-business-analysis/reports/domain-expert/, docs/06-governance/reports/pm/2026-12-10-plan-torrent-import.md
---
Role: domain-expert

# TOR-39: how a download reaches import and Wine install

Evidence labels: **read** = I read the code or spec, nothing was run; **doc** = general Wine/installer knowledge from documentation, not seen on this project's machines; **opinion**. I ran no code, no torrent and no installer, and opened no downloaded file. No real Wine install was done for this report. The project's own docs say no real installer has yet been clicked through the wizard (PC-INSTALL.md, "Not done, or not verified").

## 1. Where each payload goes today, and what a download source lacks

There are three doors, not one:

- Door A, library import (`roms::import_file`, `import_folder`; `crates/library/src/roms.rs`). Takes ROMs and discs, **copies** into `<data>/roms/<system folder>/` (the original stays; `moving` is true only for files unpacked from an archive).
- Door B, the Windows installer wizard (`inspect_pc_installer`, `install_pc_game` in `src-tauri/src/commands/pc.rs` -> `wine_installer::install_game`). Takes a path to one file.
- Door C, a Windows game that is a file in the `pc` ROM folder (`.iso`, `.zip`, `.7z`, `.pcgame`).

| Payload | Today (read) | What a download source lacks |
|---|---|---|
| Installer `.exe` / `.msi` | Door B only. `install_game` finds its kind by signature (`installer_kind.rs`: Setup Factory, InstallShield, Inno, NSIS, MSI, else unknown), runs silent when the kind is known, else in a window, then writes `<name>.pcgame`. Door A refuses `.exe` (not an extension of any system). | Nothing calls Door B with a path; the wizard asks the person to pick the file. A download needs a handover that passes the path and shows the warning (CD-012 Q4). |
| zip / 7z | Door A: `import_file` lists the archive; if it holds a disc image (cue, iso, chd, bin-less list in `unpack::DISC_EXTS`) it is unpacked, cues mended, entries imported. Otherwise it is copied as is and needs a system hint, because `detect_system` refuses an archive outside a system folder (`detect.rs`, ARCHIVE_EXTS). In the `pc` folder a zip/7z is a Windows game: first Play unpacks it to `native/pc/<id>/game` (`unpack_into_game`). | An archive can be a console ROM set, a Windows game, or a Windows installer set. Today the person's choice (folder or hint) settles it; a download has neither. An archive holding `setup.exe` (a repack) is **not** handled: Door C would treat it as an already-installed game and look for a program in it (hypothesis: it would pick `setup.exe` or fail; not run). |
| rar | `unpack` already reads and extracts rar through the `unrar` crate (`Cargo.toml`, `unpack.rs`). `import_file` handles rar only to unpack a disc inside it. `systems.json` `windows` has no `rar` extension and `detect.rs` ARCHIVE_EXTS has only zip/7z, so a rar cannot be a Windows entry. | CD-012 Q2 says rar is "handed over as is" and the TA is to look at a decoder licence: the code already links `unrar` (C++ library with the RAR licence). That fact must reach the TA (read; licence not checked by me). |
| Disc image `.iso` | Door C if in `pc` folder. Door B also accepts an `.iso` and finds `setup.exe`/autorun inside via the in-process reader `iso.rs` (ISO 9660 only; no Joliet, no UDF; read). `.iso` is shared by PSP, PS2 and others: without a system folder `detect_system` returns none. | A downloaded `.iso` needs the PC-vs-console decision (section 2). |
| `.bin/.cue`, `.mdf/.mds`, `.nrg`, `.ccd/.img` | Console cue/bin goes through Door A (e.g. psx). The `windows` system lists only iso/zip/7z/pcgame; the Wine side reads ISO 9660 only. A PC `.bin/.cue` is **not supported** as a Windows game (read). | A PC game as bin/cue is common in the wild (doc). Needs conversion (not in scope) or a clear "not supported yet" message. Not a TOR-39 job. |
| Already installed game folder (GOG/portable) | Door B with the main `.exe` and the "needs no installer" guess: `is_preinstalled` is true if the file name has none of setup/install/unins/update/patch/redist and at least 2 other entries sit beside it. Then **the whole folder containing the exe** is copied into the game's Windows (`copy_tree(source, ...)`, `install_into`). | The copy takes the exe's parent. In a torrent whose files are not under their own folder, or if two torrents share one folder, the parent could be the whole downloads area. Each download needs its own folder and the handover must pass the right exe. |
| Console ROM / disc | Door A, by extension and folder name (`detect.rs`). Several systems share extensions, so some need a hint. | A torrent has no system folder. Ambiguity as in section 2. |
| Folder as input (any kind) | `import_folder` walks it with `scan::scan` and imports each recognised file. It does **not** know a Windows game folder. | A download is a folder; the handover needs a classifier in front (section 2). |

What is missing overall (read): (1) a classifier from "what the torrent contains" to a door; (2) a way to hand a path to Door B and Door C without the file picker; (3) a source flag ("from a download") that makes the warning show (the wizard's Agreement is once per computer; CD-012 asks for a warning before **each** such installer); (4) a decision about cleanup (section 3). None exists.

## 2. Rules for detecting the payload kind

Ids are for the BA to reuse; the BA assigns final requirement ids.

- **RULE-WINE-T01 (read, confirmed by code)**: classify by file names and magic bytes only; never run or mount anything. `installer_kind::detect` and `pe_info::parse` already read headers without running, and `iso.rs` reads in place.
- **RULE-WINE-T02 (hypothesis)**: look at the top 2 folder levels after dropping a single wrapper folder (the same idea as `unpack_into_game`, which strips one wrapping folder). Torrent trees are often `Release Name/…` with the files inside.
- **RULE-WINE-T03 (doc)**: markers by layout:
  - Installer: a `setup*.exe`, `install*.exe` or `*.msi` at the top, often with `*.bin` parts beside it (GOG offline installers: `setup_<name>_<ver>.exe` plus `setup_<name>_<ver>-1.bin`; Inno multi-part). Door B works with parts because the exe's folder is mapped as drive `I:` (read, `install_into`).
  - Repack: `setup.exe` plus `*.bin` and often a `.url`, `.nfo`, a "redist"/`_CommonRedist` folder or a `MD5`/`verify` tool. Treat as installer, with the warning (hypothesis that most are Inno or custom; not seen on this project's machine).
  - Installed/portable: no setup exe, one or more game `.exe`, many data files, often `.dll`, `.pak`, `.dat`. Door B with `preinstalled`.
  - Disc image: `.iso` (or an archive of one).
  - Console ROM: extensions in `systems.json` other than `windows`.
- **RULE-WINE-T04 (read)**: skip files that are not the game: `unins000.exe`, `vcredist*`, `dxsetup.exe`, `directx` folders, `.nfo`, `.txt`, `.url`, `.sfv`, `.md5`, crack folders. `is_preinstalled` already rejects the install-like names. A name list is an opinion; keep it short and tell the person what was found.
- **RULE-WINE-T05 (hypothesis, safety)**: a "crack", "keygen", "patch" or "fix" folder or exe in the torrent is never picked and is reported as found. PC-INSTALL.md says vuretro never offers, bundles or applies a crack or no-CD file; the app should not install one by choosing it.
- **RULE-WINE-T06 (read)**: zip/7z inside a download are unpacked by `unpack::extract` (Q2 = B). Unpacking happens into a fresh directory inside `downloads/`, never into the library. Nested archives (a zip of a zip, split `.part1.rar`, `.7z.001`) are **not** handled by the code; say "not supported" and ask the person.
- **RULE-WINE-T07 (read)**: a single rar, an `.iso`, a `.bin/.cue` and `.chd` are handed over as is (Q2 = B). A rar arrives at Door A, which unpacks it only to find a disc.

Ambiguous cases and what the person must be asked (the BA decides the exact screen; I give only the facts):

| Case | Why ambiguous | Ask |
|---|---|---|
| `.iso` or archive with an iso, no system | PSP, PS2, GameCube, PC share `.iso` | "Which system is this?" with the likely one first; a Windows iso with `autorun.inf` or a PE `setup.exe` inside (`installer_in_iso` finds it) leans PC (read for the finder; the lean is opinion) |
| zip/7z with no disc and no recognisable file | Console ROM set, PC game or both | system choice; do not guess |
| several `.exe` at the top | Installer, launcher, config tool | which is the game; `choose_installed` already asks after an install, but not before |
| installer plus a game folder | Repack that also holds the installed game | installer or folder |
| `.bin/.cue` | Console (PS1, Saturn) or PC | system; PC not supported now |
| several games in one torrent (a bundle, a collection) | One download, many entries | which to import; default none selected for PC installers |
| `.msi` only | Might be a redistributable (opinion) | confirm |
| nothing recognised | | say so, keep files, offer "open folder" |

## 3. After a successful import or install: keep, move or delete

Facts from the code (read):

- Door A **copies** (`copy_into`, `moving=false`); the source stays. Archives unpacked for a disc are removed (`.unpack-<pid>` temp) and their entries moved.
- Door C: the library entry **is** the downloaded file copied into `roms/pc/`, and the game later unpacks to `native/pc/<id>/game` on first Play. A game from an archive therefore sits on disk three times: download, library copy, unpacked game, plus the prefix (a note in PC-INSTALL.md puts one game at 1.1 GB for the prefix and files, megaman-x8, DEF-012). A downloaded ISO is copied into the library and then read in place (no second unpack for Door C; `copy_root` copies its files into `game/` for a disc, so an iso is also stored twice).
- Door B: installs into `native/pc/<id>/prefix`; after success `profile.installer.file` keeps only the path as a record (read, `install_into`). Nothing reads it later (hypothesis; I did not search every use). So the source installer can be deleted after a successful install. The staging `.iso-<id>` is removed by `install_game`.
- Disk: the installer path is the worst case: download (D) + unpacked (U, if an archive) + installed (I, usually larger than D for installers that compress) + the prefix base (hundreds of MB, shared template copied; `template_dir`). Peak is about D + U + I, since the download cannot be deleted before the install ends and an install that fails leaves the files for a retry. A game folder from a repack can be 2 to 3 times its download size installed (doc, repacks are heavily compressed; opinion on the ratio).
- No free-space API is used in the repo (`sysinfo` is only for CPU/RAM; read). The "check disk space first" in TOR-39 needs a new call (TA). A torrent's size is known from the metadata, but extraction and install sizes are not: use a margin and say it is an estimate (opinion).

Rules:
- **RULE-WINE-T08 (hypothesis)**: after a successful Door B install or Door A import of a kind whose library copy is complete, offer to delete the downloaded copy; default is the person's choice (CD-012 Q3 = A says "removed after a successful import (the person may keep them)": the BA must say whether "removed" is the default or the offer; I treat it as a question for the user's wording).
- **RULE-WINE-T09 (read)**: never delete the download while seeding is on or while an install runs; never delete a library entry that is the copy of the download (for Door C the entry itself is the file).
- **RULE-WINE-T10 (hypothesis)**: when the torrent is still seeding (Q1 = B switch on) and the files are deleted, stop and remove the torrent item, or warn: deleting the files breaks seeding. "Move" is not recommended: the torrent client's own state points at the path (doc).
- **RULE-WINE-T11 (hypothesis)**: for Door C, after import the download is a duplicate of the library file; delete is safe once the copy is verified by size. For a game kept in the library, the person should be told that the large file will exist once more as the unpacked game after the first Play.
- Failure: an install failure removes `native/pc/<id>` and the entry (`install_game`, read); the download must stay.

## 4. Wine hazards for downloaded installers (what the warning should cover)

Known (read or doc) versus opinion is marked.

| # | Hazard | Label |
|---|---|---|
| 1 | Wine is not a sandbox: a program runs with the person's rights and can read and write their files. | known: stated in PC-INSTALL.md "Safety"; doc (Wine's own docs say it too) |
| 2 | vuretro removes `Z:` and the folders linking to the real user folders for installs it runs (`sandbox_prefix`, `host_access` false by default). This closes the default doors only; a program can still reach the host through Wine's other paths. | known (read code; not tested against a hostile program) |
| 3 | The installer folder is mapped as drive `I:` (the source folder, including everything in it). A malicious installer can read and change everything in that folder, i.e. the torrent's own folder. Keep each download in its own folder with nothing else in it. | known (read `install_into`); the consequence is opinion |
| 4 | Silent flags (`/S`, `/VERYSILENT`) hide what the installer does. For a downloaded installer silence removes the person's chance to see it. | known that the flags suppress UI; whether to run silent for downloads is a decision for the BA/user |
| 5 | Repacks and cracked installers are a common carrier of malware (doc, opinion on how often). A positive result from a virus scanner is not a promise either; vuretro has no scanner. | opinion |
| 6 | The signature check reads the first 16 MB for strings. A string in a file is not proof of what it is; an installer can name itself InstallShield and be anything. | known (read) |
| 7 | Disc protection markers are read after install (`pe_info::protection`); they only report, they do not block. | known (read) |
| 8 | Installers may run `msiexec`, drivers, services, auto-start entries inside the prefix; with `host_access` false their effect stays inside the prefix, except for what escapes through macOS-side calls (not tested). | partly doc; not verified here |
| 9 | Some installers want network, a launcher (Steam, EA App, Epic) or a login. Out of scope per PC-INSTALL.md. | known |
| 10 | Installers that need elevation or the real `C:\Windows` locations behave differently in Wine; failures do not mean the file is bad. | doc |
| 11 | A hostile archive: path traversal is refused by `unpack` (`is_safe`, `enclosed_name`, test present, read); **no limit on unpacked size or file count** exists in `extract` (zip bomb, read); symlink entries in 7z/rar were not checked (not verified). | known for traversal; the rest not verified |
| 12 | A torrent can change files on the person's disk only in its folder; vuretro must keep the client's writes inside `downloads/<item>/` (path traversal in the `.torrent` file names is the TA's concern). | doc, opinion |
| 13 | Legal: the person's right to the content. Not a Wine matter; Q4 handles it. | out of scope for me |

Suggested content for the warning (facts only; the wording is the Designer's): it comes from a download vuretro did not make or check; the installer runs inside Wine, which is not a sandbox; it can still touch your files; run it only if you trust the source and own the right to it; you can stop it (Cancel ends it with `wineserver -k`, read). I propose no claim that the warning makes it safe.

## 5. What in the pipeline would block or hamper TOR-39 (read)

1. No path-in entry for a download: the wizard needs a picked file; Door C needs a file in the `pc` folder. A handover API with a source flag is missing.
2. Rar is not a `windows` extension, and `detect.rs` knows only zip/7z archives; "rar handed over as is" gives no Windows entry. A rar can only go to Door A to unpack a disc.
3. `bin/cue` and other PC disc formats: no Windows path. Disc `.iso` must be ISO 9660; a UDF-only DVD image (big games) is not read by `iso.rs` (doc: DVD images are often UDF or UDF bridge; read says only ISO 9660 + no Joliet). Not tested with a real image.
4. A repack archive (zip/7z with a setup exe) has no flow: Door C would treat it as an installed game.
5. `is_preinstalled` copies the exe's parent whole; with a "one folder per download" rule this is fine; otherwise unsafe and wasteful.
6. No free-space check exists; no resumable download or queue lives in the repo (new crate, per the TOR-39 row).
7. Unpacking has no size limit.
8. Door A copies, so every route doubles the data unless the BA picks "move" for the download (see T08/T10).
9. The warning per installer is not in the wizard: the Agreement is once per computer (`pc_install_agreed`).
10. The Windows build (`cfg!(windows)`) refuses Door B ("On Windows run the installer yourself", read): the feature on Windows would download and then hand nothing to Wine. The BA should say what the person sees there.
11. Platform: Wine runs through Rosetta on Apple chips; 64-bit-only (32-bit game exes need Wine's WoW64: the engine in use is Sikarugir Wine 10; see PC-INSTALL.md). A downloaded 16-bit/DOS installer will not run (doc; not verified here) and the person should not be told "failed because of the download".

## Data files

No entries proposed for `pc_games.json` or `game_fixes.json`. Recipes are per game by file layout, and I have no run of a downloaded game. Proposing one would claim something not run.

## Not verified

Everything above was read, not run. Not done: any real torrent, any real repack, any GOG installer, the wizard on a real window, the free-space behaviour, symlinks in archives, the `unrar` licence terms, UDF images, and how often `profile.installer.file` is read after an install.
