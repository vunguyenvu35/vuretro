---
id: TD-WIZ-ARCHIVE
status: draft
date: 2026-12-14
author-role: ta
sources: docs/01-business-analysis/spec/wiz-archive.md (SPEC-WIZA revision 3, approved; Q-01..Q-14 all closed by the stakeholder on 2026-12-14); docs/01-business-analysis/reports/domain-expert/2026-12-14-wiz-archive-domain-rules.md (draft, folded into the spec as revision 3); crates/library/src/adapters/pe_info.rs (PeInfo fields); wine_installer.rs BASE_VERBS 2077, pending_base_verbs 2115, apply_winetricks 2134, apply_profile call 1955; docs/03-design/ZIP-ZSTD/tech-design.md; crates/library/src/unpack.rs; crates/library/src/adapters/wine_installer.rs (is_preinstalled 147, copy_tree 269, unpack_into_game 1211, INSTALLER_NAMES 2190, in_installer_engine 2287, is_helper 2297, rank_installed 2318, inspect_installer 2758, cancel_install 2825, install_game 2857, install_into 2931); src-tauri/src/commands/pc.rs, cores.rs, mod.rs, main.rs; crates/core/src/service.rs (inspect/install/cancel_pc_install), pcprofile.rs; ui/src/lib/pcwizard.js, api.js, components/PcWizard.svelte; registry sources read: sysinfo 0.33.1, zip 9.8.0, sevenz-rust2 0.25.0, unrar 0.5.8, unrar_sys 0.5.8
links: docs/02-architecture/adr/ADR-004-archive-job-and-staging.md, docs/04-wbs/backlog.md (WIZ-ARCHIVE, ZIP-SPACE, ZIP-PROGRESS, LIC-UNRAR)
---
Role: ta

# Tech design: archives in the PC install wizard (WIZ-ARCHIVE, with ZIP-SPACE and ZIP-PROGRESS)

**What is left is in 11f (step 3b, quitting) and 11g (steps 4b, 2, 5b), of 2026-12-29, with 11h (after 4b, for 5b), of 2026-12-30. Where they differ from older sections, they count.**

**Decisions made (2026-12-14, the stakeholder: "theo khuyến nghị, chấp nhận hết")**: (1) ADR-004 is Accepted as recommended (A1, B1, C1, D1, E); (2) the rar cancel limit is accepted: rar stops after the current entry, the message says so, no custom FFI (section 3.1 option A); (3) REQ-WIZA-58 runtimes apply to both the archive case (b) and the existing picked-folder branch, one shared `PlaceSource::Folder` path (section 5.3, the "not recommended" alternative is rejected). Nothing in sections 3.1, 3.2 to 3.4 and 5.3 is open any more.

Level 2. Nothing here was built or run (see "Not verified"). Evidence labels: **read** (source or file read in this session), **opinion** (my judgement, no evidence), **rev-3** (a rule that revision 3 of the spec took from the Domain-expert report and the stakeholder confirmed; the facts behind some of them stay hypotheses until a real run, and the design says which).

## 0. Summary and what depends on the spec amendments

The architecture (layers, ports, crates) does not change. Four things are new and are proposed as ADR-004 (Proposed, the stakeholder decides): (1) a **staged job** pattern: a long command that emits progress events and asks its one question by *returning*, never by blocking; (2) a **staging folder with a marker and a process-lifetime lock** and a start-up sweep; (3) `unpack::extract` gets a `Control` (cancel + progress + limits) and a typed error; (4) the `disk` feature of the existing `sysinfo` dependency.

Revision 3 of the spec (approved, nothing pending from the stakeholder) contains the items below and the design follows them; the table says where each lands. The facts behind them that are still hypotheses are checked first by the Engineer (section 11, step 0):

| # | Amendment (from the Domain-expert report) | Where in this design |
|---|---|---|
| A1 (RULE-WIZA-07, REQ-WIZA-18) | Archive root is not one folder (BlazBlue: `.url`, `Read Me.txt`, `Run Me!.bat`, game folder). Loose files are ignored and not copied; `unpack_into_game` must use the same root rule (today it would give `game/BlazBlue Centralfiction/BBCF.exe`) | 4.2 `game_root`, 11 step 1b |
| A2 (RULE-WIZA-14, REQ-WIZA-19, 11) | Fifth outcome: a disc image (`.iso`) inside the archive goes to the existing disc flow; `.bin+.cue`, `.mdf` are named "not supported yet". REQ-WIZA-11 must not say "no Windows program" when an `.iso` is present | 4.3, 6 |
| A3 (RULE-WIZA-03) | Installer proof is `installer_kind::detect` (not names), with a guard against a game that embeds an installer string; "installed" markers win (`unins000.*`, `goggame-*.info`, `steam_emu.ini`) | 4.3 |
| A4 (REQ-WIZA-14, RULE-WIZA-05) | Extended helper names and redistributable/crack folders; demote-not-exclude launchers; depth preference. `Support` is dropped from the folder list | 4.4 |
| A5 (RULE-WIZA-08) | Name proposal strips release tags and dots; never empty; trailing dot/space dropped | 4.5 |
| A6 (REQ-WIZA-55, RULE-WIZA-16) | `.bat`, `.cmd`, `.url`, `.lnk`, `.vbs`, `.ps1` are never run or read | 4.3 test |
| A7 (REQ-WIZA-56) | Case-insensitive collisions are an error, not an overwrite | 3.7 |
| A8 (REQ-WIZA-58, Q-14 A) | Base runtimes for a game that came installed: the `nobase` mark is not set for a folder source | 5.3 |
| A9 | My own extension: a third leftover prefix `.del-<job>` for instant cancel (3.4); REQ-WIZA-43 lists only `.arc-*` and `.iso-*` | 3.4 |

Points where the spec and the technical facts disagree (to the PM, section 12): REQ-WIZA-03 wording (one door), REQ-WIZA-41 for a single huge rar entry, REQ-WIZA-57 (staging is already beside the library; what is left is a check), and REQ-WIZA-58 reaching the existing picked-folder branch too.

## 1. Components and where they live

```
ui/src/lib/pcarchive.js      pure: route by extension, state machine of the archive step, progress text
ui/src/lib/api.js            commands + onPcArchiveProgress
ui/src/components/PcWizard.svelte   renders; no rules
src-tauri/src/commands/pc.rs        thin commands (below); window close guard in main.rs
crates/core/src/pcprofile.rs        serde types: ArchivePlan, ArchiveOutcome, ArchiveIssue, ArchiveProgress
crates/core/src/ports.rs            NativeInstaller gets default-erroring methods (as today for inspect/install)
crates/core/src/service.rs          App: one job slot (Mutex<Option<Job>>), claims the existing Busy, calls the port
crates/library/src/unpack.rs        readers: list(), extract(&Control), copy_limited(); feature "rar"
crates/library/src/archive/plan.rs  PURE: no I/O: space_verdict, unpack_text, split/nested/console tests, first_guess
crates/library/src/archive/decide.rs PURE: game_root, rank_programs, decide, propose_name (detect injected)
crates/library/src/archive/staging.rs Staging dir + marker + lock + sweep + retire; FreeSpace trait + sysinfo impl
crates/library/src/adapters/wine_installer.rs  orchestration only: prepare, resolve, install from staging; install_into takes a PlaceSource
```

Reasons: the pure files are testable with numbers and fake probes (the project's pattern: fakes behind ports); `wine_installer.rs` is already 5283 lines, so the new logic goes in new files and only the glue goes there (opinion). `core` stays free of I/O (`architecture.rs` test); the types in core are plain data.

## 2. Data flow

```
Choose (picker / path)            UI: routeFor(path) -> exe/msi/iso: today's flow; zip/7z/rar: archive flow
  |
  | inspect_pc_archive(file)             ~ <2 s, no events, writes nothing
  |   list entries+sizes (no unpack) -> plan.rs: split? protected? nested-only? console? no program? name proposal
  |   name_in_use? (REQ-17) -> free space check (REQ-30) -> ArchivePlan {long_wait, space, name, counts}
  v
Choose (shows size, "long" text) -> person presses Continue
  |
  | unpack_pc_archive(file, name)        LONG (minutes), emits pc-archive-progress, cancellable
  |   claim job slot -> Staging::create(.arc-<job>/{marker.json, content/}) -> extract(&Control)
  |   -> link sweep -> decide.rs -> ArchiveOutcome
  v
 outcome: installer | game | disc | ask(choices<=5)  (Ok)         or  Err(ArchiveIssue)  (staging already removed)
  |  ask -> resolve_pc_archive(job, choice)  (fast, re-runs decide with the choice) -> installer | game | disc
  v
Requirements step (one line: which outcome, which file) -> destination -> Install
  |
  | install_pc_archive(job, pick, profile)   LONG, existing pc-install-log events
  |   installer: install_game(file = staged installer)       (staging stays as drive I:)
  |   game:      place by RENAME into drive_c/Program Files (x86)/<name>, then rank_installed
  |   disc:      install_game(file = staged .iso)            (existing disc flow)
  |   always: staging removed when the command ends (success or failure)
  v
Summary (archive path and size, line of REQ-46)
```

Nothing outside `<data>/native/pc/.arc-<job>` is written before `install_pc_archive` (REQ-WIZA-12).

## 3. The four points of spec section 5, and the rest of the technical questions

### 3.1 Stop signal and progress for `extract`, and the rar/7z readers (point 1)

New (in `unpack.rs`, library-internal API; the library import keeps the old call through a wrapper):

```rust
pub struct Control<'a> {
    pub cancel: &'a AtomicBool,                 // checked every chunk
    pub progress: &'a (dyn Fn(&Progress) + Sync),
    pub declared_total: Option<u64>,            // from the list; None when unknown
    pub margin: u64,                            // REQ-33: written may exceed declared_total by at most this
}
pub struct Progress { pub files_done: u64, pub files_total: u64, pub bytes_done: u64, pub bytes_total: Option<u64> }
pub fn extract_with(archive: &Path, dest: &Path, ctl: &Control) -> Result<Extracted, ExtractError>;
pub fn extract(archive: &Path, dest: &Path) -> Result<(), String>;   // wrapper: no cancel, no progress, no limits; same text errors as today
```

One function does the copying for all three formats: `copy_limited<R: Read, W: Write>(r, w, entry_declared, &mut Counters, &Control) -> Result<u64, ExtractError>`: 1 MiB buffer, checks `cancel` per chunk, counts bytes, fails when an entry writes more than it declared or the total passes `declared_total + margin`, maps a write error to `DiskFull` (`ErrorKind::StorageFull`, and raw OS error 28 / 112), calls `progress` through a pure throttle (`should_emit(last_emit, bytes_since, now)`: at most every 250 ms, forced at 100 MB or 2 s, always at the end; a fake clock tests it). Being generic over `Read`/`Write` it is tested with a failing writer and a reader that lies, without a disk.

| Format | How the loop is driven | Stop granularity |
|---|---|---|
| zip | `ZipArchive::by_index`, `enclosed_name`, our `copy_limited` (as today but with the loop above) | one 1 MiB chunk |
| 7z | `sevenz_rust2::decompress_file_with_extract_fn` (read: gives `&ArchiveEntry`, `&mut dyn Read`, the already `safe_join`ed path; `safe_join` rejects `..`, root, prefix and treats `\` as a separator, read in `util/decompress.rs`). Our closure writes the entry with `copy_limited`; returning `Err` stops the whole run | one chunk (a solid block is decoded as the reader is pulled) |
| rar | `unrar` `read_header` loop as today, plus `cancel` checked between entries, `entry().unpacked_size` for the byte totals. `extract_with_base` writes the whole entry itself and the crate exposes no callback (read: `RARSetCallback` is used inside the crate only) | **one entry**: a 10 GB single rar entry cannot be stopped inside |

The rar limit is the one place REQ-WIZA-41 ("within 5 seconds for an archive of any size") cannot be met with the public API (read). Options: (A) accept and say it ("Cancelling… finishing the current file"); (B) call `unrar_sys::RARSetCallback` ourselves (returning -1 from `UCM_PROCESSDATA` aborts; unsafe FFI in the library, about 60 lines, not tried); (C) run rar extraction in a child process that can be killed (new binary, no). Recommendation: A for this version, B as a follow-up if a real rar game needs it (opinion; most game repacks seen are zip/7z). This is a deviation from a Must, so it goes to the PM/BA (section 12). Also not controllable from outside: 7z LZMA dictionary and rar solid dictionary memory (3.9).

### 3.2 `inspect` and the question (point 2): events, and a question answered by returning

Decision: do not make `inspect_pc_installer` long. Split by cost:

1. `inspect_pc_archive(file)`: short, synchronous from the UI's view (runs on the blocking pool), no events. Reads only the list. Budget below.
2. `unpack_pc_archive(file, name)`: long, progress by **Tauri event** `pc-archive-progress`.
3. The one question is the **return value** of (2): `ArchiveOutcome::Ask { job, choices }`. The staging stays on disk under the job id; the UI answers with `resolve_pc_archive(job, choice)` (a second, short call). No thread waits for an answer, so there is no channel to deadlock, nothing to time out, and closing the window at the question is the same as at any other idle moment.

Events versus polling: events. The repo already uses events for every progress (`core-progress`, `update-progress {done,total}`, `pc-install-log`, `native-install-log`, `covers-updated`; read), the Rust side throttles to at most 4 per second, and polling would need a job table and a timer for no benefit. One cheap query `pc_archive_status() -> Option<{job, phase, progress}>` exists so a reloaded page can re-attach (Should; opinion: useful in dev reloads and after a webview crash).

Alternatives rejected (also in ADR-004): (B) one long `inspect` that emits a "question" event and blocks on a channel until an `answer` command arrives: deadlock and leak risk if the page never answers; (C) polling.

### 3.3 Free-space reading (point 3)

Verified in the local registry (`sysinfo-0.33.1`, no network): `Cargo.toml` has `disk` as a feature; on Unix it adds no dependency (its list is only `windows/*` features), `Disks`, `Disk::available_space()`, `Disk::mount_point()`, `Disk::name()` exist, `DiskRefreshKind::nothing().with_storage()` and `Disks::new_with_refreshed_list_specifics(kind)` exist (read). The workspace has `sysinfo = { version = "0.33", default-features = false, features = ["system"] }` in `crates/library/Cargo.toml`.

| Option | Pros | Cons |
|---|---|---|
| A. sysinfo `disk` feature | no new crate, no `unsafe`, one code path on macOS, Linux, Windows | lists every mount (a stuck network mount can slow the call; opinion); we must pick the mount ourselves (longest prefix of the canonical path; macOS has `/` and `/System/Volumes/Data` for firmlinked folders; APFS volumes of one container share free space, so either answer is the container's free space; opinion, not run) |
| B. `libc::statvfs` on the path (Unix) + `GetDiskFreeSpaceExW` on Windows | exact, one syscall, no mount list | direct `libc` dependency with `unsafe`; Windows needs `windows-sys` features (new); two code paths |
| C. `fs4` or `fs2` | tiny | not in the local registry (not verified), new crate |

Recommendation: A. Interface so that the choice is replaceable and testable:

```rust
pub trait FreeSpace { fn free_on(&self, path: &Path) -> Option<(u64 /*bytes*/, String /*volume name*/)>; }
```
`SysinfoFreeSpace` implements it with the pure helper `volume_of(canonical_path, &[(mount, name, avail)]) -> Option<..>` (longest-prefix; unit-tested with a list). When it returns `None` the check says "could not read the free space" and does **not** block (honest, as REQ-WIZA-32 does for sizes). The Engineer measures the call on the dev Mac (budget 100 ms, section 8). Dependency note: a feature of an existing dependency, no new crate, no new licence; recorded in ADR-004 for the stakeholder, as ZIP-ZSTD was.

### 3.4 Staging, marker, lock, start-up sweep (point 4)

Layout, under `<data>/native/pc/` (the parent of the games' folders, same volume as `<data>/native/pc/<id>`):

```
.arc-<job>/            job = 16 hex chars (std RandomState hash of time+counter; no new crate)
  marker.json          {"v":1,"job":"<job>","started":<unix secs>,"archive":"<path>","app":"<version>"}
  content/             the extracted tree (the archive cannot collide with the marker)
