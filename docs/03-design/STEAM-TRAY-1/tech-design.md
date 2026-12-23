---
id: TD-STEAM-TRAY-1
status: ready
date: 2026-12-23
author-role: ta
sources: >
  docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md (Accepted 2026-12-23, CD-038; with "Revision 2026-12-23" and "(b)");
  docs/06-governance/decisions/CD-038.md (go, Q-A = R2, the acceptance gate);
  docs/02-architecture/reports/ta/2026-12-23-conformance-steam-tray-1.md (r1 conformance; the accepted departures are written into this design);
  docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md; docs/06-governance/decisions/CD-037.md;
  docs/08-implementation/reports/engineer/2026-12-23-spike-winemac.md (r2; build.sh appendix A and C; SHA table r2);
  docs/01-business-analysis/spec/steam-engine-patch.md (draft, read 2026-12-23 at the end of this design);
  docs/03-design/STEAM-1/tech-design.md (2.1, 2.3, 3.1-3.3, 4.4, 4.5); ADR-006; ADR-011;
  code read on main 68672eb, nothing run: crates/library/src/adapters/engines.rs (SIKARUGIR pin, locate, locate_or_fetch_stoppable,
  copies_dir, env_for), wine_installer.rs (dxmt_engine 944-995, prune_engine_copies 894-935, template_dir 1423-1438, make_prefix 1531-1578),
  storage.rs (cleanable, clean, size_of), steam/{mod.rs, command.rs, client.rs, setup.rs, play.rs 220-240, real.rs 242-263,
  remove.rs, matching.rs 50-60, probe.rs 65-105, tests.rs 417-560}; crates/core/src/steam.rs (STEAM_ENGINE, ENGINE_NEEDS, limits);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-winemac-trial.md (no-click part of the trial, read at the end);
  .gitignore; src-tauri/tauri.conf.json; ls of the installed data folder and the spike's out/ (read only).
  Wine behaviour cited from knowledge of the Wine source (not re-read): server directory from stat of WINEPREFIX; prefix update check
  against the mtime of share/wine/wine.inf; desktop explorer.exe started by the first process that needs it
links: STEAM-TRAY-1; ADR-012; CD-035; CD-037; CD-038; ADR-006; ADR-011; STEAM-1; STEAM-KEYFOCUS-1; SPEC-STEAM-ENGINE-PATCH
---
Role: ta

# Tech design: Steam runs on a patched copy of the Sikarugir engine (STEAM-TRAY-1, adopting ADR-012)

Level 2. Status: **ready** (2026-12-23). The stakeholder said go after the trial and accepted ADR-012 with Q-A = R2 (CD-038). The text matches the r1 build on `feature/STEAM-TRAY-1` (`a662676`), with the departures the TA accepted in the conformance review (section 15). Nothing merges before the approved spec, the five acceptance checks of CD-038 on the packaged build (section 9.4), M-01, S3 and the Tester's PASS (spec REQ-STEAMPATCH-20).

