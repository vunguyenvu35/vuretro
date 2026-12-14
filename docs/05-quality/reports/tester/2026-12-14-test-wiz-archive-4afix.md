---
id: TEST-WIZ-ARCHIVE-4AFIX-R1
status: final
date: 2026-12-14
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-4afix.md (worktree), docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step4a.md, DEF-WIZA4A-01/02/03, tech-design 11c/11d, spec RULE-WIZA-22, screen-spec T86/R10/VW47/VW49
links: docs/03-design/WIZ-ARCHIVE/screen-spec.md
---
Role: tester

# WIZ-ARCHIVE 4a-fix: test report r1

**Verdict: PASS on head 6d25ed7** (branch `wiz-archive-4afix`, worktree `.claude/worktrees/eng-wizarchive-4afix`, from main 89ba371). 0 blocker, 0 major, 0 minor new defects. DEF-WIZA4A-01/02/03 are fixed. Three open items for owners (below) are not defects of this round. Branch and main untouched; scratch copy for mutations in the session scratchpad.

Rounds: f783411 was tested first, then the Engineer's round 2 (e8654b2 tests, 6d25ed7 code) arrived; all checks below were re-run on 6d25ed7 unless marked.

## Scope (CD-006)
`git diff --name-only 89ba371..6d25ed7`: `crates/library/src/archive/{decide,job,plan}.rs`, `ui/src/lib/{pcarchive.js,pcarchive.test.js,pcarchive.fixtures.js}`, `ui/src/components/PcWizard.svelte`, one handoff doc. So: library crate and dependents (runner, src-tauri), core, UI.

## Checks
| Check | Result |
|---|---|
| `cargo fmt --all --check`, `cd src-tauri && cargo fmt --check` | run: ok |
| clippy -D warnings core, library, runner | run: clean |
| `cd src-tauri && cargo clippy -- -D warnings`, `cargo check` | run: clean, ok |
| `cargo test -p vuretro-core -p vuretro-library -p vuretro-runner` | run: all pass (library 398 passed, 12 ignored as before; runner 72; core 63) |
| `cd ui && npm test` | run: 566 pass, 0 fail |
| `cd ui && npm run build` | run: ok |
| Existing tests unedited | run (read of `git diff 89ba371..HEAD`, removed lines): no removed test or assert line in Rust. Removed lines are code lines, plus one UI fixture row in `pcarchive.fixtures.js` and the old inline `unsupported_disc` text, both replaced to the Designer's R10 title (expected value follows the updated spec T86, not an arbitrary change; this is the only changed expected value and I checked it against the screen spec) |
| `src-tauri` tests | skipped: no change in src-tauri |
| `node scripts/ui-shots.mjs` (design gate) | skipped: archive formats flag `ARCHIVE_FORMATS_VISIBLE` is off, the notice is not reachable on the real page; compared by text instead (see T86) |