```
The marker is written first, then extraction starts. `.iso-<id>` stays as it is (no marker; legacy).

Lock: at start-up the app opens `<data>/native/pc/.staging.lock` and takes `File::try_lock()` (std, stable since Rust 1.89; toolchain here is 1.100; read from my knowledge of the std release notes, not re-verified in std source) and keeps the handle for the process lifetime (field of `Shell`/`App`). The OS releases it when the process dies, on all three platforms. "The process that created the folder is no longer running" (REQ-WIZA-43) is therefore decided by the lock, not by a pid (pids are reused; a second app instance would otherwise delete the first one's live staging; the app has no single-instance plugin, read in `main.rs`). If `try_lock` fails (another instance is alive), this instance does not sweep and does not stage.

Sweep (`staging::sweep(pc_dir) -> Swept {removed, bytes}`), run once on a background thread started from `setup` in `main.rs` after the lock is taken (it never delays the window; budget: no UI effect; takes as long as the delete). Rules, in order, all enforced by tests on a temp dir:
1. Only direct children of `pc_dir` are considered (`read_dir` of that one folder). Never `canonicalize`, never follow a link: each child is tested with `symlink_metadata` and must be a real directory (a symlink named `.arc-x` is ignored and logged).
2. `.arc-<16 hex>`: removed if `marker.json` parses, `v == 1` and `job` equals the folder's suffix; or if the folder is empty (crash between `mkdir` and the marker). Otherwise left and logged (not ours).
3. `.iso-<anything>` and `.del-<16 hex>`: removed (the lock proves no live owner).
4. Deletion is `std::fs::remove_dir_all`, which unlinks a symlink instead of following it (std since 1.58, read from the release notes; a test with a link inside the staging folder checks the target survives).
5. One log line only when something was removed, with the freed size (sum of file lengths before removal, no symlink follow). Nothing else.

Instant cancel (A9, my extension): deleting 18773 files may take longer than the 5 s of REQ-WIZA-41. `retire(staging) -> PathBuf` renames `.arc-<job>` to `.del-<job>` (one atomic rename on the same volume) and the caller deletes it on a thread; the sweep also takes `.del-*` if the app dies meanwhile. After a cancel there is then no `.arc-*` path at once. Failures (not cancel) delete synchronously (`remove_now`) so "listing equal to before" (REQ-WIZA-42) is true when the message appears; the user is waiting for the message anyway. Whether the rename trick is needed on APFS is not measured: it is cheap, so it is built in; if the Engineer measures a synchronous delete below 2 s on the real archive, `.del-` can be dropped (decision rule, not a requirement).

Never deleted: the original archive (REQ-45: no code path takes the archive path as a delete target; the marker's `archive` field is information only); anything outside `pc_dir`; `<id>` game folders (see "leftover of a crashed install" in 12).

### 3.5 Stage then move, one volume, peak disk (Q-01)

- Staging and the game's folder are both under `<data>/native/pc/`: same filesystem unless something is mounted inside (not expected). The check is real, not assumed: `same_volume(a, b)` compares `MetadataExt::dev()` on Unix (cfg; on Windows it returns true because `install_game` refuses there) before extraction (staging root vs `pc_dir`) and again right before the rename (`content/<root>` vs the destination's parent).
- The move is `std::fs::rename(content/<root>, drive_c/Program Files (x86)/<folder>)` after the prefix exists (the Domain-expert's order: clone prefix, then rename in, then `rank_installed`). A plain rename, not a symlink (read in the report: some games call `GetFinalPathName`).
- REQ-WIZA-57 ("staging beside the library"): staging is created under `pc_dir`, the parent of every game folder, so it is on the destination's volume by construction. The real check is made **before** extraction from the nearest existing ancestor of the destination, through a seam `trait Volumes { fn device(&self, p: &Path) -> Option<u64> }` (real: `MetadataExt::dev()`; fake: a table). If the devices differ (a symlinked or mounted data folder), staging is placed on the destination ancestor's side, the person is told in one line (`moved_staging: true` in the plan) and nothing is copied. If a `rename` still returns `CrossesDevices`, the result is `ArchiveIssue::CannotMove`, staging is removed, and **no silent copy** is made (a copy above the 2 GB threshold is never done without saying so; a copy with a doubled space check is a possible later item, opinion: not reachable in practice, so not built). The criterion "no copy function called before the message" is tested with a recording fake of the place step.
- Peak disk on top of the archive: BlazBlue about 17.6 GB (staging) + the Wine prefix. The prefix is a copy-on-write clone on APFS (code comment, read) and a real copy of the engine template elsewhere (about 0.5 to 1 GB, opinion, not measured). The margin of Q-02 (the larger of 5 % and 500 MB) covers the clone case, not the non-APFS case; I propose no change, and say so in the risks. Case (a) installer: peak is staged data plus what the installer writes: REQ-WIZA-35's warning (`free_after_unpack < unpacked`) applies. Case disc (iii): the `.iso` is unpacked (N) and then the existing disc flow copies its files into `.iso-<id>` (about N again): peak about 2N; the same REQ-WIZA-35 warning rule is used for it (rev-3 A2).

### 3.6 Unpack at choice, names-only first check (Q-12)

Kept as decided (A). My answer to the BA's invitation ("if B is simpler, say so"): B is not simpler once the one question and the five outcomes exist, because Install would then have to be able to stop and ask. A needs the three short calls of 3.2 and no new state in the install step. The names-only pass (`plan.rs::first_guess(names)`) catches: split names, protected, no program and no `.iso` (rev-3 A2), nested-only, too many entries, name in use, not enough space. It cannot catch: helper-only archives and ambiguity (those need real files) and an installer that is really a game (needs `detect`).

### 3.7 Password, nested, split, unsafe paths, links

- **Protected** (REQ-51): zip: `entry.encrypted()` (read: exists in `read/zipfile.rs`) at list time, on any entry; 7z: `ArchiveReader::new(.., Password::empty())` followed by reading: `Error::PasswordRequired`/`MaybeBadPassword` exist (read in `error.rs`); header-encrypted 7z fails at open: map the same way; rar: `FileHeader::is_encrypted()` at listing, and `MissingPassword`/`BadPassword` codes (read). All three map to `ArchiveIssue::Protected{format}`. Header-level detection for 7z/rar beyond these errors is **not verified**; fixtures: zip automatic (hand-made `raw_zip` with the encryption flag bit), 7z and rar by hand (as the spec says).
- **Nested** (REQ-52): pure `plan.rs::is_nested_only(names)`: no program, no `.iso`, and at least one archive extension. A game folder with a side `extras.zip` is not nested (it has a program).
- **Split** (REQ-53): pure `split_kind(file_name)` over `.part1.rar`/`.part01.rar`, `.7z.001`, `.z01`, plus the scene `.r00` and `.001`-style names (rev-3 A2: the Domain-expert says scene releases come as split rar); also `unrar::Archive::is_multipart()` / `volume_info()` for names that hide it (read: exist). Checked before opening anything.
- **Unsafe names**: zip `enclosed_name` (as today), 7z `safe_join` (read), rar `is_safe` (as today). Additionally one **write guard** for all formats: `ensure_parent(dest_root, rel)` creates directories component by component and refuses any existing component that is a symlink (`symlink_metadata`), caches the last verified parent (about 100k `lstat` for BlazBlue, below one second; opinion); files are opened with `create_new(true)` so an existing path, including a symlink, is never written through.
- **Links**: no link is ever created. zip: `is_symlink()` or unix mode `S_IFLNK` entries are skipped and counted; 7z: the crate has no symlink handling at all (ADR-003 note, and the default function writes a regular file); we skip entries whose attribute word carries the unix `S_IFLNK` in its high half (**opinion**, from the 7z format; needs a fixture); rar: `file_attr` check (**not verified**; the crate may or may not create links). Defence in depth for every format: after extraction a `walkdir` pass with `follow_links(false)` removes any symlink found and counts it. A test plants a link in a staging tree and checks the target survives.
- **Case collision / duplicates** (rev-3 A7): `create_new` fails on the second entry whose name differs only in case on a case-insensitive volume: `ArchiveIssue::NameCollision{name}`, not an overwrite.
- **Entry cap** (my proposal, opinion): more than 500 000 entries is refused (`TooManyEntries`) so the list in memory and the inode use stay bounded; BlazBlue has 18 773.

### 3.8 rar and LIC-UNRAR: one switch

A Cargo feature `rar` on `vuretro-library` (default on). `#[cfg(feature = "rar")]` wraps `rar_names`, `rar_extract` and the `unrar` import; `unpack::SUPPORTED: &[&str]` is built from `cfg!`. `PcOptions` (the existing `pc_options` command, normalised in `pcwizard.js`) gains `archive_formats: ["zip","7z","rar"]`; the picker filter is built from it, so turning rar off is the Cargo feature alone, nothing in the UI. With the feature off a `.rar` path gives `ArchiveIssue::UnsupportedFormat{format:"rar"}`. Note: the library import also uses rar today, so the feature also turns that off (one switch, one behaviour; say so in the release notes). The check of the licence itself (LIC-UNRAR) stays a separate row; what I have read is the vendored `unrar_sys-0.5.8/vendor/unrar/license.txt` quoted in ADR-003 (decompression-only use allowed, keep the paragraph in the licence text or documentation if modified source is distributed, the text must not be used to re-create RAR compression); this is not legal advice and it does not close LIC-UNRAR.

### 3.9 Memory behaviour for 17 GB and 18 773 entries

- Lists: zip central directory 18 773 entries is about 4 MB in `ZipArchive`; our `Vec<Entry{rel,size}>` about 3 MB (opinion, not measured). It never goes through IPC: the plan carries counts and at most 5 choices.
- Extraction is streaming: one 1 MiB buffer plus the decoder. zstd decoding window: the C library's default maximum window is 128 MiB (my knowledge; the crate's default; not verified here), repacks normally use far less. Budget for zip: peak resident memory added by the unpack no more than 256 MB.
- 7z (LZMA/LZMA2 dictionary, set by the archive) and rar (solid dictionary) memory is chosen by the archive, not by us (ADR-003 flags up to about 1.5 GB for 7z). The design does not claim a bound for them. Cheap mitigation proposed, to be verified by the Engineer: refuse a 7z whose dictionary exceeds half of the available RAM with the plain sentence "This archive needs more memory than this computer has" if the reader exposes the dictionary size before decoding (not verified that it does).
- No whole file is ever held in memory; `detect` reads 16 MB at most per candidate (3.3 of the decide rules limits candidates to 8, so at most 128 MB read, one at a time).

### 3.10 Error taxonomy (what the Designer's strings map to)

One serde enum `ArchiveIssue`, `#[serde(tag = "kind", rename_all = "snake_case")]`, returned as the `Err` of the commands (the invoke rejection is the JSON object, not a string; `api.js` and the wizard use `issueText(e)`; the existing `String(e)` pattern in the wizard must not be used for these, because it would show `[object Object]`). `cancelled` is not shown as an error. `Display` gives the English sentence for logs and for the library-import wrapper, so a string error still exists for old callers.

| kind | params | REQ | ends as |
|---|---|---|---|
| `not_readable` | format | 04 | stays on Choose; nothing written |
| `protected` | format | 51 | same |
| `split` | | 53 | same |
| `nested` | | 52 | same |
| `no_windows_program` | console_hint: bool | 11 | same (rev-3 A2: only when no program, no `.iso`) |
| `name_in_use` | name | 17 | same, before space check |
| `not_enough_space` | needed, free, volume | 30 | same; nothing created |
| `too_many_entries` | count | proposal | same |
| `unsupported_format` | format | 3.8 | same |
| `no_game_program` | only_helpers: bool | 16 | staging removed, back to Choose |
| `unsupported_disc` | ext | rev-3 A2 | same |
| `larger_than_declared` | | 33 | staging removed |
| `disk_full` | | 34 | staging removed |
| `unsafe_name` | name | 54 | staging removed |
| `name_collision` | name | rev-3 A7 | staging removed |
| `corrupt` | detail | 42 | staging removed |
| `cannot_move` | | 3.5 | staging removed |
| `busy` | | | another job holds the slot |
| `cancelled` | | 41 | staging retired; the wizard just returns |
| `io` | detail | 42 | staging removed; detail only in the log, not in the person's sentence |

The "size could not be read" (REQ-32) and the case (a)/(iii) space warning (REQ-35) are not errors: they are fields of `ArchivePlan` (`size_assumed: bool`, `space.warn_after_unpack: Option<{unpacked, free_after}>`).

## 4. Pure logic (the testable core)

### 4.1 `plan.rs`

- `space_verdict(needed_sizes_sum, free, margin_rule) -> Verdict` with `margin = max(sum/20, 500 MB)` (Q-02 A); boundary: equal to needed + margin passes; zero-size entries pass; empty list is not a space matter (REQ-11).
- `assumed_size(archive_len) = archive_len * 3` flagged `size_assumed` (Q-02 A; the factor remains a hypothesis).
- `unpack_text(bytes) -> String`: below 2 GB `"Unpacking the game's files"`; at or above `"Unpacking the game's files (about N GB). This can take a long time."`, N rounded, one decimal under 10 GB; never "minute". The threshold is one constant, and `ArchivePlan.long_wait: bool` is computed in Rust so the UI repeats no number.
- `split_kind`, `is_nested_only`, `console_hint(names)`, `first_guess(entries) -> Guess`.
- `fn warn_after_unpack(unpacked, free_after) -> bool` (REQ-35).

### 4.2 `decide.rs`: `game_root` and the staged decision (rev-3 A1)

Inputs are plain data: `Vec<File{ rel: String, size: u64 }>` (files only; directories are implied) and an injected probe `&dyn Fn(&str) -> Kind` for `installer_kind::detect` (fake in tests). Nothing in this file opens, reads or executes a file by name; the real probe is only given names that pass `looks_like_installer` and that are not in the never-read list (A6).

