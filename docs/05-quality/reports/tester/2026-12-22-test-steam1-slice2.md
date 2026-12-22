---
id: TEST-STEAM-1-S2-r1
status: draft
date: 2026-12-22
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam2, branch feature/STEAM-1-slice2-library, head 358ea8e (base main c0e7190), tested as a clean git archive extract;
  handoff r2 docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice2.md (worktree);
  docs/05-quality/reports/tester/2026-12-22-testplan-steam1.md (section 2); TA conformance docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md;
  Designer review docs/03-design/reports/designer/2026-12-22-review-steam1-slice2.md; docs/03-design/STEAM-1/screen-spec.md (main checkout, revisions 2026-12-22 incl. T5c / VST-61b);
  docs/03-design/STEAM-1/mockup/library-steam-menu.png
links: STEAM-1; CD-029; DEF-STEAM2-01
---
Role: tester

# Test report — STEAM-1 slice 2 (Steam games in the library), Tester round r1 (Engineer handoff r2)
- Build tested (commit): 358ea8e, clean `git archive` extract (PRO-34: worktree `git status` clean, HEAD = 358ea8e as the coordinator stated).   Date: 2026-12-22   Environment: macOS 26, Apple Silicon (x86_64 stable toolchain under Rosetta), one Mac; Tester's own cargo target folders in the scratchpad (PRO-35P = A), `CXXFLAGS=-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1`; UI = built `ui/dist` with the mock backend in a throwaway headless Chrome.

## 1. Verdict: FAIL
0 blocker, 0 major, 1 minor (DEF-STEAM2-01). Every scoped automated check is green, every Engineer test passes, 11 extra Rust cases (fixtures for mixed, flags, fuzz, traversal, guard case variants and links) pass, and every slice-2 screen criterion holds on the real page except one: VST-61b's Home half (Delete key on an open Steam game on Home gives no T5c toast; Home has no Delete key for any game). process.md step 4 needs all cases green for a PASS. The fix is small: a Home key path from the Engineer, or the Designer restates VST-61b to the Library only. M3 (raw error on Play before slice 3) is known and decided (option A) and is not counted.

