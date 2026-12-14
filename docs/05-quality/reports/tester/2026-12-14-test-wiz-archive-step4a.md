---
id: TEST-WIZ-ARCHIVE-S4A-r1
status: draft
date: 2026-12-14
author-role: tester
sources: branch wiz-archive-step4a d5e8eae (worktree .claude/worktrees/eng-wizarchive-4a, not altered) merged onto main e0c57b4 in a scratch clone; engineer handoff and plan 4a; tech-design 4, 11a, 11b, 11c; ADR-004; spec wiz-archive.md; screen-spec.md; 5a handoff on main
links: 2026-12-14-DEF-WIZA4A-01-a-game-whose-own-top-folder-is-named-like-a-never-folder-is-refused.md, 2026-12-14-DEF-WIZA4A-02-unsupported_disc-ext-has-no-dot-and-no-and-wording-the-page-expects.md, 2026-12-14-DEF-WIZA4A-03-a-stop-that-arrives-as-the-unpack-ends-has-no-test.md
---
Role: tester

# Test report: WIZ-ARCHIVE step 4a (look, decide, place; backend and commands), r1
- Build tested: branch `wiz-archive-step4a` HEAD d5e8eae (base 6da6a35) merged without conflict onto main e0c57b4 (step 5a UI, flag off), in a scratch clone `/private/tmp/claude-501/s/470997086627/scratchpad/scratch` (branch, main and the worktree untouched; nothing pushed).   Date: 2026-12-14   Environment: macOS (Darwin), `CXXFLAGS=-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1`, `--offline`. CI is off: local checks only.

## 1. Verdict r1: PASS (backend steps, headless, synthetic archives)
No blocker and no major defect. Three minor defects are open (DEF-WIZA4A-01 a game whose own top folder is named like a never-folder is refused; DEF-WIZA4A-02 `unsupported_disc.ext` shape differs from T86 and the page; DEF-WIZA4A-03 one branch has no test). The PASS is for the steps, not for the real BlazBlue 17 GB zip, a real Wine or a real winetricks (never run, see section 5). DEF-WIZA4A-02 should be settled before the PM flips `ARCHIVE_FORMATS_VISIBLE` (it is a user-visible wording drift once the flag is on).

## 2. Figures and scoped checks (CD-006; scope from `git diff --name-only 6da6a35 HEAD`: core pcprofile/ports/service + core/tests/service, library adapters (native_installer, wine_installer) and archive/{decide,emit,job,plan,rank,mod}, src-tauri commands/pc.rs and main.rs, two engineer docs; UI files are not in the 4a diff but the contract changed, so UI was run on the merged tree)
- `cargo fmt --all --check` and `cargo fmt --manifest-path src-tauri/Cargo.toml --check`: run, clean.
- `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-runner --all-targets -- -D warnings`: run, clean.
- `cargo test -p vuretro-core -p vuretro-library -p vuretro-runner`: run, all green: core 63 + 4 + 98, library 394 passed (12 ignored, old), runner 72 passed (1 ignored, old).
- `cargo check -p vuretro-library --no-default-features` and clippy `-D warnings --all-targets` of the same: run, clean.
- `cargo check --manifest-path src-tauri/Cargo.toml`: run, clean. Clippy `-D warnings --all-targets` of src-tauri: run, clean. `cargo test --manifest-path src-tauri/Cargo.toml`: run, 4 passed (none covers the new commands: thin glue, read instead, section 4 item 9).
- `npm test` (merged tree, 5a UI): run, 564 pass, 0 fail. `npm run build`: run, ok.
- Existing tests unedited: run/read. `git diff 6da6a35 HEAD` on wine_installer.rs, native_installer.rs and core/tests/service.rs has no removed `assert`, `#[test]` or test `fn` line (checked by grep); only additions, and the old `is_helper`/`rank_installed` bodies are replaced.
- Tester's own scratch tests (11 tests in 3 modules appended in the scratch copy of `wine_installer.rs`, source in `/private/tmp/claude-501/s/470997086627/scratchpad/tester_tests.rs`, not in the branch): run, all pass on the real code (section 4).
- Mutation checks M1..M6 and the nobase one: run (section 4).
- `scripts/ui-shots.mjs` / design gate: skipped, no screen changed in 4a and the wizard has no scenario (as in the 5a report); the Look cases belong to 5a.
- Full suite: skipped, not asked ("test all").