## Own cases
**D01 (never-folder names as the game's own root).** Probed with scratch tests (not committed) on 6d25ed7 / f783411:
- `Bonus, VC, Crash, Update, Redist, Soundtrack, Extras, Patch` with `Play.exe` + 2 paks as root: all `Game`, also lower case and UPPER (`bonus`, `BONUS`, `vc`...): run, ok.
- `Crack/Game.exe` only: `OnlyHelpers`. `Crack/` + exe + 2 dlls: `OnlyHelpers`. Engineer's tests for TA 11d: `Reloaded/` + `data/` game; `Crack/` flat stays helpers; `Fix/` beside `Game/` gives Game; marker in `Crack/` wins: all pass; I also reproduced them in probes (F: marker gives Game `Crack`, G: Game).
- Below the root, whole-component naming still holds (`G/Crash/c.exe` excluded; `Game/Crack/Game.exe` beside `Game/Game.exe` gives `Game/Game.exe`).
- **Carve-out risk probe (TA's matter, not decided).** After the 11d narrowing: a root named `Fix`, `Reloaded`, `Codex`, `Plaza`, `Crack` that is **flat** (no subfolder), alone at top and has no marker is refused as `OnlyHelpers` even with a real exe plus several `.pak` (probe K: `Reloaded/Game.exe` + 3 paks; probe B: `Fix/Game.exe` + 2 paks). With a subfolder or marker it is a game. So the remaining false refusal is a flat game folder literally named like a release group. Also `Game/Codex/Game.exe + a.dll` and `Wrap/Crack/...` (flat crack in a wrapper) are helpers (intended). Likelihood judged low (a real game folder is normally the game's name), but it is a real false refusal and there is no override in this path. (Probes with only one exe and one pak, e.g. `Reloaded/Game.exe + data/x.pak`, give `NoProgram`, the pre-existing weak-signal rule, unrelated to the name.)

**D02 (format text).** `issueText` run on `mdf, mds, bin+cue, cue, chd`: titles `This archive holds a disc image (.mdf)`, `(.mds)`, `(.bin and .cue)`, `(.cue)`, `(.chd)`: all five, no "a mdf" (the article is gone by design), no `+`, no `undefined`: run, ok. A pre-written `.bin and .cue` is kept: ok.

**T86 / R10 / VW47 / VW49 against the updated screen-spec (main checkout).** Title `This archive holds a disc image ({ext})`, body `Only .iso disc images can be added for now. Convert it to an .iso and choose that file. Nothing was changed.`, line 3 `If it is a console game, add it with Add games in the library.`: compared character by character with spec lines 129, 202, 205, 223 (plain ASCII, the sentence has no typographic quote; the quotes in VW49 are only the spec's delimiters): equal. Lines: 3 for `bin+cue`, `cue`, `chd`; 2 for `mdf`, `mds`, and "Add games" absent from them: run, ok. The page renders the hint in both places: plan-phase failure (`failure.hint`, PcWizard.svelte line ~467, `failure` from `issueText`) and install-time `archiveError` (`w.archiveError.hint`, line ~537, also from `issueText`): read in the diff, build ok. The page template is not covered by a rendering test of the hint (the existing `pcwizard.render.test.js` checks source text only and has no hint case): **read only, not run**.

**D03 (late stop).** Test `a_stop_that_arrives_as_the_unpack_ends_...`: run 10 times in the scratch copy (job.rs unchanged between f783411 and 6d25ed7): 10/10 pass, 0.06 s each, no flake. Mutation (the late-stop `if cancel...` branch made `if false && ...`): test FAILS (panics at job.rs:965); restored: passes. Meaningful.

**Q-16 `first_guess`.** Test `a_cue_or_a_chd_is_a_disc_not_supported_yet_at_the_plan_too` passes and I read it: mdf, mds, `Game.cue`+`.bin` (also upper case) = `bin+cue`, lone cue, chd = `UnsupportedDisc`; `.sfc`, `.pbp` = `no_windows_program` with hint true; lone `.bin` = hint false; exe/msi/iso beat a cue. Matches the case list. Mutation of this table: not run (skipped: the test names each branch and the handoff shows it red before the code; the Engineer committed tests first, 10ff571).

**CHECKEVT.** Test "a progress report of the phase checking is ignored" passes. Mutation (the `ev.p.phase === 'checking'` line deleted in the scratch copy): that test FAILS; restored in scratch only. (Three render test files failed in the scratch copy only because of my symlinked `node_modules`; not a finding, the real worktree is 566/566.)

## Open items by owner (reported, not decided)
| Owner | Item |
|---|---|
| TA | Crack-name carve-out (`crack, fix, codex, skidrow, plaza, reloaded, hi2u, onlinefix`) after the 11d narrowing: remaining false refusal for a flat, unmarked game folder with such a name (probes B, K above). Confirm acceptance or give a rule. |
| Designer | T86 "Add games" line: now present in screen-spec and on the page (R10, 6d25ed7). Closed by this round; nothing open except wording for `.mds`, `.cue`, `.chd` which the spec now lists. |
| TA / PM (contract) | `ArchiveIssue::UnsupportedDisc` has no `console_hint` field; the page derives the hint from the format token (tech-design 11d, 3: a fixed function). Works today; say if the contract should still carry it. Rust `Display` of `UnsupportedDisc` still prints the token (`({ext})`), unchanged, log text only. |

## Not verified
- VW49 computed style (same font, colour, gap, line 3 equal to line 2, gap +/- 1 px): needs a real DOM and a visible flag; not run. No real-page screenshot (flag off).
- The Svelte hint rendering in the live app (read and built only); no real archive (.mdf, .cue, .chd, `Reloaded` game) was unpacked; real app window, Windows, Ubuntu not tried.
- `src-tauri` tests; the marker root inside a crack-named folder beyond the unit case; late-stop timing on a slow disk (test waits up to 5 s for the background delete).
- Mutation of the `first_guess` table not run.
