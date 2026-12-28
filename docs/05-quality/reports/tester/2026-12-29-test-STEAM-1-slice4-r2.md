---
id: TEST-STEAM-1-SLICE4-r2
status: final
date: 2026-12-29
author-role: tester
sources: docs/05-quality/reports/tester/2026-12-29-test-STEAM-1-slice4-r1.md, docs/08-implementation/reports/engineer/2026-12-29-handoff-STEAM-1-slice4.md (section 6), docs/01-business-analysis/spec/steam.md (REQ-STEAM-27)
links: docs/09-user-guide/PC-INSTALL.md, docs/09-user-guide/TROUBLESHOOTING.md, docs/09-user-guide/USAGE.md
---
Role: tester

# Test report: STEAM-1 slice 4, r2

- Tested: `d73111d` on `feature/STEAM-1-slice4` (worktree clean). Code unchanged since r1 (`082e88c`). Date: 2026-12-29. Method: reading against the code; estimate 10 minutes.

## 1. Verdict: PASS for slice 4 at `d73111d`

D1 to D3 are closed. No blocker or major defect is open.

## 2. Checks

| Check | Result |
|---|---|
| `git diff` from `0627fc3` | run: the three guide files, the handoff and the r1 report; nothing else |
| each changed sentence against the code | run: section 3 |
| `docs-linkcheck` | run: no problem in `09-user-guide` |
| trial merge with `design/DATA-SAFE-SAVES-1` (`545b339`), which changes the same guide | run (`git merge-tree`, nothing written): no conflict |
| fmt, clippy, tests, `npm run build` | skipped: no code changed; the r1 results stand (all passed) |

## 3. The defects of r1

**D1, closed.**

| Sentence | Against the code |
|---|---|
| a backup leaves out the saves of Windows, Steam and native games | true: `includes()` in `backup.rs` gives `settings.json`, `library.json`, `config`, `dats`, `saves`, `covers`; nothing of `native/` |
| **Open folder ▸ Game data** holds the whole game with its Windows and saves | true: the menu entry is in `gameMenu.js`; it opens `native/pc/<id>` (`tool_folder`, "data") |
| Steam's Windows is `native/steam/prefix/drive_c/` | true (`prefix_of`). The user folders in it are real ones, not links to the Mac's (`sandbox_prefix`), so saves in "Documents" are there too |
| `saves/` holds the saves of console games only; the others are in `native/pc/` and `native/steam/` | true |

**Is the warning met in time?** Yes. In USAGE the backup line itself says what is left out, right below **Remove Steam…**, and says to copy the save folder before removing Steam. In PC-INSTALL the same part that explains the button has "A backup does not keep these saves" and a list "Before you remove Steam". USAGE section 9 and TROUBLESHOOTING section 4 no longer suggest that `saves/` is everything.

**D2, closed:** the third text is word for word the app's (`steamOpening.js`, F4 with "Open Steam to try again.").

**D3, closed:** the logs and what each is for are right; `steam.log.1` is the run before.

## 4. Notes, no defect that holds the slice

- **N1 (minor):** "only the saves of console games are" in a backup is too wide for the memory cards of Dreamcast and PS2. The branch DATA-SAFE-SAVES-1 adds the paragraph that says so, and merges without conflict. If that branch is not merged, the sentence needs the exception.
- **N2 (minor):** the guide does not say to close the Steam game before copying its save folder. For a Windows game it does.
- **Backlog, from r1:** the backup box in the app (**Settings ▸ Data**) does not say that saves of Windows and Steam games are left out. A player who does not read the guide still meets that gap; the box of **Remove Steam…** does say that the saves are deleted.
- **For the PM, from r1:** the older OnlineFix advice ("a built-in Steam emulator") against REQ-STEAM-03.

## 5. Not verified

- Copying a save folder and putting it back was not tried, with any game.
- No app, Steam or Wine was started, and no person new to Steam here read the guide. Windows and Linux were not run.

## 6. Traceability

REQ-STEAM-27 is met for the guide. Its line on RULE-WINE-18 rests on the BA's record, for the user's final review. G1 to G8, K1 and C1 to C6: done (r1).
