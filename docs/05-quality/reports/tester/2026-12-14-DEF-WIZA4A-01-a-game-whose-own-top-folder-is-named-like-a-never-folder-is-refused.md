---
id: DEF-WIZA4A-01
status: draft
date: 2026-12-14
author-role: tester
sources: crates/library/src/archive/decide.rs (decide, step 3/4), rank.rs (in_never_folder), tech-design 11c ruling 6(c)
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step4a.md
---
Role: tester

# DEF-WIZA4A-01 — a game whose own top folder is named `Bonus`, `VC`, `Crash`, `Update`, `Redist` or `Soundtrack` is refused as "only setup helpers"
- Severity: minor   Priority (PM): P3
- Commit: wiz-archive-step4a d5e8eae merged onto main e0c57b4 (scratch clone)   Environment: macOS, `cargo test -p vuretro-library`   Frequency: always
- Found in: r1, own case "folder names as whole path components below the game root" (TA ruling 6(c))   Owner: Engineer   Status: new

## 1. Steps to reproduce
Scratch test (not in the branch) calling `decide::decide` with the files `<R>/Play.exe` (900 B), `<R>/a.pak`, `<R>/b.pak` and game name `<R>`, for R in Bonus, VC, Crash, Update, Redist, Soundtrack.

## 2. Expected result
TA ruling 6(c) (tech-design 11c): folder names are matched as whole path components, "only below the game root, never the root's own name". A game whose top folder happens to carry such a name is a game: `Game { root: "<R>", program: "<R>/Play.exe" }`.

## 3. Actual result
All six return `Nothing(OnlyHelpers)`, so the person sees "...holds no game program: only setup helpers". Cause: `decide` filters `outside` (and `marker_dirs`) with `rank::in_never_folder(&f.rel)` on the path from the top of the archive, which includes the game root's own folder name; only the later `valid` loop uses the path below the root. Components below the root behave as ruled: `G/Crash/c.exe` is excluded, `G/Updated Levels/x.exe` and `G/vcore/y.exe` are not (whole-component match works).

## 4. Failing test / test to add
`decide` over `[("Bonus/Play.exe",900),("Bonus/a.pak",1),("Bonus/b.pak",1)]`, name "Bonus": expect `Decision::Game`. Same for the other five names. (The scratch cases print as `TESTER-RANK root=...`.)

## 5. Notes on cause
Rare in practice (a top folder named exactly like one of the 15 words or a scene folder). The fix is to apply the never-folder test to the path below the found game root; it needs `game_root` before the filter. Not fixed by the Tester.
