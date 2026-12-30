---
id: TEST-WIZ-ARCHIVE-CRASH-R2
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE-CRASH)
---
Role: tester

# Test report: WIZ-ARCHIVE-CRASH, round 2

**Verdict: PASS** for branch `design/WIZ-ARCHIVE-CRASH` at c6a37ad9 (code 03707d60, `main` b4dc78e8 in, page key a2d8c37c5a0652d5 from `tools/build-once.sh get`). No blocker or major defect. DEF-036 to 039 are fixed within section 8 and the corrected requirements. One new trivial defect (DEF-040). Model: Sonnet 5.6 (claude-sonnet-5-6). No child agents. About 9 minutes.

## Old defects
| Defect | Result | Evidence |
|---|---|---|
| DEF-036 | **fixed** | My repro, install ending 20, 60 and 120 ms into Clean, with both clean names: 6 of 6 refused "A game of the library uses this folder", game there. Loop on the real install path with an out-of-date library list: 36 installs (30 by installer, 6 installed-already), 36 Clean calls overlapping them, 0 deletions. Finished between listing and click: refused. Same name installing again while the old row is pressed: refused with both names, folder unchanged |
| DEF-037 | **fixed** | Halfway Clean: row stays "unfinished", mark there, twice; after the access rule was removed, Clean took all; top-level links out of the folder left their targets. Failed install that cannot be taken back: row "unfinished", same name says "did not finish", Clean later takes it |
| DEF-038 | **fixed** for `winetricks` and what it starts | Real install path, `winetricks` stand-in, installing process killed between two Wine calls: both names refused, nothing changed; still refused with only the stand-in's child alive; Clean works once all ended. A plain Mac child with only its working directory in the folder, or only an open file there, **still does not stop Clean** (the folder goes, the child lives); one with the path on its command line does. REQ-LO-14 (b) now names Wine programs and `winetricks` only, so this is outside it. Section 8 "Left open" does not say it; worth one line there |
| DEF-039 | **fixed** | One-line mark: fresh, 23 h and 48 h in the future not offered and refused with both names; 25 h offered and cleaned. An older app still installing after 24 h stays open, as section 8 says |

## What the fixes could break
| Case | Result |
|---|---|
| Ordinary install, both kinds | PASS: whole, mark gone |
| Cancel of a running install | PASS: folder and entry gone (the error text is the stand-in's "installer left no program") |
| Failed install | PASS: taken back, the source file there |
| Removal and reinstall while a left "service" still holds the output of `winetricks` | PASS: `winetricks.run` deleted after the install, removal `Ok`, reinstall `Ok` |
| Clean names from outside: `../`, `../../`, empty, `.`, `..`, other case in the id and in the prefix, a linked folder, an absolute path, doubled prefix, the wrong kind for the folder | PASS: all refused, nothing changed |
| Page at 1000 x 640 | PASS: the three scenarios; no call without the yes; the clean name sent is `unfinished:`. Looked at the question picture: it matches the screen spec |

## DEF-040: the guide does not say that an install cut by an older vuretro is listed only after a day
Severity: trivial. USAGE and CHANGELOG did not change in this round. They say a cut install is listed, and USAGE names two exceptions (a disk without locks, an unknown linked folder). REQ-LO-10 (d) adds a third: folders left by the previous version, which are the ones people have now, show only when the mark is more than 24 hours old. Still open from round 1: the CHANGELOG says the same name "says that the earlier install did not finish", which holds only when the folder is listed.

## Checks
| Check | Result |
|---|---|
| fmt (workspace, src-tauri) | run: clean |
| clippy `-D warnings` (library, runner, src-tauri) | run: clean |
| `cargo test -p vuretro-library -p vuretro-runner` | run: 1351 passed, 0 failed, 36 ignored |
| src-tauri `cargo test` | run: 99 passed |
| Page tests (touched files, library, steam, mock.*, ui-shots files) | run: 231 passed |
| `ui-shots`, 3 scenarios, 1000 x 640 | run: ok; `SecurityAgent` absent before and after |
| Own probes (10, temporary folders) | run: 9 passed, then the tenth passed after I fixed an error in my probe (it wrote into a folder an earlier case had cleaned) |
| 1280 x 800 | skipped: not asked; `Storage.svelte` did not change since round 1, where it passed |
| Full suite, whole `npm test`, core, controls, settings, play | skipped: CD-006, not changed |
| `npm run build` | skipped: stored page reused |

Probes used a made-up game name with no recipe or fix, a window setting that fetches nothing, stand-ins for Wine, `winetricks` and `cabextract` first on the path, and ran in a sandbox that denies the network (tried first: a connection fails). No download and no downloaded script.

## Breaks (extract only)
| Break | Caught |
|---|---|
| R3: Clean ignores what the list showed | yes |
| R4: the report reads the library before the marks | yes |
| R7: every one-line mark counts as old | yes |
| Clean does not look at `winetricks.run` | yes |
| The second look at the mark before a left-behind folder is deleted is removed | **no** |

The last is a coverage gap only: that look matters for an install that makes its mark in the instant between two steps of Clean. The clean code was rebuilt before each hold ended.

## Not verified
- No real Wine, installer, game or `winetricks`; the real app was not started; the real data folder was not touched.
- Two real app instances (stood in for by separate objects and a separate process), a disk without locks, a full disk, Linux, Windows, a real pad.
- The loop's calls mostly wait on the held mark and answer at the end of the install; the earlier phases of a running install were covered in round 1 and by the case with the old row, not call by call again.

## State left
Worktree clean at c6a37ad9, nothing committed. My scratch folders are removed (a folder `scratchpad/wac` there is not mine and was left), my processes have ended, the lock is free.
