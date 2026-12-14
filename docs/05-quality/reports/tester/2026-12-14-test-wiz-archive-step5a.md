---
id: TEST-WIZ-ARCHIVE-S5A-r1
status: draft
date: 2026-12-14
author-role: tester
sources: .claude/worktrees/eng-wizarchive-5a (branch wiz-archive-step5a, HEAD 1c4160f, base main 6da6a35); engineer handoff and plan 2026-12-14; docs/03-design/WIZ-ARCHIVE/screen-spec.md; crates/core/src/pcprofile.rs on main
links: docs/05-quality/reports/tester/2026-12-14-DEF-WIZA5A-01-five-strings-use-curly-quotes-where-the-screen-spec-has-straight.md, docs/05-quality/reports/tester/2026-12-14-DEF-WIZA5A-02-stale-outcome-and-failed-guards-have-no-test.md, docs/05-quality/reports/tester/2026-12-14-DEF-WIZA5A-03-focus-ring-rule-changes-every-wizard-button-also-with-the-switch-off.md
---
Role: tester

# Test report: WIZ-ARCHIVE step 5a (wizard UI on a mock backend), r1
- Build tested: branch `wiz-archive-step5a`, HEAD 1c4160f (worktree `.claude/worktrees/eng-wizarchive-5a`; not altered).   Date: 2026-12-14   Environment: macOS, node test runner, vite build; no browser, no Tauri, no backend. CI is off (local checks only).