`game_root(files)`: ignore loose root files whose extension is in `IGNORED = [url, txt, nfo, diz, bat, cmd, sfv, md5, jpg, jpeg, png, lnk, vbs, ps1]` (they are neither read nor copied); root-level directories that are scene or redistributable folders (the `NEVER_PROGRAM_FOLDERS` list below) are ignored for this choice too, so `Crack/` or `Redist/` beside the game folder does not stop the descent (and is not moved); if exactly one directory remains at the root, descend into it (repeat while a single directory remains and no program is at that level, at most 3 levels); otherwise the root is the archive root. When the root is the archive root itself, the ignored loose files and ignored scene folders are removed from staging before the move (`prune_ignored`: `remove_file` / `remove_dir_all` by name, never opened), so they are not carried into the game (REQ-WIZA-18). Used by both the wizard flow and `unpack_into_game` (step 1b), so the same archive gives the same game folder in both places. For BlazBlue it gives `BlazBlue Centralfiction/`.

`decide(files, game_name, probe) -> Decision`, in this order (Domain-expert section 4, with its guards):
1. **Disc**: an `.iso` at depth 0..=2, and no program outside crack-like folders: `Disc{rel}`. `.bin`/`.cue`/`.mdf`/`.mds`/`.chd` only: `Nothing(UnsupportedDisc)`.
2. **Installed markers** in one folder (`unins000.*`, `goggame-*.info`, `goglog.ini`, `steam_emu.ini`, `steam_appid.txt`, `*.rne`): that folder is an installed game: skip to step 4 with that folder as root (a marker is a hint for ranking, never a promise that it runs: Steam rips without an emulator need Steam; no user-facing promise).
3. **Installer**: candidates are exes with `looks_like_installer` (stem has `setup`/`install`, or it sits at depth 0..=1 beside `.bin`/`.dat` payload siblings, or it is the only program at the top) plus every `.msi`; at most 8 are probed. An installer is an exe whose probe is not `Unknown`, **and** the guard holds (a name that says setup/install, or payload siblings, or the only program at the top), or an `.msi`. `unins000.exe` beside a bigger program is never an installer.
4. **Game**: programs = `.exe` files not under `NEVER_PROGRAM_FOLDERS` (crack, fix, update, patch, codex, skidrow, plaza, reloaded, hi2u, onlinefix, redist families, `Common Files`, `Installer`, `InstallShield*`; matched on any path component, case-insensitive; `Support` is not in the list, rev-3 A4) and not a helper (`is_helper`, extended list). At least one program, and the folder it sits in (or the game root) holds at least two other items outside the ignored extensions (the test of `is_preinstalled`, but counted after ignoring `.url`/`.txt`/`.bat`): `Game{root, ranked}`.
5. **Ask** (Q-04 option A as amended): `Installer` and `Game` both present; or two or more installers; or two or more non-demoted programs where the name match does not single out exactly one (a case where "biggest" would decide counts as ambiguous, REQ-WIZA-14 item 3). Demoted programs (launcher family) do not count as candidates when at least one non-demoted program exists. At most 5 choices, likeliest first, one `preselected`, "None of these" is the UI's.
6. Otherwise `Nothing(OnlyHelpers)` when helpers exist, else `Nothing(NoProgram)`.

`rank_programs(programs, game_name) -> Vec<Ranked>`: groups 0 name-like (after removing launcher words from the program name before the comparison, so `FooLauncher.exe` is not rescued), 1 other programs, 2 demoted (stem contains `launcher`, `launch`, `bootstrap`, `updater`, `patcher`, `autorun`, `config`, `settings`, `options`, `crash`, `report`), 3 helpers; inside a group depth 0..=2 first, then size descending, then the name (the existing deterministic tie-break). It is the same function the existing `rank_installed` now calls (the before/after map is turned into the program list; the existing tests stay), so installers and archives rank alike (one rule, not two). The extended helper names (A4) are added to `is_helper`; this changes the existing install path for the better but it is a behaviour change there: the Engineer keeps one test per added name.
**Not built until a real game proves it** (REQ-WIZA-14 item 4): preferring the UE root stub over `*-Win64-Shipping.exe`. **Built behind the step 0 results**: (i) the PE `ProductName` signal: for candidates whose file name does not match, `ProductName`/`FileDescription` from the PE version resource (at most 8 candidates, no whole-file read) is compared with the game's name in group 0. `PeInfo` has no such field today (read: only `is_64bit`, `imports`, `sections`, and `read` loads up to 96 MB), so `pe_info` gets a separate small reader; spike E0a decides if it is cheap and reliable, else the signal is dropped and an acronym exe falls to the ask path. (ii) 32/64-bit pairs (`Game.exe` / `Game64.exe`): `rank_programs` takes `caps: PrefixCaps { runs32, runs64 }` and a header-only `is_64bit` probe; once E0b answers: both run, prefer the 64-bit one of a pair; only one runs, demote the other. Until then `caps` defaults to both and the pair rule is off. With one program (BlazBlue) the ranking is trivial and the outcome is `Game` without a question.

### 4.3 `has_game_program(folder)` (REQ-WIZA-70)

Pure over a file list; used (a) by `decide` and (b) by `install_into` before `copy_tree` in the folder branch, so the existing "picked exe from a folder" branch gets the early check, the new message `ArchiveIssue`-independent (a plain `String` error with the REQ-70 text) and no copy. REQ-71's copy-branch message replaces `rank_installed`'s text only when the caller says the branch is copy/place (a parameter `Branch::{Installer, Folder}`; the installer text stays for the installer branch). REQ-72: an `.msi` never takes the folder branch (`preinstalled` forced false for `.msi`).

### 4.4 `propose_name(top_folder, archive_stem) -> String` (rev-3 A5)

Top folder first; unhelpful folders (`game`, `files`, `setup`, `install`, a bare release-group name) fall back to the archive stem with `.` and `_` turned to spaces and tails removed (`-AnkerGames`, `-unpackgames[.com]`, `-GOG`, `-GOG-Rip`, `-FitGirl`, `[FitGirl Repack]`, `-Repack`, `-ElAmigos`, `-Portable`, `vN.N.N`, `Build N`, `www.site.tld`); trailing dot/space dropped; never empty (falls back to `Game`). The existing `entry_name` still validates characters at install time.

## 5. Placing the game, install paths

### 5.1 `install_into` gets an explicit source

Today `install_into(file, ...)` derives `source = file.parent()` and the folder branch copies it. Replace the pair `(file, preinstalled)` by

```rust
enum PlaceSource {
    Installer { file: PathBuf },                    // as today
    Folder { root: PathBuf, program: PathBuf, mode: Place },   // Place::Copy (picked folder, original stays) | Place::Move (staging)
}
```
`Copy` keeps `copy_tree` (and gains a symlink guard: a link loop would recurse forever, read in `copy_tree`: `is_dir()` follows links; to be fixed in step 2 as part of REQ-70, see 12). `Move` does the rename of 3.5. The selected program path is relative to `root`; `rank_installed` runs on the placed tree.

### 5.2 Disc and installer outcomes

`install_game(file = staged .iso or staged installer, ...)` is reused unchanged except that the caller (`install_pc_archive`) owns the staging and removes it in a `finally`-style block on every path. The installer's folder becomes drive `I:` exactly as today.

### 5.3 Base runtimes for a game that came installed (REQ-WIZA-58, Q-14 A)

Read: the one mark that controls it is `nobase`. `install_into` builds `marks = ["installed", "nobase"]` (line 2957); `pending_base_verbs` returns nothing when `nobase` is present, else `BASE_VERBS = ["corefonts", "vcrun2015"]` minus the verbs already marked `winetricks:<verb>`; `apply_winetricks` runs them through winetricks (fetched with a checked SHA-256 when the machine has none), **best effort**: a failing verb logs "`<verb>` was not installed, going on without it" and the game is still added; an unfetchable winetricks logs one line and goes on. `apply_profile` (called at the end of `install_into`, line 1955) already calls `apply_winetricks`, and the same function runs again when the game is prepared at launch (line 1758), so a verb that failed (not marked) is retried the next time the game starts or its settings are saved. That is the retry REQ-58 asks for, with no new code.