Scope chosen in CD-037: D1 (`steam.exe` gets no Dock icon) + P-a2 (Steam's tray icon gets no menu-bar item); T1/T2 dropped; constraint C-1 (no DXMT or D3DMetal on the copy); Steam keeps running until vuretro quits (D-Q05, REQ-STEAM-26 unchanged). The binary is the r2 spike build, SHA-256 `09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404`, 535,008 bytes.

## 0. Summary

| Question | Decision in this design |
|---|---|
| 1. Where `winemac.so` comes from | **R2 (accepted, CD-038; changes ADR-012 by revision (b)):** the trialled binary is committed in `vendor/wine-winemac/` beside its patch, build script and `SOURCE.md`, and embedded in the macOS app (`include_bytes!`). No release asset and no download. Q-A decided R2 (section 12) |
| 2. The engine copy | APFS clone of the stock `sikarugir-10.0` with `clonefile(2)` into `<data>/native/steam-engine/<key>/`, **not** `engine-copies/` (the DXMT cleanup would delete it). Only `winemac.so` replaced. The stock file's SHA is checked before, the new file's SHA after. Atomic rename, mark file, idempotent. Clone or nothing: never a 1 GB full copy. Any failure means the stock engine plus one log line |
| 3. The two values | `ShowInDock=n` and `ShowTrayIcon=n` under `HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver`, written with `wine reg add … /f` through the one Steam command builder (one closed `Action::SetAppDefault(AppExe, AppDefault)` variant, pairs from one const table), before every start of `steam.exe` itself; not before a hand-off to a running Steam |
| 4. Command builder and ADR-011 | One resolver gives the wine of the copy (or the stock wine) to every process run in the Steam prefix. The environment-equality test stays and gains the new actions. The ADR-011 tie does not depend on the engine path: the server directory comes from the prefix's device and inode |
| 5. Migration | Nothing stored changes. The first cold Steam start after the update makes the copy (a one-off of about a second, to be measured) and runs on it. A Steam already running on the stock engine keeps running untouched; the copy is made at the next cold start |
| 6. Tests | 22 unit tests (U-01..U-22), run on macOS with no Wine; 3 real-machine `#[ignore]` tests (R-01..R-03); 1 manual rebuild check (M-01); the acceptance on the app build is derived from the trial (section 9.4) |
| 7. Cost | Disk ≤ 10 MB real per copy; per cold start ≤ 15 ms of checks plus ≤ 2 s for the two values; the first copy ≤ 3 s once per pin; app binary +0.53 MB on macOS only |

## 1. Components and where they live

| Component | Where | New or changed |
|---|---|---|
| `vendor/wine-winemac/` | repository root | **new**: `SOURCE.md`, `patches/winemac-dock-hidetray.patch` (the r2 patch under its spike name, SHA `26199827…413e`, the only patch `build.sh` applies), `patches/winemac-tray-t1t2.patch` (the dropped T1/T2 variant, SHA `08871e38…8fcc`, kept for the record and marked **not applied, not built, not shipped** in `SOURCE.md`, the patch header and `build.sh`), `build.sh` (r2, `build.sh [--unpatched] TARBALL OUTDIR`, work folder `$TMPDIR/vuretro-winemac-build`, nothing written into the repository), `winemac.so` (the r2 binary), `SHA256SUMS.txt` (the spike's list, verbatim, paths relative to the spike folder), `COPYING.LIB` (LGPL-2.1 text) |
| `.gitignore` | root | add `!/vendor/wine-winemac/winemac.so` after the `*.so` line |
| Pairing constant | `crates/library/src/adapters/engines.rs`, next to the Sikarugir pin | **new** `STEAM_WINEMAC: Option<WinemacPairing>` (contract below) |
| Embedded bytes | the same file, `#[cfg(target_os = "macos")]` | **new** `PATCHED_WINEMAC: &[u8] = include_bytes!(<vendor path>)` |
| Engine copy | `crates/library/src/adapters/steam/engine_copy.rs`, macOS only | **new**: `ensure`, `look`, `prune`, `remove`, plus the `EngineChoice` type |
| `SteamSys` | `steam/mod.rs` | **changed**: two methods with default bodies (`steam_engine_ensure`, `steam_engine_look`) that return the stock wine, so existing fakes stay valid. `engine_wine()` keeps its meaning: the **stock** wine |
| Resolver | `SteamAdapter::prefix_wine()` in `steam/client.rs` | **new**: the only place that chooses the wine for processes in the Steam prefix |
| Command builder | `steam/command.rs` | **changed**: `Action::SetAppDefault(AppExe, AppDefault)`, closed `enum AppExe { Steam }` (`"steam.exe"`), `enum AppDefault { ShowInDock, ShowTrayIcon }`, the const table `APPDEFAULTS: &[(AppExe, AppDefault)]` (written in its order) and `APPDEFAULTS_KEY`. No string from outside reaches `reg` |
| Start | `SteamAdapter::start` | **changed**: write the values before spawning `steam.exe` when Steam itself is not running; one engine log line per cold start |
| Remove Steam | `SteamHost::remove`, `engine_copy::remove` | **changed**: the app's copies in `native/steam-engine/` are set aside one by one and deleted with the Steam folder (section 3.4) |
| Storage, DXMT cleanup | `storage.rs`, `wine_installer.rs` | **unchanged** (the copy is outside `engine-copies/`), pinned by regression tests |
| Real machine | `steam/real.rs` | **changed**: `RealSys` implements the two methods through `engine_copy`, and reads the support override `VURETRO_STEAM_ENGINE=stock` |

Nothing in `vuretro-core`, `src-tauri`, `ui/`, IPC, events, `GameView`, settings or `state.json` changes. `STEAM_ENGINE` stays `"sikarugir-10.0"` (REQ-STEAMPATCH-09).

### 1.1 Contract: the pairing (load-bearing)

```rust
pub struct WinemacPairing {
    pub engine_sha256: &'static str,        // must equal SIKARUGIR_SHA256 (U-02)
    pub stock_winemac_sha256: &'static str, // the shipped file the patch was built and checked against
    pub patched_sha256: &'static str,       // the embedded bytes (U-01)
    pub patched_bytes: u64,
    pub rel_path: &'static str,             // "wswine.bundle/lib/wine/x86_64-unix/winemac.so"
}
pub const STEAM_WINEMAC: Option<WinemacPairing> = Some(WinemacPairing {
    engine_sha256: "c6a6d9ca1a697af5e91858c81e267e87cc90097873feabce603e2e64f42fadde",
    stock_winemac_sha256: "e55ad44ff97c94921ee52810a817741f35d2b42100a0fd851f92b7f5f21981d9",
    patched_sha256: "09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404",
    patched_bytes: 535_008,
    rel_path: "wswine.bundle/lib/wine/x86_64-unix/winemac.so",
});
```

- `None` means "this pin has no patched build": Steam runs on the stock engine and the cleanup removes old copies (REQ-STEAMPATCH-13).
- Changing the Sikarugir pin without rebuilding fails U-02, so the build is caught before release.

### 1.2 Contract: the values (load-bearing; names fixed by the spec, REQ-STEAMPATCH-06)

`wine reg add "HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver" /v <ShowInDock|ShowTrayIcon> /t REG_SZ /d n /f`, for each `(exe, value)` pair of `APPDEFAULTS`, in order.

- The names are a contract between the patch and the app. U-03 reads the vendored patch text and checks that it reads exactly these names under `AppDefaults`.
- The trial's no-click part (DE, 2026-12-23, DC1 and DC2 traces) found the tray icon's owner is `steam.exe` (spec Q-05 settled), so `steam.exe` alone is right for both values. The builder takes `(AppExe, AppDefault)` pairs from the one const table `APPDEFAULTS`, so a future Steam change is a new `AppExe` variant and a table row.

## 2. Q1: where `winemac.so` comes from at run time

### 2.1 Options

| Option | What | Pros | Cons | Cost |
|---|---|---|---|---|
| R0 | Build on the user's Mac | — | needs clang, bison, the Wine tarball: manual setup. Rejected by the rules (as ADR-006 D) | — |
| R1 | Build locally with `vendor/wine-winemac/build.sh`, publish the binary as a project release asset (ADR-006 pattern), fetch it like the engines (SHA-pinned) | ADR-012 as written; no binary in git; the app binary does not grow; the source offer sits next to the binary in the release | a **publication act per pin and patch revision**, which is the stakeholder's call, and the merge then waits for it; a new download failure mode (offline, missing asset) with retry logic (spec Q-09) and its tests; the repository's release assets must be downloadable by users (not checked, ADR-006 honesty note) | about 1 day of fetch, cache and fallback code and tests (reusing `download_file` and `saved_copy`), plus an upload per revision |
| R1' | As R1, built in CI | no local builder | CI is off (the user, 2026-12-07); CI would need bison and the Wine tarball at every build | rejected for now |
| **R2 (recommended)** | Commit the trialled binary in `vendor/wine-winemac/` with its patch, `build.sh` and `SOURCE.md`; embed it in the macOS app with `include_bytes!` (precedent: the icon in `adapters/bundle.rs`). The app writes it into the copy and checks its SHA | **the shipped bytes are the trialled bytes**; no publication needed to merge; no network, no download failure path, no per-session retry; CI-checkable (U-01..U-03 hash and compare files in the repository); the source (patch and build script) sits beside the binary in the same repository | a 535 KB binary in git, +0.5 MB of history per revision (a few per year expected); it cannot be reviewed as code, so it is trusted through the reproducible build (M-01); the macOS app binary grows by 0.53 MB; the app itself distributes the LGPL binary, so the notice and source offer go with app releases | about 0.5 day (embed, write, verify); no fetch code |

### 2.2 Weighing

- **Licence (LGPL-2.1, TA reading, not legal advice).**
  - vuretro (MIT) never links or calls `winemac.so`; Wine loads it. Shipping it inside the app is aggregation of two works (LGPL §2, last paragraph).
  - The duty is the same under R1 and R2: offer the complete source, meaning the upstream `wine-10.0` tarball plus our patch and build script, and give the licence text and a notice of the change (§2(a), §6).
  - Under R2 the patch, build script and `COPYING.LIB` are in the same repository the app is released from. The upstream tarball is referenced by URL and SHA in `SOURCE.md`. I recommend a mirror of the tarball as an asset of the first app release that ships the copy, so the offer does not depend on WineHQ (LGPL §6(d), "equivalent access from the same place"). That is a publishing act: part of Q-A.
  - A variant of R2 ships the file as a separate resource in the app bundle (`tauri.macos.conf.json` `bundle.resources`) rather than inside the executable. That is a cleaner "separate file" for aggregation, but it needs the resource path passed down to the adapter (about half a day more). If the app is ever signed with a Developer ID, `codesign --deep` would also re-sign the nested `.so` and change its SHA, and the copy would then always fall back to stock. I do not recommend it now; it is the choice if the stakeholder prefers a separate file.
- **Repository size.** 0.5 MB per revision against a repository that already ignores large artefacts. Acceptable.
- **CI off.** R2 needs no CI and no network to build or test. R1' is impossible today.
- **Reproducibility.** `build.sh` gave identical bytes on two clean runs (r2). The bytes depend on the toolchain (Apple clang 21.0.0, SDK 26.5 in `LC_BUILD_VERSION`). `SOURCE.md` records the toolchain, and "reproducible" means "on that toolchain". M-01 (the Tester re-runs `build.sh` and compares the SHA) is the trust anchor for the committed binary, run once before the merge and at each revision.
- **PRO-22.** Only the PM installs tools. bison 3.8.2 (Homebrew, keg-only) is already installed by the PM for the spike. A rebuild is needed only when the pin or the patch changes, and is done by the Engineer with the installed tools. Nobody installs anything for R2 at build or test time; `cargo` alone suffices.

### 2.3 Recommendation

**R2**, with the tarball mirror attached to the first app release that ships the copy. R1 remains a sound alternative. The Engineer builds behind a seam so that Q-A does not block the work: `engine_copy::ensure` takes the patched bytes as `&[u8]` (R2 passes `PATCHED_WINEMAC`; R1 would pass the bytes of the verified download). If the stakeholder chooses R1, only the source of the bytes changes, plus the fetch, cache and once-per-session rule of spec REQ-STEAMPATCH-10 (spec Q-09: one attempt per session is right).

**Urgent, for the PM:** the r2 artefacts live only in the session scratch folder (`wine-spike/`), which a reboot clears. Copy `patches/winemac-dock-hidetray.patch`, `build.sh`, `out/winemac.so` and `SHA256SUMS.txt` into the Engineer's worktree (`vendor/wine-winemac/`) now. The SHA after copying must equal the table in section 0.

## 3. Q2: making the Steam engine copy

### 3.1 Layout

```
<data>/native/steam-engine/                     Steam only; never listed as an engine; not under engine-copies/ or steam/
├─ sikarugir-10.0-09d3028268fe/                 <key> = STEAM_ENGINE + "-" + first 12 hex of patched_sha256
│  ├─ .winemac-09d30282…a404                    mark (empty file), written before the rename
│  └─ sikarugir-10.0/                           APFS clone of native/engines/sikarugir-10.0
│     └─ wswine.bundle/{bin/wine, lib/wine/x86_64-unix/winemac.so (replaced), lib/external, share/wine/wine.inf, …}
└─ .work-<pid>/                                 only while a copy is being made
```

Why not `engine-copies/`:
- `prune_engine_copies` deletes every entry there whose name is not a current DXMT key (`wine_installer.rs:911-920`), and it runs during PC installs (`wine_installer.rs:1929`). A Steam copy there would be deleted under a running Steam.
- Storage's "Clean engine copies" also deletes the whole folder (`storage.rs:180-186`).

Why not inside `native/steam/`:
- `storage::size_of` counts cloned blocks in full (`storage.rs:9-11`), so Steam's space and Remove Steam's freed figure would grow by about 1 GB that is not real (spec REQ-STEAMPATCH-16).
- Rule D3 says nothing is made in `native/steam/` before `state.json`.

The copy is not shown on the Storage page. Its real cost is a few MB, and `size_of` would overstate it. Adding a line there would be a Designer matter and is not needed.

### 3.2 `ensure(paths, stock_wine, pairing, bytes) -> EngineChoice` (only when no process of the Steam prefix runs)

1. Without a pairing, or with the override `VURETRO_STEAM_ENGINE=stock`: prune (step 8), then return stock with reason `no-pairing` or `override`.
2. Resolve the stock root from `stock_wine` (canonical path, two levels up from `bin/wine`, as `dxmt_engine` does). It must be `engines_dir/sikarugir-10.0`, a real directory and not a link (the id is reserved, so it is always the app's).
3. **Already there?** `<key>/` exists, holds the mark for `patched_sha256`, `program_in(<key>/sikarugir-10.0)` exists, and the SHA-256 of `<key>/sikarugir-10.0/<rel_path>` equals `patched_sha256`. Then prune and return the copy. The hash costs about 1-2 ms for 535 KB. A copy that fails this check is removed and made again.
4. **Stock check.** The SHA-256 of `<stock root>/<rel_path>` must equal `stock_winemac_sha256`, otherwise return stock with reason `stock-winemac-differs`. This guards against an engine that is not the one the patch was built and checked against (A1-A3, A5).
5. **Clone.** Remove any `.work-*`. Then `clonefile(2)` (`libc::clonefile`, present in the pinned `libc` 0.2.191; `CLONE_NOFOLLOW` = `0x0001` from `<sys/clonefile.h>` is defined in `engine_copy.rs` because that crate version lacks the constant; `libc` is already a direct dependency, ADR-011) of the stock root into `.work-<pid>/sikarugir-10.0`, one call for the whole tree.
   - It preserves mtimes, which matters (risk K1, section 10). It copies symlinks as symlinks, so the framework link loops seen in the spike are not followed.
   - `ENOTSUP`, `EXDEV` or any error: remove `.work-<pid>`, return stock with reason `clone-failed (<errno>)`. **No full copy is made**, so `ENGINE_NEEDS` and the setup's space check do not change.
   - The data folder is in `~/Library/Application Support`, on the APFS system volume of every supported macOS, so this fallback is an edge case.
   - If the Engineer finds `clonefile` unavailable in the pinned `libc`, the TA rules on the alternative. `cp -c` may fall back to a full copy silently (not verified), so it is not a drop-in.
6. **Replace.** Unlink `<work>/sikarugir-10.0/<rel_path>`, write `bytes` to a new file at the same path (mode 0755), `fsync`, re-read and hash it.
   - Its SHA must equal `patched_sha256` and its length `patched_bytes`, otherwise reason `patched-sha-mismatch`.
   - Writing a new file rather than in place keeps the stock engine's blocks untouched by construction.
   - The bytes keep their embedded ad-hoc signature. Wine processes are not hardened, so library validation does not apply (spike: `codesign -v` OK). The file is written by the app, so it has no quarantine attribute.
7. **Commit.** Write the mark `.winemac-<patched_sha256>` into `.work-<pid>/`, then `rename(.work-<pid>, <key>)`. The rename is atomic on one volume. A crash at any earlier point leaves only `.work-*`, which the next `ensure` removes. Return the copy.
8. **Prune** (after 1, 3 or 7). In `steam-engine/`, delete every real directory other than `<key>` whose name is `.work-*` or holds a `.winemac-*` mark. Anything else is left alone and noted in the app log (`log::info!`, not `steam.log`). Nothing outside `steam-engine/` is touched.

`EngineChoice { wine: PathBuf, patched: bool, reason: Option<String>, build: Option<String>, made_ms: Option<u128> }`; `build` and `made_ms` only feed the log line (section 6). It is internal to the Steam adapter: no IPC, event or stored format carries it. One mutex in the adapter serialises `ensure`, so two starts never race on `.work-*`.

### 3.3 `look(paths, stock_wine, pairing) -> EngineChoice` (while processes of the Steam prefix run)

Read only: step 3 without the hash (mark plus program exist), else stock. It never makes, replaces or prunes anything (REQ-STEAMPATCH-11). Cost: two `stat` calls.

### 3.4 `remove(paths)` (Remove Steam, after the shutdown)

`native/steam-engine` must be a real directory, not a link (otherwise refused, nothing followed). Each child that is a real directory and carries a mark or is named `.work-*` is renamed to `native/.steam-del-engine-<time>-<n>` and deleted with `remove::delete`. The existing `remove::sweep` (prefix `.steam-del-`) deletes such folders at the next setup or remove after a crash. Anything else in the folder is left, and the folder itself is removed only when empty. Renaming the whole folder instead would hand any foreign content in it to a later sweep (spec REQ-STEAMPATCH-16: only the app's copies are deleted). A failure is one `steam.log` line and Remove Steam still succeeds; the leftover costs a few MB and the next `ensure` prunes or reuses it. Deleting the data folder removes everything (REQ-STEAMPATCH-17).

### 3.5 When the copy is made (answers spec Q-08)

- **Setup, step `engine`:** after `fetch_engine` returns the stock wine, `Setup` calls `prefix_wine()` (section 5), which ensures the copy. New setups therefore run `windows10`, `install` and `firstStart` on the copy.
- **Every cold Steam start** (Open Steam, Play, Uninstall-in-Steam when Steam is stopped, the first start): `ensure` runs synchronously before the values and `steam.exe`. When the copy is already there this costs ≤ 15 ms. The first time per pin it costs the clone (budget ≤ 3 s, section 8).
  - So the existing setups of spec REQ-STEAMPATCH-12 already run on the copy at their first start after the update. The spec allows a first start on stock; this design does better without breaking it.
- Not at app start and not in the background. That avoids a race with a start, and ensures the copy is made only when the prefix is idle.
- **Template:** the `prefix` step keeps the **stock** wine (`sys.engine_wine()`). `template_dir` is keyed by the wine path and its mtime (`wine_installer.rs:1423`), so the copy's path would build a second template (a 30-60 s `wineboot --init`) for no gain. The template is a different prefix and runs no Steam process.

## 4. Q3: writing the values (G-F)

- **When.** In `SteamAdapter::start(wine, arg)`, when the probe says `steam.exe` is not running (the same test that rotates `steam.log`). Then, in order: rotate the log, write the engine line (section 6), run `SetAppDefault(ShowInDock)` then `SetAppDefault(ShowTrayIcon)` with `run_bounded`, then spawn `steam.exe`.
  - When Steam already runs (a hand-off: Open Steam, `-applaunch`, uninstall, `-shutdown`), nothing is written:
    - `ShowInDock` is read by `steam.exe` at its own start;
    - `ShowTrayIcon` is read in `explorer.exe` at `NIM_ADD` (G-F), which has already happened;
    - a write would cost a Wine process and change nothing.
  - This refines spec REQ-STEAMPATCH-06 and AC-01: "before every start of `steam.exe`", which covers Open Steam, Play and the end of setup whenever Steam is stopped. See section 11, A-3.
  - "When `steam.exe` is not running" rather than "when no process runs" is deliberate. A server lingering for a few seconds after a shutdown or a `reg query` still gets the values, because `explorer.exe` reads `ShowTrayIcon` at each `NIM_ADD`.
- **How.** Through the one builder (`command::build`, same program, environment and `WINEPREFIX` as every Steam command; RULE-WINE-50). Arguments come from the closed enum: no free text can reach `reg`. Working folder `prefix/drive_c`, like `RegQueryActiveUser`.
- **Bound.** New `APPDEFAULT_WRITE = 5 s` per write, a constant of the adapter (`steam/client.rs`), since nothing in `vuretro-core` changes (section 1). On a cold prefix the first `reg` also starts the wineserver, which `steam.exe` then reuses.
  - A failure or timeout writes one `steam.log` line ("Steam's Dock settings could not be written: …") and the start goes on (REQ-STEAMPATCH-06). The defects come back for that run.
  - During setup's `firstStart`, a Stop pressed during the writes waits at most 10 s. Today's bound for that row is 2 s; the slower bound is accepted as rare and noted for the Tester.
- **Idempotent.** `reg add … /f` overwrites with the same data.
- **Steam prefix only.** The builder always sets the Steam `WINEPREFIX`. No PC-game code path knows the action (U-12, spec AC-02).
- **Engine independent.** The values are written whatever engine `prefix_wine()` chose, because they are inert on the stock `winemac.so` (spec RULE-STP-01, checked in the trial, AC-T7). Rollout and rollback order therefore do not matter, and the logic stays simple.
- **Why not read first and skip.** Reading the current values would itself be a Wine process. Reading `user.reg` directly is not allowed: it holds `AutoLoginUser` (ADR-011, SECURITY-PRIVACY 7). So the values are always written.

## 5. Q4: one wine for the Steam prefix; the ADR-011 tie

### 5.1 The resolver

`SteamAdapter::prefix_wine(&self) -> Option<EngineChoice>`:
1. `stock = self.sys.engine_wine()?` (unchanged meaning).
2. `probe = self.probe()`. If `!probe.any`, call `self.sys.steam_engine_ensure(&stock)`; otherwise call `self.sys.steam_engine_look(&stock)`.
3. Return the choice.

It is used at **every** site that runs a process in the Steam prefix:

| Site | Today | New |
|---|---|---|
| `Setup::wine()` (windows10, install, firstStart; resumed setups too) | `sys.engine_wine()` | `prefix_wine()` |
| `Setup::engine` after the fetch | stores the stock wine | stores `prefix_wine()` |
| `Setup::prefix` (template copy, no process in the Steam prefix) | engine wine | **stock** (`sys.engine_wine()`), section 3.5 |
| `start_with` (Open Steam, Uninstall in Steam) | `sys.engine_wine()` | `prefix_wine()` |
| `play` | `sys.engine_wine()` | `prefix_wine()` |
| `shut_down` (`-shutdown`, `wineserver -k`/`-w`) | `sys.engine_wine()` | `prefix_wine()` (a `look`, since processes run) |
| `signed_in` (`reg query ActiveUser`) | `sys.engine_wine()` | `prefix_wine()` |
| space check | `sys.engine_wine().is_some()` | unchanged (stock presence) |

Why one resolver matters (risk K2):
- P-a2 runs in `explorer.exe`, not in `steam.exe`.
- The desktop `explorer.exe` is started by the first process of a cold server that needs a desktop. It runs on that process's engine and lives as long as the server.
- If any process in the prefix ran first on the stock engine (for example a `reg query` from a `signed_in` call), `explorer.exe` would carry the stock driver and Steam's menu-bar item would show for that whole run.
- So no Steam-prefix process may bypass the resolver. U-14 pins it.

Why no in-memory "engine of the running server":
- The copy is made, replaced and removed only while the prefix is idle (`ensure` only when `!probe.any`).
- So `look` returns the same answer for the whole life of a server, except after an adoption (below).
- Telling which engine started a running server would need the wineserver's executable path. Its `argv[0]` may be the bare name (not verified), and sysinfo `exe()` is not read today. That is not worth adding.

### 5.2 The environment-equality test and the builder

- `command::build` is unchanged except for the new arguments. The environment is derived from the given wine: `env_for` gives `DYLD_FALLBACK_LIBRARY_PATH=<copy>/wswine.bundle/lib:<copy>/wswine.bundle/lib/external:/usr/lib`, because the clone carries `lib/external`.
- `machine_env(.., Some(SIKARUGIR))` is unchanged: `WINEMSYNC`, `ROSETTA_ADVERTISE_AVX`.
- `every_steam_command_carries_the_same_environment` and `every_steam_command_runs_the_engines_own_wine_with_its_environment_and_never_login` keep their assertions and add both `SetAppDefault` variants to their action lists (U-12).
- U-13 and U-14 add the run-level form: every command of one run is built from the same `bin/`.

### 5.3 What moving the engine path does to ADR-011 and to a running Steam

- **The server directory does not move.** Wine names it `/tmp/.wine-<uid>/server-<dev hex>-<ino hex>` from `stat` of `WINEPREFIX` (the prefix folder), not from the engine. `ServerDir` is already computed from the prefix only (`SteamSys::server_dir(prefix)`).
  - The tie (descriptors, then regions), `is_wineserver` (by file name), the loader-name test in `matching.rs:50-60` (by file name), `ChildSeen` (by PID and start time) and the Windows-path classification never look at the engine path.
  - So the tie, Play, Stop and the quit hook are unaffected. U-21 pins it with fake processes whose loader is under the copy's path.
- **Mixing engines in one server is safe within one pin.**
  - The stock engine and the copy differ in one file only: `winemac.so`, confirmed by the spike r2's no-follow manifest of 5,613 entries.
  - So `wineserver`, `ntdll.so` and the server protocol are byte-identical. A `wine` from the copy can talk to a server started from the stock engine, and the reverse.
  - The only effect is cosmetic: each new process loads the `winemac.so` of its own engine.
- **A Steam already running on the stock engine** (adopted after a crash, or a server left from before the update):
  - it keeps running untouched;
  - hand-offs (Open Steam, `-applaunch`, `-shutdown`) and `wineserver -k` are built from `look`'s answer. That is the stock engine if no copy exists yet; if a copy exists, it is the copy;
  - Steam's Dock icons and menu-bar item stay as they are for that run, because `explorer.exe` and `steam.exe` are stock;
  - the copy is made at the next cold start. Not verified at run time: trial and acceptance item A-6 (section 9.4).
- **Pre-existing, out of scope:** a Steam adopted across a Sikarugir **pin** change would meet a different server protocol ("version mismatch"). That is true today without this item; the PM may log it in the backlog.

## 6. Logging

- One line in `steam.log` per cold start, written after the rotation: `Steam's engine: the patched copy (sikarugir-10.0, winemac 09d3028268fe)` (the first 12 hex of `patched_sha256`, the same as the folder key) or `Steam's engine: the stock engine (<reason>)`.
- The reason is a fixed word plus at most an errno: `override`, `no-pairing`, `stock-not-found`, `stock-winemac-differs`, `clone-failed (errno N)`, `write-failed (errno N)`, `patched-sha-mismatch`, `rename-failed (errno N)`, `no-copy` (from `look`), and `no-copy-on-this-machine` (the trait's default, never on the real machine). It never contains raw tool output and never reaches the UI (REQ-STEAM-24).
- No line on hand-offs. A copy made for the first time adds `made in <ms> ms`, which feeds the budget (section 8).
- `ensure` called from setup writes the same line to `steam-setup.log`.

## 7. Q5: migration and a running Steam

- **Stored data:** none changes. `state.json` v1 keeps `"engine": "sikarugir-10.0"`. No version bump, no migration step (REQ-STEAMPATCH-09; spec AC-07 is the existing `STEAM_ENGINE` test plus U-20).
- **Existing setup, Steam stopped (the usual case: vuretro quits Steam on quit):**
  1. The first Open Steam or Play after the update sees `!probe.any`;
  2. `ensure` makes the copy;
  3. the values are written;
  4. `steam.exe` starts on the copy;
  5. Steam's saved login, client and games are in the prefix and untouched.
- **Prefix update check (risk K1):**
  - Wine compares the prefix's `.update-timestamp` with the mtime of the engine's `share/wine/wine.inf`. The Steam prefix was made from the stock engine.
  - `clonefile` keeps the mtime, so Wine sees the same timestamp and does **not** run `wineboot --update` (the "Wine configuration is being updated" window, about 30 s).
  - A plain `cp -R` would change the mtime and trigger an update at each switch between stock and copy.
  - U-04 checks the mtime is preserved; acceptance item A-5 checks that no such window appears.
- **Steam already running on the stock engine** (vuretro crashed earlier and adopted it): section 5.3. Nothing is made or switched under it (REQ-STEAMPATCH-11, U-10). The next cold start moves it over.
- **Downgrade:** an older vuretro ignores `native/steam-engine/` (about 0 bytes of real space) and the values, which are inert on stock.

## 8. Q7: performance and disk budget

| Item | Budget | How it is measured |
|---|---|---|
| Real disk per copy (APFS) | ≤ 10 MB: the 535 KB file plus directory metadata for about 5,600 entries | R-01: `statfs` free blocks before and after `ensure` on the installed engine, in a scratch data folder; the figure is reported, and noise from other writers is accepted |
| First copy (once per pin, per Mac) | ≤ 3 s, release build | R-01 times `ensure`; the `made in <ms> ms` log line on the first real start |
| `ensure` when the copy exists (every cold start) | ≤ 15 ms (hash of 535 KB plus a few `stat` calls) | U-05 asserts no clone happens; R-01 times the second call |
| `look` (hand-offs, shutdown) | ≤ 1 ms | by construction (two `stat` calls); not measured |
| Writing the values (cold start only) | ≤ 2 s added to a cold Steam start; 0 on a hand-off | `steam.log` timestamps around the two writes in acceptance A-1, five cold starts (the median is reported). If it is over budget, the TA rules (option: one `reg import` from a file in `drive_c`) |
| Steady state (Steam idle, in game) | no change: D1 acts at window or activation time in `steam.exe`, P-a2 once per `NIM_ADD` in `explorer.exe`; no polling, no monitor (T2 dropped) | the existing in-game CPU check (≤ 1 % of one core, DEF-STEAM3-07 method) re-run once in A-2 |
| vuretro start | no change: nothing runs at app start | — |
| App size | +0.53 MB in the macOS executable only (`cfg`); Linux and Windows builds unchanged | the size of the release binary, before and after |

## 9. Q6: test strategy

The Engineer writes the U tests first. They must fail before the code. Tests use temporary data folders with a small **fake engine tree**: a few files including `wswine.bundle/bin/wine`, `lib/external/`, `share/wine/wine.inf` with a set mtime, `lib/wine/x86_64-unix/winemac.so` with known bytes, and a symlink loop. A test pairing (`WinemacPairing` built in the test) points at fake bytes, so no test depends on the real engine.

Clone and write failures are injected through a seam: `ensure` takes `clone: fn(&Path, &Path) -> io::Result<()>` and the bytes as arguments, and the real code passes `libc::clonefile` and `PATCHED_WINEMAC`. The adapter-level tests use the existing fake `SteamSys` (`tests.rs`, `Bed`) with the two new methods overridden.

No test starts Wine or Steam or touches the network. The temporary folders of the macOS test runs are on APFS. U-04..U-09 need a real `clonefile`, so they are `#[cfg(target_os = "macos")]` like the rest of the Steam adapter. Linux and Windows CI compile none of it.

### 9.1 Unit tests (run locally on macOS; CI-capable on a macOS runner; no Wine)

| ID | Test (suggested name) | Asserts | Spec AC |
|---|---|---|---|
| U-01 | `the_embedded_winemac_is_the_pinned_build` | SHA-256 and length of `PATCHED_WINEMAC` equal `STEAM_WINEMAC`'s | AC-11 (code half) |
| U-02 | `the_patched_winemac_is_paired_with_the_current_sikarugir_pin` | if `STEAM_WINEMAC` is `Some`, its `engine_sha256 == SIKARUGIR_SHA256` and every SHA field is 64 lowercase hex | AC-08 |
| U-03 | `the_vendored_patch_and_source_record_match_the_app` | `vendor/wine-winemac/*.patch` reads `ShowInDock` and `ShowTrayIcon` under `AppDefaults`, the same strings as `AppDefault`'s; `SOURCE.md` names the same patched SHA, the base tarball SHA `c5e0b3f5…3601` and LGPL-2.1-or-later | AC-11 |
| U-04 | `the_copy_is_a_clone_with_only_winemac_replaced` | after `ensure`: every file and link of the copy equals the stock tree except `rel_path`; `rel_path` has the patched bytes; the `wine.inf` mtime is equal; the mark is present; the stock tree's manifest is unchanged; the returned wine is the copy's `bin/wine` | AC-02, AC-04 |
| U-05 | `a_ready_copy_is_used_again_without_cloning` | second `ensure`: the clone seam is not called and the same path is returned | AC-04 |
| U-06 | `a_failure_while_making_the_copy_leaves_nothing_and_falls_back` | a failure injected after the clone (write error; wrong bytes for the SHA): no `<key>`, no `.work-*`; stock returned with a reason | AC-04, AC-05 |
| U-07 | `a_stock_engine_whose_winemac_differs_gets_no_copy` | stock `winemac.so` not equal to `stock_winemac_sha256`: no clone, stock returned, reason `stock-winemac-differs` | AC-05 |
| U-08 | `no_full_copy_when_the_volume_cannot_clone` | the clone seam returns `ENOTSUP`: stock returned; no copy and no extra files under `native/` | AC-05 |
| U-09 | `stale_copies_and_work_folders_are_pruned_and_nothing_else` | entries with another key's mark and `.work-*` are deleted; an unmarked foreign folder, `engines/`, `engine-copies/` and `steam/` are untouched | AC-08 |
| U-10 | `nothing_is_made_or_removed_while_the_prefix_runs` | fake probe `any = true`: `ensure` is never called, `look` is; with a ready copy, `look` returns it; without one, stock; no file changes | AC-06 |
| U-11 | `the_dxmt_cleanup_and_storage_clean_never_touch_the_steam_copy` | `prune_engine_copies` and `storage::clean("engine-copies")` leave `native/steam-engine/` intact | (regression, section 3.1) |
| U-12 | the two existing builder tests, extended | `SetAppDefault(ShowInDock/ShowTrayIcon)`: exact arguments `reg add "HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver" /v <name> /t REG_SZ /d n /f`; same environment as every other action on the four machines; absolute program, not under `/usr/bin`, `/bin`; no `-login` | AC-01, AC-02 |
| U-13 | `a_cold_start_writes_both_values_then_starts_steam_on_the_same_engine` | fake records the built commands: ensure, then `ShowInDock`, `ShowTrayIcon`, then `steam.exe`, all from the copy's `bin/`; with Steam running (hand-off) no `SetAppDefault` is built; with only a lingering server (`any`, not `steam`) the values are still written | AC-01 |
| U-14 | `every_process_in_the_steam_prefix_uses_the_resolved_engine` | setup (windows10, install, firstStart), Open Steam, Play, Uninstall, `signed_in`, `shut_down` (`-shutdown`, `-k`, `-w`): every built program is under the copy; `make_prefix` gets the stock wine | AC-03 |
| U-15 | `a_failed_value_write_is_logged_and_steam_still_starts` | fake `run` errors or times out on `SetAppDefault`: one `steam.log` line; `steam.exe` spawned | AC-01, AC-05 |
| U-16 | `one_engine_line_per_cold_start_and_none_on_hand_off` | exactly one `Steam's engine:` line after a cold start (copy or stock with a reason), none after a hand-off; no hash or raw output in any `SteamIssue` | AC-05 |
| U-17 | `remove_steam_removes_the_copy_and_sweeps_a_leftover` | Remove Steam: `native/steam-engine` gone, stock engine intact; a `.steam-del-engine-*` left by a crash is swept; a link at `native/steam-engine` is refused and not followed | AC-10 |
| U-18 | `the_support_override_forces_the_stock_engine` | `VURETRO_STEAM_ENGINE=stock` gives stock with reason `override` and no clone (the variable is read once in `RealSys` and passed in, so the test needs no process-wide environment) | — |
| U-19 | `no_metal_renderer_on_the_steam_path` | the copy holds no `winemetal.so`; no Steam command sets a DXMT or D3DMetal override or variable; the Steam path never calls `dxmt_engine` or the GPTK setup | AC-09 |
| U-20 | (existing) `STEAM_ENGINE` / `SetupRecord::new().engine` test, plus a v1 `state.json` read unchanged after a cold start on the copy | the record is not rewritten with another engine | AC-07 |
| U-21 | `the_prefix_tie_does_not_depend_on_the_engine_path` | fake processes with the loader under `steam-engine/…/bin/wine` are tied and classified as before; `server_dir` depends only on the prefix | (ADR-011) |
| U-22 | `pc_games_never_get_the_steam_copy` | `engines::locate`, `engine_for` and `list` for `sikarugir-10.0` and the default return paths outside `steam-engine/`, before and after a copy exists | AC-03 |

### 9.2 Real-machine tests (`#[ignore]`, run by exact name on this Mac; they read the installed engine, start no Wine)

| ID | Test | Asserts |
|---|---|---|
| R-01 | `real_steam_engine_copy_on_the_installed_engine` | `ensure` on the installed `sikarugir-10.0` into a scratch data folder: ≤ 3 s first, ≤ 15 ms second; a no-follow manifest differs in one line (`rel_path`); `codesign -v` passes on the new file; `wine.inf` mtime equal; real disk change ≤ 10 MB; scratch removed afterwards |
| R-02 | `real_a5_exports_of_the_patched_and_stock_winemac` | `nm -gU` of both: the only difference is `_macdrv_functions` (ruled, C-1); any other difference fails. Run at every pin or patch change |
| R-03 | `real_a1_imports_resolve_against_the_installed_engine` | every `ntdll`/`win32u` import of the embedded build is exported by the installed engine's `ntdll.so` and `win32u.so` (spike method) |

**M-01 (manual, Tester, before the merge and at each revision):** run `vendor/wine-winemac/build.sh` twice from the verified `wine-10.0` tarball on the recorded toolchain. Both outputs must equal the committed `winemac.so` (SHA). The tarball is data; only our script runs it. This needs bison, which the PM installed, and network for the tarball. It is not a cargo test.

### 9.3 What CI could run (CI is off; for when it returns)

On macOS: U-01..U-22 (U-04..U-09 need APFS temporary folders, which macOS runners have). Linux and Windows: compile only. R-01..R-03 and M-01 never run in CI.

### 9.4 Acceptance on the app build, derived from the trial

**Merge gate (CD-038):** on the packaged build with the stakeholder's own Steam: (1) signed in, the library, the store and a game install work; (2) 5 starts of Steam; (3) vuretro's Open Steam; (4) 5 minutes of a game in fullscreen; (5) one D3D11 game started through Steam. Each is reported as run (result) or not run; the merge waits for all five. A-1..A-7 below are run in the same session where they apply.

These run after the spike trial passes (spec 6.2, AC-T1..T9), on the app built from the branch, with the stakeholder's own Steam setup. The stakeholder only clicks and looks; the team reads logs and `ps`. They refine the spec's AC-A1..A4.

| ID | Check | Spec |
|---|---|---|
| A-1 | Five cold starts (Open Steam ×3, Play ×2): one Steam Dock icon, no Steam menu-bar item, `steam.log` says "the patched copy"; value-write time from the timestamps (median ≤ 2 s) | AC-A1, AC-A2 |
| A-2 | Play a Steam game: keys without a click (STEAM-KEYFOCUS-1 with an accessory `steam.exe`), Stop ends it, Steam stays with no menu-bar item, Open Steam brings the window; in-game CPU ≤ 1 % | AC-A2 |
| A-3 | Quit vuretro with Steam idle: no process of the prefix left, within 35 s | AC-A3 |
| A-4 | One imported Windows game on `sikarugir-10.0`: its `wine` process path is under `native/engines/`, never `steam-engine/` | AC-A4 |
| A-5 | First start after the update on the existing setup: no "Wine configuration is being updated" window, no new sign-in, games all listed; the copy's `made in` time ≤ 3 s | AC-A1 |
| A-6 | With `VURETRO_STEAM_ENGINE=stock`: two Dock icons and the menu-bar item come back (values inert), the log says `override`; then without it, the next cold start is on the copy | AC-T7 in app form |
| A-7 | Remove Steam (only if the stakeholder agrees to set Steam up again; otherwise on the G-1 test data folder): `native/steam-engine` gone | AC-10 |

## 10. Risks

| ID | Risk | Likelihood / impact | Mitigation |
|---|---|---|---|
| K1 | Copy mtimes differ, so Wine updates the prefix at every switch (30 s window, ping-pong between stock and copy) | high if `cp -R` were used / medium | `clonefile` keeps mtimes; U-04; A-5 |
| K2 | A Steam-prefix process started on the stock engine starts `explorer.exe` on stock, so the menu-bar item shows for that run | medium / low (cosmetic) | one resolver for every site (U-14); left only after an adoption, which heals at the next cold start |
| K3 | The DXMT cleanup or storage Clean deletes the Steam copy under a running Steam | certain if the copy were placed in `engine-copies/` / high | separate folder `native/steam-engine/`; U-11 |
| K4 | The tray icon's owner is not `steam.exe` (spec Q-05) | **settled 2026-12-23**: the trial traces show `steam.exe` (DE trial report) / — | a later Steam update could move it: the builder takes `(exe, value)` pairs from one const table, so the fix is a spec revision and a constant |
| K5 | An accessory `steam.exe` changes keyboard focus or Cmd-Tab (STEAM-KEYFOCUS-1 yields to bundle id `org.winehq.wine`; accessory apps can still be activated, doc/knowledge) | low / medium | trial AC-T9 observation; A-2 |
| K6 | The committed binary cannot be reviewed as code | — / medium | M-01 reproducible rebuild before the merge and per revision; U-01; `SOURCE.md` |
| K7 | Toolchain drift (SDK or clang update) breaks byte reproducibility | medium / low | `SOURCE.md` records the exact toolchain; a rebuild on another toolchain is a new revision with a new SHA, A1-A3, A5 and a short re-trial |
| K8 | A new Sikarugir pin without a rebuild | certain at the next pin / low | U-02 fails until the pairing is updated or set to `None` (Steam on stock) |
| K9 | The r2 artefacts are lost from the scratch folder before they are vendored | high (reboot) / high (rebuild and re-trial) | PM copies them now (section 2.3) |
| K10 | Licence reading of embedding (R2) is challenged | low / medium | separate-file variant available (2.2); tarball mirror; TA reading is not legal advice |
| K11 | `clonefile` on a directory with link loops misbehaves | low / low | `CLONE_NOFOLLOW`; R-01 manifest check |
| K12 | Value writes add more than 2 s to a cold start | low / low | measured in A-1; option `reg import` in one process |

## 11. Alignment with the BA's draft spec (`steam-engine-patch.md`), for the BA through the PM

The spec was found at the end of this design. Its requirements hold. Five points differ in detail and need the BA's wording, not a stakeholder decision unless Q-A goes to R1:

| # | Spec text | This design | Proposed spec change |
|---|---|---|---|
| A-1 | REQ-08: "On another file system the copy costs about 1 GB and the space check counts it"; edge case "not enough space (non-APFS)" | clone or nothing: on a volume that cannot clone, Steam runs on stock; no full copy, no space-check change | replace with "where the disk cannot share the files, no copy is made and Steam runs on the stock engine" |
| A-2 | Section 9: "an engine copy under `engine-copies/`, using the DXMT copy's pattern"; "a new SHA-pinned download"; REQ-10, AC-05, REQ-16 mention downloads and a cached build | the copy is in `native/steam-engine/` (section 3.1); under R2 there is no download or cache | section 9 per this design; the download bullets of REQ-10, AC-05 and REQ-16 apply only if Q-A = R1 |
| A-3 | REQ-06 and AC-01: values written "again before every Steam start (Open Steam, Play, the end of setup)" | before every start of `steam.exe` itself; not on a hand-off to a running Steam (G-F makes it useless) | "before every start of `steam.exe` when Steam is not running" |
| A-4 | REQ-08: "whether the copy is made at setup, app start or background" (Q-08) | at setup's engine step and at each cold start, synchronously, ≤ 3 s once per pin (section 3.5) | Q-08 answered; REQ-12's "first start may still run on stock" can stay (it remains possible on fallback) |
| A-5 | Q-04 (publish a tools release, recommended A) | R2 recommended, which needs no tools release; the tarball mirror goes with the first app release | Q-04 replaced by Q-A below |

The spec's Q-01 (no automatic retry on stock): technically agreed, **A**. Q-02 and Q-03 are product matters with no technical objection to A. Q-09: moot under R2; under R1, one attempt per session is right.

## 12. Stakeholder question (for the PM's decision request)

**Q-A. How the patched `winemac.so` reaches the app.**

| Option | What | Pros | Cons |
|---|---|---|---|
| **R2 (recommended)** | The trialled file is kept in the repository with its patch and build script and built into the macOS app. A copy of the Wine 10.0 source is attached to the first app release that ships it | the file people get is exactly the one tried; works offline; no extra release to publish before merging; fewer failure cases | a 0.5 MB binary in the repository per revision; the app (macOS) is 0.5 MB larger; the Wine source offer goes with app releases |
| R1 | A separate "tools" release carries the file, the patch and the Wine source (as for cabextract); the app downloads and checks it | the precedent already accepted; no binary in the repository | a release to publish before each merge that changes it; a download that can fail (Steam then shows the old icons until a retry) |
| R2 without the source mirror | as R2, with a written offer of the source (on request through the repository's issues) | nothing to attach | the offer depends on WineHQ keeping the tarball, or on a request being answered |

Recommendation: **R2**. It ships the tested bytes, removes a failure path and needs no publication to merge.

**Decided 2026-12-23 (CD-038): R2.** The tarball mirror with the first app release that ships the copy is a release act, asked when a release is decided.

## 13. Slices (one branch, one merge after the go; slices for review order)

| Slice | Content | Tests |
|---|---|---|
| S1: the copy | `vendor/wine-winemac/` (from the preserved r2 artefacts), `.gitignore` exception, pairing constant, embedded bytes, `engine_copy` (ensure, look, prune, remove), the two `SteamSys` methods in `RealSys`, the Remove Steam cleanup. Not wired to Steam yet: no behaviour change on its own | U-01..U-11, U-17, U-19, U-22; R-01..R-03 |
| S2: Steam on the copy | `prefix_wine()` at every site, `SetAppDefault` actions and the start sequence, the engine log line, the override | U-12..U-16, U-18, U-20, U-21; the existing Steam adapter suite |
| S3: docs (after the go) | `THIRD-PARTY-NOTICES.md` (Wine, modified `winemac.so`), `SECURITY-PRIVACY` (an embedded, SHA-checked Wine part; values written into the Steam prefix only), SAD 5.4, 6 and 12 "Data directory" (`native/steam-engine/`), ADR-012 accepted, user guide note (BA/PM) | reading only |

Checks for the merge (decision table): `cargo fmt --all --check`, clippy `-D warnings` and tests of `vuretro-library` and its direct dependents (`src-tauri`); no UI files change. Plus R-01..R-03 by exact name, and M-01.

## 14. Rollback

1. **Support switch, no rebuild:** `VURETRO_STEAM_ENGINE=stock` (not in the UI; for diagnosis only; manual only as an override).
2. **Data:** delete `native/steam-engine/` while Steam is not running. Steam runs on stock at the next start; the values are inert.
3. **Code, small:** set `STEAM_WINEMAC = None` in a patch release. Steam runs on stock and `ensure` prunes the old copy.
4. **Code, full:** revert the merge. The older code ignores the folder and the values. No stored format to roll back.

## Not verified

- Nothing was built or run for this design. No Wine, Steam or game was started. The r2 binary, its SHA and its ABI results are the Engineer's records; I read the spike's `out/` folder listing (535,008 bytes) and did not re-hash it.
- That `clonefile(2)` clones the whole engine tree in one call, keeps mtimes and returns `ENOTSUP` rather than copying on a non-APFS volume is doc/knowledge, to be shown by U-04, U-08 and R-01. The Engineer checked that the pinned `libc` 0.2.191 exposes `clonefile` but not `CLONE_NOFOLLOW` (handoff r1).
- Wine's prefix-update check against the `wine.inf` mtime, and the desktop `explorer.exe` taking the engine of the process that starts it, are from my knowledge of Wine's source, not re-read. K1 and K2 depend on them; A-5 and A-1 test them.
- That mixing stock and copy processes in one server works at run time rests on the binaries being identical except `winemac.so` (the spike manifest). It was not run (A-6 partly covers it).
- The time and disk figures in section 8 are budgets, not measurements.
- The licence reading is mine, not legal advice. Whether the repository and its release assets are publicly downloadable is not known.
- One Mac, one engine pin, one Steam build.

## 15. As built (r1, `a662676`): departures accepted in the conformance review

Ruled in docs/02-architecture/reports/ta/2026-12-23-conformance-steam-tray-1.md; the sections above already say what was built.

| # | Departure | Ruling |
|---|---|---|
| 1 | Patch under its spike name; T1/T2 variant vendored, marked not applied; `SHA256SUMS.txt` verbatim from the spike | accepted (PM instruction; `build.sh` applies only the main patch; the shipped binary's source is unambiguous) |
| 2 | `build.sh` work folder `$TMPDIR/vuretro-winemac-build` | accepted on condition that M-01 reproduces the committed SHA from the new folder |
| 3 | `SetAppDefault(AppExe, AppDefault)` with the `APPDEFAULTS` table | accepted: it is what section 1.2 asked for; the old section 1 text was wrong |
| 4 | `APPDEFAULT_WRITE` in the adapter | accepted: the old section 4 text contradicted section 1 |
| 5 | `EngineChoice.build`, `made_ms` | accepted: adapter-internal, log only |
| 6 | Log hash `09d3028268fe` | accepted: the old `09d30282fe65` in section 6 was a typo |
| 7 | Remove Steam sets aside only the app's children | accepted: it meets REQ-STEAMPATCH-16, which the old whole-folder rename did not |
| 8 | Local `CLONE_NOFOLLOW = 0x0001` | accepted: the value matches `<sys/clonefile.h>`; use the `libc` constant when a pinned version has it |
| 9-13 | Foreign entries in the app log; extra reason words; the override prunes; test-code changes; U-03's WCHAR spelling | accepted (9-11 as written above; 12-13 are for the Tester's review) |
