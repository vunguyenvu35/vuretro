Role: tester

# Test report: BASE-RETRY (failed base step recorded, logged, retryable; cabextract provided), round r1

Verdict: **FAIL** (3 major defects, 0 blocker). Head tested: **f091d22e1e808528df3555118c995cfc02f1f126** (code ab2c4c0; includes my earlier pass over 35e6019 / 8c236e1). Branch defect/BASE-RETRY-failed-base-verb. Base: merge-base dbedc35 (main now b574f9c, docs only since).

## PRO-34
- Worktree `git status --porcelain`: empty at 35e6019 and at f091d22: run, clean.
- Tested fresh `git archive` extracts in new empty scratch folders (35e6019, then f091d22). One earlier folder I had reused was not empty (leftovers); I discarded its results and redid them in new ones.
- Handoff stale lines: it says ADR-005 is Proposed, it was Accepted by the stakeholder 2026-12-15 (stale line, not a code defect); the r1 handoff still says CABEXTRACT_PIN is None, which ab2c4c0 changed (the r2 note covers it).
- Scope (`git diff --name-only main...`): library (wine_installer, cabextract, native_installer, mod), core (pcprofile, ports, service, tests/service), src-tauri (launch.rs, main.rs), ui (App, DownloadBanner, Home, Library, api, baseRetry(+test), gameMenu, launchcard(+test), mock, store), package.json, 2 Engineer docs. Delta 35e6019..f091d22: cabextract.rs, wine_installer.rs (test-only step), handoff note.

## Checks (at f091d22 unless stated)
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| clippy -D warnings --all-targets: library, core, runner | run: clean |
| clippy -D warnings --all-targets: src-tauri manifest | run: clean |
| tests library / core / runner | run: library 490 pass (13 ignored, were ignored before), core 64+4+106, runner 72 (1 ignored); 0 fail |
| tests src-tauri; `cargo check` src-tauri | run: 7 pass; clean |
| `npm test` (633 incl. baseRetry.test.js 12, launchcard) and `npm run build` | run: 633/633 pass; built. New svelte a11y warning on DownloadBanner (listeners on a non-interactive div), minor, not a defect |
| Full suite, Windows/Linux builds, svelte-check | skipped: not asked ("test all"); no Linux/Windows toolchain; svelte-check not installed offline |
| No `pkill`/`killall`/brew/sudo/`/usr/local`/`/opt/homebrew`/shell-file edits in the code diff | run (grep of the added lines): none in code (only prose "no pkill" in docs). Only `wineserver -k` with `WINEPREFIX` of that game's prefix, and `child.kill()` |
| REQ-BASE-06: which games get the base set / run it at launch | read: `pending_base_verbs` rule kept, `install_into` uses `base_not_done` (same test as before); callers unchanged. OK |

## Mutation checks (scratch copies; tests fail = good)
| Mutation | Result |
|---|---|
| remove failure-mark write | killed (6 tests) |
| remove engine-key comparison (always skip / never skip) | killed (3 / 7 tests) |
| repeated failure not "changed" in `apply_winetricks` | killed (1 test) |
| same in `apply_profile` (count compare) | **SURVIVES** -> DEF-BASERETRY-01 |
| drop PC_BUSY guards (both / playing only) | killed |
| drop only the "being set up" claim | **SURVIVES** -> DEF-BASERETRY-02 |
| remove redaction | killed |
| retry clears all caches instead of one verb | killed |
| retry does not stop the wineserver | killed |
| log cap off | killed |
| `nobase` no longer wins | killed (3) |
| retry clearing all failure marks (M9) | equivalent mutant (clears the same set) |
| delta: test-only step reaches the fetch path (stub fetch, no network) | killed (the no-network test and 7 others) |
| delta: hash check skipped | killed (2). Size rule changed to decide instead of hash | killed (2) |
| delta: pin hash altered by one char; cap below the file size | each killed by the pin test |

## Delta at f091d22 (the pin)
- URL `https://github.com/vunguyenvu35/vuretro/releases/download/tools-cabextract-1.12/cabextract-1.12-macos-universal` and SHA-256 `6eae609f414527523dd9f151df9ae01e45013ee245eb4c78eee08af6fa94093c`: run (grep of the source and the test): equal to the values in the coordinator's message. I did not download or run the binary, so I did not check the hash against the real file.
- Cap 512 KiB (524,288) > 220,384 and <= hard cap 4 MiB: run (test + reading). The hash decides (`digest != pin.sha256` is the refusal; the size is checked first only as a runaway guard): mutations above confirm.
- macOS-only: `#[cfg(target_os = "macos")]` Some, else None: read only; a non-macOS build was not run.
- No network in tests: the test-only `cabextract_step` answers Unsupported without a fake; `http_fetch`/`ensure` are dead code in tests; mutation killed it.

