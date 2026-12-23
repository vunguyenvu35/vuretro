---
id: TEST-DEF-RESHOOT-01-04-r1
status: draft
date: 2026-12-23
author-role: tester
sources: docs/03-design/SET-13/screen-spec.md (7d), docs/04-wbs/backlog.md (DEF-RESHOOT-01 to 04), docs/05-quality/reports/tester/2026-12-23-test-report-docref-reshoot-1-r1.md
links: docs/08-implementation/reports/engineer/2026-12-23-handoff-def-reshoot-01-03-04.md
---
Role: tester

# Test report — DEF-RESHOOT-01, 02, 03, 04 r1
- **Build tested:** 0d1a4ac, clean `git archive` extract. The worktree was clean (PRO-34 ok).
- **Scope:** the diff from 8717446. It also contains a merge of `main`, so the item itself is c0f4c79 to 0d1a4ac: 28 files.
- **"Before" build:** c0f4c79 (specs changed, code not yet).
- **Date:** 2026-12-23
- **Environment:** macOS, Node 23.0.0, headless Google Chrome, mock backend, device scale 1.

## 1. Verdict: PASS
All targets of 7d hold on a render, the sample data matches the registry, and the six pictures reproduce from this commit. One trivial docs defect is open.

## 2. Figures and checks
| Check | Result |
|---|---|
| `node --test` on the handoff's 15 test files | run, 279 of 279 pass |
| `npm run build` | run, ok |
| Ten single changes that undo part of the fix | run, 10 of 10 caught by the unit tests |
| ui-shots, 42 scenarios (listed in section 4) | run, all ok |
| ui-shots on deliberately broken sample data, 4 scenarios | run, all 4 fail as they should |
| Render measurements before and after | run, section 3 |
| Committed pictures against my own shots | run, section 3 |
| `docs-linkcheck` | run, exits 1; the trial merge has the same 144 problems as `main`, and 0d1a4ac the same 142 as before the item; none added |
| Trial merge with `main` a31f833, scratch clone | run, no conflict; 279 of 279 pass; build ok; 28 files change |
| cargo | skipped, no Rust change |
| Rest of `npm test`, other ui-shots scenarios | skipped, scoped testing (CD-006) |

## 3. Results per defect

### DEF-RESHOOT-01
**System cards.**
- The new test compares each card with `systems.json`: name, cores, file types, BIOS files and notes, `hardware`, `coin_op`, `renderer_ready`. It does so for five page addresses.
- I printed the registry and compared it with the picture: PlayStation has three optional BIOS files and a core selector, PC (Windows) shows `wine` and `.iso .zip .7z .pcgame`, and Nintendo 64 has its second core.
- `renderer_ready` follows the backend (`service.rs`): true for 2D systems, false for 3D.

**Names.**
- The strings in `mock.js` and the wizard's sample file hold no real game name.
- "Road Rash" stays only as the command of a real feature.
- Unit tests elsewhere still use real titles as test input. They feed no picture.

**The wizard, opened in a browser.**
- I walked it from Introduction to Summary. It shows "Unpacking Sample Arena Tournament.zip", then "Installed game found, SampleArena.exe".
- The name field is filled with "Sample Arena Tournament", and the Summary names the same game and archive.
- The `arena`, `rar` and `fail-disk_full` addresses work. The old `blazblue` address falls back to the new sample.

**`#nobios`.**
- Neo Geo is the only system in the mock whose BIOS the registry requires.
- With `#nobios` its card reads "BIOS missing" and `neogeo.zip` is red. Its games are locked in the Library and "Unavailable" on Home. The other systems do not change.

**Changed expected values: sound, not bent.**
- `home:system` now types "er" and expects 1 and 7. Counted by hand from the titles: Shooter, Platformer, Runner, Fighter, Racer, Puzzler, Brawler; only Runner is a PC game. The old word "sam" would now match both PC games.
- `home:states` finds the blocked game by name instead of taking the last tile, and still checks the lock, the reason, the chip and the key path.
- When I broke the sample data, `cores`, `library:menu:blocked`, `home:states` and `home:system` each failed with the right message.

**`RENDERER_DEFAULT`:** removed. `cores` passes without it, and fails when the field is taken out of the mock.

### DEF-RESHOOT-02
Line 169 now lists app-library, app-welcome, app-cores, app-controls and SET-13 `display.png` as re-made on 2026-12-23.

