---
id: TEST-WIZ-ARCHIVE-5B-R2
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE)
---
Role: tester

# Test report: WIZ-ARCHIVE step 5b, round 2

Model: Claude Sonnet 5.6 (`claude-sonnet-5-6`). Date: 2026-12-30. No child agents; `test-runner` not used.

## Verdict: PASS
**Tree tested:** the merged tree `3850bdd81d7b04692716815a511cc4bb1676555f` (`git merge-tree --write-tree 3c44373c a6560cdc`), on a clean `git archive` extract. Branch `design/WIZ-ARCHIVE-5B-FIX`, head `a6560cdc00f35fdf83f3bc1213ef4de9891b6131` (code `bd7d2e62`), main `3c44373c`. Page key `2ec24c3c29d15de7` (`get`: REUSED).

Main brings only documents: the merged tree differs from the branch head in 5 files under `docs/04-wbs`, `docs/05-quality` and `docs/06-governance`, and main differs from the tree of round 1 in documents only.

0 blocker, 0 major, 0 minor in this change. All four findings of round 1 are fixed. One older fault on the pad is listed below for the backlog. This is round 2, and no FAIL so far. The verdict does not cover the real app, WebKit, a real archive or pad, Linux or Windows.

## Criteria
| Criterion | Result | Evidence |
|---|---|---|
| D-1: one discard for each way of leaving | PASS | On the built page: mouse, keyboard and pad on Cancel, Esc, B, each at the question, with an answer pending and at the result: 1 each. Wizard taken away by other means (the library's "+ Windows game" pressed by script, which remounts it): 1 each, also during the unpack with and without the box. After an install and Done: 0 |
| D-2: the C9 test fails on a synchronous command | PASS | Run: `a_discard_does_not_run_on_the_main_thread` failed, and passed after restore |
| D-3: USAGE | PASS | "Add games ▸ Install a Windows game…" and the button "+ Windows game" match the code (read) |
| D-4: box open while the unpack ends | PASS | 4 ends (result, question, failure, still running) by both buttons, Enter, Tab then Enter, Space, Esc, pad B, A and Right then A, and a click beside the box. Behind the box nothing changes and the wizard is inert. Keep: what came is shown, focus on Next, the first row, or the file button. Stop: cancelled note, one discard, focus on the file button. A failure shows after either answer. No answer to the question was ever sent |
| 2: other boxes over the wizard | PASS, with observation 1 | The one other box I could raise over it is the library's "Remove …?" (by Backspace, the logged fault), at the question, the result and Destination. Both buttons, Enter, Tab then Enter, Esc, pad A and Right then A, and a click beside: answered, wizard no longer inert, Cancel then works and discards once. Focus returns to the row or to Next; on Destination it stays on the body |
| 3: tests, scenario, src-tauri | PASS | See Checks |

No box in the wizard itself stops an install, and no password box of the app opens over it (read). A box that the app closes by itself frees the wizard too, since `inert` follows `dlg.open` (read, not driven).

## The two points of the handoff
- **The discard count, never seen red:** now seen red. I put the second release back into `cancel()` in a copy of the built page, and `library:archive-ask` failed with "2 (wanted 1)" in 11 checks (Cancel, Esc and B, among others).
- **The test that reads the source:** good enough as a quick guard. It fails when `releaseArchive()` is put back in `cancel()` (run). It only reads text, so a second discard by another route would pass it. The page scenario is the real guard, and it runs only when someone runs it.

## Defects
None in this change.

## Observations (not counted)
1. **Older fault, worth a backlog row: the pad's B on any box over the wizard also closes the wizard.** Steps: at the question or result, Tab or point the focus to Cancel, press Backspace (the logged library fault) so "Remove …?" opens, then press B. Seen: the box closes, the wizard closes too, and the unpacked files are discarded. A real Esc closes the box only. Cause: `gamepadNav.js:144` sends an Escape that cannot be cancelled, so the box's `preventDefault` has no effect. The file and the wizard's condition are not changed by 5b or this fix (read; not run on the older tree). "Stop unpacking?" is safe, because the wizard is busy then and the new `box` guard ignores the call. By reading, B on an open drop-down of the wizard would close the wizard the same way.
2. After "Stop and delete" on an unpack that had already ended, the page also sends `cancel_pc_archive`. It does nothing when no unpack runs (read).
3. If the wizard is replaced while "Stop unpacking?" is open, the box stays over the new wizard and the old files are discarded when it is answered. I reached this only by script.
4. One component test, "nothing is drawn without a quick exit (REQ-QEXIT-13, screen spec 7)", failed once in 4 runs of the whole set, then passed 3 times and alone. It is not touched by this change.

## Checks
| Check | Result |
|---|---|
| `tools/build-once.sh get` | run: REUSED, key `2ec24c3c29d15de7` |
| `cargo fmt --check`, clippy `-D warnings`, tests: `src-tauri` | run: ok, ok, 99 passed, 0 failed; one script, one hold, sources touched first, temporary HOME |
| page tests: the lib files of the area, `components/*.test.js`, three script tests | run: 340 tests; first run 339 passed and 1 failed (observation 4), then 340 passed three times |
| `library:archive-ask`, 1000 x 640 | run: ok |
| my page cases | run through `ui-shots.mjs` in copies of the extract, with the mock's archive calls hooked in the built bundle |
| 1280 x 800 | skipped: no style or layout line changed |
| tests of library, runner and other crates; whole `npm test` | skipped: no file of theirs changed |
| real app, real archive, Linux, Windows | skipped: not allowed or not possible here |

`pgrep -lx SecurityAgent` showed nothing around the browser runs.

## Breaks (extract only)
| # | Break | Result |
|---|---|---|
| 1 | Discard synchronous again | caught |
| 2 | Second release in `cancel()`, in the built bundle | caught by `library:archive-ask` |
| 3 | The same in `PcWizard.svelte` | caught by the source test |

## Not verified
- The real app: the path through Tauri, WebKit's handling of `inert` and focus, a real pad.
- The pad and box cases at sizes other than 1000 x 640.

## Slip of mine, to record
One command of mine used a path pattern that also matched a second folder (`scratchpad/r2.txt`, not mine, left alone), so its `cd` failed and it ran in the main checkout: `node scripts/ui-shots.mjs … library:archive-ask` on that checkout's old `ui/dist` (it failed and wrote no picture) and one `node --test` of a single file. `git status` of the main checkout is unchanged (only the untracked `.claude/worktrees/`) and no output folder appeared. I did not check for caches under its `node_modules`. A first start of the Rust script failed for the same reason before building anything.

## State left
Worktree `wiz-archive-5b-fix` clean at `a6560cdc`; nothing committed. My scratch folder is removed. The shared `tauri` cargo folder holds a build from my extract, so the next build must touch its sources. The app's data folder was not touched, the app was not started, nothing was installed. About 15 minutes of work.