## Requirements to tests (read + run)
| REQ / scenario | Covered by | Status |
|---|---|---|
| 01 record, not rerun, verbs judged alone (sc. 6) | `a_base_verb_that_failed_is_not_pending...`, `a_failed_base_verb_is_recorded_and_not_run...`, `the_first_base_verb_failing_does_not_stop_or_hide_the_second` | covered |
| 02 log (full output, header/footer, cap, 0600, in game folder, redaction) | log tests, cap + redaction mutants killed | covered. Not run: deletion with the game (dies with the folder; read only) |
| 03 manual retry (one verb cache, own wineserver, only failed verb, second failure recorded) (sc. 7) | `the_retry_clears_one_verb...`, `a_retry_runs_only_the_failed_verb...`, service busy test | covered, except the "being set up" refusal (DEF-02) |
| 03 engine change once, app update none (sc. 8) | `a_failure_of_the_same_engine...`, `an_engine_change_gives_one_try...` | covered at `apply_winetricks`; `apply_profile` wiring untested (DEF-01) |
| 04 text true in every case, notice | S1..S12 compared to the spec table by script: all 10 present strings match, S5 maps, S11 `Dismiss` aria-label present; `baseRetry.test.js`; headless render (below) | covered. Guide grep fails (DEF-03) |
| 05 old `ready`, damaged lines, `nobase`, recipe verbs unchanged (sc. 9, 10) | `a_ready_file_from_before_loads...`, `a_damaged_failure_mark...`, `nobase_wins...`, `a_recipe_verb_that_fails...` | covered. Sc. 10 (no profile: no extra run) read only: first set-up path (line ~1865) records marks; later-launch rule unchanged |
| 06 scope unchanged | diff review | pass |
| 07 tool provided (sc. 1, 3) | `cabextract::tests` with a fake fetch; real pin now set | covered with a fake; real fetch NOT verified |
| 08 real reason (sc. 2, 4, 5) | `a_missing_tool_skips_the_verbs...`, mapping tests | covered with fakes |
| 09 checksum mandatory | wrong sum, damaged stored file, oversize tests; mutants killed | covered |
| 10 nothing system-wide | PATH set on the child only (`winetricks_run_command`); no brew/sudo in diff | review pass; clean-Mac check NOT run |
| 11 licence entry | THIRD-PARTY-NOTICES.md | **missing** (DEF-03) |
| Tool-refused / timeout words, mixed causes priority | `reasonKey`: [verb,tool-refused] -> checksum, [verb,timeout] -> timeout, unknown/empty/undefined -> component | run, pass |

Other checks run: old `ready` and damaged lines (tests above, plus my read of `parse_failed`: fewer than 4 parts or unknown cause gives an empty key, so it never triggers a retry); log cap and redaction (tests + mutants); no raw backend line reaches the card (`stepText` of `Skipping the Windows components` -> `Getting things ready`, of `cabextract` lines -> S5, notice built only from the cause code; VW-BR-31/32 by script and render); UI mapping and priority; mock/non-Tauri path (run in node: `pcBaseStatus` gives `{failed:[],log:false}`, `retryPcBase` resolves, `noticeAfterSetup` handles no payload, read failure, several causes).

## Design gate / look (headless Chrome of my own, throwaway profile, local server ended by pid; component rendered in a scratch harness because `ui-shots` has no scenario for this item and the mock cannot show the notice; no file in the repo changed; no screenshots saved under docs/03-design/BASE-RETRY/real/, PNGs are only in the scratch folder)
At 1280 (window 713 high): card left 20, bottom gap 20 (VW-BR-10 pass); width 350 (-11); at a 300 px frame width 260, no overflow, X inside (-11/12 pass); no element overflows (-12); icon 18x18 at inner left edge, X 24x24 at inner right edge, centres level (-13 pass); row gaps 8 px (-14); role=status, aria-live=polite, aria-label Dismiss, focus unchanged (-15); no animation, no bar in the notice (-25); setup to notice keeps left/bottom/width (-24, same CSS box, seen in two renders). Footnote S3 / S4 render as their own element (VW-BR-20/21 pass; no "at once" text). Contrast from token hexes over --surface #0f121a: --text 15.6:1, --muted 6.1:1, --accent icon 10.5:1 (-16 pass); disabled --faint 4.45:1 (spec's own token, informational).
Not verified: VW-BR-1..8 in a real menu (logic tested only), -17 timer 12 s, hover/focus pause, Esc, -19 click-through, -26 overlap with Home's Play button, gamepad, reduced-motion setting, the menu item appearing after the status read, real window.

## Not verified / could not be run
Real Wine, winetricks and cabextract; the real download of the pinned binary (hash against the real file, Gatekeeper, arm64 and x86_64 slices); BlazBlue twice on a Mac without cabextract; offline first launch for real; 900 s limit on a real network; clean-Mac footprint (winetricks config folder); Windows and Linux builds. Retry when winetricks itself cannot be fetched clears the failure marks and records nothing (TA ruling 4, known): the notice then disappears; to be decided later. `run_winetricks` reads the whole temp output file every 100 ms and the cap applies at the end: a runaway verb could write much before the cap (observation, not rated).

## Defects
- DEF-BASERETRY-01 (major): `apply_profile` "changed" compare has no test (mutant survives).
- DEF-BASERETRY-02 (major): retry refusal while this game is being set up has no test (mutant survives).
- DEF-BASERETRY-03 (major + minor part): THIRD-PARTY-NOTICES entry missing (REQ-BASE-11 gate); TROUBLESHOOTING.md line 47 not updated (REQ-BASE-04).

## Re-test (round r2)
After DEF-01 and DEF-02 get tests that fail under the two mutants, and DEF-03 files are updated, I will re-run the scoped checks and these mutants on the new head. The product code looked correct in every extra case I ran.
