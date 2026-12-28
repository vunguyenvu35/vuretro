---
id: TEST-DATA-SAFE-SAVES-1-r2
status: final
date: 2026-12-29
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-29-handoff-DATA-SAFE-SAVES-1.md (section 6); docs/09-user-guide/TROUBLESHOOTING.md (at 3576b00); docs/01-business-analysis/spec/game-saves.md
links: docs/05-quality/reports/tester/2026-12-29-test-DATA-SAFE-SAVES-1-r1.md
---
Role: tester

# Test report: DATA-SAFE-SAVES-1 (E1 to E3), r2

- Tested: code `4737c09`, documents `3576b00`, with main `8fb2359` merged in a throwaway copy (tree `a8e9be9`, no conflict). One Intel Mac, macOS. Estimate 22 min, used about 11, no child agent.

## 1. Verdict: PASS
0 blocker, 0 major. G1, G2, C1 and T1 of r1 are closed. One minor point is new (L1): **the condition "no save is lost with a name from 242 letters on" does not hold in one rare case.** It is no worse than main. The PM decides whether it becomes a named limit or a backlog row.

## 2. Checks, on the merged copy
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| clippy `--all-targets -D warnings`: core, play, library, runner, test-core | run: clean |
| tests `library` | run: 797 (24 ignored), 25 (1 ignored), 16, 16 passed |
| tests `play` | run: 123 passed |
| tests `runner` | run: 121 (4 ignored), `saves` 8, `stop` 5 passed |
| tests `core` (main changed it) | run: 131 (1 ignored), 4, 233 passed |
| `src-tauri`: `cargo check`, tests | run: ok, 52 passed |
| smoke | skipped: start and arguments not changed since r1, where it passed |
| clippy of `src-tauri`; npm; ui-shots | skipped: this branch changes no file there; what main changed there was not checked by me |
| full suite | skipped: not asked for |

## 3. Defects
| # | State |
|---|---|
| G1 (major, guide) | **closed.** Walked as written, carry on switched on and off, with and without the old `.stateauto`: the game gets save 3 and the file stays 3; the new game's save is in the second folder |
| G2 (minor, guide) | **closed.** Steps 1 to 7, on and off, after a try that only looked and one that saved: save 2, then save 1, and it stays. After two tries that saved, `.srm.bak2` in `saves` is written over, so taking it from the copies is right |
| C1 (minor) | **closed,** section 4 |
| T1 (minor, tests) | **closed.** Both breaks of r1 are caught now, and two new ones too (no cut; cleaning by the uncut name) |
| **L1** (minor, new) | A name of 242 to 245 one-byte letters, a game whose core keeps its own save file, carry on switched on, a crash after a save: the next start loads the older place, and the core then writes the older save over the newer one. There is no copy |
| X1 (outside this item) | open, not touched |

**L1, to repeat:** name of 243 letters `a`, a core without save memory that writes its own file: save 10, close; start, save 11, kill. Next start: the game has 10, and at the end the file holds 10. With 241 letters, and with 246, it stays 11. The reason: `.stateauto` fits on the disk, `.stateauto.old` does not. The handoff says that the times of the two files still protect; that is true only for cores that give vuretro their memory. Main loads the older place after a crash with a name of any length, so this is what is left of an old fault, not a new one. It needs four rare things at once, and carry on is off by default. If it is mended: not loading a place that cannot be set aside would do.

## 4. Beyond the suite
- **Names,** letters of 1, 2, 3 and 4 bytes, 22 lengths from 217 to 255 bytes with `.srm`: written, replaced, and a write that fails halfway leaves the old file and nothing else. The temporary name is never over 255 bytes; up to 218 bytes it holds the whole name; the cut falls between two letters.
- **Two games whose names begin alike:** written at the same time, one inside the other, and by four threads 600 times: never each other's bytes. A running write is not cleaned by the other game. A leftover of 23 hours stays, one of 25 hours goes, whichever of the two starts.
- **`library.json`, `ready` and short names:** names as before; they never clean a long name's file, nor the other way round. The backup's match still takes only our exact names.
- **Whole sessions with long names** (three saves, a kill, an erased save):

| One-byte letters | Result |
|---|---|
| 241 | all as with a short name |
| 242 | the same, but after a kill within 10 s the older place is loaded; the newer save is then in `.srm.bak` |
| 246 | saves and copies work; no place to carry on from |
| 247, 250, 251 | saved, no copies; an erased save is refused and the title bar says "File name too long"; the good save stays |

  In three-byte letters 250 bytes work fully: the Mac counts letters, not bytes.
- **Random kills again:** 60 rows of 40 sessions, 5,180 saves, 301 kills, 1,852 erasures, late memory, own files, a small core: the newest good save was always in the file or a copy.

## 5. Not verified
As in r1: no window, no app, no real game; no real core that writes only at unload; Windows, Linux, arm64, a power cut. New: disks that take shorter names than 255. The real cores of r1 were not run again, as the writing of ordinary names did not change.

**Only the user can try:** as in r1, section 6.