## 2. Figures: run / passed / failed / skipped, by group
Scope from `git diff --name-only c0e7190...358ea8e` (49 files: core, library, src-tauri, ui, scripts, docs). Checks per the decision table (CD-006):
- `cargo fmt --all --check`: run, clean.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check`: run, clean.
- `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings`: run, clean (play and runner: direct dependents of core).
- `cargo test -p vuretro-core -p vuretro-library`: run, pass (core 85 + 4 + 123, 1 ignored existing; library 531, 14 ignored existing).
- `cargo test -p vuretro-play -p vuretro-runner`: run, pass (107; 72, 1 ignored existing). Not strictly needed (ports.rs adds a trait, `GameProcess` is unchanged); run to widen the scope.
- `cargo test -p vuretro-library two_hundred -- --ignored` (timing budget, 200 manifests ≤ 20 ms): run once in debug and once in release, both pass (0.04 s and 0.03 s for the whole test binary run).
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: run, clean.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run, 15 pass (incl. the `GameView` JSON with and without `steam`, the uninstall issue wire form, the event name).
- Data row `steam_hidden.json`: covered by `the_hidden_list_holds_the_redistributables_and_steamvr` in the library run above: pass.
- UI tests of the touched modules (every test importing `gameMenu`, `homeInfo`, `pcIcons`, `steamGames`, `store.svelte`, `api`, `mock`, `Library/Home/App.svelte`, plus `scripts/ui-shots.test.mjs`; 15 files): run, 271 pass, 0 fail.
- `npm run build`: run, ok (node_modules copied from an earlier clean extract with the identical `package-lock.json`).
- ui-shots, the six Steam scenarios (`library:menu:steam-game|steam-updating`, `library:details:steam-game|steam-updating`, `home:steam-game|steam-updating`) at 1280x800, 720x800, 1000x640, 1920x1080: run, 24/24 ok (their DOM checks: VST-55, 57, 58, 59, 60, 62, 62b, 62d, 62e). Pictures in `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/out/shots-s2/<size>/`.
- ui-shots rail (folded sidebar): skipped, there is no rail variant of the Steam scenarios and this item changes no sidebar or grid layout; the expanded sidebar was seen at every size.
- Full `npm test`, `cargo test --workspace`, all ui-shots: not run (no "test all").
- Tester extra Rust cases (`crates/library/tests/tester_s2.rs` in a separate scratch copy of the extract, never in the worktree): run, 11/11 pass.
- Tester page probes (`probe-s2b.mjs`, `probe-s2c.mjs`, `probe-s2d.mjs`): run, 12 checks, 1 FAIL (VST-61b Home). The planned `probe-s2.mjs` was written before the code existed; its selectors did not match the built page (sections timed out), so its results are discarded and replaced by the ui-shots DOM checks plus the probes above.
- Static audit (`static-audit.sh`): run; every hit judged by reading: the only non-test reads are `fs::read_dir` of a `steamapps` folder that passed `inside()` (guard + inside the prefix) and `File::open` in `vdf::read_file` after the guard and the link check; `open -R` in `platform.rs` is the existing reveal; no `-login`, no URL, no process start, no kill in slice 2 code.
- Sentinel scan (`scan-sentinels.sh`): skipped, slice 2 writes no log or state file (nothing to scan); the "never read" side is covered by the guard tests and the extra cases.

## 3. New, closed and open defects (by severity)
| ID | Severity | Summary | Status |
|---|---|---|---|
| DEF-STEAM2-01 | minor | On Home, Delete (or Backspace) on an open Steam game gives no T5c toast (VST-61b Home half); Library passes | new, `2026-12-22-DEF-STEAM2-01-home-delete-key.md` |

Known and not counted: M3 (Play on a playable Steam game reaches `launch_game` and, on the real backend, shows the raw "unknown system for this file"; stakeholder chose A: slice 2 merges with or right after slice 3). In the mock Play "succeeds" ("Started Portal 2"), which I used only to put a Steam game in the open state for VST-61/61b. VST-62f (F-4) is deferred to the slice 1 merge and was not tested.

## 4. Beyond the suite: extra cases, a real run of the app
Rust (fixtures from `gen-fixtures.mjs`, each copied into a temp prefix with `dosdevices/c: -> ../drive_c`):
- mixed: lists 10 (playable, "Complete Game") and 11 (not playable); 12, 228980, 13-17 absent: pass. "SDK Hero" (18) is hidden by the name rule as written: for the Domain expert, not a defect.
- flags: each update bit with bit 4 (2, 256, 512, 1024, 1 048 576, 2 097 152, 4 194 304) → listed, not playable; 4 → playable: pass. `4|8` ("uninstalling?") is listed **playable**: question for the Domain expert at G-1 B0, not judged.
- fuzz: no panic; the good manifest 10 listed once (the `0010` file is refused, not a duplicate); BOM, CRLF, escaped quotes, comments, upper-case keys, 10 000-char title all parse and list; `.acf.tmp`, `appmanifest_0`, `-3`, `abc`, overflow refused; the upper-case file name `APPMANIFEST_31.ACF` is not listed (Steam writes lower case; acceptable, noted).
- traversal: of 8 `installdir`s (`..\..`, `../..`, `C:\Windows`, `/Users`, `Game/../../..`, empty, `.`, `..`) none is listed; of the library folders `D:\Games`, `Z:\`, `C:\..\..\..`, UNC, `/Users/someone` only the Steam folder is kept: pass.
- `dosdevices/c:` linked to `/` and to `/Users`: no library folder outside the prefix: pass.
- Guard, case variants as library folders (`C:\PROGRAM FILES (X86)\STEAM\CONFIG`, `...\steam\Userdata\7`, `...\Steam\LOGS`, `.\config`, `steamapps\..\config`): none read, none counted (stamp counts only the Steam folder's 9 manifests): pass.
- Links inside the prefix: a library folder `C:\LibLink` → `Steam/config`; a library whose `steamapps` → `Steam/userdata/9`; a library whose `common` → `Steam/logs`: none of their games listed: pass (TA M1/M2 hold).
- C2 over-match: a data folder under `config/`, `userdata/`, `Logs/`, `Steam/config/` still lists its games: pass.
- Guard examples (TD D5): refusals case-insensitive, `..` and relative paths refused; `steamapps/common/config/...` allowed; a path in another case than the root is still refused: pass.
- Report only: a manifest that is a **hard link** to `config/loginusers.vdf` is read (the guard is by path; a hard link cannot be told apart by path). Only a Windows program inside the person's own Steam prefix could make one; recorded as a residual risk for the TA, not a defect against the D5 rule as written.
Page (built `ui/dist`, mock `#steamgames`):
- T2 after Delete on a closed Steam game in the Library: exactly one "Confirm the uninstall in Steam’s window." (info): pass.
- VST-61: with Portal 2 open, "Uninstall in Steam…" is disabled in the details panel, the Library menu and the Home "…" menu: pass.
- VST-61b Library: two Delete presses on the open game → two T5c toasts `Close Portal 2 first, then uninstall it in Steam.` (info), no T2: pass. VST-61b Home: no toast: **FAIL** (DEF-STEAM2-01).
- VST-1 regression: without `#steamgames`, no visible or attribute text contains "Steam" on Library or Home: pass.
- Design gate: the 1280x800 Library menu matches the mockup `library-steam-menu.png` (same rows, order, separators, hints, red danger row, sub-line `PC (Windows) · Steam`; differences are test data and menu position only). Home menu and caption, the details panel (no File row, no `steam:620`, no Open Cores & BIOS, "🔒 Updating in Steam" locked, red "Uninstall in Steam…") and the updating game's "Unavailable" chip and panel row were seen at 1280x800, 720x800 and 1920x1080 and match screen spec 2.5/2.6 and the Designer's section 11 table. The Engineer's pictures in the worktree's `docs/03-design/STEAM-1/real/` were made from the same code; mine are fresh ones from the extract.
- Not a real run: the Tauri app was not started (no Steam prefix exists on this Mac, and slice 2 has nothing to show without one).

