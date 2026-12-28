---
id: CONTEXT-WIN-41
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/WIN-41/tech-design.md; docs/01-business-analysis/spec/pc-game-window.md
links: docs/04-wbs/backlog.md (WIN-41)
---
Context note of WIN-41 (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## State (engineer, 2026-12-29)
- **Not built, on hold** by the user's word of 2026-12-29. The design and the spec are written; there is no code and no test of W1 to W7.
- **The guide text is kept in commit 52e1dc1**, not on `main`: the part "Guilty Gear -Strive- in a window (Mac)" of `docs/09-user-guide/PC-INSTALL.md` (before "Safety"), and the pointer to it in the row "A Windows game window is too big, or has no title bar" of `TROUBLESHOOTING.md`. Put both back with the code: `git show 52e1dc1:docs/09-user-guide/PC-INSTALL.md`. The commit stays reachable through the merge of `design/RAISE-WIN41`.

## What RAISE-WRONG-WINE-1 left ready for it
- `src-tauri/src/front.rs`: `zoom_wine_window(ours)` takes the game's app from `choose_for_zoom`; `raise_wine_game(asked, renew, ours)` is where the centring is switched off for a `centre` game; `search(rounds, wait, look)` is the loop with a stand-in for the clock.
- `src-tauri/src/commands/launch.rs`: `STARTS` is the counter each start raises (W7 needs it too); `windows_of` decides which searches a start begins.
