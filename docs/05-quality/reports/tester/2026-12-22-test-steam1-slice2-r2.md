---
id: TEST-STEAM-1-S2-r2
status: draft
date: 2026-12-22
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam2, branch feature/STEAM-1-slice2-library, head 6c04e83 (on top of 358ea8e), tested as a clean git archive extract;
  handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice2.md sections 7 (r3) and 8 (r4) (worktree);
  docs/03-design/STEAM-1/screen-spec.md (main checkout: VST-61b restated to the Library only, VST-62g, T5c, T5d);
  docs/03-design/STEAM-1/tech-design.md (main checkout: 4.2 "Hard links (D5b)", section 10 row "Hard links");
  round 1: 2026-12-22-test-steam1-slice2.md, 2026-12-22-DEF-STEAM2-01-home-delete-key.md
links: STEAM-1; CD-029; CD-031; DEF-STEAM2-01
---
Role: tester

# Test report — STEAM-1 slice 2 (Steam games in the library), Tester round r2 (Engineer handoff r3 + r4)
- Build tested (commit): 6c04e83, clean `git archive` extract (PRO-34: worktree `git status` clean, HEAD = 6c04e83 as stated). Commits since r1: d14baaa/5d47df4 (VST-62g busy → T5d/T5c), 90504dc/f373f25 (D5b nlink hardening), e8b7af8/6c04e83 (handoff, docs only).   Date: 2026-12-22   Environment: macOS 26, Apple Silicon, one Mac; Tester's own cargo target folders in the scratchpad (CD-031 / PRO-35P = A); `CXXFLAGS=-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1`; UI = built `ui/dist` with the mock backend in a throwaway headless Chrome.

## 1. Verdict: PASS (of 6c04e83, for what can be tested without a real Steam)
0 blocker, 0 major, 0 open defects in scope. DEF-STEAM2-01 is closed by the Designer's restatement of VST-61b (Library only; Home has no Delete key by design), and VST-61b as restated passes on the page. VST-62g passes at unit level (the page cannot reach `busy` on this branch: the backend never answers it before slice 3 and `settingUp` is a seam fixed to `false` until slice 1). The D5b hardening matches tech design 4.2 and the section 10 row; the Engineer's test and 4 new Tester cases pass. Every scoped check is green. Merge conditions are unchanged and are not mine: CD-029 (after slice 1 and G-1), M3 option A (with or right after slice 3), the TA's reconciliation at merge, and G-1 B0 for the real file formats.

