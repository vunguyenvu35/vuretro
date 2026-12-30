---
id: TEST-BACKUP-SYSTEM-1-R1
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (BACKUP-SYSTEM-1, BACKUP-WORDS-1)
---
Role: tester

# Test report: BACKUP-SYSTEM-1, round 1

Model: Claude Sonnet 5.6 (`claude-sonnet-5-6`). No child agents, no `test-runner`. One Mac, macOS. 2026-12-30, about 07:41 to 08:00.

## Verdict: PASS for `d104d092` (branch `design/BACKUP-SYSTEM-1-C`; code `bf8c9ff8`; `main` b0d9d536 merged in; page key `62395f220d74585e`)
0 blocker, 0 major, 3 minor. Covers BACKUP-SYSTEM-1 with BACKUP-WORDS-1, runs B2 to B6 and the fix of tech-design 12a. Some points are proven by a unit test or by reading only; see "Not verified".

**Which head each check ran on.**
- `55496c0c` (code `66d23777`, page key `0f973fa05e69100a`): all Rust checks, my Rust cases, the Rust breaks, the first pictures.
- `d104d092`: the page tests, my page cases, one page break, the new pictures.
- `git diff --stat 55496c0c..d104d092` shows documents, `ui/src/lib/backupNotices.js` and its test, and no Rust file, so the Rust results carry over.
- Both worktrees were clean at the start and at the end. Both pages came from `tools/build-once.sh get` (REUSED, built by the Engineer).

## Criteria
| Criterion | Result | Evidence |
|---|---|---|
| Cards go into a backup and come back byte for byte, both systems | PASS | My case: all 16 names, Mcd001 at 69,206,016 and Mcd002 at 8,650,752 bytes, restored into an empty data folder, all equal. Folder cards of the refused kind: see the odd-cards row |
| Odd cards are left out and told, never written over | PASS | Made-up files: folder card `Mcd001.ps2/` (`notFile`; a later restore of a file card left the folder and its save whole), good and dangling link (`link`), mode 000 (`unreadable`), 131,073 and 0 bytes (`size`). A card growing or shrinking during the read: left out as `size`, Dreamcast and PS2. A folder `system/DC` on this disk: the card is in the backup |
| A restore that stops around the cards loses no old card | PASS | My case: 28 stop points, each as an error and as a panic. Old cards: bad A1, good B2, odd-size MCD1, good MCD2, `VMU_SAVE_C1.BIN`. At every point each old content was in its place, in the safety copy or in `backups/`; when only in `backups/` and the call returned, the answer named it; no half card under a card name |
| Restore twice, then the first safety copy | PASS | My case: both cards back to the first content, both safety copies kept |
| Damaged card, wrong sum, too large entry, path that leaves the folder | PASS | Repo tests (`restore_cards`). My case: 9 hostile names (`..`, `.`, `//`, absolute, backslash, no `data/`, NUL, other case): nothing written |
| `main`'s backups and the old fixture restore | PASS | A backup made by `b0d9d536` code restored on the branch: its save back, the card on disk unchanged, nothing told. Old fixture: repo test C10 |
| `main` refuses a new backup with a card and changes nothing | PASS, partly read | A card backup says `format` 2, one without says 1. `main`'s `App::restore_backup` refuses a higher format in `check_manifest` before the safety copy (read). Run on `main`: its archive layer left the card unchanged and opened the backup without a card. The refusal itself was not run on `main` |
| A game, a backup and a restore exclude one another; nothing stays locked | PASS | Repo G1 to G7. My case: 9 threads x 150 rounds (backup and restore against console, native and demo starts), a panic in the archive now and then: no overlap, no deadlock, everything worked afterwards. Windows set-up and Steam: repo tests |
| Play time after a game does not overwrite a restored library | PASS | Repo test `a_game_is_over_only_when_its_play_time_is_saved`; code read |
| 12a: stopped, restored, reloaded: T9 stays with all kept cards until closed | PASS | My page case on `d104d092`: stopped (kept 1), good restore with its reload, second reload: T9 names 1. Stopped (kept 2), good restore: names 1 and 2. Closed, reload: gone |
| Page: VBK checks, both sizes | PASS | Script measured at 1000 x 640 and 1280 x 800, list below |
| Data notices of SEC-AUDIT-1.3 and quick exit cards unchanged | PASS | `library:data-course`, `home:data-course`, `home:data:part`, `library:quick-exit` at 1000 x 640 ok (`55496c0c`); their unit tests pass on `d104d092` |
| T5 and T13 stay after a reload | PASS | `backup-reload` (with the 60 s wait) ok on both heads and both sizes |
| Words: guide, CHANGELOG, page | PASS with D-2 | Read. No "all saves"; the saves of Windows, Steam and native games are said to be left out; both systems are said not to start today (`hardware: true` in `systems.json`) |

## Design gate
Real pages against `mockup/board.png` and the screen spec. I looked at: the longest restore question, T13 with 250 places, the 16-card message, the storage-refused dialog, the long card on Home, the refusal line on Home (1000 x 640), and T6 after a reload (1280 x 800). Words and parts match the board. Nothing overlaps Play; titles and buttons are whole; long lists scroll inside their box. I put no pictures into `docs/03-design/BACKUP-SYSTEM-1/real/` (that folder does not exist and I was told to change nothing). The pictures are in `/private/tmp/claude-501/s/837890841234/scratchpad/tbk-shots/` if the PM wants them filed.