So the opt-in is clean and one line: a pure `base_marks(source: &PlaceSource) -> Vec<String>` returns `["installed"]` for `PlaceSource::Folder` and `["installed","nobase"]` for `PlaceSource::Installer` (and the disc flow, whose installer brings its own). The REQ-58 test reads `base_marks` (answer to the Tester's question: the mark is **`nobase`**; absent means the base runtimes run) and a fake winetricks runner checks the verbs and the failure path. One addition: before the first verb `apply_winetricks` logs once "Adding the Windows runtimes the game needs" (the text of REQ-58), through the existing `pc-install-log` event, so no new IPC. A failed verb leaves the game's folder untouched; a verb killed midway by Cancel could leave a damaged prefix (not verified), and a cancel already removes the whole `<id>` folder.

Scope note for the PM: the existing branch "a game that is there already, picked from a folder" is the same `PlaceSource::Folder` code, so it also stops skipping the runtimes. REQ-58 says "case (b)"; I treat both as one rule (one code path, one behaviour). If the stakeholder wants the picked-folder branch unchanged, `base_marks` takes `Place::Move` only (one line, but two behaviours for the same kind of game; opinion: not recommended). Cost: a slower first add and a download (Q-14 A). Whether BBCF needs them is decided by the hand run with and without; the design makes the switch one mark.

## 6. IPC contract

New, additive; no existing command changes its arguments or reply.

| Command (Tauri) | Args | Returns | Notes |
|---|---|---|---|
| `inspect_pc_archive` | `file: String` | `ArchivePlan` | blocking pool; Err `ArchiveIssue` |
| `unpack_pc_archive` | `file`, `name` | `ArchiveOutcome` | long; claims the job slot and `Busy`; events below |
| `resolve_pc_archive` | `job`, `choice: String` (a `rel` from `choices`) | `ArchiveOutcome` (never `ask`) | short; `choice` is validated against the stored choices, never used as a path directly |
| `discard_pc_archive` | `job` | `()` | idempotent |
| `cancel_pc_archive` | | `()` | sets the cancel flag of the current job; no argument (one job at a time) |
| `install_pc_archive` | `job`, `pick: String` (rel of the chosen installer/program/iso), `profile: PcProfile` | `PcInstalled` | long; existing `pc-install-log` events; always discards the staging at the end |
| `pc_archive_status` | | `Option<ArchiveStatus>` | Should |
| (extended) `pc_options` | | adds `archive_formats: [..]` | normalised in `normalizeOptions` |

Event `pc-archive-progress`, payload `{ job, phase: "unpacking"|"checking" (rev 11c: no "moving"; `job` is null during "unpacking", see 11c-1), files_done, files_total, bytes_done, bytes_total|null }`, at most 4 per second, the last one at the end of a phase. Close guard: `main.rs` handles `CloseRequested`; if `App::archive_job_running()` it calls `prevent_close`, emits `pc-archive-close-asked`, and the page shows the question of REQ-44; "Quit" calls `cancel_pc_archive` and then closes (the sweep does the rest if the app ends before the background delete).

Types (`core/pcprofile.rs`, serde, snake_case):
```text
ArchivePlan   { file, format, name, entries, unpacked_bytes, size_assumed, long_wait,
                space { needed, free: Option<u64>, volume: Option<String>, warn_after_unpack: Option<{unpacked, free_after}> },
                first_guess: "usable" }
ArchiveOutcome = { kind:"installer", job, rel, info: PcInstallerInfo }   // info = inspect_installer of the staged file
               | { kind:"game",      job, root_rel, program_rel, name }
               | { kind:"disc",      job, rel, info: PcInstallerInfo }   // REQ-WIZA-19: the staged .iso, as if the person had chosen it
               | { kind:"ask",       job, choices:[{rel, what:"installer"|"program"|"disc", preselected}] }   // at most 5
```
Stored formats: none change (`PcProfile`, `.pcgame` entries untouched). New on-disk: `marker.json` v1 and `.staging.lock`; both are temporary, deleted with the staging; the `v` field gives future readers a rule (an unknown `v` is left alone by the sweep and logged). Contract changes = ADR-004.

Frontend: `pcarchive.js` (pure): `routeFor(path)`, `archiveReducer(state, event)` with phases `idle | listing | confirm | unpacking | asking | placed | failed`, `progressText({bytes_done, bytes_total, files_done})` ("X GB of N GB" only when `bytes_total` is a number; no `%`, no "almost", REQ-23), `issueText(issue)` (the Designer's strings keyed by `kind`). `chooseInstaller()` in the component becomes a thin caller. `mock.js` gets the same commands so `npm run build` and the browser demo work.

## 7. Cancel semantics and atomicity

| When | Action | Result |
|---|---|---|
| listing | the page ignores the reply (the call is short); nothing written | library unchanged |
| unpacking | `cancel_pc_archive` sets the flag; `copy_limited` returns `Cancelled` within one chunk (rar: after the current entry); the job `retire`s the staging and deletes it on a thread | `extract` returns in well under 5 s; no `.arc-*` path; library unchanged |
| asking / confirm / summary before Install | `discard_pc_archive` | staging removed |
| installing (installer) | existing `cancel_pc_install` (ends the Wine processes); `install_game` already removes `<id>` and its entry; `install_pc_archive` removes the staging | as today |
| moving | the rename is atomic and instantaneous; the flag is checked before it, not during | before: nothing moved; after: the normal failure cleanup applies |
| any failure | `remove_now(staging)`, then `<id>` and the `.pcgame` file if made (existing code) | listing of `<data>/native/` equals the one before |
| crash / kill | nothing can run | the sweep at the next start |

The archive file is never opened for writing and never named in a delete (REQ-45); a test compares size and modified time.

## 8. Performance budget (numbers and how they are measured)

All figures are targets proposed by the TA (opinion: no run yet) to be measured by the Engineer's step reports and the Tester's hand check on a real Mac; "not measured" must be said where it holds.

| Item | Budget | How measured |
|---|---|---|
| `inspect_pc_archive` on the 18 773-entry zip | under 2 s; UI never blocked (blocking pool) | timestamps in the log around the call on the real archive; a unit test on a generated 20 000-entry zip asserts under 2 s on the CI machine (generous, as a smoke check) |
| free-space call | under 100 ms | `Instant` around `free_on` in a test run on the dev Mac |
| unpack of 17.6 GB on an internal SSD | not slower than the disk allows; target at least 150 MB/s sustained (about 2 min of writing, plus decode) | wall clock from the first to the last progress event on the real archive; reported with the machine and disk |
| progress events | at most 4 per second; the UI thread does no work per event beyond one state assignment | counted in a unit test of the throttle with a fake clock |
| cancel latency | contract (REQ-WIZA-41): `Cancelled` returned and no `.arc-*` path within 5 s for zip/7z. Measured in 3a: 27 ms (zip), 64 ms (7z) for 100 of 2000 entries; 1 s is only a tighter engineering target, not a requirement | a 2000-entry fixture in a test (REQ-41); and by hand at about half of the real archive |
| rar cancel | after the current entry (not bounded) | stated, not hidden |
| memory added by a zip unpack | at most 256 MB resident (flat while unpacking) | `/usr/bin/time -l` (maximum resident set size) or Activity Monitor on the real archive; "flat" = no growth after the first minute |
| sweep at start | off the UI thread; no effect on the time to the first window | the sweep runs on its own thread; the Tester checks the window appears while a 17 GB leftover is being deleted (hand) |
| 60 fps UI beside a running emulator | an unpack job and an emulator at once are not designed for; the wizard is modal | not measured; the extraction thread is one thread, the I/O is the cost |

## 9. Cross-platform notes

- The wizard flow only matters where `install_game` works (macOS; Linux too if Wine is used there; Windows refuses and is unchanged, spec section 2). The library crates must still **compile and test** on all three: `File::try_lock`, `symlink_metadata`, `StorageFull` and `sysinfo` disks are all cross-platform; `MetadataExt::dev()` is `cfg(unix)` with a `true` stub elsewhere; symlink tests are `#[cfg(unix)]`.
- Path comparisons for the sweep and the same-volume check use real paths from the data folder only; no case folding of paths on Linux (case-sensitive) vs macOS (usually insensitive): the collision test (A7) is meaningful only on a case-insensitive volume, so it is a hand check on macOS and a pure unit test of the detection function elsewhere.
- Ubuntu: volume names from sysinfo are device names (`/dev/sda2`), shown as such (the Designer's string says "on <volume name>"; for a device name it should not read oddly: note to the Designer through the PM).
- Windows build of zstd-sys remains the open item of ZIP-WIN-UBUNTU; this item adds no C code.

## 10. Test strategy

Principle: pure functions with numbers and fake probes; fixtures are built inside the tests (no checked-in game data); a real machine only for what a unit test cannot say.

Shared helper (moved from `unpack.rs` tests to a `#[cfg(test)] pub(crate) mod fixtures`): `zip_with` (deflate/stored via `ZipWriter`), `raw_zip` (any method, flags, and a declared size different from the content: extends the current helper for `lie.zip` and the encrypted flag), `add_symlink` (zip crate has it, read), 7z through the existing `compress` dev feature, a 2000-small-entry zip, a generated 20 000-entry zip. rar: no rar compressor exists in the toolchain, so a small checked-in `.rar` fixture is needed, made once by the stakeholder or the PM with the real tool and recorded with its source in the test comment (hand-writing RAR bytes is possible for a stored entry but not worth the risk, opinion); if absent, REQ-50 rar is a hand check and the Tester says so.

| REQ | Unit (fakes, no disk or temp dir) | Needs a real machine |
|---|---|---|
| 01, 02, 03 | `pcarchive.js` `routeFor`, picker filter from `archive_formats`, component text test | picker on screen |
| 04 | text file named `x.zip` -> `not_readable`, dir listing equal | |
| 10 | list returns sizes/count, nothing under `native/` (temp data dir) | list time on the 17 GB zip |
| 11 | `first_guess` on `rom.zip` / `empty.zip` names; `.iso` present is not "no program" (A2) | |
| 12 | during a fake-controlled unpack the only new path is `.arc-<job>` | |
| 13, 14, 15, 16 | `decide` with the fixtures of spec section 8 plus the BlazBlue-shaped one (4 root entries, one exe, `Digital Extras`, `steam_emu.ini`) and the fakes probe; ask list max 5 | outcome (b) on the real archive |
| 17 | `name_in_use` before space check (order asserted with a fake `FreeSpace` that records calls) | |
| 20, 21 | `unpack_text` table; component test of the step text | |
| 22, 23 | reducer test; text search for `%`/`almost` | clock on screen |
| 24 | throttle with a fake clock; `copy_limited` over a reader of known size: at least 3 reports, last equals total, never decreasing | |
| 30, 32, 35 | `space_verdict`, `assumed_size`, `warn_after_unpack` tables (17.6 vs 10.0; equality; zero entries) | message with the disk nearly full (hand) |
| 31 | `unpack_into_game` with a fake `FreeSpace`; `game.unpacking` and `game` absent after failure | |
| 33 | `copy_limited` with a lying reader; `lie.zip` | |
| 34 | `copy_limited` with a writer failing `StorageFull`; `classify_io` | a real full volume (hand, optional) |
| 40 | staging path parent equals `<id>` parent; `same_volume` true on a temp dir | different-volume case (hand, needs a second volume) |
| 41 | 2000-entry zip, flag set after 100 entries, returns `Cancelled` fast, `retire` leaves no `.arc-*`; rar between-entries test only if a rar fixture exists | cancel at about half of the real archive |
| 42 | one test per failure fixture: temp `native/` listing equal before/after | |
| 43 | sweep on a temp `pc_dir`: removes `.arc-<hex>` with marker, empty `.arc-`, `.iso-x`, `.del-<hex>`; leaves `mygame`, a folder named `.arc-notmine` with no marker and content, an unknown marker `v`; ignores a symlink named `.arc-x`; never leaves `pc_dir`; lock test: second `try_lock` fails while the first handle lives | close and reopen with a real leftover (hand) |
| 44 | `App::archive_job_running` and the close decision as a pure function | the dialog (hand) |
| 45 | archive size and mtime before/after success, cancel, each failure | |
| 46 | component text; search for no delete handler | |
| 50 | zip (deflate, stored, zstd mixed), 7z, rar equal trees | rar if no fixture |
| 51 | encrypted zip (flag bit) -> `protected` | 7z and rar by hand |
| 52, 53 | `is_nested_only`, `split_kind` tables, plus the crate's `is_multipart` | |
| 54 | `../evil.exe`, absolute path, backslash, a symlink entry in zip; planted link in a staging tree survives; write-guard test with a pre-made link directory | 7z and rar symlink behaviour (hand) |
| 60-62 | text searches | |
| 70, 71, 72 | `has_game_program` tables; the folder branch with a recording fake for `copy_tree`/place (zero calls); the two messages | |

Also: the never-read rule (A6): `decide` is given a probe that panics on a name ending `.bat`/`.cmd`/`.url`/`.lnk`/`.vbs`/`.ps1`; the BlazBlue-shaped fixture contains `Run Me!.bat`.

Real machine only (the Tester says "not run" when not done): the real 17.4 GB zip, end to end (outcome b, `BBCF.exe`, name, memory, peak disk against 3.5, cancel at half, close-and-reopen sweep, near-full-disk message, executable bit under Wine, the Wine run itself and Q-14), the unpackgames 7z (a second real layout; the Domain-expert asks for it), a real rar.

Checks per step (CD-006): `cargo fmt --all --check`, clippy and tests of `vuretro-library` and its dependents (`vuretro-core` for the types and port; the `src-tauri` workspace builds the commands, separately); UI steps: touched component tests and `npm run build`. The `src-tauri` command and close-guard code compiles in its own workspace and has no unit tests; its only logic is one `if`.

## 11. Delivery order (Q-11 B): separate Engineer steps, each with acceptance

**Sequencing superseded by section 11a (stakeholder, 2026-12-14: "theo khuyến nghị, ưu tiên bước 4"). The contents of the steps below stay valid; 11a says which parts go first, which wait, and what gap that opens.**

**Step 0: checks first, no product code kept** (the Engineer's spike notes go into the handoff; each has a pass/fail and a fallback; the PM or the Tester runs what needs a program started):
- E0a `pe_info` ProductName: can a small reader get `ProductName` / `FileDescription` from the PE version resource without reading the whole file (budget 50 ms per file on a 100 MB exe)? Test input: PE files generated by the test helpers (`build_pe` in `pe_info.rs`, `succeed_exe()`), plus, by hand and read-only, the header of `BBCF.exe` from the real zip (one entry copied to a scratch folder; the file is parsed, never run). Fallback: drop the signal (4.2).
- E0b 32/64-bit: does the prefix run both? Read how `make_prefix` and the engine build lay out the prefix (is there a `syswow64`; Wine version and WoW64 mode), then on a real prefix start the generated 32-bit `succeed_exe()` (our own bytes) and a 64-bit program the app already tests with; report `runs32` / `runs64`. Fallback: pair rule off.
- E0c library facts this design could not verify: the 7z attribute word of a symlink entry (make one with a real 7z tool if present, else mark "hand"); whether `unrar` creates links and what `file_attr` says; whether `sevenz_rust2` shows the LZMA dictionary size before decoding; `File::try_lock` on the three platforms (compile on CI scope); `sysinfo` `Disks` call time and the mount chosen for the data folder on the dev Mac.
- E0d the hidden-folder scan check of section 12 item 8.


**Step 1: ZIP-SPACE and ZIP-PROGRESS on the existing path** (REQ-WIZA-20, 21, 30, 31, and the `game.unpacking` part of 42).
Build: `plan.rs` (`space_verdict`, `assumed_size`, `unpack_text`), `staging.rs::FreeSpace` + `SysinfoFreeSpace` (+ `disk` feature in `crates/library/Cargo.toml`), `unpack::list(archive) -> Listing{entries with sizes}` (new; `names` becomes a wrapper), the check and the cleanup of `game.unpacking` in `unpack_into_game`, the texts at `wine_installer.rs:1222` and the doc comment near 1602, the wizard text of REQ-21 (`PcWizard.svelte` near line 375). Errors are still `String` here (`Display` of the future enum).
Acceptance: the REQ-30/31/20/21 criteria; no "a minute or two" text in the repo; the existing ZIP-ZSTD tests still green; `cargo tree -i sysinfo` shows no new package; checks: fmt, clippy and tests of `vuretro-library` and `vuretro-core`; UI touched test and `npm run build`.

**Step 1b: the game root of `unpack_into_game`** (rev-3 A1). `game_root` pure function (in `decide.rs`) and its use in `unpack_into_game` (replacing the "exactly one entry" rule). Acceptance: the BlazBlue-shaped fixture gives `game/BBCF.exe` with the loose files dropped; an archive with one folder still works; an archive with files at its root still works. Can ship with step 1 or right after; it is a behaviour change of an existing path, so it has its own acceptance.

**Step 2: the honest copy branch** (REQ-WIZA-70, 71, 72, independent of archives): `has_game_program`, `Branch` parameter, `.msi` never in the folder branch, symlink guard in `copy_tree`. Acceptance: REQ-70..72 criteria; the existing installer-branch text unchanged for the installer branch.

**Step 3: stoppable, measured, safe extraction and staging** (REQ-WIZA-24, 33, 34, 40, 41, 42, 43, 45, 54, 51 for zip, 50 formats): `Control`, `ExtractError`, `copy_limited`, the three readers on it, write guard, link sweep, `staging.rs` (create, marker, lock, sweep, retire, remove_now, `same_volume`), `rar` feature, `ArchiveIssue`. No UI. Start-up sweep wiring in `main.rs` and the lock held in the shell. Acceptance: the REQ criteria in the table above for these IDs; the library import still passes its tests with the wrapper.

**Step 4: look, decide, place (backend)** (REQ-WIZA-10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 32, 35, 52, 53, 55, 56, 57, 58, with the E0 results): `plan.rs` rest, `decide.rs`, the five commands and the event, `PlaceSource` and the rename, `install_pc_archive`, core types and port, `pc_options.archive_formats`. Acceptance: fixture outcomes; BlazBlue-shaped fixture reaches `Game` with `BBCF.exe` and the proposed name; the failing-fixtures listing test.

**Step 5: the wizard UI and documents** (REQ-WIZA-01, 02, 03, 21 part, 22, 23, 44, 46, 60, 61, 62): `pcarchive.js`, component, `api.js`, `mock.js`, the close guard, guides. Needs the Designer's strings (`issueText`) and the screen spec; the Designer has not yet produced `docs/03-design/WIZ-ARCHIVE/` screen material (not present when I wrote this). Acceptance: component and reducer tests; `npm run build`; screenshots of the real page for the Tester.

## 11a. Re-planned order: BlazBlue end to end first (stakeholder 2026-12-14)

**Decision record (stakeholder, 2026-12-14, "theo khuyến nghị A, chấp nhận hết")**: he accepts the temporary gaps listed at the end of this section (REQ-WIZA-43/44 sweep and close guard until 3b, with manual deletion of `native/pc/.arc-<job>` as an accepted temporary step; REQ-70..72 deferred; REQ-60..62 docs after 5b; the item is "not done" until 5b) and chooses option A: the **installer and disc outcomes move into 4a/5a**; only the **ask** outcome (and `resolve_pc_archive`) stays in 4b. The table, the steps and the gap list below are updated to this decision; where they differ from the first version of 11a, this is the current text.

State: step 0 and step 1 are merged (main 0091796); step 1b (`game_root`, branch wiz-archive-step1b) is being implemented. Goal: choose the real zip in the wizard, space check, unpack, detect an installed-game folder, pick `BBCF.exe`, register the game, base runtimes. Q-11 (ZIP-SPACE, ZIP-PROGRESS first) is satisfied.

### Which parts of steps 2, 3, 5 are prerequisites

| Part | Needed for the BlazBlue path? | Decision |
|---|---|---|
| Step 3: `copy_limited` with cancel flag, progress, honesty limit, disk-full; `ExtractError`; write guard (no write through links, `create_new`, case collision); link sweep; zip/7z/rar on `extract_with` | Yes. The loop is one function; cancel and progress cost nothing extra once it exists. The write guard is the safety of unpacking untrusted data and the case-collision check is REQ-56 | **Before 4a** (3a) |
| Step 3: `Staging::create`, marker v1, `same_volume`/`Volumes` seam (REQ-57), `remove_now`, `retire` (`.del-*`) | Yes: the job needs somewhere to unpack, failures must remove it, cancel must return fast | **3a** |
| Step 3: lock file, start-up sweep, close guard (REQ-43, REQ-44), `pc_archive_status` | No. The marker is written from the first version, so a later sweep also cleans folders left by this version | **3b, after the demo** |
| Step 2: REQ-70, 71, 72 (copy-branch honesty) | No: the archive path never uses `copy_tree` (rename) and `decide` only returns `Game` when a non-helper program exists. The `PlaceSource` refactor of 4a touches the same function, so 2 comes after 4a to avoid a merge fight | **After 4a** |
| Step 4 plan-phase checks (`first_guess`: split, protected, nested, no program, console hint, name in use, space) | Yes: pure, small, and without them a wrong file gives an unreadable failure | **4a** |
| Step 4 `decide` with outcome `game`; `PlaceSource::Folder{Move}`; `base_marks` (REQ-58, both branches, decided) | Yes | **4a** |
| Step 4 outcomes `installer` and `disc` (existing `install_game` on the staged file), `unsupported_disc` | Not for BlazBlue; pulled in by the stakeholder's option A | **4a** |
| Step 4 REQ-35 tight-space warning (`warn_after_unpack`, the T22 block) | Applies to installer and disc only | **4a/5a, rides along** (see the gap table) |
| Step 4 outcome `ask` + `resolve_pc_archive`, REQ-32 (unknown size, rar/7z without sizes) | No | **4b** |
| Step 5 wizard: picker (REQ-01), Requirements text (REQ-02), route by extension (REQ-03), working card with Cancel (T10 to T18), failures (T20 to T24, T50 to T59), result (T32/T33), Install texts (T61, T70 to T73), summary line (T82) | Yes | **5a** (installed-game outcome only) |
| Step 5: installer and disc result cards (T30, T31, T34, T35) and the tight-space block (T22) | Pulled in (option A) | **5a** |
| Step 5: ask rows (T40 to T43), close dialog (S14, T83), docs REQ-60/61/62 | No | **5b**, with 4b and 3b |

### Numbered Engineer steps, ready to hand over

**1b. Game root of `unpack_into_game`** (in progress). Acceptance as in section 11. `game_root` lives in `archive/decide.rs` as a pure function and is reused by step 4a unchanged.

**3a. Safe, stoppable extraction and staging core (no UI, no start-up task).**
Build: `Control`, `Progress` with the throttle, `ExtractError`, `copy_limited`, `extract_with` on zip, 7z (`decompress_file_with_extract_fn`) and rar (between entries), the `extract` wrapper, the write guard, the post-extraction link sweep, `rar` Cargo feature; `archive/staging.rs` with `Staging::create` (`.arc-<job>/{marker.json, content/}`), `remove_now`, `retire`, `Volumes` seam and `same_volume`, no lock and no sweep. `ArchiveIssue` enum and `Display` texts for the kinds the extraction can raise.
Acceptance (REQ-24, 33, 34, 40, 41 for zip and 7z, 42 for these failures, 45, 50 for zip and 7z, 51 for zip, 54, 56, 57): tests of the table in section 10 for those IDs: lying zip, failing writer, 2000-entry cancel returns `Cancelled` within 5 s (REQ-WIZA-41; 1 s was an early target) and `retire` leaves no `.arc-*`, traversal and link fixtures, case collision (skipped on a case-sensitive volume), the library import tests still green with the wrapper. Checks: fmt, clippy and tests of `vuretro-library` and `vuretro-core`. Not run: rar (no fixture), real-volume cases.

**4a. Look, decide, place: installed-game, installer and disc outcomes (backend).**
Build: `plan.rs` rest (`first_guess`, `split_kind`, `is_nested_only`, `console_hint`, `space` fields, `long_wait`), `decide.rs` rest (ranking with launcher demotion and depth, helper list extension, the never-read rule, decision steps 1 to 6; the probe is a fake in tests; `ProductName` and 32/64 pair rules only if the E0 spikes said yes, else off), the commands `inspect_pc_archive`, `unpack_pc_archive`, `discard_pc_archive`, `cancel_pc_archive`, `install_pc_archive` (outcomes `game`, `installer`, `disc`), the event `pc-archive-progress`, `PlaceSource` with `Folder{Move}` and the rename, `base_marks` (REQ-58: no `nobase` for any `Folder` source, so the picked-folder branch gets the runtimes too), the log line "Adding the Windows runtimes the game needs", `runtimes_failed` on `PcInstalled`, core types and port, `pc_options.archive_formats`, `PcInstallError` (string or `ArchiveIssue`). Outcome `installer` runs the existing `install_game(file = staged installer)` and `disc` runs `install_game(file = staged .iso)`, both with the staging removed when the command ends; `unsupported_disc{ext}` for `.bin+.cue`/`.mdf`; `plan.space.warn_after_unpack` (REQ-35). For outcome `ask` this step returns the temporary issue `io{detail:"not available in this build yet"}` after discarding the staging (not a screen-spec string; removed in 4b).
Acceptance (REQ-WIZA-10, 11, 12, 13(a)(b)(d), 14, 16, 17, 18, 19, 35, 55, 57, 58): the BlazBlue-shaped fixture (four root entries, one exe, `steam_emu.ini`) gives `game` with `BBCF.exe`, name "BlazBlue Centralfiction", no loose file in the game's folder, nothing under `<data>` but staging before Install; the fixtures of spec section 8 for helpers-only, empty, nested, split, protected, rom, name in use; a `Run Me!.bat` fixture whose probe panics if read; the failure listing equals before; `base_marks` test; a fake winetricks runner (success and failure: game added, one line, no half prefix); installer and disc fixtures (`inst.zip`, `game.iso` + `.nfo`) reach `install_game` with the staged file and the staging is gone after success and failure; `.mdf`-only gives `unsupported_disc`; `warn_after_unpack` table (17.6 vs 10.0 warns; 20 does not); the placed game is a rename (no copy function called, test double). Checks: fmt, clippy, tests of `vuretro-library`, `vuretro-core`; the `src-tauri` workspace builds the commands.

**5a. Wizard UI for the installed-game path.**
Build: `pcarchive.js` (route, reducer, `progressText`, `issueText` for the kinds of 3a and 4a), `api.js` and `mock.js` additions, `PcWizard.svelte` for the picker and texts (T01 to T05 / REQ-01..03), the working card with Cancel (T10 to T18), failure notices (T20 to T24, T50 to T59), the result cards for the installed game, installer and disc (T30 to T35), the tight-space block T22 with Continue and Cancel, the Install texts T61, T70 to T73, the summary line T82, per `screen-spec.md`. The temporary `io` issue shows the generic string with the detail "not available in this build yet" (flagged to the Designer; temporary).
Acceptance: REQ-01, 02, 03, 20, 21, 22, 23, 24 (display), 46 (text), and the screen spec's VW criteria for the screens built; component and reducer tests; `npm test`, `npm run build`; screenshots of the real page for the Tester. **Hand check by the stakeholder or the Tester, on a real Mac, not CI:** the real BlazBlue zip end to end: size and "long time" text, space check, unpack with bytes line, result "Installed game found", `BBCF.exe`, Install, game in the library, runtimes step in the log, cancel at about half (staging gone, library unchanged), memory flat, disk peak about 17.6 GB, executable bit and a Wine run (Q-14 with and without runtimes). This is the point where the stakeholder can try it.

After the demo (any order, each with its own acceptance from section 11): **4b** the ask outcome, `resolve_pc_archive`, REQ-15, REQ-32, remaining REQ-52 to 54 checks, removal of the temporary `io`; **3b** lock, start-up sweep, close guard backend (REQ-43, 44); **2** REQ-70..72; **5b** ask rows, installer/disc cards, T22 block, close dialog, docs REQ-60 to 62; E0c/E0d leftovers.

### Handover list with what each branch may touch (to avoid conflicts)

Start **now**: 3a, from `main`. 1b is in test; its files are separate.

1. **3a** (start now, branch from main). May touch: `crates/library/src/unpack.rs`; new `crates/library/src/archive/staging.rs`; `crates/library/Cargo.toml` (the `rar` feature); `crates/core/src/pcprofile.rs` (add `ArchiveIssue` only); new test fixtures in `unpack.rs`. Must not touch: `wine_installer.rs` (1b edits `unpack_into_game` there; 3a keeps the `extract` wrapper so none is needed), `archive/decide.rs`, `src-tauri`, `ui`. Shared line: `archive/mod.rs` (module declarations): whoever merges second resolves the one-line `pub mod` conflict (3a adds `pub mod staging;`, 1b adds `pub mod decide;`). Acceptance: "3a" above.
2. **1b** (in progress, branch wiz-archive-step1b). Owns `archive/decide.rs` (`game_root`) and the `unpack_into_game` change in `wine_installer.rs`. Merges before 4a edits `decide.rs`.
3. **4a-pure** (may start now in new files only): new `archive/plan.rs` and new `archive/rank.rs` (ranking, helper lists, `NEVER_PROGRAM_FOLDERS`; kept out of `decide.rs` so it does not collide with 1b), with tests. No dependency on 3a.
4. **4a** (after 3a and 1b are merged; includes 4a-pure). May touch: `archive/decide.rs` (decision rules), `wine_installer.rs` (`install_into`, `PlaceSource`, `base_marks`, the runtimes log line, a thin prepare/install-from-staging), `adapters/pe_info.rs` (only if E0a said yes), `crates/core/src/{ports,service,pcprofile}.rs`, `src-tauri/src/commands/pc.rs` and the handler list in `main.rs`. Must not touch `ui/`. First commit publishes the types and the command list so 5a can start on the mock.
5. **5a** (mock-based work may start when the 4a types are published; merges after 4a). May touch only `ui/` (`pcarchive.js`, `api.js`, `mock.js`, `PcWizard.svelte`, tests). No Rust.
6. After the demo: 4b, 3b, 2, 5b. 2 comes after 4a (both edit `install_into`); 3b touches `main.rs` setup, `archive/staging.rs` and `Shell`, so it comes after 4a's `main.rs` edit.

### The gap this order opens, said plainly (for the stakeholder to accept)

| Deferred | Approved REQ contradicted until it ships | What the person sees | Mitigation until then |
|---|---|---|---|
| Start-up sweep and lock (3b) | REQ-WIZA-43 (M), REQ-WIZA-44 (S) | If the app is quit, killed or crashes during an unpack, up to about 17.6 GB stays in a hidden folder `<data>/native/pc/.arc-<job>` (or `.del-<job>` if it died during a cancel) and nothing removes it; disk space is silently used. Quitting during the unpack does not ask first | T13 already says "Do not close the app"; the first log line of the job names the folder; the marker is written from day one so 3b will also clean these old folders; until 3b the folder can be deleted by hand (only by the person running this build: the stakeholder; it is a manual step, which the project rule allows only as a temporary exception he is asked to accept here) |
| Ask outcome (4b) | REQ-WIZA-15 | An archive with several candidate programs, or an installer and a game together, unpacks and then ends with a generic message; staging is removed | Installer and disc are no longer deferred (option A); ask needs a list screen and `resolve`, so it waits for 4b |
| REQ-35 tight-space warning | none: it rides along in 4a/5a | n/a | `warn_after_unpack` is a pure function on numbers the plan already has, and the T22 block is one `.warn` card with two buttons on the Requirements step; cost is small, so it is **not** deferred (a Should; if 5a runs late the Engineer may cut the block, keep the plan field, and say so in the handoff) |
| Copy-branch honesty (2) | REQ-WIZA-70, 71, 72 | The existing "game is there already, picked from a folder" branch can still copy a big folder before failing with the installer-worded message the stakeholder has seen (not changed by this item so far) | none needed for the archive path; fix follows 4a |
| Docs (5b) | REQ-WIZA-60, 61, 62 | the user guide still says archives are a later feature while the wizard accepts them | the PM must not call WIZ-ARCHIVE done before 5b; each step is accepted on its own and the item stays open |
| rar | REQ-WIZA-41 (accepted limit), REQ-WIZA-50 for rar | rar cancel waits for the current file; rar is not covered by a fixture | already accepted; the Tester says "rar not run" |

Not a gap: cancel works from 3a (flag plus `retire`), so REQ-WIZA-41 holds for zip and 7z in the demo build; REQ-WIZA-45 (archive untouched) holds; REQ-54, 56, 57 hold.

Two process notes for the PM: (1) between 4a and 4b `main` has a visible partial feature (the picker takes archives, some shapes end in the temporary message); the PM may keep the archive formats out of `archive_formats` until 4a and 5a are both merged, so nothing is visible before the UI exists. (2) 1b, 3a and the pure part of 4a (`plan.rs`, `decide.rs` except `game_root`) touch different files and can be built in parallel worktrees; 4a's `install_pc_archive` waits for 3a, and 5a waits for the 4a contract (types and mock first).

## 11b. Rulings after step 3a (TA, 2026-12-14) and the 4a start brief

Status: 1b and 3a are merged (main 2aa7fa0). Rulings on the open items of the 3a handoff.

**R1. Staging on another volume (handoff item 6).** `staging_parent` puts `.arc-<job>` beside the destination, outside `pc_dir`, so the 3b sweep (direct children of `pc_dir`) cannot see it. Decision (technical, no stakeholder impact: the person loses nothing and sees nothing more; the case is rare, a symlinked or mounted game folder): keep REQ-WIZA-57 as built and add a **pointer file** in `pc_dir`. When `moved_staging` is true, before extraction starts, the job writes `<pc_dir>/.arc-<job>.ptr` (one line: the absolute staging path). The 3b sweep gets rule 6: for each direct child named `.arc-<16 hex>.ptr` (regular file, `symlink_metadata`), read the path; apply rules 1, 2 and 4 to it (must be a real directory, name `.arc-<same job>`, valid marker with the same job); remove the folder, then the `.ptr`; a `.ptr` whose target is gone is removed; anything that does not validate is left and logged. The normal end of a job (remove, retire, move) removes the `.ptr` too. Rejected: a registry in settings (a stored format, needs a version and an ADR, and goes stale), forcing staging under `pc_dir` (a 17 GB copy across volumes, which REQ-57 forbids doing silently, and the disk may not have the space). Cost: one tiny file, about 40 lines and 4 tests, in 3b (the `.ptr` writing sits in `run_unpack`, so 3b touches it; 4a only calls `run_unpack` and must not bypass it). Until 3b, a leftover beside another volume is not cleaned: the same accepted gap as REQ-43. ADR-004 gets one line (C1 note); no new ADR, the marker format v1 is unchanged.

**R2. rar `EWrite` as `Io` (item 8).** Accepted, no change in 3a. The rar loop is not run on a real file yet; the free-space check of 4a runs before the unpack. Optional, in 4a, in the rar branch only: when a rar fails with `Io`, re-read free space through `FreeSpace` and report `DiskFull` if less than 64 MiB is free. Not required for 4a acceptance.

**R3. Cancel latency (item 9).** The design states 5 s as the contract (REQ-WIZA-41 as the stakeholder changed it); 1 s is an engineering target only. Section 8 and 11a are corrected above. Nothing for the BA to change in REQ-41; 11a is the text that was out of line.

**R4. REQ-WIZA-24 and the 4 per second cap (item 1 of the handoff).** Two layers. The library callback (`should_emit`) follows REQ-24 exactly (100 MB or 2 s, 250 ms minimum gap, forced at the end); above 400 MB/s the 100 MB rule fires faster than 4 per second, as built and tested. The event emitter in 4a (the code that turns `Progress` into `pc-archive-progress`) is where the 4 per second cap lives: it keeps only the latest snapshot, sends it when at least 250 ms passed since the last send, always sends the first report, the report with `bytes_done == bytes_total` and the end of each phase, and a timer tick sends the pending snapshot so an idle stretch never goes silent for more than 2 s. Values are cumulative, so dropping intermediate reports loses nothing. For the BA: REQ-24 is verified at the library callback (at least 3 reports, last equals total, never decreasing); the cap is verified at the emitter with a fake clock (at most 4 per second, the last one delivered). The wording "at least once per 100 MB or 2 s" holds for the callback; the UI receives at most 4 per second.

**R5. Storage report rows `.arc-*`, `.del-*`, `.iso-*` (handoff section 5).** `report()` lists every directory of `native/pc`, so an unpack in flight, a leftover or a retired folder shows as a "games" row with a raw name, a size and no clean action. A minimal fix is a change of the storage adapter only (core), no new action, but it shows a new visible word, so the Designer owns the string.

| Option | What the person sees | Cost | Note |
|---|---|---|---|
| A. Hide every name starting with `.` | Nothing; a 17 GB leftover before 3b is invisible and cannot be found | one filter, no string | Hides disk use; not recommended |
| B. Label them as one row "Temporary files of an unpack" (Designer's wording), sized, no clean button | An honest row that says what the space is | one filter and one string; about 20 lines and 2 tests | Recommended |
| C. Leave as is | A raw `.arc-0123...` row in "games" | nothing | Confusing, but honest |

Recommendation: B, in 4a (4a is when real unpacks start, so it is when the row first appears), as its own small commit touching only `crates/core/src/adapters/storage.rs` and its test (no overlap with the 4a files). It needs one Designer string (ask through the PM); if the string is not ready when 4a is accepted, ride it in 3b instead, and until then C. This is not an architecture matter and not a data-format matter; the PM can decide with the Designer unless the stakeholder wants to choose between A and B (he sees the result). The full clean action stays WIZ-ARCHIVE-STORAGE.

**R6. Is 11a still right?** Yes, with these corrections: (a) the 1 s of 3a acceptance (fixed above); (b) 3a is done as listed, plus `archive/extract.rs` and `archive/fixtures.rs` as new files; (c) 3b gains the `.ptr` rule (R1); (d) 4a gets the event emitter throttle (R4) and may carry R5; (e) `ArchiveIssue` lives in `crates/core/src/pcprofile.rs`.

### 4a start brief: exact entry points (read from main 2aa7fa0)
Use, do not rewrite:
1. Unpack: `archive::staging::run_unpack(pc_dir, destination, archive, &Control, &dyn Volumes, app_version) -> Result<Staged{staging, extracted, moved_staging}, ArchiveIssue>`. It does precheck, `staging_parent`, create, `extract_with`, and on failure removes or retires. The command `unpack_pc_archive` is a thin wrapper on the blocking pool: it passes `RealVolumes`, a `Control::new(&cancel_flag, &progress_fn)` where `progress_fn` feeds the emitter of R4. Never call `unpack::extract_with` or `Staging::create` directly from a command.
2. Cancel: `cancel_pc_archive` only sets the `AtomicBool` the job's `Control` holds; the retire and background delete are already inside `run_unpack`. `discard_pc_archive` and every failure after the unpack call `Staging::remove_now` (or `retire` plus `delete_in_background`).
3. Placing the game: `archive::staging::move_dir(&dyn Volumes, src, dst)` (never copies; refuses another volume with an `ArchiveIssue`) from `staging.content()` or the `game_root` folder inside it; `PlaceSource::Folder{Move}` in `install_into` (`wine_installer.rs`, near line 3021). Never `copy_tree` (`wine_installer.rs:269`) on this path.
4. Plan and decide: `archive::plan` (exists, step 1), `archive::decide::game_root` (1b, reuse unchanged), `is_ignored_file`, `is_scene_folder` (exist). Add the rest in `plan.rs` and `decide.rs`; `unpack::list` and `unpack::precheck` for the plan phase; `unpack::SUPPORTED` for `pc_options.archive_formats`; `is_split_name` (in `extract.rs`) is reused by `split_kind`.
5. Free space: `FreeSpace` and `SysinfoFreeSpace` (step 1), through the trait in tests.
6. Errors: `ArchiveIssue` (`kind` snake_case, `Display` holds the screen-spec sentences) from `crates/core/src/pcprofile.rs`; `ExtractError::issue()` for extraction errors. New kinds for 4a (`NoGame`, `NameInUse`, `Split`, `Nested`, and so on) are added there, with the Designer's strings from T01..T83. The temporary `io{detail:"not available in this build yet"}` for outcome `ask` stays.
7. Installer and disc outcomes: existing `install_game` (`wine_installer.rs:2947`) with the staged file; remove the staging when the command ends.
8. `unpack_into_game` (the old non-wizard path) keeps its behaviour; it is not a model for the new flow.
9. Not in 4a: the lock, the sweep, the `.ptr` file, the close guard (3b); the ask outcome (4b); REQ-70..72.
10. Tests: reuse `archive/fixtures.rs` (`lying_zip`, `seven_with`, `many_zip`, `many_seven`, `raw_zip_flags` and the earlier builders); a fake `Volumes` and a fake `FreeSpace` for the other-volume and tight-space cases; the emitter throttle with a fake clock.

Not verified in 11b: I read `staging.rs`, the handoff and the names in main by grep only; I did not run any test or read the 3a code line by line.

## 11c. Rulings after step 4a (TA, 2026-12-14)

Read from the 4a handoff only; I did not read the 4a code or run anything. Numbers are the handoff section 4.

1. **`ArchiveProgress.job` is Option: accepted for 4a.** Not needed before the flag is flipped, on two conditions the Tester checks: (a) the emitter's timer thread is stopped and joined (pending snapshot flushed) before `unpack_pc_archive` returns, so no event of job A is sent after its outcome; (b) the page (5a) applies `unpacking` events only while its phase is `unpacking`, and takes the job id from the outcome. The `on_staged` hook goes into 3b: 3b already edits `run_unpack` (lock, `.ptr`), where the job id is first known, so it costs a few lines there. Until then one wizard job at a time (shared `pc-install` key) bounds the risk.
2. **No `moving` event: accepted.** The move is a same-volume rename (cross-volume is refused, REQ-57), so it has no duration to show. Section 6 is corrected: `moving` is dropped. `pc-install-log` carries T73. No sink for `install_pc_archive`.
3. **`cannot_move` at install time as text: accepted.** `Display` of `ArchiveIssue` holds the screen-spec sentence, so the person reads the same words; only the `kind` is lost, and nothing branches on it in 5a. Do not change the return type of `install_game` for this. Revisit only if the Designer gives `cannot_move` a different action (for example "choose another place"); then map it in `install_from_job`, not in `install_game`.
5. **Items-beside test: right.** REQ-WIZA-13 (b) says "the same test as `is_preinstalled`", which counted every entry, so scene folders count; REQ-WIZA-18 says loose root files are ignored, so loose notes do not. An installed marker (RULE-WIZA-07 evidence) waiving the test is consistent with its purpose. A lone game exe is not "only setup helpers": REQ-WIZA-16 says to say what was found, and the true sentence is "no game program found that looks installed". `no_game_program{only_helpers:false}` is the honest kind; the BA should confirm that the Designer's string for it does not mention helpers. Known cost: a portable single-exe game in a zip is refused until the `ask` outcome (4b) can offer it.
6. **`rank_programs` shared, new `is_helper` names: acceptable, with a watch list.** One rule for both paths is what the design asked (section 4.2); two rankings would drift. Risk is moderate and local: it changes which program is registered after an installer ran, and the person can still override it in the game settings. For the Tester: (a) every existing installer-path test stays green without edits (if one had to be edited, report it); (b) an installed game whose only program is a launcher (still chosen, only demoted); (c) a game installed under a folder whose name is on a list (`Update`, `Bonus`, `VC`, `Crash`): component matching must be on whole path components, not substrings, and only below the game root, never the root's own name; (d) a program named like a helper word inside a longer word (`Setupia.exe`, `Patchwork.exe`) is a hypothesis to see in a real archive; (e) depth is measured from the shallowest program, so one `Tools/x.exe` at depth 1 does not push the real game at depth 3. The names stay hypotheses (RULE-WIZA-05) until a real archive shows them.
7. **Engineer's additions: accepted.** A stem of 1 to 2 letters cannot be a meaningful name match, and a demotion word that is in the game's own name (`Crash Bandicoot`) must not demote its own program; both only reduce false demotions. They refine REQ-WIZA-14 (1), so the BA should record them in the spec; no stakeholder impact (a launcher that is the only program is still chosen).
9. **Protected zip found during extraction: accepted for 4a, with a follow-up.** REQ-WIZA-51 wants it at the list step "where the reader can tell"; for zip the encryption flag is in the central directory, so it can be told at plan time (not verified that the reader exposes it). The gap hurts only a protected archive whose first entries are unencrypted: it fails after some writing, with staging removed, which is the REQ-42 outcome. It is not a risk for the BlazBlue file. Log in the backlog: plan-time check for zip, in 3b or 5a; 7z and rar remain by hand (spec section 8).

### What the stakeholder must know before trying the real BlazBlue zip (flag on)
No design blocker for the try. The Tester's PASS is for the steps, not for this file (never run on the real 17 GB zip, a real Wine or a real winetricks).
- Peak disk is about 17.6 GB in staging plus the 500 MB margin (stage then rename: one copy, not two). The free-space check runs first and says how much is missing.
- Until 3b: a leftover `native/pc/.arc-<job>` (force quit, crash, power loss, or closing the window mid-unpack, which has no question yet) is not cleaned at the next start. It shows in the storage report as a raw row (R5 not done) and has to be deleted by hand. A cancel and a normal failure clean up by themselves.
- No lock yet: do not start two unpacks or run two app windows.
- The first add now also downloads and runs winetricks (REQ-58), so it needs the network and is slower; if it fails the game is still added and the failure is reported (`runtimes_failed`).
- Cancel stops a zip within about 5 s; the unpack of 17.6 GB takes a long time; a laptop that sleeps pauses it.
- Programs are chosen by hypotheses (`BBCF.exe` is the only exe, so the clear case). Any archive that is ambiguous ends with "not available in this build yet" and staging removed (4b).
- Not tried: Windows and Ubuntu, rar, memory use on 18 773 entries with the real app, the event rate in a real window.

## 11d. Rulings after the 4a-fix (TA, 2026-12-14)

Read from the 4a-fix handoff, spec RULE-WIZA-22 and the Q-16 text only; I did not read the code of the fix or run anything.

1. **D01 carve-out: accepted, narrowed.** Ruling 6(c) stands (the root's own name is ignored) with one exception: the found root counts as a crack folder only when (a) its name is in `is_crack_folder`, (b) it is the only real folder at the archive's top level (loose files ignored, REQ-WIZA-18), and (c) it holds no subfolder (only programs, dlls and loose files), no installed marker and no data. An archive that is just `Crack/Game.exe` plus dlls stays `OnlyHelpers`; `Reloaded/` with `data/`, `Content/` or any other subfolder is a game. Condition (c) is the "no other sign of a game" test; the Engineer may implement it as "no directory entry below the found root". Residual false-refusal risk: a real game that is a flat folder named like a scene group (for example a game titled "Reloaded" shipped as one exe plus dlls); it ends in `no_game_program`, nothing is written, and the person can still add the game folder by hand. Accepted because the scene "Crack" case is far more common than a flat single-exe game with that title. Tests to add: `Reloaded/` + `data/x.pak` + exe is a game; `Crack/` + exe + dll only is `OnlyHelpers`; `Fix/` beside a real `Game/` is unchanged. The marker root inside a `Crack`-named folder (handoff "not verified") stays a hypothesis; a marker wins.
2. **D02: accepted.** The backend contract keeps clean tokens (`mdf`, `mds`, `bin+cue`, `cue`, `chd`, no dot, no words); the page formats them (".mdf", ".bin and .cue", ".cue", ".chd"). Section 14 is read that way: `ext` is a token, not display text. `Display` in Rust keeps its own sentence.
3. **Contract: no change to `ArchiveIssue`, the page derives the hint.** From RULE-WIZA-22 and the REQ-WIZA-11/19 table: the console hint is shown for `bin+cue`, `cue` and `chd`; not for `mdf` and `mds` (the table rows for `.mdf`/`.mds` carry no hint). The rule is a fixed function of the token, so a `console_hint` field would only repeat it; the table also holds the same split at plan time and in `decide`, so the two backend paths cannot disagree. Rule for the page: `hint = ['bin+cue','cue','chd'].includes(ext)`; text "If it is a console game, add it with Add games in the library" (the Designer owns the exact string, T86 has none yet: PM to raise). Touches only `ui/src/lib/pcarchive.js` (a helper beside `discFormat`) and the 5a page that renders T86, plus a `pcarchive.test.js` case per token; no Rust file, no stored or IPC format, no version change. Revisit (add a field, ADR-free but a contract note here) only if a format with a different rule appears.

## 11e. Rulings after step 3b (TA, 2026-12-14)

Read from the 3b handoff, `sweep.rs` and `pc.rs` in the 3b worktree; nothing was run.

1. **D1: accepted as an interim.** In 3b the close guard asks with the system dialog (tauri-plugin-dialog) using the exact S14 strings ("Quit" / "Keep working"); 5b replaces it with ConfirmDialog and deletes the dialog in `hold_for_unpack`. The strings are the Designer's and are unchanged, so no new copy; the only deviation is the look (native, not the app's ConfirmDialog), which is why it is interim. The PM tells the Designer in one line (no design work); the 5b acceptance must include "no system dialog left".
2. **D2: accepted.** A `.ptr` target may be `.arc-<job>` or `.del-<job>` (`retire` renames the folder before the background delete). Rule R1 reads: target `.arc-<job>` with a marker naming the job, or `.del-<job>`; any other target is left and logged.
3. **D3: accepted, R1 amended.** "Target gone" means gone while its parent exists. If the parent is missing (unmounted volume) the pointer is kept and logged, because deleting it would orphan a staging on that volume forever.
4. **D5: accepted.** Lock file unopenable: no sweep, staging not blocked (the lock, not the sweep, protects the live process; a failed sweep only leaves litter). `NotTaken` blocks nothing (tests and tools).
5. **D6: real.** `kind_of` maps `.iso-<id>` to `Kind::Iso` and the sweep removes it with no check (sweep.rs line 231), and `install_pc_game` (pc.rs) does not wait on the `Gate`. Smallest fix: `install_pc_game` waits on the same `Gate` before `core.install_pc_game` (inside `blocking`, the unpack command already does). Step 3b fix-up (a few lines plus one test: gate closed, install does not start until it opens); not 5b. Residual: a crash mid ISO install leaves `.iso-*`, swept next start, as intended.

## 11f. Step 3b on today's main: quitting, conflicts, the flaky test (TA, 2026-12-29)

Read: main 8640b5d2; branch `wiz-archive-step3b` (48137f1e), with `git merge-tree` for the conflicts; the sources of tauri 2.12.6, tauri-runtime-wry 2.12.4, tao 0.37.2 and muda 0.20.0 in the cargo folder. Nothing was built or run.

### 1. A finding first: Cmd+Q does not reach the code that asks or closes Steam
| Way to quit on a Mac | What the libraries do (read) | Reaches `ExitRequested`? |
|---|---|---|
| Red button, Close Window | `CloseRequested`, the window goes, then `ExitRequested` without a code | yes |
| `app.exit(0)`, `app.restart()` from another thread | `ExitRequested` with a code | yes |
| **Cmd+Q, menu Quit** (`menu.rs:29`, `.quit()`) | muda sends `terminate:`; tao has no `applicationShouldTerminate`, only `applicationWillTerminate`, so the first thing that comes is `RunEvent::Exit` | **no** |
| Dock > Quit, logging out, restarting the Mac | the same `terminate:` | **no** |

So on `main` today Cmd+Q should leave Steam running (REQ-STEAM-26, NFR-REL-04), and the guard of 3b would not ask either. By reading only; the user's try (final review, "thoát vuretro bằng Cmd+Q") would show it. The conformance note of STEAM-1 slice 1 had left this question open.

**Ruling:** the menu gets an item of our own, id `quit`, text "Quit Vuretro", `CmdOrCtrl+Q`, in the place of `.quit()`. `menu::handle` calls `app.exit(0)` for it. Same look, same key, and all of section 2 then holds for it. **The Dock's Quit and logging out stay as they are**: nothing is asked, Steam stays open and is taken over at the next start, and the partial files go at the next start. Holding back `terminate:` would also stop a logout of the Mac. A row for the PM.

### 2. The order at quitting
1. **Steam is being closed already:** hold the request, ask nothing.
2. **The unpack question** (S14), while the window is still there. *Keep working* ends the quit: Steam is not touched and no window is hidden.
3. **Quit chosen:** `cancel_pc_archive()` at once, so the unpack does not go on writing while Steam closes; then `app.exit(0)`. What the background delete does not finish goes with the sweep at the next start.
4. **Steam:** hide the windows, `steam_shutdown()` (at most 35 s), `app.exit(0)`. As today.
5. **Quit.**

Why this order: the question can be taken back, closing Steam cannot; and step 4 hides the window the question belongs to. `steam_needs_shutdown()` looks at processes, so it is asked only when step 2 lets the quit pass.

**The last save has no step.** Quitting leaves a console game open (DATA-SAFE-SAVES-1, choice 7); it saves when its own window closes. If Stop was pressed just before, the runner has its close line and goes on by itself. Do not add a wait. A Windows game stays open too; a Steam game ends with Steam, as today. PLAY-LOCK-01 has no part in this: its state lives in the app and ends with it.

**An update that restarts the app** comes as `ExitRequested` with `RESTART_EXIT_CODE`. It must never be held by the question: tauri has then already marked the app "restart on exit", and the thread of `restart()` never returns. So:
- `install_update` refuses **before the download** while an archive is being unpacked. The page shows the text as it shows other update errors. Proposed: "An archive is still being unpacked. Install the update when it is done." (the Designer confirms).
- An unpack that began during the download is stopped without a question: rare, and the archive itself is untouched.
- **Steam is left running** (ruling of 2026-12-29, after 3b-A; the first text here, "the Steam step stays", was wrong). tauri ignores `prevent_exit` for a restart, so the app cannot wait there. `on_exit` answers `Allow` for a restart before it looks at anything, and nothing is hidden or closed. The new vuretro finds Steam by its processes, as after a crash (STEAM-1 tech design 4.1), and closes it when the person quits.

| Option | For | Against |
|---|---|---|
| Close Steam in `install_update` before `restart()` | nothing runs for the seconds between the two versions | up to 35 s more after the download, with a text of its own; ends a Steam game that is being played; a Steam that does not close needs one more rule; Steam has to start again afterwards |
| **Leave it (chosen)** | no wait, nothing can hang; the way after a crash is used, which is built; opens nothing of Steam again | if the new version does not start, Steam stays open until vuretro is started and quit, or the Mac restarts |

What is built today, on `main` too, is neither: the thread that closes Steam starts, and the app ends under it. Steam may get `-shutdown` or not, and the new vuretro may meet a Steam that is just going. So the ruling needs a small change (slice 3b-D). A Steam **setup** that runs at that moment ends as after a crash and goes on from its marks.

Look at this again if a new version must change Steam's engine or Windows at its first start: then Steam has to be closed first.

### 3. `main.rs`: how to resolve it
Neither side alone. `closeguard.rs` gets the one decision, pure, and `main.rs` only carries it out:
```rust
pub enum SteamQuit { Idle, Closing, Closed }
pub enum Exit { Allow, Hold, Ask, CloseSteam }
pub fn on_exit(steam: SteamQuit, restart: bool,
               unpack: impl FnOnce() -> Verdict, steam_runs: impl FnOnce() -> bool) -> Exit
```
- Take `on_run_event` of `main` as the frame, with `on_exit` in place of `quit_step`, which goes with its test (its cases move here). The two statics stay.
- `on_window_event` of the branch stays: `CloseRequested` asks before the window is destroyed. By `ExitRequested` it is too late for that way.
- `setup`: both lines, `start_up()` first, then `steam::watch`. They share nothing (`native/pc`, `native/steam`). `start_up` returns at once. Use `app.state::<Shell>().app`, as `main` does; the extra clone `core` goes.
- The system dialog stays until 5b (11e, D1), with `quit_chosen(); cancel_pc_archive(); exit(0)`.

### 4. `native_installer.rs`: how to resolve it
Both sides, they do not touch each other:
- the struct gets `unread` **and** `staging_lock`, `sweep_gate`; `new` sets all three; `enum StagingLockState` after the struct;
- `if_complete` and `tell_unread` of `main` **and** `wait_for_sweep`.

The sweep needs no look at the library (`if_complete`): it removes only `.arc-`, `.del-` and `.iso-` folders, which hold copies vuretro made, never `<id>/`. `ports.rs`, `service.rs` and `tests/service.rs` merge by themselves. A `kept` mark is never put in them (`crates/library/tests/kept_games.rs`, on main).

### 5. Rebase first? Yes
**The PM's suggestion is accepted.** A result on the code of 2026-12-14 says nothing about what is merged: `native_installer.rs`, the library's tests and their number changed much. Make a **new branch from `origin/main` and merge `wiz-archive-step3b` into it** (`--no-ff`): the conflicts are resolved once, the old commits stay readable, and the old branch is not moved.

**The repeat** (Tester, quiet Mac, no other build, 40 minutes): test programs of `main` and of the new branch, built one after the other from clean extracts and copied out of the shared folder. Full library suite, run in turns A B A B, without `taskpolicy`. At least 120 runs of the new branch: at the old rate (6 of about 260) at least one failure would then show in about 94 of 100 cases.

| Result | Then |
|---|---|
| none in the new branch | DEF-WIZA3B-04 is closed as "not seen again on the merged code", with the figures; no cause is claimed |
| in both | not of 3b: a row of its own, 3b goes on |
| only in the new branch | the same pair **for arm64**. The target `aarch64-apple-darwin` is installed (`rustup target list --installed`), so `--target aarch64-apple-darwin` needs no new toolchain, and option B of P-11 is not needed. None there: it comes from running translated programs; accept and name it. There too: back to the Engineer, first the test that starts programs beside the lock, moved to a test program of its own |

The failure is the `sh` of a test that dies, not vuretro's code. No retry is added to the product for it.

### 6. Slices of 3b
| Slice | Who | Min | Files | Tests |
|---|---|---|---|---|
| 3b-A | Engineer | 40 | the merge; `closeguard.rs`, `main.rs`, `menu.rs`, `commands/steam.rs` (`quit_step` goes), `commands/update.rs`, `native_installer.rs`; handoff | Q1 to Q7, failing first |
| 3b-B | Tester | 40 | none | the repeat of point 5 |
| 3b-D | Engineer | 15 | `closeguard.rs` (`on_exit`: `if restart { return Exit::Allow; }` as the first line), its comment and the one of `on_run_event`; Q4. After 3b-B, before 3b-C; 3b-B stays valid, no file of `crates/` changes | Q4, failing first |
| 3b-C | Tester | 40 | none | the round: core, library, runner, `src-tauri`; two real processes and the lock; kill during an unpack, then start |

| ID | Test (`closeguard.rs` unless named) |
|---|---|
| Q1 | An unpack runs and Steam runs: `Ask`, and `steam_runs` is not called |
| Q2 | After Quit: `CloseSteam`; after Steam was closed: `Allow`. After Keep working: `Ask` again |
| Q3 | Steam is closing: `Hold`, and neither question is asked |
| Q4 | Restart: always `Allow`, for `Idle`, `Closing` and `Closed`; neither the unpack nor Steam is looked at |
| Q5 | No unpack: as `quit_step` today (its old cases) |
| Q6 | `menu.rs`: the source has no `.quit()`, and has the item `quit` with `CmdOrCtrl+Q` |
| Q7 | `update.rs`, a small function: refused while an unpack runs, else not |

**3b does not wait for WIN-41.** They meet only in `ports.rs` and `service.rs`, in other places; the later one merges `main` first. `main.rs` is free now; SEC-AUDIT-1.3 step 2 and 1.1 also want it, so one at a time.

**Only a real run shows:** Cmd+Q, the red button and the menu during an unpack; the same with Steam open; that the dialog comes to the front; an update with Steam open: Steam stays, the new vuretro shows it as running, and Cmd+Q then closes it.

## 11g. Steps 4b, 2 and 5b against today's code (TA, 2026-12-29)

Read at main 8640b5d2, nothing run. Where this differs from sections 4 to 7, 11 or 11a, this counts. Line numbers move; the names count.

### Step 4b: the question
| The design says | The code | Correction |
|---|---|---|
| `resolve` continues as Game | `Decision::Ask(Vec<Choice>)` drops the game's folder and what is to be pruned, which `Found::Game` needs | `Decision::Ask { choices, root, prune }`. For a picked program they are used exactly as for a game that was clear. The whole `root` is moved, also when a second program or the installer lies in it: taking only the program's own folder could lose `Data/` beside `Bin/` |
| `choices: [{rel, what, preselected}]` | `ArchiveChoice` is the same, but the screen shows a size in each row (T41) | add `size: u64` to `Choice` and `ArchiveChoice`; `decide` has it. Nothing sends `ask` yet, so no reader breaks |
| the job waits in the job map | `Job.found` says what was found, and `install_job_files` in `wine_installer.rs` matches it | **a second map**, `asking`, in `native_installer.rs`, with its own type (staging, archive, name, choices, root, prune). An open question then cannot be installed, by its type, and **`wine_installer.rs` is not touched** |
| the stale jobs are discarded at the next unpack | only `jobs` | both maps; `discard_pc_archive` looks in both |

`resolve_pc_archive(job, choice)`: claims `pc-install` like the unpack (else `Busy`); compares `choice` with the stored rows and never uses it as a path; reads the installer or disc with `inspect_installer`; moves the job to `jobs`; answers with `installer`, `disc` or `game`. An unknown choice or a failed read removes the staging and gives `Io`, as at the unpack. An unknown job: `Io`, nothing is touched. "None of these" is `discard_pc_archive`, no new command.

**4b may be merged before 5b:** today's page already turns `ask` into the failure notice and discards the job (`archiveReducer`, `orphan`).

REQ-WIZA-32 is built in the backend; one figure on the page is wrong (5b). REQ-WIZA-52 to 54 need nothing more in this step. Not in it: WIZ-ARCHIVE-4A-ZIPPROT, `pc_archive_status` (no one needs it).

Files: `archive/decide.rs`, `archive/job.rs`, `adapters/native_installer.rs`, `core` `pcprofile.rs`, `ports.rs`, `service.rs`, `src-tauri` `commands/pc.rs` and the list in `main.rs`.

| ID | Test |
|---|---|
| A1 | `decide`: the ask rows carry the size, and `root` and `prune` equal those of the same tree without the second program |
| A2 | Two programs: `ask`, staging kept; resolve the second; install: that program plays first |
| A3 | Installer and game: resolve each; the right `Found`, the right `info` |
| A4 | A `choice` that is not a row, also `../x` and an absolute path: `Io`, staging gone, nothing outside read |
| A5 | Install while the question is open: refused, nothing changed. Discard while open: staging gone. A new unpack: the old question's staging gone |
| A6 | `core`: resolve while an install runs gives `Busy`, and the question stays open |
| A7 | The JSON of `ask` and of the three answers, as section 6 has it with `size` |

### Step 2: the honest copy branch
| The design says | The code | Correction |
|---|---|---|
| 4.3: the check is in `install_into`, before `copy_tree` | by then the engine was fetched, `<id>/` and the whole Windows were made. REQ-WIZA-70 wants no folder at all | the check goes into `install_game_logged`, for a chosen file in the "installed already" branch, **after the name checks and before `locate_or_fetch`** |
| 4.3: `preinstalled` is forced to false for `.msi` | then the installer would run although the person said "installed already"; REQ-WIZA-72 wants the message of REQ-WIZA-70 | the spec counts: `.msi` with that choice gives the message, nothing is run. For the BA: the sentence "No game program (.exe) was found in this folder" is untrue when a game program lies beside the `.msi` |
| REQ-WIZA-71: the text of `rank_installed` is replaced in the copy branch | `rank_installed` fails only when there is **no** program at all; with only helpers it succeeds and a helper becomes the game | after `Place::Copy`: when no new program is a real one, the text of REQ-WIZA-71. After `Place::Move`, where the files were not copied: the text of `NoGameProgram`. The installer branch keeps its behaviour and its text |
| `has_game_program` new | `programs_under`, `is_helper` and `in_installer_engine` are there | the function is these three together, over a folder; it follows links to folders as the copy does, and leaves out one that leads back; refusing uses `surely_no_game`; `is_helper` only ranks here |
| a folder that holds the app's data (ruling of 2026-12-30) | choosing a program in the home folder would copy all of it, and through `z:` the whole disk | `check_installed_game` refuses it after the `.msi` test and before the folder is looked through, when the real data folder or `native/pc` is in it; a folder deeper inside stays allowed |
| links to folders around the game (ruling of 2026-12-30) | the guard knew only the folders being copied | `keep_out(from, to)`: the real `to`, all that hold it, and all that hold `from` are never entered, by the copy (discs that are folders too) and by the check. Folders are compared by path and by volume and number (Unix), so `/System/Volumes/Data/...` is known too |
| names like helpers in archives (direction of 2026-12-30, for the TA to rule on) | `is_helper` finds "patch" in `Dispatch.exe` | `how_helper` in `rank.rs`: doubtful only when the word is inside a longer one; it ranks below a launcher and is asked about only beside an installer or an ordinary game. A word by itself, a known tool, or the word with a common one (`autopatch`) is a helper as before |
| `copy_tree` needs a guard against link loops | still so (`is_dir()` follows links); `copy_root` uses it for disc folders too | links are followed as today, but a link to a folder that is being copied already (the list of real folders above it) is left out, with a log line. That also ends two links that point to each other |

Two callers must not change: discs that are folders (`copy_root`) and the archive's move. `gptk.rs` has a `copy_tree` of its own: not touched.

Files: `wine_installer.rs` only. Its texts reach the page as they are.

| ID | Test |
|---|---|
| B1 | A folder with `readme.txt`, `data.bin`, `a.dll`, and one with only `unins000.exe`: the message; no engine is asked for, no `<id>/`, the list of `native/` as before |
| B2 | `.msi` with "installed already": the message, Wine is not called |
| B3 | The programs are gone after the copy, and only a helper is left after the copy: the text of 71, nothing is added |
| B4 | An installer that leaves nothing: the old text; the three tests that hold it today stay as they are |
| B5 | A link to its own parent folder, and two links in a circle: the copy ends, all real files are there. A plain link to a file and to another folder: copied as today |

### Step 5b: the page and the guides
Built already in 5a: the result cards, the tight-space block, all failure texts. Left:

| Part | What the code needs |
|---|---|
| The question (S8, T40 to T43) | `archiveReducer`: phase `asking` with the rows and the choice; `TEMP_ASK` goes. `isBusy` stays false in it. A radio list in `PcWizard.svelte`; Next calls `resolvePcArchive`, then the existing hand-over |
| **Leaving while the question is open** | `releaseArchive` knows the job only through `w.archive`, which is set after the hand-over. In `asking` it must take `arc.outcome.job`, else Cancel, another file and closing the wizard leave the files until the next unpack or start |
| REQ-WIZA-32, one figure | the text "about N GB is assumed" uses `unpacked_bytes`; the spec wants N **with the margin**: `plan.space.needed` |
| `mock.js`, `api.js` | `resolve_pc_archive`; a scenario `#archive=ask`. The backlog rows WIZ-ARCHIVE-MOCK and -SHOTS stay their own, but for this one picture |
| Guides | `PC-INSTALL.md` has its archive part (REQ-WIZA-60). Take out "(hypothesis: ...)" there. **`USAGE.md` has no word about archives of Windows games** (REQ-WIZA-61): one sentence in its Windows part. REQ-WIZA-62 is done |

**The question at quitting (S14): a choice for the PM and the Designer.**

| Option | For | Against | Cost |
|---|---|---|---|
| **A. Keep the system's dialog of 3b (recommended)** | same words; also answers when the page hangs or is hidden; built | does not look like the app's own boxes (VW42) | 0 |
| B. The app's own box, as the screen spec and 11e have it | one look | one more event and one more command for the answer; a page that does not answer would make vuretro impossible to quit, so it needs a second way out | 40 min and a test round |

With A: VW42 is checked by the words only, 11e point 1 ("no system dialog left") falls, and the event `pc-archive-close-asked` goes out of INTERFACE-SPEC. The plan below assumes A.

| ID | Test |
|---|---|
| C1 | Reducer: `ask`, choose, answer, failure, reset; a late answer of an older file is dropped |
| C2 | Cancel, another file and closing in `asking` each discard the job, once |
| C3 | "None of these": discarded, T43, the file button has the focus |
| C4 | Words T40 to T43; at most 5 rows and the last one; arrow keys, Enter, the pad (VW20 to VW28) |
| C5 | The assumed size is the figure with the margin |
| C6 | `USAGE.md` and `PC-INSTALL.md`: the text search of REQ-WIZA-60 and 61, by reading |

### Order and slices
| # | Slice | Who | Min | Waits for |
|---|---|---|---|---|
| 1 | 3b-A, 3b-B, 3b-C (11f) | Engineer, Tester | 40, 40, 40 | nothing |
| 2 | 4b-1: `decide`, `job`, the map, A1 to A5 | Engineer | 45 | 3b merged (same places in `job.rs`, `native_installer.rs`) |
| 3 | 4b-2: `core`, command, A6, A7, handoff | Engineer | 25 | 4b-1 |
| 4 | test of 4b | Tester | 35 | 4b-2 |
| 5 | 2: B1 to B5, handoff | Engineer | 45 | **WIN-41 merged** (`wine_installer.rs`: one item at a time) |
| 6 | test of 2 | Tester | 30 | slice 5 |
| 7 | 5b-1: reducer, list, leaving, C1 to C5 | Engineer | 45 | 4b merged |
| 8 | 5b-2: mock, one picture scenario, guides, changelog, handoff | Engineer | 30 | 5b-1 |
| 9 | test of 5b | Tester | 40 | 5b-2 |
| 10 | WIZ-ARCHIVE-CRASH | | | 3b and 2 merged, as before |

- **Only step 2 must wait for WIN-41.** 3b and 4b meet it in `ports.rs` and `service.rs` only: WIN-41 adds a field to `NativeSpec` and `Running`, these add methods beside the archive ones. The later one merges `main` first.
- Step 2 and 4b share no file, so step 2 may go first if WIN-41 is merged first. 5b needs 4b, not 2.
- No new ADR: ADR-004 names the command and the outcome; `size` is a new field of a row that no build has sent. INTERFACE-SPEC 2.3 follows after the merge of 4b (TA).
- **Real runs that no test replaces:** an archive with an installer and a game in it; a picked folder without a program; a kill during an unpack and the next start.

## 11h. After 4b was built: rulings, and what changes for 5b (TA, 2026-12-30)

By reading: design/WIZ-ARCHIVE-4B at 6a3d4ebe (code ce433e1c), the page as in main cf272dbf. Nothing was run. Only what differs from 11g is here.

**4b conforms to 11g. No code change is needed before its merge.** All six points of the handoff are accepted. The test in `wine_installer.rs` (point 2) is right: 11g kept that file closed only because of WIN-41, now merged. The unused answer for a disc (point 5) stays.

### Discard becomes async, in 5b-1
`discard_pc_archive` runs in `blocking` and returns `Result<(), String>`. Until then nothing gets worse: today's page never calls `resolve_pc_archive`, so no discard can wait for one.

| Order | Risk | Rule |
|---|---|---|
| Discard, then a new unpack at once | Not to the files: each job has its own folder, and both take a job out of the map under its lock. **But the free space is measured while the old files are still going**, so "Not enough free space" may be said wrongly | the page keeps the promise of the last discard **outside the component** (it outlives a closed wizard) and waits for it before `inspectPcArchive`. The card "Looking inside" already shows then; after the wait it is checked that this pick still counts. The discard of `arc.orphan`, not awaited today, goes the same way |
| Answer, then discard | none: whichever comes first, the files go; the late answer is dropped | none |
| Quit during a discard | the rest goes with the sweep at the next start | none |

Closing the wizard and opening the file chooser do **not** wait for the discard: with nothing on the screen to say so, the wizard would seem stuck.

### The question at quitting: option A stands
Nothing in 4b speaks against it. While the question is open no unpack runs (`archive_job_running` is false), so quitting asks nothing and the unpacked files go at the next start. Accepted: the archive is untouched, only the wait is lost.

### Corrections for 5b-1
| 11g says | Today's code | Do |
|---|---|---|
| phase `asking`, `isBusy` false in it | the reducer drops `failed` when not busy, and `outcome` when not `unpacking` | both are taken in `asking` too. `busy` keeps the question and its choice, and shows only the title of `busy` ("Another install is still running") above the list, because its second line, "choose the file again", is untrue here (the Designer confirms); every other error ends in `failed` |
| Next calls `resolvePcArchive` | a second press would get "not there any more" while the first one succeeds | a mark `resolving` in the state: Next, Back, the rows and the file button are off, **Cancel stays on** |
| the existing hand-over | it stands inside `takeArchive` | make it a function of its own, used by both. The answer shows the usual result card, and stays on Requirements: the block for little space (T22) must be seen |
| (nothing) | `canGoNext` wants `w.installer`, so Next would be off with "Choose the installer of the game" | in `asking` the gate is open |
| T43 after "None of these" | phase `cancelled` always says "Unpacking was cancelled" | a phase of its own, `declined`; the focus goes to the file button as after a cancel |
| arrow keys, Enter, the pad | the pad now stays inside the open dialog; the wizard is one, so nothing is to be added. It measures the `input` itself | the radio covers its whole row (44 px), not a dot of 14 px; Enter in the list presses Next by a key handler |

The data notices and the backup cards do not touch the wizard. More tests, beside C1 to C5:

| ID | Test |
|---|---|
| C7 | `busy` keeps the question and its choice; another error ends it; a second Next while `resolving` sends nothing |
| C8 | A new pick calls `inspectPcArchive` only after the last discard ended, also in a new wizard and after an orphan; a pick cancelled during that wait calls nothing; closing does not wait |
| C9 | `commands/pc.rs`: the source has `discard_pc_archive` as `async` with `blocking` |

### Corrections for 5b-2
- `OUT_ASK` in `pcarchive.fixtures.js` has one row and no `size`: give it an installer and two programs with sizes. The fixtures of an assumed size get their own `space.needed`, else C5 proves nothing. The two tests that hold the "not available in this build yet" text go with it.
- `mock.js`: `resolve_pc_archive` answers by the kind of the row; add `busy` once, as an extra word of the scenario like `hold`.

Slices: 5b-1 becomes **two runs**. 5b-1a, 35 min: reducer, gate, words, C1, C5 and the reducer part of C7. 5b-1b, 40 min: list, answer, leaving, async discard, C2 to C4, C7 to C9. 5b-2 stays at 30 min. `commands/pc.rs` changes, so the checks of `src-tauri` belong to 5b-1b.

## 12. Risks, deviations to raise, and items for the PM

1. REQ-WIZA-41 for rar: bounded by the largest single entry (3.1). Needs the BA/stakeholder to accept the wording or choose option B.
2. REQ-WIZA-03 says "the same `inspect` call": this design has one UI door (`routeFor`) and a different backend command; `inspect_pc_installer` given an archive path returns a clear error pointing to the archive command. If the BA wants literally one command, say so; the cost is a union reply type.
3. REQ-WIZA-14's fixture (a `redist/vcredist_x64.exe` and `Launcher.exe` beside `BBCF.exe`) is not the real archive (Domain-expert, seen). Use the BlazBlue-shaped fixture of 4.2 as the main one.
4. REQ-WIZA-43's "process no longer running" is replaced by the lock; the Tester's hand test "kill the app mid-unpack, restart" proves it.
5. A crashed install leaves `<data>/native/pc/<id>/` with an `installing` mark and nothing cleans it (read: `install_game` cleans only on a returned error). Not in scope; log it as a backlog row (PM).
6. Peak disk for a disc image in an archive is about 2N (3.5); and the Wine prefix may be a real copy on non-APFS volumes (not measured).
7. `unpack_into_game` of a library entry (REQ-31) keeps the old "marker + `game` folder" shape; only its root rule and checks change.
8. Hidden folders under `native/pc/`: the Engineer must check that `found_native_games`, the storage report and any scan of `native/` ignore `.arc-*` and `.del-*` (not verified; `service.rs` reads `native_dir()` entries and parses `game.json` only, read, but the storage report was not read).
9. Q-14 (`nobase` / missing runtimes) can make outcome (b) install fine and fail at first run; the app would say "installed". The PM should decide whether the summary says anything (not a design matter).
10. Volume names on Ubuntu are device names (9).

## Not verified

Nothing was built, run or measured. Read only: the files in `sources`. Not read: `installer_kind::detect` body beyond its signature, `pe_info`, the storage report code, `ui/src/lib/mock.js`, the Designer's materials (none exist for this item yet), `copy_prefix`. Not verified (E0c lists the ones the Engineer checks): `File::try_lock` stability and semantics on each OS (from my knowledge of the Rust 1.89 release notes); `remove_dir_all` not following links (from my knowledge of the 1.58 fix); zstd's default window; the 7z and rar symlink/attribute handling; whether the `sevenz_rust2` reader exposes the dictionary size before decoding; whether `unrar` creates links; every figure in section 8; `sysinfo` behaviour on APFS firmlinks and with network mounts; the rar fixture. The licences were not re-read except the `unrar_sys` text already quoted in ADR-003. The Domain-expert's report is a draft (`status: draft`); its docs-labelled claims (repack layouts, Wine behaviour, the runtimes BBCF needs) were not checked by me; the spec revision 3 carries them as hypotheses where the report did. I read revision 3 only in the lines the coordinator named (RULE-WIZA-07, REQ-WIZA-14, 18, 19, 55 to 58, Q-14, section 5), not in full. `winetricks` was not run.

## 13. Spec section 5, answered (the four points and the disc handover)

| Point | Answer | Where |
|---|---|---|
| 1. Stop signal and progress callback on `extract` change a signature | Yes, library-internal only: `extract_with(&Control)` is new; `extract(archive, dest)` stays as a wrapper with the same text errors, so the library import is untouched. rar stops between entries only | 3.1 |
| 2. `inspect` as a long command with progress and a question | Not one long `inspect`: a short list command, a long unpack command with events, and the question answered by returning an outcome plus a second short call. New IPC commands and one event kind: ADR-004 | 3.2, 6, ADR-004 |
| 3. Free-space reading | sysinfo `disk` feature (verified in the local registry source) behind a `FreeSpace` trait; no new crate | 3.3 |
| 4. Start-up cleanup | Yes, a new background task: lock plus marker plus strict name rule, never outside `pc_dir`; plus `.del-*` | 3.4 |
| REQ-WIZA-19 handover to the disc flow | The unpacked `.iso` stays in staging; the outcome `disc` carries `PcInstallerInfo` from `inspect_installer` of that file, and `install_pc_archive` calls the existing `install_game(file = staged .iso)`; no change to the disc flow itself. Only `.iso` is read by that flow (`is_iso`, read); `.bin+.cue`, `.mdf` give `unsupported_disc{ext}`. Peak about 2N | 3.5, 5.2 |

So the BA's statement "the architecture does not change" holds for layers, ports and stored formats; it does not hold for the IPC surface (new commands, one event) and for two new temporary on-disk artefacts (marker, lock), which is why ADR-004 exists.

## 14. Issue kinds and the Designer's strings (screen-spec.md, T01..T83)

Checked against the strings table of `screen-spec.md` (read, section "strings"). `issueText(e)` in `pcarchive.js` takes a string (old commands) or an object with `kind`.

| Kind (or field) | String | Note |
|---|---|---|
| `not_readable{format}` | T50 | `{fmt}` from `format` |
| `no_windows_program{console_hint}` | T51 (false), T52 (true) | |
| `protected{format}` | T53 | |
| `nested` | T54 | |
| `split` | T55 | |
| `unsafe_name{name}` | T56 | `{name}` is the first offender |
| `no_game_program{only_helpers}` | T57 | the T57 variant "no program at all" is `only_helpers: false`; this replaces the kind `only_helpers` of 3.10 |
| `name_in_use{name}` | T58 | see O-2 of the screen spec (name edited on Destination): the kind is raised by `inspect_pc_archive` with the proposed name; the BA/Designer decide the "(2)" proposal; the kind stays valid either way |
| `name_collision{name}` | T59 | |
| `not_enough_space{needed,free,volume}` | T20 + T21 | |
| `disk_full` | T23 | |
| `larger_than_declared` | T24 | |
| `cancelled` | T18 (info, not an error) | |
| plan `space.warn_after_unpack` | T22 | also used for the disc outcome |
| plan `size_assumed` | T15 | |
| plan `long_wait` | T13 and T70 (T14, T71 below the threshold) | threshold is a Rust constant |
| plan `moved_staging` | T60, first sentence only | the design never copies, so the "if a copy is unavoidable" clause of T60 does not apply |
| outcomes `installer`, `game`, `disc` | T30/T31, T32/T33, T34/T35 | `size` from the plan |
| outcome `ask` | T40 to T42 | "None of these" calls `discard_pc_archive`, then T43 (UI text, no kind) |
| REQ-WIZA-70 error | T80 | new kind `no_program_in_folder`, returned by the existing install command |
| REQ-WIZA-71 error | T81 | new kind `copied_no_program`, same command |
| runtimes failed | T62 | new boolean `runtimes_failed` on `PcInstalled` (not in 3.10 before this table; `PcInstalled` is a returned value, not a stored one) |
| progress phases and log lines | T10 (local state, shown only while the short list call runs, so P-6: it is often not visible), T11, T12, T16, T17, T61, T72, T73 | T61 and T72 are `pc-install-log` lines built in Rust (`unpack_text` for T72); T73 is the log line of the move |
| UI-only | T01 to T05, T36, T82, T83 (close guard), T43 | T82 uses the archive path and size the page already holds |

**Legacy error type.** `install_pc_game` and `install_pc_archive` return `Err` as either a plain string (all old failures) or an `ArchiveIssue` object (`#[serde(untagged)]` wrapper `PcInstallError`), so old callers keep working and the page uses one `issueText`.

**Kinds with no string in the screen spec** (the Designer should add strings, through the PM; until then the page shows the proposed fallback):

| Kind | Proposed fallback |
|---|---|
| `corrupt{detail}` | T50 (title "cannot be read", body "may be damaged"); detail goes to the log only |
| `unsupported_disc{ext}` (REQ-WIZA-19: names the format) | none fits: needs a string, for example "This archive holds a disc image in a format vuretro cannot read yet ({ext})" |
| `unsupported_format{format}` (rar switched off) | T50 is wrong (the file is fine): needs a string |
| `too_many_entries{count}` | needs a string (rare; my own proposal, drop it if the Designer prefers no string) |
| `cannot_move` | needs a string (rare; only if a rename fails across disks after the early check) |
| `io{detail}` | needs a generic string ("Something went wrong while unpacking. Nothing was changed.") |
| `busy` | needs a string, or the page prevents the second start and never shows it |

**Strings with no kind:** none left after this table (T60, T61, T62, T80, T81 got a field or a kind above).
