---
id: TEST-SCAN-UNREADABLE-1-r1
status: final
date: 2026-12-29
author-role: tester
sources: docs/01-business-analysis/spec/pc-game-removal.md (REQ-LO-03, 03a to 03i); docs/03-design/SCAN-UNREADABLE-1/tech-design.md; docs/08-implementation/reports/engineer/2026-12-29-handoff-SCAN-UNREADABLE-1.md
links: docs/04-wbs/context/SCAN-UNREADABLE-1.md
---
Role: tester

# Test report: SCAN-UNREADABLE-1 r1

- Build tested: code `33fc615`. The extract was taken at `3960a2f`; `origin/main` (ac8c777) was already in the branch, so the merged tree is the branch itself. The handoff head `779f94e` and the later commits `3960a2f`, `8d7fc80`, `ceb4db3` change only documents (`git diff --name-only 33fc615 HEAD`).
- Date: 2026-12-29. One Mac, macOS, other builds running (load 8 to 22). `git status` was clean at the start.
- Time: estimate 35 minutes, actual about 30. No child agents.

## 1. Verdict: PASS
No folder of a game that was still there was offered or deleted while a folder could not be read, and real leftovers were still cleaned. 0 blocker, 0 major. The real app was not opened, and a refusal by macOS privacy was not tried (section 5).

## 2. Checks
Scope: `crates/library` changed; `runner`, `test-core` and `src-tauri` depend on it.

| Check | Result |
|---|---|
| `cargo fmt --all --check`, root and `src-tauri` | run: clean |
| clippy `--all-targets -D warnings`: `library`, `runner`, `test-core` | run: clean |
| clippy the same, `src-tauri` | run: clean |
| tests `library`, `runner`, `test-core` | run: all passed (`library` 797; `data_files` 25, `kept_games` 16, `macro_keys` 16, `unread_folders` 13) |
| tests `src-tauri` | run: 52 passed |
| the Engineer's disk image test, by name | run: passed |
| the time test, release, against `origin/main` | run: section 4 |
| the new test L1 on `origin/main` | run: fails there, so the fault was real |
| the other ignored tests of `library` and `runner` | skipped: need Wine, the network or real games; not touched here |
| `core`, `play`, `procon` tests | skipped: no file changed there |
| npm, ui-shots, smoke | skipped: no page, script or start of a game changed |
| full suite | skipped: "test all" not asked for |

## 3. Defects
**Of this change: none.**

**Older, for the backlog (not caused here):**

| | What | Severity |
|---|---|---|
| O-1 | **The app can abort when an ExFAT drive is pulled at the moment its folders are listed.** Seen on `origin/main` and on this branch with a disk image as the linked folder, `App::overview` in a loop, and `hdiutil detach -force`: "unexpected error during closedir: Device not configured", then SIGABRT. It comes from Rust's standard library, under `walkdir`. No game folder was lost. Not seen with HFS+ (10 forced detaches). ExFAT and MS-DOS detached normally did not do it. This change lists the folders once more on Disk space and Clean, so the moment is slightly longer there | minor: rare, no data lost |
| O-2 | **Folders that all link to each other make the scan very slow:** 6 such folders 1.2 s, 7 folders 11 s for the library page (debug build). By reading, the walk is the same on `main` | minor: unusual folders |

No separate defect files: the task asked for this report only. The PM logs O-1 and O-2.

## 4. Beyond the suite
My own test file ran only in the throwaway copy. It uses the real `App` and adapters.

**Random trees and faults against a model: 4,900 rounds in 4 seeds, no game folder lost.** The model knows which games exist, whatever can be read. Trees have folders and files joined by links. In each round one fault came before the offer or between offer and Clean, then Clean was pressed for every folder, then the fault was healed.

| Fault, at any depth of `roms/` or the linked folder | Seen |
|---|---|
| closed folder (modes 000, 111, 311), dead link, `x` to `y` to `x`, root missing, root a file, root empty or with only system files | nothing offered, every Clean refused |
| link to a parent or to its own folder, closed `$RECYCLE.BIN` | library known, real leftovers offered |
| mode 444 | no game offered or lost |
| after healing | exactly the real leftovers offered; all cleaned (464 in the first seed, 1,597 to 1,669 in the two others read); the games' saves whole |

- **During Clean: 205 rounds, no loss.** A second thread closed, opened, moved and emptied folders while Clean was pressed on everything.
- **Drives (HFS+, ExFAT, MS-DOS images of 8 MB): no loss.** Unmounted: nothing offered. Mounted again: as before. Detached five times each during Clean: every Clean of the drive's games refused.
- **Names that are not valid UTF-8:** APFS and ExFAT refuse them. HFS+ and MS-DOS accepted the write; it was in the root, where no Windows game is looked for. Not tried in `pc/`, nor on Linux.
- **Linked folder** written with `/`, `/.` or `/../`, or being `roms/`, its parent or `roms/pc`: right.
- **With SEC-AUDIT-1.3:** while the linked folder was closed, it was unlinked or changed, or the settings file was damaged, deleted or closed (60 cases). No game was offered or lost, also after a restart; `library.json` stayed the same byte for byte.
- **Log:** at most 262,128 bytes after 1,800 changes of reason, whole lines only. With `logs/` closed, `logs` a file, or `data.log` read-only, the offer and Clean still worked. The `~`, one line per reason: the Engineer's L10, run and read.

**Is the feature still alive?** Yes, for everyone who imported or installed something. The app makes `roms/` only then (read in the code; seen: without it nothing is offered, with an empty one it is).
- A person who only links a folder has a Windows game's folder only by playing a disc image or archive from it, and a leftover only after deleting that file by hand.
- So it touches few people, and costs disk space, not saves. The spec, design and guide now say so.

**Time,** 5,000 files, median of 41, three rounds in turn, load about 20:

| | `main` | this branch |
|---|---|---|
| Library page | 450, 364, 469 ms | 392, 415, 532 ms |
| Disk space | 477, 403, 596 ms | 444, 599, 530 ms |

The noise is larger than the difference. The budget (twice) holds.

**Broken on purpose: 12 of 12 caught:** errors dropped; dead links ignored; empty counts as read; system folders count; a circle counts; `roms/` not looked at; linked folder not looked at; games not compared; Clean does not look again; told at every look; no log limit; a log failure stops the look. The item's own tests caught 11. The log limit was caught by mine; an older unit test in `store.rs` covers it, not run against the break.

## 5. Not run, not verified
- **macOS privacy refusal** (Documents, removable drives), network drives, iCloud files that are not downloaded: could not be made here safely.
- The real app and its page, a real game, a real USB drive; the user's data folder was not opened.
- Linux and Windows.
- A home folder written another way (other capitals, `/System/Volumes/Data/...`) could show its name in the log. Read only; the folder picker is not expected to give such a path.

## 6. Traceability
03a, 03b, 03c, 03d, 03e, 03g, 03h: the item's tests and the model. 03f: L7, and `library.json` in the settings cases. 03i: L10 and the log test. None left out.

## 7. Residual risks
- **Known limit, seen:** when the empty mount folder of a drive holds one ordinary file, the drive's games are offered (3 of 3). The same for a drive mounted inside a linked folder that has other files (spec, "Limits"), and for the games of an emptied `roms/` beside a good linked folder (03c). Clean still asks first.
- One dead link anywhere stops all offers, and only the log says why: LIB-UNREADABLE-MSG-1 is worth doing.
- Recommended: the user tries one linked folder in Documents with access refused, when the app is next built.
