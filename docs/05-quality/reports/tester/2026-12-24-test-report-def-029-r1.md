---
id: TEST-DEF-029-r1
status: draft
date: 2026-12-24
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-24-handoff-macro-name-r1.md; docs/04-wbs/backlog.md (DEF-029)
links: DEF-029; DEF-024
---
Role: tester

# Test report — DEF-029 r1
- Build tested: f760582. The worktree was clean at the start and still clean when checked later in the run. Tested on clean `git archive` extracts in a new, empty folder with their own cargo targets. "Old" below is a8a45fd.
- Date: 2026-12-24. Environment: one Mac, Darwin 27.2.0, rustc 1.100.0.

## 1. Verdict: PASS
A macro name is now cut at 60 whole characters (Unicode code points) and no name I tried stops the macros from being saved or loaded.

## 2. Figures
Scope: `crates/controls/src/macros.rs`, `CHANGELOG.md` and the handoff.

| Check | Result |
|---|---|
| fmt, root | run: clean, on the branch and on the merge with fe9b2d4 |
| clippy `-D warnings`: controls, core, library, play, runner | run: clean |
| controls tests | run: 46 passed on the branch, 46 on the merge with fe9b2d4 |
| core tests | run: 129 + 4 + 161 passed, 1 ignored |
| play tests | run: 107 passed |
| library `macro_keys` | run: 16 passed |
| library unit tests, filter `store` | run: 11 passed, 1 ignored |
| runner, filter `input` | run: 9 passed |
| `cargo check` of src-tauri, with a placeholder `ui/dist` | run: clean |
| Trial merge with main 19eb7e0 and fe9b2d4 | run: no conflict |
| docs-linkcheck | run: same list before and after the merge, 144 problems on 19eb7e0 and 142 on fe9b2d4 |
| Rest of the library and runner tests | skipped: their code is unchanged and does not touch macro names |
| src-tauri clippy and tests | skipped: no change there and no change to a function's signature; `cargo check` was run |
| UI tests and build | skipped: no UI change |
| Full suite | skipped: not asked for (CD-006) |
| CI | skipped: switched off by the user |

## 3. Defects
**In the change: none.**

**Side effect, trivial, for the user to know.** The new version can now write a name that older versions cannot read. A file with "a" + 40 "é", saved by the new build, makes the old build panic when it loads macros. Before, the old version could not write such a file at all. It matters only to someone who goes back to an older version. By reading, the old game window loads the same file, so a game might not start there; this was not tried.

**Remark, trivial.** A letter written as a base letter plus separate accent marks counts as several characters. A name over 60 can therefore lose a mark, or part of a combined emoji, at the cut. Nothing fails, and the handoff says so.

**Old, elsewhere.** The `autorun.inf` fault in the handoff's section 5 is already logged on main (05969ca). I did not test it.

## 4. Beyond the suite
I put 18 names into a macros file in four places: every game, a system, a game and a profile. Other macros sat beside them. Each file was saved, loaded and saved again, and each was also loaded as a file that already held the name.

| Name | Old code | New code |
|---|---|---|
| "a" + 40 "é" | save and load panic, nothing written | kept whole |
| Vietnamese, 60 characters, composed | panic, nothing written | kept whole |
| Vietnamese, 61, composed | panic, nothing written | cut to 60 |
| Decomposed accents, 60 | silently cut to 36 | kept whole |
| Decomposed accents, 62 | silently cut to 36 | cut to 60 |
| 58 letters + "ệ" decomposed (61) | panic, nothing written | cut to 60, last mark lost |
| 30 emoji | silently cut to 15 | kept whole |
| 59 letters + emoji | panic, nothing written | kept whole |
| 60 letters + emoji | cut to 60 | cut to 60 |
| 57 letters + family emoji (62) | panic, nothing written | cut to 60 |
| 61 Chinese characters | silently cut to 20 | cut to 60 |
| 20 Chinese characters; 30 "é" | kept whole | kept whole |
| ASCII 60, 61, 500; empty; with spaces | 60, 60, 60; kept; kept | the same |

For all 18 names with the new code:
- the name was the same in all four places, profiles included;
- every other entry and field stayed equal;
- the second save wrote an identical file;
- a file that already held the name loaded, and saving it gave the same result.

**Tests seen failing.**
- With the cut by bytes put back, all 3 new tests fail with the panic.
- With a limit of 59, 2 fail.
- With no limit, 1 fails.

**By reading.**
- The two other text limits in the same file, profile names (40) and written moves (400), already cut by characters.
- The changelog line is true.

## 5. Not run, and why
- The packaged app and typing such a name on its page: forbidden for this test.
- The user's own macros file: not read.
- Windows and Linux: no machine.

## 6. Traceability (DEF-029 row of the backlog)

| Criterion | Result |
|---|---|
| (1) cut at a whole letter, no panic | pass; for decomposed accents see the remark in section 3 |
| (2) a file with such a name loads, and all macros are saved and found again | pass |
| (3) up to 60 characters kept whole | pass |
| (4) a test fails before the fix and passes with it | pass, 3 tests |

## 7. Residual risks and recommendations
- After the local build, the user can give a macro a long Vietnamese name, restart the app and see that it is still there.

---
Scratch evidence: the folder named in /private/tmp/claude-501/s/837890841234/scratchpad/def029.path (`rust.log`, `clippy.log`, `name.rs`, `red.sh`). None of my processes is still running.