## 3. New, closed and open defects
| ID | Sev | One line |
|---|---|---|
| DEF-WIZA4A-01 | minor | game root folder named `Bonus`/`VC`/`Crash`/`Update`/`Redist`/`Soundtrack` is refused as "only setup helpers": the never-folder test includes the root's own name (TA 11c 6(c) says it must not) |
| DEF-WIZA4A-02 | minor | `unsupported_disc.ext` is `mdf`/`mds`/`bin+cue`/`cue`/`chd`; T86 and the page expect `.mdf` / `.bin and .cue`, so the page would say "a mdf disc image" |
| DEF-WIZA4A-03 | minor | the late-stop branch of `job::unpack` has no test (a mutant survives); the Tester's scratch test kills it |
Closed: none (first round). No blocker, no major.

## 4. Beyond the suite: own cases and results
All on synthetic zips in scratch temp dirs, nothing from `~/Downloads`, no program from an archive run (the probe is a fake or `inspect_installer` of text files; Wine and winetricks are the test fakes of the suite).
1. Installed game end to end (BlazBlue shape: 3 loose root entries `.url`, `.txt`, `.bat` plus folder `BlazBlue Centralfiction/` with BBCF.exe, data/, steam_api.dll, steam_emu.ini) through the real adapter `RoadRashInstaller`: inspect (name "BlazBlue Centralfiction", no staging written) then unpack (`game`, root_rel and program_rel as expected) then `install_pc_archive`: run, pass. The file `data/b.bin` keeps its inode in the game's `Program Files (x86)` (moved by rename); none of the three loose root files is carried into the game; no `.arc-*`/`.del-*` left; a second install of the same job says "not there any more".
2. Nothing left in staging on every path: success (1), cancel (flag set before the start: `Cancelled`), discard (twice, idempotent), wrong pick (`../../x.exe`: refused, staging gone), install failure (unknown engine: error, staging gone, no entry added in `roms/`), `ask` (two games: temporary io "not available in this build yet", staging gone): run, pass. Late stop (flag set when the last entry is reported): run, pass (this is the case DEF-03 is about).
3. Installer and disc outcomes up to `install_game` with a fake: the engineer's `an_installer_from_an_archive_is_run_from_the_staged_file...`, `a_disc_image_goes_to_the_disc_flow...`, `an_installer_that_fails_takes_the_staging...` run and pass (read). Own `job::unpack` cases with a fake probe: `Setup.exe` gives `Installer` (rel, info with the person's name; staging kept while it waits), `game.iso` gives `Disc`: run, pass.
4. `unsupported_disc` and neighbours (printed): `cue+bin` only gives `no_windows_program{console_hint:true}` (at plan time, not unsupported_disc); `mdf+mds` only gives `unsupported_disc{mdf}` at plan time; `chd` only gives `no_windows_program{console_hint:true}`; `Crack/game.exe` plus bin+cue / mdf / chd give a usable plan and `unsupported_disc{bin+cue | mdf | chd}` after unpacking, staging gone. Behaviour as the Engineer described (point 4); the ext shape is DEF-02.
5. `name_in_use`: at inspect it is raised before the disk is asked; at unpack it stops before any staging: run, pass. `no_game_program`: a `Crack/game.exe` only and a helpers-only archive (`unins000.exe`, `vcredist_x86.exe`) both end `only_helpers:true` with staging gone; a lone `portable.exe` ends `no_game_program` through `Nothing(NoProgram)` (`only_helpers:false`): run, pass.
6. REQ-WIZA-35 numbers (declared 4,000,000,000 bytes, margin = 500 MB floor, so needed = 4.5 GB): free 4,499,999,999 gives `not_enough_space`; free 4.5 GB gives `warn_after_unpack{unpacked 4.0e9, free_after 0.5e9}`; 7,999,999,999 warns; 8,000,000,000 (free_after = unpacked) and above do not warn; disk unreadable (`None`) gives no warning and `free:None`: run, pass. Matches REQ-35 ("below the unpacked size", not "equal").
7. REQ-WIZA-58 runtimes: archive case (moved game: winetricks `corefonts`, `vcrun2015` called, `nobase` not in the marks, log line present), picked-folder branch (same), failing runtime and an unobtainable winetricks (game still added, `runtimes_failed` true, one line): the engineer's tests run and pass; mutation M4 (add `nobase` to `Folder`) makes 5 of them fail (section M4).
8. Emitter: fake-clock tests (first sent, latest kept, never goes back, >=250 ms, last (`bytes_done == bytes_total`) and `flush` forced, tick sends pending, under 2 s silence) run and pass. Own real-clock test with a 250 ms ticker thread like the command: first report sent at once, 2 later reports inside the gap, only the latest (3) sent by the timer before 700 ms, exactly 2 events: run, pass.
9. Ruling checks of the coordinator (TA 11c):
   - (1) Timer thread: read `src-tauri/src/commands/pc.rs::unpack_pc_archive`: the blocking closure runs `unpack_pc_archive`, then `emitter.flush()` (pending sent); after `await`, `over` is set and `ticker.join()` is called before the function returns. After the flush nothing is pending, so a tick between flush and join sends nothing; report, tick and flush share one mutex. A panic in the closure skips the flush but the ticker is still stopped and joined. Not run in a real window (Tauri commands are not covered by a test). The page (5a): `reduce` ignores a `progress` event unless the phase is `unpacking` or `stopping` and takes `job` from the outcome (`PcWizard.svelte` line about 171: `archiveInstall(arc)` gives `a.job`); read and covered by the 5a tests, not run in a window.
   - (2) rank/is_helper: all existing installer-path tests pass unedited (grep above, and the full library run). Launcher-only game: `Game/Launcher.exe` + 2 other items gives `Game{program: Game/Launcher.exe}` (chosen, demoted only). Whole components: `G/Crash/c.exe` excluded, `G/Updated Levels/x.exe` and `G/vcore/y.exe` not excluded (not substrings). Root's own name: NOT as ruled, DEF-01. `Setupia.exe` = helper, `Patchwork.exe` = helper, `Installation Tycoon.exe` = helper, `Updater.exe`, `Configurator.exe` = helper, `Reportage.exe` = not a helper (the helper words match anywhere in the stem; the old `is_helper` did the same for `setup`, `install`, `update`, `patch`, `config`; the new words `crash*`, `unarc`, `be*` etc. are new). It is the hypothesis the TA named; no real archive has shown it. Depth from the shallowest program: `Tools/x.exe` beside `Game/Bin/Win64/Game.exe` (+ siblings) still gives `Game/Bin/Win64/Game.exe` as the program, with and without the Tools folder.
   - (3) Protected zip: `unpack::list` returns `ListEntry{name,size}` only, so the encryption flag is not exposed at list time by this crate. The zip reader itself does expose it (`encrypted()` on `by_index_raw`, used by `zip_extract`). Read: `zip_extract` scans EVERY entry of the central directory for `encrypted()` before it writes anything (unpack.rs about line 179), so a zip that is protected at any entry stops with no file written (the empty staging is then removed); the TA's remark that it could fail "after some writing" does not hold for zip. Not run for a mixed zip (only the engineer's all-encrypted fixture ran). 7z with encrypted headers: `list` fails and ends as `not_readable`, not `protected` (read, not run, no fixture). rar not run.
   - (4) `no_game_program{only_helpers:false}`: `issueText` gives "The archive unpacked, but it holds no game program" with body "Nothing was added and the unpacked files were deleted."; T57 gives the same sentence for that variant; neither mentions "helpers" (read in `pcarchive.js` and screen-spec T57). A lone single-exe game ends there, and the sentence is true but a person may find it odd when a program exists (BA/Designer, section 7).