### DEF-RESHOOT-03
| Target | Before | After | Result |
|---|---|---|---|
| T-SET-13 largest step, column A, 1x to 6x (limit 4) | 21 to 22, at y 223 | 2 at every size | pass |
| T-SET-14 y 222, 223, 224 and 226 at 1x and 2x | pink from y 223 (#231624) | #0d101a | pass |
| T-SET-15 brightest row and colour, 1x | y 223 to 224 | y 269 to 270; #502239 at y 270 | pass |
| T-SET-16 ends of the pink; y 318 | 289 and 287 px; #0d101a | 289 and 287 px; #0d101a | pass |
| T-SET-17 boxes, texts, pill colours, all six sizes | | identical | pass |

By eye, at 1x, 2x and 6x: a soft oval, with no line through the pill.

### DEF-RESHOOT-04
Measured at 1280, 1000 and 720 px, for all games, one system and one game.

| Target | Before | After | Result |
|---|---|---|---|
| T-CTL-1 gap, all nine cases | 4 px | 26 px | pass |
| T-CTL-2 everything from the card down (475 to 493 elements) | | position from the card and size identical in all nine; the card starts 22 px lower | pass |
| T-CTL-3 Settings, three game tabs, three widths | 26 and 20 px | 26 and 20 px | pass |

### Pictures, each looked at whole
| Picture | Against my shot | Against the texts |
|---|---|---|
| `app-library` | 0 pixels differ | made-up names; "Sample Runner" shows its icon plate, as the inventory says |
| `app-cores` | 0 | agrees with the BIOS table in USAGE.md: Neo Geo required and present, PlayStation and Game Boy Advance optional |
| `app-controls` | 0 | shows the 26 px gap UI.md now mentions |
| `app-home` | only the clock digits | agrees with UI.md; "Sample Tycoon" shows its monogram |
| `home-open` | only the clock digits | agrees with its row (line 158) |
| SET-13 `display` | 0 | 2 px tab bar and soft glow |

- **Icon plate on Home:** no text still says it is in view. Line 158 says it is not, and points to `app-library.png`, which does show it.
- **Pictures not re-made:** `rail-tip-hover.png` differs by 0 pixels and `app-welcome.png` only in the clock digits, so leaving them was right.

## 4. Beyond the suite
ui-shots scenarios run:
- **Pages and Settings:** `sidebar:expanded`, `sidebar:rail-tip-hover`, `cores`, `controls`, `settings:display`, `settings:data` (`leftover`, `confirm-clean`, `steam`, `steam-confirm`), `steam:intro`, `steam:ready`.
- **Home:** `open`, `states`, `system`, `contrast`, `empty`, `steam-game`, `steam-updating`, `quick-exit`, `quick-exit:long`, `menu-bottom`, `keys`, `many`.
- **Library:** all six `menu` scenarios for normal, blocked, windows, wine, steam-game and steam-updating; `details` (both); `confirm-remove`; `quick-exit` (plain, generic, long, esc, play, steam-game); `steam-wait:w1`; `steam-failed`; `steam-open` (wait, playing).

No page errors in my own runs.

Findings, not defects of this change:
1. **Order of systems.** The mock lists PC (Windows) before Nintendo 64; the registry has them the other way round. The Engineer reported it; log it if the pictures should match the real order.
2. **Old names in older documents.** STO-18 spec 8.5 and the STEAM-1 spec describe the mock with the old names, and older pictures show them. The handoff names these for the Designer.
3. **The name test is a list of forbidden words.** A different real title added later would not be caught.

## 5. Not run, and why
- The real app (WKWebView) and real Cores & BIOS data: only headless Chrome with sample data was used. Statements about the backend come from reading the code.
- Other device scales, Linux and Windows: not tried.
- The other wizard addresses (`small`, `installer`, `disc`, `tight` and so on): not opened. Only shared names changed there.

## 6. Traceability
- **Covered:** T-SET-13 to 17, T-CTL-1 to 3, and the acceptance of DEF-RESHOOT-01 to 04.
- **Not covered:** the Word rebuild of DOCREF-RESHOOT-1, which is a separate open step.

## 7. Residual risks and recommendations
- The branch can be merged. If `main` moves past a31f833 in `ui/` or `scripts/`, rerun the 15 test files and the build.
- Fix the two inventory lines before the Word rebuild, if that document includes them.
- DEF-018 and DEF-019 will change the "Applies to" list and the Controls page. Check then whether `app-controls.png` needs a new shot.
