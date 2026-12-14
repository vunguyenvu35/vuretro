---
id: HANDOFF-WIZ-ARCHIVE-4AFIX-R1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step4a.md, DEF-WIZA4A-01/02/03, tech-design 11c, wiz-archive.md RULE-WIZA-22
links: docs/03-design/WIZ-ARCHIVE/tech-design.md
---
Role: engineer

# WIZ-ARCHIVE 4a-fix, handoff r1 (not a PASS confirmation)
Branch `wiz-archive-4afix` (worktree `.claude/worktrees/eng-wizarchive-4afix`), from main 89ba371. Tests committed first (10ff571, red: decide and plan tests failed, UI ext test failed; the late-stop test is a coverage test and passed at once, as the Tester said). Code in the next commit. No push, no merge. Flag `ARCHIVE_FORMATS_VISIBLE` untouched; lock, sweep, .ptr, ask, storage report untouched.

## Plan (short)
1. D01: `decide` computes `game_root` first; the never-folder test (`never`) is applied to the path below the found root. 2. D02: page formats the token. 3. D03: test only. 4. Q16: `first_guess` same table as `decide`. 5. CHECKEVT: reducer drops phase `checking`.

## What changed
| Item | Change | Test |
|---|---|---|
| D01 | `decide.rs`: `never()` ignores the root's own name; names below match as whole components | `a_game_whose_own_folder_is_named_like_a_never_folder_is_a_game` (Bonus, VC, Crash, Update, Redist, Soundtrack, a marker case, `G/Crash/c.exe` still excluded) |
| D02 | Design is silent on who formats; smaller change = page. Backend keeps clean tokens (`mdf`, `mds`, `bin+cue`, `cue`, `chd`, so no Rust test value changed); `pcarchive.js` `discFormat` gives ".mdf", ".bin and .cue", ".cue", ".chd"; an already written text (the existing fixture `.bin and .cue`) is kept | `pcarchive.test.js` "unsupported_disc names the format with its dot" (mdf, mds, bin+cue, cue, chd) |
| D03 | test only | `a_stop_that_arrives_as_the_unpack_ends_is_still_a_stop_and_leaves_nothing` (flag raised by the last unpacking report; `Cancelled`; no `.arc-*`/`.del-*` after the background delete) |
| Q16 | `plan.rs` `first_guess`: mdf, mds, cue(+bin)=`bin+cue`, `cue`, `chd` give `UnsupportedDisc`; `.sfc`/`.pbp` keep `no_windows_program` + hint; lone `.bin` no hint; exe/msi/iso still win | `a_cue_or_a_chd_is_a_disc_not_supported_yet_at_the_plan_too` |
| CHECKEVT | `pcarchive.js` progress case returns the state unchanged for `ev.p.phase === 'checking'` | `pcarchive.test.js` "a progress report of the phase checking is ignored" |

## Checks (run in the worktree, `CXXFLAGS` set)
- `cargo fmt --all --check`: run, ok. `cd src-tauri && cargo fmt --check`: run, ok.
- `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-runner -- -D warnings`: run, clean. `cd src-tauri && cargo clippy -- -D warnings`: run, clean.
- `cargo test -p vuretro-core -p vuretro-runner -p vuretro-library`: run, all pass (library 397 passed, 12 ignored as before).
- `cd src-tauri && cargo check`: run, ok. `src-tauri` tests: skipped (no change there).
- `cd ui && npm test`: run, 566 pass, 0 fail. `npm run build`: run, ok. `node scripts/ui-shots.mjs`: skipped (no visible change; flag off).
Commands: `cargo test -p vuretro-library archive`, `cd ui && npm test`.

## Deviations and items for the TA / Designer / PM
1. **Crack-folder carve-out (TA to confirm).** Ruling 6(c) literally excludes the root's own name, but the existing test `a_scene_folder_program_is_never_the_game_nor_offered` (not edited) expects an archive of only `Crack/Game.exe + 2 dlls` to be `OnlyHelpers`; `game_root` descends into a lone scene folder, so a plain implementation made it a game. I kept both green: the root's own name is ignored EXCEPT when it is `crack, fix, codex, skidrow, plaza, reloaded, hi2u, onlinefix` (`is_crack_folder`, decide.rs). `Update`, `Patch` and the six names of the defect are treated as game names. TA: confirm or rule otherwise.
2. **T86 has no "Add games" line (Designer).** The screen-spec T86 string is title plus body ("Only .iso disc images can be added for now...") only; spec RULE-WIZA-22 wants the "not supported yet" sentence plus "If it is a console game, add it with Add games in the library". The page shows T86 as is; I did not invent text. Also `ArchiveIssue::UnsupportedDisc` carries only `ext`, no `console_hint`, so the page cannot show a hint line even once the Designer gives a string; that needs a contract change (TA/PM), not done. T86 also lacks wording for `.mds`, `.cue`, `.chd` (page uses the same pattern "a .cue disc image").
3. Rust `Display` of `UnsupportedDisc` still prints the token in its own sentence (`({ext})`); unchanged.

## Not verified
Real archives, the real app window, Windows/Ubuntu; the marker-case behaviour with a marker root inside a `Crack`-named folder (root_is_crack uses found root only, not the marker root); the late-stop test's timing on a slow disk (waits up to 5 s for the background delete); `src-tauri` tests.

## Round 2 (new commits on top of f783411, nothing rewritten)
Tests first (commit "failing tests first", red: the crack-root test and two UI tests failed), then code.
1. **D01 narrowed (TA 11d).** `decide.rs`: the root's own name counts as a crack folder only if it is in `is_crack_folder`, it is the only top-level folder (`top_dirs`), and nothing below it is a subfolder or an installed marker. Tests `a_crack_named_root_is_a_crack_only_when_it_is_flat_alone_and_unmarked`: `Reloaded/` + `data/` is a game; `Crack/` + exe + dlls is `OnlyHelpers`; `Fix/` beside a real `Game/` unchanged; marker in `Crack/` wins (game). The old round-1 test stays green unedited.
2. **T86 (R10).** `pcarchive.js`: title "This archive holds a disc image ({ext})", `{ext}` from the token (`.mdf`, `.mds`, `.bin and .cue`, `.cue`, `.chd`); body unchanged; `issueText` adds `hint` ("If it is a console game, add it with Add games in the library.") only for `bin+cue`, `cue`, `chd` (and their written forms); other kinds have no `hint` key. `PcWizard.svelte` renders `hint` as a third `<span>` in the same notice block in both places (plan-phase `failure` and install-time `archiveError`). No Rust or ArchiveIssue change. The strings have no typographic quotes. Test updated to all five ext (3 vs 2 lines, "Add games" absent for mdf/mds, no "+", no "undefined"). The fixture ISSUES title for `.bin and .cue` and my round-1 ext test were changed to the new T86 title because the spec changed (not a behaviour-preserving edit).
3. Checks, all run: `cargo fmt --all --check` ok; `src-tauri cargo fmt --check` ok; clippy -D warnings core, library, runner, src-tauri clean; tests core+runner+library pass (library 398, 12 ignored); `src-tauri cargo check` ok; `npm test` 566 pass 0 fail; `npm run build` ok. Skipped: src-tauri tests, `ui-shots` (flag off).
4. Not verified: VW49 computed style, gap equality (+/-1 px) and "exactly three text lines" in a real DOM (no component test harness for it; the third span reuses the body's span, so no new CSS); a real archive; marker inside a nested `Crack` root deeper than the top.