## 2. Figures: run / passed / failed / skipped, by group
Scope from `git diff --name-only 358ea8e...6c04e83`: `crates/library/src/adapters/steam/{library.rs,vdf.rs}`, `ui/src/lib/{steamGames.js,steamGames.test.js,store.svelte.js}`, the handoff (docs). The direct dependents of `vuretro-library` are `vuretro-runner` and src-tauri. Core and play are unchanged since r1 (all green there).
- `cargo fmt --all --check`: run, clean.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check`: run, clean.
- `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings`: run, clean.
- `cargo test -p vuretro-library`: run, 532 pass, 14 ignored (already ignored before), incl. `a_manifest_hard_linked_to_a_login_file_is_not_read_and_leaks_nothing`.
- `cargo test -p vuretro-runner`: run, 72 pass, 1 ignored (existing). The Engineer did not re-run it this round.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: run, clean.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run, 15 pass.
- Timing test `two_hundred` (release, `--ignored`): run, pass (0.03 s for the test binary; `vdf::read_file` now opens once and stats the open file; re-run to confirm the budget).
- `cargo clippy` / `cargo test` of core and play: skipped, unchanged since r1 (no file of theirs or of their dependencies changed).
- UI tests importing a touched module (`steamGames.js`, `store.svelte.js`): run, 6 files, 54 pass, 0 fail (`steamGames`, `baseRetry`, `launchcard`, `pcIcons.wiring`, `pcwizard.render`, `quickExit`). The Engineer did not re-run UI tests after r3.
- `npm run build`: run, ok (node_modules copied from the r1 extract; `package.json` and `package-lock.json` identical).
- ui-shots, the six Steam scenarios at 1280x800: run, 6/6 ok (regression of the menus, details and Home after the store change). Other sizes: skipped, no layout or markup changed since r1 (24/24 ok then).
- Tester page probes (`probe-s2b.mjs`, `probe-s2d.mjs`): run; all checks in scope pass (section 4). The probe's Home VST-61b check still reports "no toast": out of scope after the restatement, kept only as a record that Home behaviour did not change.
- Tester extra unit cases for VST-62g (`x-vst62g.mjs`): run, 8/8 pass.
- Tester extra Rust cases (`crates/library/tests/tester_s2.rs` in a scratch copy, never in the worktree): run, 15/15 pass (11 from r1 + 4 for D5b).
- Static audit: skipped this round; the only new I/O is `File::open` + `file.metadata()` in `vdf::read_file`, after the guard and the link check (read in the diff).
- Sentinel scan: skipped, slice 2 writes no log or state file.
- Full suite: not run (no "test all").

## 3. Defects
| ID | Severity | Status |
|---|---|---|
| DEF-STEAM2-01 (Home Delete key, VST-61b Home half) | minor | closed: the criterion was restated by the Designer (screen spec revision 2026-12-22, VST-61b "Library grid … Home has no Delete key for any game, by design; not checked there"); no code change; Library half re-tested: pass |

New: none. Trivial observation, not a defect: `uninstallToast({kind:'busy'})` called without a game yields `Close  first, …` (two spaces). The only caller (`store.uninstallSteam`) always passes the game, so the page cannot reach it.

## 4. Beyond the suite
VST-61b (restated, Library): with Portal 2 open in the mock, two Delete presses on its tile give two toasts `Close Portal 2 first, then uninstall it in Steam.` (info), no T2: pass. `steam_uninstall_game` calls = 0 is judged by the absence of T2 (the mock answers `null` → T2 on any call) and by reading `Library.svelte:186-190`; the mock's call count is not observable from the page.
VST-61: "Uninstall in Steam…" disabled in the details panel and the Library menu while the game is open: pass. T2 on a closed game: pass. VST-1 regression (no Steam text without Steam games, Library and Home): pass.
VST-62g (unit level, `steamGames.js` of the extract): `busy` + `settingUp` → T5d `Steam is being set up. Uninstall Half-Life 2 when the setup has finished.` (info), exact; `busy` otherwise → T5c (info) equal to `closeFirst`; a renamed title is used; `busy` is never T10 and never `error`, whatever the state; `settingUp` does not change `steamDidNotStart`, `other` or unknown kinds (T10 error); success stays T2; one-argument calls still work. The store passes `{ game, settingUp: false }` (read): the `settingUp` source is the slice 1 seam, so T5d is reachable only after the slice 1 merge and `busy` only after slice 3: to re-test on the page then.
D5b (tech design 4.2 "Hard links", section 10):
- Engineer test (section 10 row): pass. It covers the hard-linked `appmanifest_7.acf` → `loginusers.vdf` with a `users` block; the sentinel is in no game, `GameView` JSON, issue JSON or stamp; a normal manifest is still read.
- Tester, worst case: a login file shaped as a top-level `AppState` block with the linked app ID and a sentinel name (the shape the TD's guarantee relies on not occurring). With the hardening it is not read at all (`read_file` → `None`), not listed, and the other games are still listed: pass. In r1 the same case listed the sentinel as a game; the hardening closes it.
- `libraryfolders.vdf` with a second hard link: not read, so only the Steam folder is a library and a game of a second library leaves the list: pass, matching the TD ("a refused manifest costs one game not listed"; the same holds here for a library folder list).
- Cost and recovery: a manifest with a second hard link (a backup) leaves the list, and comes back as soon as the extra link is removed: pass. `games_stamp` still counts it by name (stat only, nothing read): harmless.
- A symlink to an outside file named as a manifest: still refused.
- The check reads `nlink` from the opened file (`file.metadata()`), with the size cap repeated there: as the TD asks. Windows has no check (TD: no Steam prefix there).

## 5. Not run, and why
- VST-62g on the page and T5d end to end: unreachable on this branch (no `busy` before slice 3, `settingUp` seam until slice 1); unit level only, as instructed.
- Real Steam data (G-1 B0): the manifest and `libraryfolders.vdf` format, `StateFlags` (incl. `4|8`, listed playable), hidden IDs and name words, one-folder `installdir`, and that Steam never writes manifests as hard links (the D5b cost assumption).
- Steam's uninstall dialog (no uninstaller until slice 1); VST-62f (deferred to the slice 1 merge); M3 (decided, slice 3).
- Windows and Linux builds; the real Tauri app (no Steam prefix on this Mac); one Mac only.
- ui-shots at 720x800, 1000x640, 1920x1080 and rail this round (no layout change since r1).

## 6. Traceability
| REQ / criterion | Covered by | Result |
|---|---|---|
| REQ-STEAM-08, D5 / D5b | guard and link tests (r1), Engineer D5b test, 4 Tester D5b cases | pass |
| REQ-STEAM-12 | r1 results unchanged (library code changed only in `read_file`); library tests and the fixture cases re-run | pass |
| REQ-STEAM-13, VST-61, VST-61b (Library), T2 | page probes | pass |
| VST-62g | unit tests (Engineer + Tester) | pass at unit level; page after slices 1 and 3 |

## 7. Residual risks and recommendations
- After the merges, re-test VST-62g and T5d on the page with slice 1's real `settingUp` state and slice 3's `busy`, and VST-62f at the slice 1 merge.
- G-1 B0 should confirm that real manifests have a link count of 1 (otherwise D5b would hide real games).
- Fix the `busy` toast text when no game is given (trivial) if the function gets other callers.