10. Mutation checks (each applied in the scratch clone, suite run, then reverted):
   - M1 `Move` replaced by `copy_tree`: killed (3 tests fail: the engineer's move test, the other-disk test, my inode test).
   - M2 `job.discard()` removed from `install_from_job`: killed (8 tests fail).
   - M4 (`nobase` for `Folder` marks): killed (5 tests fail).
   - M5 `fail()` keeps the staging in `unpack`: killed (2 engineer tests, 2 of mine).
   - M3 emitter cap (`MIN_GAP_MS = 0`): killed (3 emit tests, my real-clock test).
   - M6 late-stop branch does not delete: SURVIVED the branch's 394 tests, killed by my scratch test (DEF-03).
11. Hostile name: `unpack_pc_archive(file, "../../evil")` then install with that profile name: nothing created outside the data dir (no `evil` beside it), staging gone: run, pass.
12. Contract check of the six assumptions of the 5a handoff against the real commands (read; the commands and the mock are not run together):
   1. `install_pc_archive(job, pick, profile)`: holds. `pick` is compared with `rel` (installer, disc) or `program_rel` (game) of the outcome, never used as a path; a wrong pick is a text error and the staging goes. The handoff says 4a ignores `pick` ("`_pick`"): it does not any more (it is compared). No drift in what the page sends (`program_rel` for a game, `rel` otherwise).
   2. `unpack_pc_archive(file, name)`: holds; the page sends `plan.name`. Progress events during the unpack carry `job: null`; the `checking` event carries the job id. DRIFT (benign): 4a sends one more event with `phase: "checking"` and `bytes_done == bytes_total`; the page has no case for the phase (it would show the full bar and "N of N files" for the time the folder is checked); the mock never sends it.
   3. Argument names: holds. `file`, `name`, `job`, `pick`, `profile` are single words, so Tauri's camel-casing of argument names does not change them. `cancel_pc_archive` takes nothing; the flag is only set while a job runs (a cancel that arrives before the unpack starts is lost; the page cannot send it earlier, low risk).
   4. Error serialisation: holds. Archive commands return `ArchiveIssue` as `{kind, ...}` (snake_case, tag `kind`); `install_pc_archive` returns `PcInstallError` untagged: `{kind...}` or a plain string. The page reads both. DRIFT: the `ext` value of `unsupported_disc` (DEF-02). Outcome `ask` is never returned by 4a (the ask becomes a temporary `io` issue and its staging is removed), consistent with the page treating it as temporary.
   5. `warn_after_unpack.free_after`: holds (`ArchiveTight{unpacked, free_after}` under `plan.space.warn_after_unpack`; `free_after` is the free space after the unpack, in bytes). The page reads `unpacked` and `free_after`.
   6. `archive_formats`: holds. `pc_options.archive_formats` is `[]` while `ARCHIVE_FORMATS_VISIBLE = false` (a test asserts it), so the whole feature stays hidden. When it is flipped the list is `["zip","7z"]` or `["zip","7z","rar"]` by the `rar` feature, which the page accepts (a `.rar` is then simply not routed to the archive path in a build without rar).
   Further drifts: `PcInstalled.runtimes_failed` exists in the real struct (the page reads it); `ArchivePlan` still has no archive size (T82 dropped it, R8); `pc-archive-progress` is emitted at most 4 a second by the backend, the page does not throttle. The page's mock `install_pc_archive` ignores `job`; the real one fails for an unknown job with a string ("this unpacked archive is not there any more: choose the file again"), which the page shows through the T91 fallback body (not a T-string).
13. Other reads: service layer: `install_pc_archive` discards the job when the profile is invalid, the risk is not agreed, the runtime cannot be installed, and (adapter) on every result; when another job holds the shared `pc-install` key it returns the busy text and KEEPS the job (the page can retry). `unpack_pc_archive` takes the key first and only then drops stale jobs. Residual: `archive_cancel` is reset after `unpack` returns but not on a panic, so `archive_job_running` could stay true (it matters only to the 3b close guard); not exercised.

## 5. Not run, and why (not verified)
- A real Wine, a real winetricks (fake scripts only), a real game start: not available/not in scope for this step.
- The real 17 GB BlazBlue zip, peak disk and memory (18,773 entries in the real app); only a 20,000-entry list test (0.45 s, engineer's) was run.
- Any rar archive (no fixture); 7z through `job` (zip fixtures only); a protected 7z/rar; a mixed zip with only a later entry encrypted.
- A real disc-image success path (no ISO builder; the disc outcome stops at `install_game` called with the staged file).
- The Tauri commands and the `pc-archive-progress` event in a real window, the ticker with the app's runtime, the page against the real backend (UI and backend were only compared by reading); window close during an unpack (3b).
- Windows and Ubuntu builds; case-sensitive volumes (the temp volume is case-insensitive); another-volume move on a real second disk (a fake device table was used).
- Design gate (screenshots): no screen changed; 5a's Look cases remain with 5a.

## 6. Traceability
Covered (run): REQ-WIZA-13 (a), (b) with the items-beside test, (d); REQ-WIZA-19 up to the disc outcome and the unsupported formats; REQ-WIZA-35 (boundaries); REQ-WIZA-57 (rename, never copy; other disk refused); REQ-WIZA-58 (archive case and picked folder, failure path); REQ-WIZA-17 (name in use); REQ-WIZA-16 (no game program); REQ-WIZA-24 (event rate); RULE-WIZA staging cleanup on every path. Partly: REQ-WIZA-51 (zip by the engineer's fixture and a read of the pre-scan; 7z/rar by hand later, as the spec says). Not covered: REQ-WIZA-15 (ask, 4b), 43/44 (lock, close guard, 3b), 70..72.

## 7. Engineer's points (section 4 of the handoff), as matters for TA, BA or Designer; the Tester decides none of them
1. `ArchiveProgress.job` optional: TA (accepted in 11c; the conditions were checked, item 9(1)).
2. No `moving` event: TA (accepted in 11c); the spec/design text should drop it (TA).
3. `cannot_move` at install time as text: TA (accepted in 11c); Designer only if it later needs its own action.
4. `.cue`/`.bin` and `.mdf`/`.mds`/`.chd` handling (REQ-WIZA-11 vs REQ-WIZA-19): BA (spec lines contradict: a `.cue` is a console file for the library import); observed behaviour in section 4 item 4; wording and ext shape (DEF-02): Designer plus TA.
5. `name_in_use` and the "(2)" proposal (O-2): Designer (and BA); the page shows the T58 text.
6. Items-beside rule and the lone-program outcome: BA to confirm REQ-WIZA-13 (b) wording (TA accepted it in 11c, item 5); Designer to say whether "holds no game program" is the right sentence when one program exists (a portable single-exe game is refused until 4b).
7. Engineer's additions (1-2 letter stems never name-like; a demotion word in the game's own name does not demote): BA to record in the spec (TA accepted in 11c).
8. Behaviour change on the installer path (`rank_installed`, new helper words): TA (accepted with a watch list in 11c; the Tester's findings above are the watch-list answers: tests unedited and green, launcher-only chosen, whole-component match works, DEF-01 for root names, helper words match inside longer words, depth from the shallowest holds).
9. Margin not caught at job level and protected zip found at extraction (points 9 and 11 of the handoff): TA (11c accepts; for the zip the pre-scan means nothing is written, see item 9(3)); 7z encrypted headers ending as `not_readable`: TA/BA (spec REQ-WIZA-51 wording).
Also for the PM: handoff points 10 (one shared `pc-install` key; "Busy" text), 12 (cfg(test) seam), 13 (R2 rar `Io` to `DiskFull` not done; R5 storage-report rows need the Designer's string) are not decided here.

## 8. Residual risks and recommendations
- Settle DEF-WIZA4A-02 (and the wording for `.mds`, `.cue`, `.chd`) before the flag is flipped.
- First real run (BlazBlue, flag on, real Wine) remains the check for the hypotheses: helper words, runtimes, peak disk, event rate, the `checking` phase showing a full bar.
- Helper words match inside longer names (`Setupia`, `Patchwork`): a hypothesis the first real archive should confirm or refute (RULE-WIZA-05).
