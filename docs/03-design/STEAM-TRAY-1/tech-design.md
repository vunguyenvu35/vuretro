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
  Section 16 (STEAM-DOCK-2): docs/06-governance/decisions/CD-041.md; ADR-012 revision (c);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-helper-dock-icon.md; branch code at 3569cf4 (steam/command.rs,
  steam/client.rs, engines.rs, steam/engine_copy.rs, steam/tests.rs U-03), read only.
  Wine behaviour cited from knowledge of the Wine source (not re-read): server directory from stat of WINEPREFIX; prefix update check
  against the mtime of share/wine/wine.inf; desktop explorer.exe started by the first process that needs it
links: STEAM-TRAY-1; STEAM-DOCK-2; ADR-012; CD-035; CD-037; CD-038; CD-041; ADR-006; ADR-011; STEAM-1; STEAM-KEYFOCUS-1; SPEC-STEAM-ENGINE-PATCH
---
Role: ta

# Tech design: Steam runs on a patched copy of the Sikarugir engine (STEAM-TRAY-1, adopting ADR-012)

Level 2. Status: **ready** (2026-12-23). The stakeholder said go after the trial and accepted ADR-012 with Q-A = R2 (CD-038). The text matches the r1 build on `feature/STEAM-TRAY-1` (`a662676`), with the departures the TA accepted in the conformance review (section 15). Nothing merges before the approved spec, M-01, S3, the conditions of 16.6b and the Tester's PASS. The five acceptance checks of CD-038 (section 9.4) moved to after the merge (CD-041 section 7). **2026-12-23: STEAM-DOCK-2 (patch r3) is folded into this branch; section 16 is draft and adds a soak before the swap, a binary swap and one shared acceptance round after the merge (16.6b to 16.8).**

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

> DEF-034 (slice A, built and merged on 2026-12-28, 9ed4553) replaced this condition, here and in 5.1, by "only when the prefix is not live": [DEF-034 design](../DEF-034/tech-design.md).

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
  - During setup's `firstStart`, a Stop pressed during the writes waits for the write under way, at most 5 s (as built; first designed as 10 s). Today's bound for that row is 2 s; the slower bound is accepted as rare and noted for the Tester.