## 1. Verdict r1: FAIL (superseded by the Round 2 section at the end: PASS headless)
No blocker or major defect. Three minor defects are open (five strings differ from the spec table by apostrophe form; the stale-reply guard of two events has no test; a wizard-wide focus-ring rule changes the old wizard), and the design-gate Look cases and every VW px/contrast case are unrun because no screenshot of the wizard could be made without UI automation. By the rule "PASS only with no case left unrun" this is not a PASS. The logic, strings, kinds, mock scenarios and the switch-off text are otherwise green. Next step: Engineer fixes DEF-01/02 (03 after the Designer's word) and a screenshot/VW pass is made (see section 5).

## 2. Figures and checks (CD-006 scope: UI only)
Scope from `git diff --name-only main`: package.json, ui/src/components/PcWizard.svelte, ui/src/lib/{api,mock,pcarchive,pcarchive.fixtures,pcarchive.test,pcwizard,pcwizard.render.test,pcwizard.test}.js, and the two engineer docs. No `.rs` file (checked: `git diff --name-only main | grep -c '\.rs$'` = 0).
- cargo fmt / clippy / cargo test: skipped, no Rust touched.
- `node --test ui/src/lib/pcarchive.test.js ui/src/lib/pcwizard.test.js ui/src/lib/pcwizard.render.test.js`: run, 56 tests, 56 pass, 0 fail.
- `npm test`: run, 560 tests, 560 pass, 0 fail (includes the new `pcarchive.test.js`, added to the list in package.json; confirmed in the diff).
- `npm run build`: run, ok. No warning from PcWizard.svelte, pcarchive.js or mock.js (the printed warnings are in Sidebar/Library and other untouched files, existing).
- `npm run check` (svelte-check): skipped, not in the table row for UI and not asked.
- `scripts/ui-shots.mjs`: skipped. Its scenarios are fixed and none opens the wizard (no hash opens it: `app.pcWizard` is set only by a click), so a screenshot needs clicks, that is UI automation, which was ruled out. Nothing was edited to add a scenario.
- Own check 1 (strings, all rendered T-strings): run, script `/private/tmp/claude-501/s/470997086627/scratchpad/strings.mjs <worktree>` builds each state through the real functions (`pickerOptions`, `workingView`, `resultView`, `tightView`, `issueText`, `summaryLine`, the T03/T04/T18/T36/T62 text read from the Svelte source) and compares it with the row parsed from screen-spec.md. 47 comparisons: 42 match, 5 differ: T56, T58, T60, T62, T87, all by apostrophe or quote form (DEF-WIZA5A-01). T01 to T04, T10 to T13, T15 to T18, T20 to T24, T30 to T36, T50 to T55, T57, T59, T82, T84 to T86, T88 to T90 match exactly (T57 both variants, T51/T52, T89 with and without a long reason, T12 with and without bytes). T05, T14, T40 to T43, T61, T70 to T73, T80, T81, T83 are not rendered by 5a (5b, backend log or already in main: T70/T71 equal the existing `installWaitText`, checked by reading).
- Own check 2 (switch off): run for the logic, read for the markup. `pickerOptions([])` is exe/msi/iso with the old title and filter name (test and script); `routeFor` never routes to `archive` with an empty list (mutation "route ignores switch" is killed); the template keeps the old sentence ("Add games in the library"), the button "Choose the installer…", the old installer card and the old install call when `archives` is false (diff read); `normalizeOptions` gives `archive_formats: []` when missing; the old render test was replaced by one that asserts both modes. The Install step uses `installPcGame` when `w.archive` is null. One difference with the switch off: the new component-wide `button:focus-visible` rule (DEF-WIZA5A-03); and a `runtimes_failed` warning that shows if a backend sends it (only the mock sends it). Not seen on screen.
- Own check 3 (reducer): run (own script and the mutants). Stale `planned` dropped (tested); stale `outcome` and `failed` dropped (by hand, no test: DEF-02). Cancel: `listing` gives `ignore`, unpacking below 2 GB (`long_wait` false) gives `cancel`, `long_wait` true gives `confirm`, `stopping` gives `none`; the dialog result is re-checked (`arc.phase !== 'unpacking'` after the confirm, so a job that ended while the box was open is not cancelled). Outcome while stopping goes to `cancelled` and the staging is discarded; `failed{cancelled}` goes to `cancelled`. No `%` anywhere in `workingView` (checked on the object and by the mutant). The 2 GB line itself is the backend's flag `long_wait`; the UI trusts it (boundary at exactly 2 GB is not testable here).
- Own check 4 (ArchiveIssue kinds): run. The 20 variants of `ArchiveIssue` on main (not_readable, protected, split, nested, no_windows_program, name_in_use, not_enough_space, too_many_entries, unsupported_format, no_game_program, unsupported_disc, larger_than_declared, disk_full, unsafe_name, name_collision, corrupt, cannot_move, busy, cancelled, io; serde `tag = "kind"`, snake_case) all give a specific title; `cancelled` gives null (not an error). Unknown kind, `{}`, `undefined` and a plain object give "This archive could not be added" (or the object's `message`); never `[object Object]`.
- Own check 5 (mock scenarios): run (read plus loaded fixtures). `mock.js` has blazblue, small, rar, installer, disc, tight, assumed, moved, nobytes, `fail-<kind>` for the 19 error kinds (from `F.ISSUES`: 20 rows, `cancelled` is reached by Cancel), `,hold` and `,rtfail`. The inspect-time kinds throw from `inspect_pc_archive`, the others at step 8 of the unpack. Not run in a browser, so the scenarios were not seen on a page. Not covered by a scenario: an install-step failure on the archive path (S12/VW35) and `ask` (5b).
- Own check 6 (mutations, in a scratch copy of ui/src/lib, the worktree untouched): run, 12 mutants on pcarchive.js against `pcarchive.test.js` (baseline 36 pass). Killed (10): cancel always `cancel`; cancel always `confirm`; `planned` stale guard removed; progress allowed to go backwards; a percentage added to the bytes line; long-wait sentence ignoring the flag; cancel in listing sent as `cancel`; unknown kind rendered as `String(issue)`; routing ignoring the switch; `cancelled` treated as an error. Survived (2): stale `outcome` guard removed, stale `failed` guard removed (DEF-WIZA5A-02).
- Own check 7 (accessibility from code): read only. Error notice `role="alert"`, info `role="status"`, working card `role="status" aria-live="polite"`, spinner and bar `aria-hidden` (no percent is announced, as intended), the title starts with the glyph "⚠" so it is not colour alone, `.reason` carries the full detail in `title` (T89). Focus moves (effect on `arc.phase`): listing/unpacking to footer "Cancel unpacking", placed to Next, failed/cancelled to "Choose a file…". During `stopping` the footer Cancel is disabled and nothing takes the focus (it falls to the body; the spec is silent). Back, Next and the file button are disabled while busy (VW13, VW48). Esc: the wizard's handler runs `cancel()` which, while busy, goes through `cancelAction` (asks from 2 GB, no ask below, ignored while stopping); it is skipped when `e.defaultPrevented`, and ConfirmDialog (mounted before PcWizard in App.svelte, lines 97/107, so its window listener runs first) calls `preventDefault` on Esc, so Esc with the box open should answer "keep" only. This order was read, not exercised. Esc during the install run stays ignored (`!w.running`). Radio rows and the S14 dialog are 5b. Gamepad, focus ring size and contrast: not verified.

## 3. New, closed and open defects (all new, all minor)
- DEF-WIZA5A-01 (minor): T56, T58, T60, T62, T87 use curly apostrophes or quotes where the spec table has straight ones; the handoff's statement that the table has typographic ones is wrong. Designer to say which form is the spec.
- DEF-WIZA5A-02 (minor, test gap): no test for the stale-reply guard of `outcome` and `failed`.
- DEF-WIZA5A-03 (minor): `button:focus-visible` outline rule is component-wide, so it changes the keyboard focus look of the old wizard with the switch off.

## 4. Beyond the suite
Extra cases tried by script: progress dropped across a new pick (the progress is cleared on pick); a `bytes_total` of 0 or null gives no bar and "{a} files unpacked"; `io` detail with 300 characters is cut to at most 120; `corrupt` takes the chosen file's format; the tight block is absent for an installed game and Next reads Continue only with the block; `unsupported_format` and `protected` use the issue's format. Real game or app run: not done (see 5).

## 5. Not run, and why (not verified)
- The real 4a backend: 4a is not merged (main has no `*_pc_archive` command); the contract was read from the handoff and from `ArchiveIssue` on main only. Not run in Tauri either.
- Any screenshot of the wizard: design gate Look cases are UNRUN (no `real/` folder in docs/03-design/WIZ-ARCHIVE; no ui-shots wizard scenario; a headless click-through is UI automation). The comparison with `mockup/*.png` was not made.
- All VW px, colour, contrast and font-size measurements (VW1, 3 to 5, 7 to 11, 17, 18, 29, 31, 37 to 41), VW14 (clock after 61 s), VW15/VW45 timing, VW16 (400 px dialog, focus on "Keep unpacking"), VW41 reduced motion, VW42 (S14, 5b), the 720 x 600 narrow case.
- VW32 (no folder created), VW43 (runtimes log line T61, backend), VW46 (500,000 entries on a real file): need the backend.
- Gamepad (VW28 is 5b), the 5 s cancel and the 17 GB BlazBlue hand check on a real Mac.
- The mock scenarios in a browser (`npm run dev`, `/#archive=...`): not opened.
- Windows and Linux: not tried (UI logic only, no OS code).

## 6. Traceability
Covered by tests or the script: REQ-WIZA-01..03 (route, picker, sentence), 19 and 20..24 (display), 30..35 (messages, tight block, Continue), 46 (summary line, text), 50..59, 85..90 (every kind), 21 (long-wait text). Not covered here: REQ-WIZA-41 (5 s cancel), 43..46 start-up cleanup, 58 (T61 log), 70/71, and every VW listed above.

## 7. Residual risks, contract assumptions and spec gaps (not decided by the Tester)
Engineer's six contract assumptions (about 4a; 4a is not merged, so none could be checked against merged code; the Tester should recheck them at the merge of 4a):
1. `install_pc_archive(job, pick, profile)` with `pick` = `rel` or `program_rel`, while 4a ignores `pick` today (`_pick`): TA (contract).
2. `unpack_pc_archive(file, name)` gets `plan.name`; progress carries `job: null` while unpacking: TA (contract); it also means progress events are not tied to a job (see backlog note 3).
3. Argument names are the snake names of the 4a commands (`file`, `name`, `job`, `pick`, `profile`): TA to confirm at 4a; Engineer fixes any drift.
4. `PcInstallError` serialises as a string or `{kind}`; `ask` (never returned by 4a) is shown as a temporary io: TA (contract) and the 5b owner.
5. `warn_after_unpack.free_after` is the "{M} GB are free" of T22: TA (meaning of the field), Designer only if the wording changes.
6. `archive_formats` empty hides the whole feature (4a keeps `ARCHIVE_FORMATS_VISIBLE=false`, the PM flips it after 5a): TA for the flag design, PM for the flip, the stakeholder for releasing it.

Engineer's seven spec gaps (handoff section "Spec gaps"):
1. T82 needs the archive size and `ArchivePlan` has none; the line shows the path only: TA (add a field) or Designer/BA (drop the size).
2. T58 `name_in_use`: the "existing text" is not in the spec; Engineer used a sentence as title, no body: Designer (title and body), BA (O-2, the auto-name proposal).
3. T89 vs tech-design 3.10 (screen spec shows the system reason, TA says `io` detail is for the log): TA and Designer to settle (the Rust `Io` doc comment says log only, which supports the TA).
4. Fallback title for an unknown kind ("This archive could not be added") is not in the T table: Designer.
5. Apostrophes: the handoff says T03 straight and the rest typographic "as the table has them"; the table is all straight (DEF-WIZA5A-01): Designer.
6. T56 name as plain text (no code style); T72/T73/T61 assumed to be backend log lines: Designer for T56 style; TA/Engineer 4a for the log lines.
7. S12 / VW35 install failure shown in the existing `.bad` paragraph, not the notice block B3; "Try again" hidden: Designer.
Also listed there as notes: VW6 (built as the spec says), S8, S14, T40..T43, T83 are 5b.

Other facts a reader needs: the sentence "Archive chosen. Unpacked and looked at:" over a result is not in the T table (Designer should confirm or give a string); the install failure line joins title, reason and body with " · " (Designer).

## 8. Out-of-scope notes for the backlog (PM)
1. `scripts/ui-shots.lib.mjs` has no wizard scenario and no way to open the wizard; needed for the Look and VW checks (as the Engineer also said).
2. Real-backend check when 4a merges: cancel during the list step only drops the reply (`ignore`) and does not tell the backend; if the backend list call holds the job slot, the next pick could meet `busy`. Verify with the real 4a.
3. `pc-archive-progress` events carry `job: null` and no pick number, so a late event of a cancelled job could land on the next job; the page only drops events whose `bytes_done` goes backwards. TA to decide whether the event should carry the job.
4. After a stop is accepted, the footer Cancel is disabled and keyboard focus is lost to the body; Designer to say where the focus should go.
5. The mock has no scenario for an install-step failure on the archive path (S12) or for `ask`.
6. Existing: the Sidebar/Library build warnings (unused CSS selectors, a11y tabindex) are not from this change.

## 9. Files
Report: /Users/vunguyenvu/Projects/myapp/vuretro/docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step5a.md. Defects: the three `2026-12-14-DEF-WIZA5A-0N-*.md` files beside it. Scratch (not in the repository): `/private/tmp/claude-501/s/470997086627/scratchpad/strings.mjs`, `kinds.mjs`, `mut/`.

---
# Round 2 (r2): head 7b87a66, Designer rulings R1..R9 (spec section 8b, uncommitted in the main checkout)

## R2.1 Verdict: PASS headless
0 blocker, 0 major. DEF-WIZA5A-01, 02 and 03 are fixed (re-tested). One new minor test gap, DEF-WIZA5A-04, is open and non-blocking. This PASS covers logic, strings, kinds, reducer, build and tests on a mock backend only; everything in "not verified" below is NOT RUN, not passed. Per the coordinator's rule for UI items, visual cases that need a screenshot are recorded as not run with the reason.

## R2.2 Checks
- Diff r1 to r2 read: PcWizard.svelte, pcarchive.js, fixtures, tests, pcwizard.js, handoff doc; no `.rs` file; cargo skipped (no Rust).
- `node --test` pcarchive, pcwizard, pcwizard.render: run, 60 tests, 60 pass, 0 fail.
- `npm test`: run, 564 tests, 564 pass, 0 fail.
- `npm run build`: run, ok, no warning from the touched files.
- Strings against the NEW table (curly): run, `strings2.mjs`, 50 comparisons, 50 match, 0 differ. Includes T03 (curly in the Svelte source), T56 (name in “ ”, no code style), T58 (title plus the new body "Nothing was changed. Rename or remove that game in the library, then choose the file again."), T60, T62, T87, T89 (two lines, no reason line, body adds "Check the disk, then choose the file again."; a 300-character detail gives no reason), T91 (an unknown kind, `{}` and `undefined` all give the title "This archive could not be added" and the body "Nothing was added. Choose the file again, or try another one."), T82 (no size: "The archive is still at {path}. You can delete it now to free the space."). A plain string error from the old path gives the same title with the string as the body (checked).
- Kinds: run, all 20 `ArchiveIssue` kinds still have a specific title; `cancelled` null; fallback is T91.
- R7: read, the "Archive chosen. Unpacked and looked at:" line is gone from the template, and a test asserts it. R3: the `.reason` span and CSS are gone from the template; the word `reason` appears nowhere in the component (test asserts it).
- Stale replies: run (script and mutants). Stale `outcome` and `failed` leave the new job alone; the new test catches both mutants (DEF-02 fixed). Cancel while stopping gives `none`; the stop then resolves to `cancelled` (also for `failed{cancelled}`).
- Focus-ring (DEF-03): read plus mutant. The component-wide `button:focus-visible` is replaced by `.btn.ring:focus-visible`, applied only with `archives` true to the file button, footer Cancel and Next. The mutant that restores the global rule is killed.
- R6 (install failure on the archive path): read. On failure with `w.archive` set, `issueText(e)` fills `w.archiveError`; the Install step shows the S9 notice block (`role="alert"`, ⚠ title, body) instead of `.bad`; Back is `primary` and goes to Requirements (idle, archive reset), Next is not primary, "Try again" is hidden (installer cleared); the plain-installer path keeps `.bad`. Not run in a browser; only a source-regex test covers it (DEF-04).
- R9 (focus): read. On `stopping` the focus goes to the working card (`tabindex="-1"`, outline removed); on `cancelled` and `failed` it goes to "Choose a file…". The note has `role="status"`. Not exercised; not covered by a behaviour test (DEF-04).
- Mutants r2 on pcarchive.js: stale outcome, stale failed, T56 apostrophe: all killed. On PcWizard.svelte: ring rule back to global: killed; R9 focus removed, install notice turned off, Back primary class removed, `class:ring` removed from the buttons: all SURVIVE (DEF-04). (A scratch run of the render test needs the repo's vite root; the render test counted as one fixed failure in the scratch baseline, so killed means one more failure than that baseline.)

## R2.3 Defects status
- DEF-WIZA5A-01: fixed. DEF-WIZA5A-02: fixed. DEF-WIZA5A-03: fixed (code; look not seen).
- DEF-WIZA5A-04 (new, minor, test gap): R6/R9/Back-primary/ring-class guarded only by source regexes.

## R2.4 Engineer's gaps and contract assumptions after the rulings
The Designer closed: T58 (R2), T89 (R3, agrees with the TA), fallback (R4, T91), apostrophes (R1), T56/T61/T72/T73 (R5), S12 look (R6), T82 size (R8: no field needed). The six 4a contract assumptions are unchanged and still unchecked, because 4a is not merged (TA matters; recheck at the 4a merge).

## R2.5 NOT verified (not run; nothing here is called verified)
- Any screenshot of the wizard and the mockup comparison (design gate Look cases): not run, no ui-shots scenario opens the wizard and a click-through is UI automation.
- All VW px, colour, contrast, font-size, reduced-motion and 720 x 600 measurements; VW14 clock, VW15/VW45 timing, VW16 dialog 400 px and focus, VW36 on screen.
- The real 4a backend and Tauri; the real BlazBlue 17.6 GB hand check, the 5 s cancel; VW32, VW43, VW46.
- The Esc order against ConfirmDialog, the R9 focus and the R6 notice behaviour in a browser (read only); gamepad; the mock scenarios opened in a browser (`/#archive=...`).
- Windows and Linux.
- The spec change itself is uncommitted in the main checkout; the strings were compared with that working copy.