## Defects (none blocks)
**D-1, minor: a second Back up or Restore, while the first still runs, takes the page's lock away.** On `55496c0c` and `d104d092`.
- Steps: start a long backup; go to Home; return to Settings, Data (the buttons are enabled again); press Back up and choose a file. The answer is T14 "still running". Now press Play.
- Cause: in `ui/src/components/Backup.svelte`, `working()` sets `app.dataWork = null` when the call fails, also when another call set it.
- Effect: the page no longer refuses Play itself. The backend still refuses, so no data is at risk. A console, Windows or native game gets the right words (T8). A Steam game is told that Steam is updating it, which is untrue (read from `steam_play.rs` and `busyToast`).
- Reproduced in the page with the mock, which has no backend guard: after T14, Play started "Sample Shooter" while the first backup was still held. The same happens with a second Restore, which also calls `restoringData(false)` during the first (read only).

**D-2, minor (words): the guide's new link does not name Dreamcast.** USAGE, "Backup, restore and export": "cannot start Dreamcast and PS2 games ([3D systems])". The target is "3D systems (N64, PSP, GameCube, PS2, 3DS)", with no Dreamcast. The sentence itself is true.

**D-3, minor: a reload of the page loses what only the page holds.** This is the gap of the handoff and of 12b. I judge it minor and agree with a backlog row: it needs a reload from outside, the backend keeps games out, and kept cards stay in `backups/` with a line in `logs/data.log`. Add to that row: T9 of a restore that **stopped** is held only in memory until a later restore works (`stopped()` never calls `after.leave`), so a reload or a quit before that loses it, although 03e says the notice comes back after every reload. Read, not run.

**Observations, no defect.**
- The guide says Back up and Restore only tell you to close an open game. A console game left open by an earlier vuretro is not seen (a limit in the spec, not in the guide).
- A panic or crash in the middle of writing a card can leave a hidden `.vmu_save_A1.bin.<n>.tmp` beside it. It is not a card name and harms nothing.

## Checks run
On a clean `git archive` extract of `55496c0c`, sources touched, one hold of the build lock, temporary HOME for cargo only:
- `cargo fmt --all --check`, and for `src-tauri`: exit 0.
- clippy `-D warnings`, core, library, play, runner: exit 0.
- `cargo test`, the same four crates: exit 0 (my script cut the output, so I have no total).
- clippy `src-tauri`: exit 0. `cargo test` `src-tauri`: exit 0, 98 passed.

Page tests (`backupText`, `backupNotices`, `dataNotices`, `playLock`, `quickExit`, `ui-shots.backup`): 83 passed on `55496c0c`, 85 passed on `d104d092`.

Pictures, all with the mock and `--use-mock-keychain`; `pgrep -lx SecurityAgent` was empty each time it was checked:
- `55496c0c`, 1000 x 640: backup-made, cards, question, unkept, busy, long, refused, pad, fits, home card, home line: ok.
- `55496c0c`, 1280 x 800: reload, times, made, cards, question, unkept, busy, home card: ok.
- `d104d092`, 1280 x 800: reload, made, refused, home card, home line: ok. `backup-long` FAILS there because the message is only 33 px longer than its area and the script asks for a lower window; this is the script's precondition, and the scenario passed at 1000 x 640.
- `d104d092`, 1000 x 640: made, cards, unkept, busy, reload: ok.
- My own page cases on `d104d092` (throwaway extract): pad B closes the backup card and it is not stored any more; Play from the Library during a backup answers T8 and starts nothing.

My first run of the stop-point case failed on my own assertion (it did not expect the `.tmp` file left by a simulated panic). I corrected my test, not any project test or expected value, and it passed.

Skipped: the full suite and the whole `npm test` (scope, CD-006); the other picture scenarios (not touched).

## Deliberate breaks (extracts only)
All seven were caught by the project's own tests.
| Break | Head | Caught by |
|---|---|---|
| no put-aside of an old card the safety copy lacks | `55496c0c` | 4 tests of `restore_cards` |
| a short zip entry taken as a whole card | `55496c0c` | the damaged-card test |
| links not looked for at restore | `55496c0c` | the link-or-folder test |
| safety copy made without cards | `55496c0c` | `memory_cards_go_with_the_tick_and_into_every_safety_copy` |
| a Windows set-up not looked at before a backup | `55496c0c` | `a_windows_game_that_is_being_set_up_stops_both` |
| a card name in other case not made right | `55496c0c` | the other-case test |
| open kept cards not carried into the next restore (the extra break you asked for in the delta) | `d104d092` | 3 tests of `backupNotices` |

The clean code was built again (test binaries, four crates and `src-tauri`) before the lock was given back, and again after my two short later runs of the library tests.

## Not verified
- The real app: no real backup, restore, reload or game; no real memory card; Dreamcast and PS2 games cannot be started. Windows and Linux.
- A real full disk or a pulled drive: stops were simulated in the code.
- VBK-27, the order with a data notice F and a quick exit: unit test only, not measured in the page. The T6, T9, T13 order was measured.
- VBK-8 from Native games: read only (the same `mayPlay`). Home and Library were measured.
- VBK-21c, sizes of questions that fit, against a build of `main`: not compared. The diff of `ConfirmDialog.svelte` is two ARIA attributes only, so no geometry change is expected.
- Whether flycast and pcsx2 tell their options without a game (Q-07).
- The password notice of SEC-AUDIT-1.1 is not built yet.

## State left
- Nothing changed or committed in either worktree; only the git-ignored `ui/dist` was written by `get`. Build lock free.
- My extracts and temporary HOME are removed. Kept: the pictures (folder above) and `checks.log` and `one.log` in `/private/tmp/claude-501/s/837890841234/scratchpad/`.
- The shared cargo folder was also used to build a `main` extract; the last builds in it are of clean `55496c0c`. Touch sources before the next cargo run, as usual.
- The real data folder was not read or listed. The real app was not started.