- **One second try (DEF-035, ruled 2026-12-29 by reading `4921e3b`; the measurements are the Engineer's, on one Mac).** This adds to the two lines above.
  - Cause: the first write also waits for the cold Wine server (about 1.2 s) and, after an update, for the first use of a new engine copy (about 2.6 s more). Together 4.2 s on a fairly quiet Mac and more than 5 s on a busy one. The write is ended, its value is missing, and the server goes on starting.
  - Rule: a value whose write failed **before a later one worked** is written once more, in order, before `steam.exe` starts. The first second try that fails ends them. When no write worked there is none.
  - Log: one line for each value written at the second try; one line that names every value still missing, each with its reason. The start goes on. The next cold start writes all of them.
  - Limits: `APPDEFAULT_WRITE` stays 5 s, because it may not be longer than `SHUTDOWN_START` (a quit waits that long, and a write is not cut short). Whether the start is given up is asked before every write, second tries included, so a quit waits for one write at most.
  - Cost: seen, about 0.8 s for each value tried again. At worst 25 s for all writes (two run out of time, then three take nearly 5 s each), against 15 s before. The budget of section 16.4 (2.5 s) is for a start with a copy used before; the first start with a new copy is outside it (8.8 s seen, once, at load about 15).
  - **The last value alone fails: no second try.** The server has answered by then, so its start is not the cause, and nothing says that a second try would help. It would cost under 1 s when it works and up to 5 s when it does not. The loss is small: `DockWhileWindow` is missing for one run, so Steam's helper keeps its Dock icon; the log names it and the next cold start writes it. Not seen so far. A real sighting reopens this.
  - Not taken: a longer limit for the first write (the quit's limits would have to change); starting the server or using the new copy before the press (a new step with its own quit and leftover rules).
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

## 16. STEAM-DOCK-2: the helper's Dock icon only while a Steam window is shown, minimized or hidden with the app (patch r3, folded into this branch)

Added 2026-12-23. Source: [CD-041](../../06-governance/decisions/CD-041.md) (Q1 = A; D-Q03 reversed; section 5: the icon stays on Cmd+H; section 6: one merge with STEAM-TRAY-1), [ADR-012 revision (c)](../../02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md), the [DE helper Dock icon study](../../01-business-analysis/reports/domain-expert/2026-12-23-steam-helper-dock-icon.md) (sections 2 and 5), and the branch code at `3569cf4` (`steam/command.rs` `APPDEFAULTS`, `steam/client.rs` `write_app_defaults`, `engines.rs` `STEAM_WINEMAC`, `steam/engine_copy.rs` `key`, `steam/tests.rs` U-03). Status: draft, for the Engineer's plan; the spec addendum (BA, `steam-engine-patch.md`) and patch r3 (Engineer) were in progress when this was written. Sections 1-15 stay valid; this section lists only what changes.

### 16.1 Components

| Component | Where | Change |
|---|---|---|
| Patch r3 (D3) | `vendor/wine-winemac/patches/winemac-dock-dynamic.patch`, **new**, applied **after** `winemac-dock-hidetray.patch` | the dynamic Dock policy of ADR-012 (c); the r2 patch stays unchanged in the folder and in the series |
| `build.sh` | `vendor/wine-winemac/` | applies the two patches in that order (an explicit ordered list, not a glob, so the dropped T1/T2 variant is never applied) |
| `SOURCE.md`, `SHA256SUMS.txt`, patch headers | `vendor/wine-winemac/` | name both patches, their order and SHA-256, and the r3 binary's SHA-256 and size; keep the "T1/T2 not applied" note |
| `winemac.so` | `vendor/wine-winemac/` | **replaced** by the r3.1 build, only after the soak and the team runs (16.6b, passed) |
| Pairing constant | `engines.rs` `STEAM_WINEMAC` | `patched_sha256` and `patched_bytes` take the r3 values; `engine_sha256`, `stock_winemac_sha256` and `rel_path` unchanged (same pin, same stock file) |
| Command builder | `steam/command.rs` | `AppExe` gains `SteamWebHelper` (`"steamwebhelper.exe"`); `AppDefault` gains `DockWhileWindow` (the string the Engineer's r3 draft reads; the spec fixes it); `AppDefault::data()` gives the written data per value (`"n"` for `ShowInDock` and `ShowTrayIcon`, `"y"` for `DockWhileWindow`); `APPDEFAULTS` gets a third row |
| Start | `steam/client.rs` `write_app_defaults` | unchanged logic: it already loops over `APPDEFAULTS`; it now passes `value.data()` instead of a fixed `n`; one log line on any failure, as today |
| `THIRD-PARTY-NOTICES.md` | root | the Wine (modified `winemac.so`) change summary gains the r3 files and date |
| Docs | spec (BA), user guide `PC-INSTALL.md` "Steam", changelog | the icon goes when Steam's window closes; D-Q03 reversed |

In `src-tauri`, only Open Steam changes: it yields the front to Wine (`front.rs`, `commands/steam.rs`; K24). Nothing in `vuretro-core`, `ui/`, IPC, events, settings or `state.json` changes. `engine_copy` code does not change: the new key follows from the new `patched_sha256`.

### 16.2 Contract: the third value (load-bearing)

```rust
pub const APPDEFAULTS: &[(AppExe, AppDefault)] = &[
    (AppExe::Steam, AppDefault::ShowInDock),                        // /d n
    (AppExe::Steam, AppDefault::ShowTrayIcon),                      // /d n
    (AppExe::SteamWebHelper, AppDefault::DockWhileWindow),  // /d y
];
```

Built command for the new row: `wine reg add "HKCU\Software\Wine\AppDefaults\steamwebhelper.exe\Mac Driver" /v DockWhileWindow /t REG_SZ /d y /f`, through `command::build` with the same program, environment and `WINEPREFIX` as every Steam command (RULE-WINE-50).

- **Fail-safe name and data (RULE-WINE-76).** A new name, never `ShowInDock` with a new data word; a positive opt-in read with `IS_OPTION_TRUE`. On the stock and r2 drivers the name is unknown and ignored, so the helper keeps its icon (today's behaviour). On r3, a missing or mistyped value also keeps it. `ShowInDock` is **never** written for `steamwebhelper.exe` (that would be option B, which CD-041 did not keep).
- **Order and precedence.** The rows are written in order. In the driver, `ShowInDock="n"` wins over the new value, so `steam.exe` stays Accessory whatever else is set.
- **When.** As for the two values today (section 4): before each cold start of `steam.exe`, never on a hand-off. D3 reads its value in `setup_options` at the helper's process start, and the helper is always a child of the `steam.exe` started after the writes.
- **The name is a contract between the r3 patch, the spec and the app.** U-03 (extended) reads it from the vendored patch text.

### 16.2a Contract: a hidden app keeps its icon (CD-041 section 5)

"Hidden" means the whole app is hidden (`[NSApp isHidden]`): Cmd+H, Hide in the app menu or the Dock menu, or Hide Others from another app. A Steam window that Steam itself closes is not "hidden" in this sense.

- **H1, counting.** A window counts when Wine shows it and it is minimized, or it is in the window cycle with visible content and `wouldBeVisible` is true. Never test a bare `isVisible` for this: for a hidden app `wouldBeVisible` returns the visibility saved just before the hide.
- **H2, no demotion while hidden.** The process never goes to Accessory while `[NSApp isHidden]`, whatever the count is. The test sits in the delayed check itself, right before the policy change, so it also covers a quiet period that was already running when the app was hidden. While hidden, no check is re-armed (no polling).
- **H3, unhide.** The controller's `applicationDidUnhide:` calls the presence check after its existing `adjustWindowLevels`. If a window counts, nothing changes; if none does, a quiet period starts (or one already running continues) and the icon goes at its end.
- **H4, a window closed while hidden.** It stops counting at once (its order-out clears its shown state, as today). If it was the last one, the icon still stays until the app is shown again (H2), then goes by H3. A click then shows no window and the icon goes about 1.5 s later.
- **H5, a window shown while hidden.** Stock path, unchanged: `orderBelow:` unhides the app (`cocoa_window.m:1754-1755`), then H3 runs.
- **H6, hide.** No action on hide itself: no promotion and no demotion. From r3.1 on, losing active status may start one quiet period, which ends without a change (16.6a, S7). D3 does not unhide or activate by itself. When H2 keeps the icon, the check writes one trace line saying "hidden".

| Event | Hook | Result |
|---|---|---|
| Hide | none needed (`applicationWillHide`, `cocoa_window.m:2869-2872`, already saves each window's visibility) | icon stays |
| Quiet period ends while hidden | the delayed check, H2 | icon stays, no re-arm |
| Last window closed while hidden | end of `doOrderOut` | icon stays until unhide |
| Dock click, Cmd-Tab or Open Steam | macOS unhides the app; `applicationDidUnhide:` (`cocoa_app.m:2260-2263`), H3 | window back and icon stays; or no window left and the icon goes after the quiet period |

**Read in the wine-10.0 source:** `wouldBeVisible` and its comment ("would be visible if the app were not hidden"), the save on `NSApplicationWillHideNotification`, the clear in `doOrderOut` (`:1908`), the unhide in `orderBelow:`, and that Wine's reopen handler does not unhide (it relies on macOS). **Needs the trial:** that AppKit posts will-hide while the windows still read visible; that `isMiniaturized` stays true for a hidden app; the order of `isHidden` and `isVisible` changes around unhide (H2 and the quiet period are there so that this order does not matter); that a Dock click unhides the helper with its window in front; that Open Steam unhides it when its window was already shown (Wine then only activates, `makeFocused:`).

**Cmd+H itself is not certain.** The app menu's Hide item has an empty key equivalent (`cocoa_app.m:277`); only Hide Others has one (Cmd+Option+H, `:281-282`). By reading, Cmd+H with Steam in front goes to Steam as a key press and does not hide it. The rule above holds for any way of hiding. Adding the shortcut would take Cmd+H (Alt+H in Windows) away from the Windows program: not in r3 unless the stakeholder asks after the trial.

### 16.3 The binary swap and the copy key

- The swap is one commit: `winemac.so`, the r3 patch, `build.sh`, `SOURCE.md`, `SHA256SUMS.txt` and the `STEAM_WINEMAC` constant together, so U-01 and U-03 never see a half-swapped tree.
- `engine_copy::key` = `sikarugir-10.0-` + the first 12 hex of the r3 `patched_sha256`. At the first cold start after the update, `ensure` finds no folder with the new key, makes it (≤ 3 s, section 8), and prunes `sikarugir-10.0-09d3028268fe/` (it holds a `.winemac-` mark of another SHA; section 3.2 step 8). While a Steam from the r2 copy still runs, `look` answers "no copy" for the new key and the commands run on the stock engine (section 5.3: one pin, identical server); the next cold start moves over.
- No user holds an r2 copy (STEAM-TRAY-1 never merged); test machines do, and the prune covers them.
- The log line names the new 12 hex (section 6).

### 16.4 Performance budget (changes only)

| Item | Budget | How it is measured |
|---|---|---|
| Value writes per cold start | ≤ 2.5 s for the three writes (was ≤ 2 s for two); 0 on a hand-off | `steam.log` timestamps around the writes, five cold starts, median (A-1). Over budget: the TA rules (one `reg import` from a file in `drive_c`, K12) |
| D3 at run time | no timer or polling while nothing changes; one check, 1.5 s after the last counted window let go. Accepted exception: a re-check every 1.5 s while only a fullscreen transition or an emptied fullscreen Space holds the icon | the D3 trace channel: no decision lines ("keeping", "joining", "leaving", "no window holds") while Steam sits idle for 2 minutes with its window open and with it closed (trial); in-game CPU ≤ 1 % of one core with Steam's window closed (A-2 method) |
| Icon removal after close | within about 2 s (quiet period about 1.5 s plus the Dock's animation) | stakeholder's look and the trace line's timestamp against the close (trial check D2-2) |
| Disk, first copy | unchanged (≤ 10 MB real, ≤ 3 s, once per patched SHA) | R-01 re-run on the r3 bytes |
| App size | unchanged within about ±0.05 MB (the r3 file replaces the r2 file) | release binary size, before and after |

### 16.5 Risks added (numbering continues section 10)

| ID | Risk | Likelihood / impact | Mitigation |
|---|---|---|---|
| K13 | A Steam toast counts as a window and the icon flickers while the window is closed | medium (Steam's toast styles unknown) / medium | cycle-membership filter (ADR-012 (c)); trial check 6; no swap if it flickers |
| K14 | A demotion during fullscreen strands a Space or closes the window | low / high | never demote in fullscreen or a transition; trial check 7; CD-038 gate (4) on r3 |
| K15 | After a demote-promote cycle the re-opened window shows without keys (STEAM-KEYFOCUS-1 interplay) | medium / medium | stock promotion path; D3 never activates by itself; trial checks 3 and 8; A-2 |
| K16 | A demotion while active leaves a bare menu bar | medium / low | hand activation on (ADR-012 (c)); trial check 2 |
| K17 | The fold delays STEAM-TRAY-1 if r3 fails its trial | medium / medium | r3 work is a separate, revertable commit range on top of `3569cf4`; the value commit is inert on r2 (16.7) |
| K18 | `steamwebhelper.exe` is renamed or Steam moves its windows to another exe | low / low | the window stays; the icon behaves as today (the value is simply unread); a new `AppExe` row and a spec revision |
| K19 | The icon goes, or a click does not bring Steam back, when Steam is hidden | low / medium | 16.2a (H1-H3); trial check D2-9 |
| K20 | A visible window parked off-screen, in the window cycle, holds the icon after the close: the patch does not test the position (`presentsVisibleContent` tests size and shape only) | low / medium (fails safe: the icon stays) | trial check D2-2; the trace names each window shown; a position test would be a new r3.x |
| K22 | macOS returns a wrong activation policy while other processes register or end (happened in the r3 trial: the icon stayed after a close) | high on a busy Mac / medium (safe, but breaks the item's purpose) | r3.1 rules S1-S8 (16.6a); 10 closes under load in the trial |
| K23 | From r3.1 on, every app switch runs the check, so a wrong "visible" answer for a window on another Space would remove a valid icon | low / medium | `isVisible` is documented for ordered-in windows and does not depend on the Space (not run); D2-11 and the Space check in 16.7 |
| K24 | Open Steam does not yield the front to Wine (`open_steam` has no call to `yield_to_wine_now`; Play has), so on macOS 14 and later Steam may come back behind vuretro after it left the Dock | unknown / medium | by reading only; the reopen behind in the r3 trial used the scripts' hand-off. AC-A5 and AC-A6 decide. `f27e389` (reviewed by reading, accepted): Open Steam yields before it opens Steam, then every 0.5 s for at most a minute, only while vuretro is in front; not tried with a real Steam. Accepted limits: if Steam's updater window takes the front first, the renewal ends and the main window may open behind vuretro on a cold start; first-time setup and "Uninstall in Steam" do not yield, as before this change. In each case a click on Steam's icon brings it to the front |
| K21 | Open Steam brings the re-opened window up behind, found only at AC-A6, after the binary swap | medium / medium | the trial records front and keys (observation); a fail at AC-A6 goes to the PM and the stakeholder, and the swap commit can be reverted (r2 fallback, 16.8) |

### 16.6 Tests

**Red first** (they fail on `3569cf4` before the code; IDs continue section 9.1):

| ID | Test (suggested name) | Asserts | Fails before the code because |
|---|---|---|---|
| U-23 | `the_helper_gets_the_dock_only_with_windows_value` | `APPDEFAULTS` is exactly the three rows of 16.2, in order; the built third command is the exact `reg add … steamwebhelper.exe\Mac Driver /v DockWhileWindow /t REG_SZ /d y /f` with the same environment as every action on the four machines | no `SteamWebHelper` row |
| U-24 | `the_dock_value_for_the_helper_is_fail_safe` | the helper's value name is not `ShowInDock`; its data starts with `y`; no row writes `ShowInDock` for `steamwebhelper.exe`; every `ShowInDock`/`ShowTrayIcon` row writes `n` | no `data()` and no helper row |
| U-25 | `a_cold_start_writes_three_values_then_starts_steam` (extends U-13) | ensure, then the three writes in table order, then `steam.exe`, all from the copy's `bin/`; a hand-off writes none; a lingering server alone still gets all three | two writes only |
| U-26 | `one_failed_value_write_of_three_is_logged_once_and_steam_starts` (extends U-15) | a failure on the third write only: exactly one `steam.log` line, `steam.exe` spawned, the first two still written | the third write does not exist |
| U-27 | `the_vendored_patch_series_and_source_record_match_the_app` (extends U-03) | `build.sh` names the two patches in order and not the T1/T2 variant; the r3 patch reads every `AppDefault` name the app writes, as a C string or WCHAR array; `SOURCE.md` names both patch SHAs and the r3 `patched_sha256`; the `exe.name() == "steam.exe"` assertion of U-03 is replaced by "every `AppExe` name is a closed constant" | no r3 patch in `vendor/`; U-03 asserts `steam.exe` only |
| U-28 | `the_embedded_winemac_is_not_the_r2_build` | `STEAM_WINEMAC.patched_sha256 != "09d30282…a404"` and `key()` ends with its first 12 hex (U-01 then pins the bytes) | the r2 constant |
| U-29 | `an_r2_copy_is_pruned_after_the_swap` | fake tree with `sikarugir-10.0-09d3028268fe/` and its mark: `ensure` with the r3 test pairing makes the new key, removes the r2 folder, leaves a foreign folder | written with the r3 pairing fixture; red only until U-28's constant lands (it may pass early on the generic prune: acceptable, it is a regression pin) |
| U-30 | `pc_games_never_get_the_helper_value` (extends U-12, AC-02) | no PC-game code path can build `SetAppDefault`; the builder always sets the Steam `WINEPREFIX` | the variant is new |

U-01, U-02, U-04..U-22 stay and must stay green after the swap. U-29 is the one exception to "red first" and is labelled so in the test commit.

**Real machine (`#[ignore]`, by exact name, read only, start no Wine):** R-01 (the copy on the installed engine, now with the r3 bytes), R-02 (A5: the only export difference is `_macdrv_functions`), R-03 (A1 on the r3 build). **M-01** on the two-patch series: two clean `build.sh` runs equal the committed r3 SHA.

**Trial (planned before the swap; since CD-041 section 7 it is part of the round after the merge, 16.7; ADR-012 (c) gate step 2), DE and Engineer reading, stakeholder clicking, G-1 test prefix and a scratch copy:** D2-1 window open: one icon, in Cmd-Tab; D2-2 window closed: icon gone within about 2 s; D2-3 Open Steam (or `steam://open/main`): icon back, window in front, typing with no click; D2-4 minimize: icon stays, a click restores; D2-5 Cmd-Tab absent after close; D2-6 a toast while closed: no Dock flash (or recorded as not verified); D2-7 Steam window fullscreen then closed: no stuck Space; D2-8 a game started with the window closed: only the game's icon, keys with no click; D2-9 Steam's window open, then hidden: the icon stays for at least 5 s (longer than the quiet period), and a click on it brings the window back with the icon still there. For D2-9 the stakeholder presses Cmd+H first; if Steam does not hide, record that and use Hide in the app menu. Then repeat once, coming back through Open Steam. The case "last window closed while hidden" (H4) is hard to produce by hand: checked by reading, recorded as not run unless it happens. D2-10 (AC-T15) window swaps: the sign-in window gives way to the main window, and Big Picture is entered and left: the icon never leaves and returns (no "leaving the Dock" trace line during a swap, no Dock animation seen). Run D2-10 last: it needs Steam signed out, and only the stakeholder signs in; a part not run is recorded as not run. If a swap takes longer than the quiet period, the figure is revised before the swap of the binary. 5 starts for the counts; one stock-engine run with the value written: inert. A1, A3, A5 and the reproducible build come first.

### 16.6a Conformance review of the final r3, and the trial's pass/fail

Reviewed by reading on 2026-12-23: patch `fc244452…`, `winemac.so` `c1ea0e81…` ([Engineer's report](../../08-implementation/reports/engineer/2026-12-23-spike-winemac-r3.md)). H1-H6 are met, and so is ADR-012 (c) as corrected. No patch change was required before the trial; the trial then failed on D2-2, see r3.1 below. This is not a PASS.

**Rulings on the report's section 4:** (1) quiet period from the last let-go, (2) hand-off to the app in front, (3) no resettable static, (4) any minimized window counts, (6) 260 lines: all accepted, documents corrected. (5) With the scripts' hand-off, only the icon's return is pass/fail in check 3; front and keys are an observation, because vuretro's Open Steam starts from the active app and the scripts do not. The same holds for "keys without a click" in check 8. The passes are AC-A6 and AC-A8 on the packaged build.

| Check | Pass | Fail (stop and report) |
|---|---|---|
| D2-1, D2-5 | 5 of 5 starts: one Steam icon, no menu-bar item, only the main helper Foreground, Steam in Cmd-Tab; absent from Cmd-Tab after the close | any start differs |
| D2-2 | 5 of 5 closes: "leaving the Dock" at most 2.0 s after the last window let go, the icon is seen to go, another app's menu bar shows, `steam.exe` still runs | later, or the icon stays, or an empty or Wine menu bar |
| D2-3 | 3 of 3: the icon returns ("joining the Dock") and the window is shown. Front and keys: recorded | no icon or no window. Behind or no keys: record, tell the PM, **go on** |
| D2-4 | the icon stays; the icon and the tile each restore the window | the icon goes, or a click does not restore |
| D2-6 | no "joining the Dock" line and no flash during a toast | any join. No toast: "not verified" |
| D2-7 | the icon stays 30 s in fullscreen; no empty Space is left; the icon goes within about 2 s after the Space is gone, by eye (the script's figure does not apply: this path starts no "let go" line) | the icon goes in fullscreen, a stuck Space, or "keeping" lines that never end |
| D2-8 | with Steam's windows closed only the game's icon shows; closing Steam's window does not move, pause or unfocus the game. A Steam launch dialog may show the icon while it is up. Keys: recorded | a Steam icon with no Steam window, or the game disturbed |
| D2-9 | the icon stays 5 s or more and the helper stays Foreground; a click brings the window back in front. What hid Steam, and the return through the scripts, are recorded | the icon goes while hidden, or a click does not bring Steam back |
| D2-10 | no "leaving the Dock" line inside a swap, and the icon is not seen to go. A "joining" line with no "leaving" line before it is recorded, not failed | a "leaving" line inside a swap: the quiet period is revised, which is a new build. Or the Dock's system log or the stakeholder shows the icon going, with or without a trace line: stop and report |
| Idle | no decision line in 2 + 2 minutes; lines for windows Steam itself opens or hides are recorded, not failed | a repeated "keeping" line |
| Stock run | as before the change: two icons and the menu-bar item, and the icons stay after the close | any difference |
| All runs | no crash report, no version mismatch, no `err:` line from the mac driver, no macOS permission prompt | any of these |

**Changes to the report's steps** (no rebuild): start S1 with errors on, `WINEDEBUG=err+all,trace+dockpresence ENGINE=copy ./10-start.sh S1`, because the scripts' default `-all` hides "version mismatch" and `err:` lines. After S1 opens, confirm that its log holds `dockpresence` lines from the main helper's pid; if not, stop, since checks 2, 6 and 10 cannot be measured. The report's stop line for "behind or without keys" becomes record and go on.

**r3 failed check D2-2 in the trial (S1, second close, 2026-12-23): r3 is not swapped in; r3.1 below replaces it.**

What the evidence shows. The window was ordered out at 22:34:53.047 and the quiet period started at .050. No line followed, the helper stayed Foreground, and later clicks on the icon changed nothing.
- By reading, only one exit of `checkDockPresence` that can happen here is silent: "the policy does not read Regular". The silent cancel in `dockPresenceMayHaveChanged` needs a counted window, and the trace shows every window of the helper hidden. No other code in the driver cancels this timer. The main thread went on handling Dock clicks at 22:35:23 and 22:36:01, so a merely delayed timer would have fired by then.
- The macOS log shows why the read can be wrong. Another job on this Mac (a test run) was registering and ending dozens of short-lived processes: 53 check-ins in the 3 s after the close, one at 54.549, when the check was due at 54.550. At 53.915 and again at 22:35:23.812 a macOS agent logged that the **running** helper was "no longer in shared memory and so has likely quit". So macOS's shared app table gives wrong answers while it is being changed. The S1 misread at 22:29:22.936 also fell on a check-in.
- So the race is not rare: it follows process activity on the Mac. That the policy read itself was wrong at 54.55 is inferred, not logged.
- Why clicks did not heal it: activation, deactivation and reopen do not run the presence check in r3.

**r3.1: exact rules** (in the `DockWhileWindow` mode only; everything else stays as r3; main thread only)

| ID | Rule |
|---|---|
| S1 own record | `dockJoined` (starts false) says whether the patch put the process in the Dock. **No decision to leave, to skip or to start a quiet period reads `[NSApp activationPolicy]`.** |
| S2 join | `transformProcessToForeground:` with `dockJoined` false: always set Regular and run the stock block (menu, icon, activation). Set `dockJoined` true only if `setActivationPolicy:` returned YES. |
| S3 repair | With `dockJoined` true, a window counted, and the policy not reading Regular: only set Regular again and trace "repair". No menu rebuild and no activation, because the read may be wrong. |
| S4 leave | The delayed check, in this order: `dockJoined` false: trace, stop. Hidden: trace, stop (H2). Something counts: trace, keep (re-arm only for the fullscreen-only case). Otherwise hand activation on if active, set Accessory, and set `dockJoined` false only if the call returned YES. |
| S5 bounded retry | If a policy call returns NO, try again after 1.5 s, at most 3 tries in all, then trace "giving up"; the next event starts afresh. After a successful leave, one confirm check 0.5 s later: if nothing counts and the policy reads Regular, set Accessory again and trace it; at most 3 times. A join, or a window that counts, cancels retries and confirms. No timer is left running afterwards. |
| S6 no stale "pending" | Keep the deadline (system uptime) with `dockLeavePending`. If an event finds the pending flag set more than 1 s past the deadline, the timer is treated as lost: trace it and start a new quiet period. |
| S7 self-healing | `applicationDidBecomeActive:` (after its stock work), `applicationDidResignActive:` and `applicationShouldHandleReopen:` (after `unminimizeWindowIfNoneVisible`) call `dockPresenceMayHaveChanged`. If a removal was ever missed, a click on the icon, or leaving the app, removes it after one quiet period. |
| S8 trace | Every exit of the delayed check writes one line. The event function writes a line when it starts, cancels or restarts a quiet period, joins or repairs. Every policy call logs its result. When the policy reads differently from `dockJoined`, log both values. Repeated events that change nothing stay silent. |

- **Timer mode:** keep the default run-loop mode. While a menu is open or a window is being resized the check waits, then runs; it is not lost, and the policy should not change in the middle of menu tracking.
- **H1-H5 stand.** H6 changes: hiding may resign active, and S7 may then start one quiet period; it ends with the "hidden" line and no re-arm. H3 already covers unhide.
- **Known limit:** the hand-off reads other apps' policy and can also be misread. The worst case is that the next app or the Finder comes to the front instead; the trace names the pid.
- **Checks before the trial:** two reproducible builds, A1, A3, A5, a TA re-read. Suggested first, with no Wine and no clicks: a small scratch Cocoa program that reads its own `activationPolicy` in a loop while short-lived processes register, to confirm the misread on this Mac.

**Trial on r3.1** (who does what and when changed with CD-041 section 7: see "Closes by command" at the end of this section). Results of r3 do not carry over, because the join and leave paths change; only S1 had been run. So it is the planned trial once, on the new binary, with more closes:
- **5 starts, 16 closes and reopens:** 2 in each of S1, S3 and S5, and 5 in each of S2 and S4. **Pass: 16 of 16.** (r3 failed 1 of 2. A fault that hits one close in five would slip through 16 closes about 3 times in 100; a rarer one could still pass.)
- **S2 and S4 run under load:** during the closes the team runs a bounded loop of short-lived processes that register with macOS, as in the failure. The trace should show at least one line where the policy read differs from `dockJoined` and the icon still behaves. If no such line appears, record that the race was not provoked.
- D2-3 is covered by the reopens. Once each: D2-4, D2-6, D2-7, D2-8, D2-9, D2-10, idle, the stock run.
- **New check D2-11:** with Steam's window open and no other change, click the icon and switch to another app and back, 3 times: the icon stays, and no "leaving" line appears (S7 must not remove a valid icon).
- The stakeholder tries the r3.1 binary itself. By CD-041 section 7 this comes **after** the merge, on a build of `main` (16.6b).
- **Closes by command count.** The 16 closes are done by the team, by command, inside the soak of 32 (16 under load). The stakeholder closes with the X 3 times, after the merge (AC-A6). The two are reported apart, because they are not the same path:
  - *Same, by trace:* in a first run of 2 rounds on r3.1 (K0, 2026-12-23) the command hid the same main window, Steam kept running, and the icon left after 1.58 s and 1.50 s.
  - *Different:* the X leaves Steam **active**, so the patch first hands the front to another app (r3, S1: "active 1", then "handing activation"). In K0 Steam was **not active** at either close, so that step did not run. The removal follows whether or not the hand-off works.
  - So the soak proves the timer, the leave and the return, not the hand-off. Three closes would miss a fault that hits one close in three about 3 times in 10; the stakeholder is asked to report any later icon that stays.

### 16.6b r3.1: conformance, and what may merge before the stakeholder's trial

**Conformance (by reading, 2026-12-23; not a PASS).** Patch `dcb9d6dc…`, `winemac.so` `84012d62…`, two identical builds. S1-S8 and H1-H6 are met. Every exit of the delayed check, the confirm check, the join retry and the event function was followed: each exit of the three delayed functions writes a line; the event function is silent only when nothing changes.
- **Accepted: a refused leave counts as a running quiet period until its retry.** Events in between then cannot reset the three tries, and S6 still covers a lost retry timer.
- **Accepted: the confirm check reads the policy.** It only runs after macOS reported the leave as done. A wrong read there ends the confirmation early; the icon could stay only if macOS had also reported a leave it did not make. In that double fault the icon stays until the next open and close.
- **Size:** 427 added lines.

**About the cause.** The misread is reproduced outside Wine, but it covers only about 0.2 to 0.4 % of the time under load. One hit on a single check is therefore unlikely, though the elimination above leaves no other silent exit in r3. The cause of the S1 failure stays *inferred*. r3.1 does not depend on it: it also covers a lost timer and a refused call, heals on the next click or app switch, and logs every exit.

**Result of the soak and the team runs (2026-12-23, 22:55 to 23:12, G-1 test prefix, Steam signed in; the TA read the logs).** Details: section 7 of the [Engineer's r3 report](../../08-implementation/reports/engineer/2026-12-23-spike-winemac-r3.md).

| Run | Result |
|---|---|
| Soak | **32 of 32**; the icon's owner left 1.501 to 1.505 s after the window let go, the last 16 rounds under load. With the 2 probe rounds and the idle close: 35 closes, 35 leaves confirmed, no retry, no lost timer |
| Misreads | 2, neither at a delayed check: one traced with nothing to do, one 4 ms before a close, repaired |
| Without the value | after a close the helper stays in the Dock, no decision line: as r2 |
| Idle | no line in 2 minutes open and 2 minutes closed |
| Errors | no crash report, no version mismatch, no `err:` line from the mac driver |

Not covered: Steam was in the background at all 35 closes, so the hand-off of the front never ran on r3.1; no close by the X; no toast (none could be produced by command). The script's own count of leaves in the macOS log (4) is not usable, because that log dropped lines; the patch's trace and the Dock's tile lines are complete.

**What the soak shows.** 32 of 32 good closes would make a fault rate of 10 % or more unlikely (about 3 in 100 to pass by luck), whatever the cause. It did **not** hit the misread at the deciding moment; that protection rests on the test outside Wine (r3: 7 failures, r3.1: 0).

**Not tried by a person before the merge** (CD-041 section 7):

| Area | Worst thing for the user | Fails safe? |
|---|---|---|
| Close | the icon stays, as on r2; a click or an app switch starts a new check | yes |
| Minimized | the icon and the window's tile go; Steam comes back only through Open Steam (expected, not tried) or a restart of vuretro | recoverable, nothing lost |
| Hidden | the icon goes while Steam is hidden; the way back is the same | recoverable, nothing lost |
| Fullscreen, or a window on another Space | an empty Space is left, or the icon goes while the window is still open there | recoverable; quitting vuretro ends Steam |
| Toasts, icon | the icon flashes in the Dock | cosmetic |
| Toasts, focus (new with r3; r2 does not do it) | a toast that counts as a normal window, shown while Steam is out of the Dock, makes Steam join **and ask for the front**. A game from Steam's own prefix gives way to that request and loses the keyboard | **no**; nothing is lost, a click on the game gives it back |
| Window swaps | the icon goes and comes back | cosmetic |
| Games | when Steam is the active app as its icon goes, another app than the game comes to the front; the person clicks the game | recoverable |

**The toast focus case.** On macOS 14 and later Wine's request is answered only by Wine apps of the same prefix, so by reading it reaches games started from Steam, not other apps or games in other prefixes. It needs a toast that takes part in the window cycle and does not refuse activation; that Steam's toasts do neither is a hypothesis (RULE-WINE-75). The same path serves any normal Steam window that opens by itself during a game.
- **Possible rule (r3.2, not in r3.1):** when the process *re*joins the Dock and the app in front is another Regular Wine app, join without asking for the front. The first join of a process is unchanged, and so is an explicit request from Wine itself.
- **Not the wider rule** "never ask while another app is active": at Open Steam vuretro is that other app, so Steam could stay behind it.
- **Decision proposed by the TA:** not before the merge. Build it only if the stakeholder sees focus lost, with a new build, A1/A3/A5, the soak and a re-read.

None of these touches Steam's files, sign-in or downloads, and no other game or engine carries the patch. **Technically acceptable** for a merge that is followed by the stakeholder's own trial; not for a release before that trial.

**Switching it off.** By reading, r3.1 without the value behaves as r2 (every hook returns at once, the stock policy test is used). There is no switch for the user, and two traps:
- vuretro writes the value before each cold start, so deleting it by hand does not last;
- the value stays in the prefix, so a build that merely stops writing it still has it on. Going back means **reverting the swap commit** (r2 ignores the value) or writing `n`.
- For support, `VURETRO_STEAM_ENGINE=stock` gives the stock engine: two icons and the menu-bar item.

**Before the merge, all of these:**
1. **Met.** The soak: 32 of 32, no crash report, no version mismatch, no `err:` line from the mac driver. If the close command turns out not to work, the soak counts as **not run**, not as passed, and the PM decides with the stakeholder.
2. **Met.** By the team, no user needed: one start of r3.1 **without** the value (after a close the icon stays, no decision lines), and the idle check (2 + 2 minutes).
3. The swap as in 16.3 with the r3.1 bytes; U-01..U-30 green; M-01 and R-01..R-03 on r3.1.
4. The stakeholder's approval of the spec with its addendum: **given** (2026-12-23, CD-041 section 8). REQ-STEAMPATCH-30 and -31 brought in line with CD-041 section 7 (by the BA in the spec's text; to be committed); a difference from the summary the stakeholder saw is reported to them, the approval does not cover it.
5. The Tester's PASS, listing every check above that only the user can do as not run.


### 16.7 Acceptance on the packaged build (one round for both items; after the merge, CD-041 section 7)

Run on the app built from `main` after the merge, with the stakeholder's own Steam, in one session:
- **first: close with the X while Steam is the active app.** Click Steam's window, then its X, 3 times, reopening with Open Steam each time. The icon goes within about 2 s and another app's menu bar shows. This is first because the soak could not cover it (16.6b);
- **second: the toast focus case.** Play a game started from Steam with Steam's window closed; no notification takes the keyboard from the game (not verified if none appears);
- the **CD-038 gate**, on the r3 build: (1) signed in, library, store, a game install; (2) 5 starts; (3) vuretro's Open Steam; (4) 5 minutes of a game in fullscreen, Steam's window closed; (5) one D3D11 game through Steam;
- A-1..A-7 of section 9.4 (A-1 now expects the icon only while the window is shown, and the three-write median ≤ 2.5 s; A-6 with `VURETRO_STEAM_ENGINE=stock` expects two icons that stay after close);
- the STEAM-DOCK-2 criteria of the backlog: (1) window open: one Steam icon and Steam in Cmd-Tab; (2) minimized: the icon stays, a click restores; (2b) hidden with Cmd+H (or Hide in the app menu, if D2-9 showed that Cmd+H does not hide): the icon stays, a click shows Steam again; (3) closed: gone within about 2 s while Steam keeps running (D-Q05); (4) no Dock flicker on a toast; (5) not removed while a Steam window is in fullscreen or entering or leaving it (REQ-STEAMPATCH-26); a game's fullscreen does not hold Steam's icon: with Steam's window closed only the game's icon shows, and the icon leaving does not disturb the game (REQ-STEAMPATCH-27); (6) the stock engine unchanged (A-4); (7) after Open Steam the window takes keys;
- each check reported as run (result) or not run; M-01, R-01..R-03, the Tester's PASS and the spec approval come before the merge (16.6b). Neither item is Done until this round is in; a failure is fixed forward or the swap is reverted. This round includes D2-4 and D2-6 to D2-11, and one more: leave Steam's window on another Space, switch apps, and the icon stays.

### 16.8 Sequencing on `feature/STEAM-TRAY-1` (fold)

Precondition: **met**. The stakeholder amended CD-041 Q2 on 2026-12-23 ("Gộp chung một lần", CD-041 section 6): both items merge together, with one acceptance round. The stakeholder's own trial moved to after the merge (CD-041 section 7), so it no longer blocks the swap; 16.6b lists what does. In this section and in 16.1 to 16.5 "r3" means the r3.1 build.

Before the branch work, on `main` (docs only, as for sections 1-15; no conflict, the branch does not touch these files): the spec addendum (BA), ADR-012 (c) and this section (TA).

Then on the branch, on top of `3569cf4`, as one contiguous range:

1. **Red tests** U-23..U-28, U-30 (and U-29 labelled as a regression pin): one test commit, failing.
2. **The third value** (`AppExe::SteamWebHelper`, `AppDefault::DockWhileWindow`, `data()`, the table row). Inert on the r2 binary (the r2 driver ignores the name). U-23..U-26, U-30 go green; U-27, U-28 stay red.
3. In parallel with 1-2, off the branch: the r3.1 build, A1/A3/A5, the TA's re-read, and the soak with the two team runs (16.6b).
4. **The swap** (16.3), one commit. U-27, U-28, U-29 green; U-01..U-22 green. Between steps 2 and 4, U-27 (the rewritten U-03) and U-28 are red by design; nobody declares the branch green in between.
5. **Docs slice** (notices, user guide, changelog, handoff), then the Tester's PASS, then the PM's merge, then a local build of `main` and the one acceptance round (16.7).

If the soak fails and no revision passes in its time box: drop step 4 and revert steps 1 and 2 (U-03 goes back to its r2 form; an inert row would be dead configuration), and STEAM-TRAY-1 goes to its gate with r2 as built (the fallback kept in CD-041 section 6). STEAM-DOCK-2 then continues as its own item. Reverting rather than rewriting keeps handed-over history intact.

### 16.9 Not verified (section 16)

- The final patch r3 was reviewed by reading only (16.6a); the TA built and ran nothing. The TA missed the silent exit on a wrong policy read in that review. r3.1 was then reviewed by reading only (16.6b). Its first run under Wine was the Engineer's 2-round soak K0 (2026-12-23, passed), followed by the full soak and the two team runs (16.6b, passed). No close by the X, and no close with Steam active, has been made on r3.1.
- Hide and unhide (16.2a) come from reading the wine-10.0 source; nothing was run.
- Steam's toast window styles, keys after a demote-promote cycle without a click, and fullscreen behaviour are hypotheses (DE study, RULE-WINE-75, RULE-WINE-79).
- The three-write budget is a budget, not a measurement.
- One Mac, one pin, one Steam build.