## 5. Not run, and why
- Real Steam data (G-1 B0): the real `libraryfolders.vdf` / `appmanifest_*.acf` format, `StateFlags` meanings (incl. `4|8`), hidden IDs 228980/250820 and the name words, whether `installdir` is always one folder name. All fixtures are hand-written.
- Steam's own uninstall dialog for `steam://uninstall/<appid>` (no uninstaller until slice 1; the adapter answers `other` → T10 today).
- `steam-games-changed` with a real Steam finishing an install (the event and the tick are only unit-tested); the real cost of `get_overview` with a real library.
- VST-62f (deferred to the slice 1 merge); M3 (decided, slice 3).
- Windows and Linux builds (the reader is plain std code; its dosdevices tests are Unix-only).
- Rail sidebar shots (see section 2).

## 6. Traceability
| REQ | Covered by | Result |
|---|---|---|
| REQ-STEAM-12 detection, titles, partial, tools | Engineer adapter/core tests; extra fixtures mixed/flags/fuzz/traversal; VST-55..57, 62b on the page | pass (format unconfirmed until G-1 B0) |
| REQ-STEAM-13 Uninstall = Steam's, nothing deleted, play time kept | Engineer `uninstall_hands_the_app_to_steam_and_changes_no_file`, `remove_one` refusal, service tests; T2 on the page; VST-58..62 | pass, except VST-61b Home (DEF-STEAM2-01); end-to-end uninstall not testable before slice 1 |
| REQ-STEAM-01 (no Steam off macOS / without Steam) | adapter registered on macOS only (read); VST-1 regression probe | pass by reading and probe; no other-OS build |
| REQ-STEAM-08 / D5 credential guard on every read | guard tests, TA M1/M2 tests, extra case/link cases, static audit | pass (hard-link residual risk noted) |
| REQ-STEAM-23 sidebar count | overview adds Steam games to the Windows count (read; mock shows PC (Windows) 3) | pass |

## 7. Residual risks and recommendations
- DEF-STEAM2-01: Designer decides whether Home gets a Delete path for Steam games or VST-61b becomes Library-only; then re-test (r2).
- Hard-linked manifest (section 4): for the TA to decide whether D5 needs an inode/`nlink` check; low likelihood.
- `4|8` StateFlags listed as playable: Domain expert at G-1 B0.
- Merge-time reconciliation (TA review section 7) will change ports, the guard, the watcher and the uninstaller; slice 2 needs a scoped re-test of both slices' areas after it.
