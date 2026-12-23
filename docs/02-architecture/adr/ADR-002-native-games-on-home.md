---
id: ADR-002
status: accepted
date: 2026-12-23
author-role: ta
sources: docs/01-business-analysis/spec/ui-09-home.md (R72, R37, R38); docs/03-design/UI-09/tech-design.md (section 3, point 6); decision of the user 2026-12-08 (option C); built in 5a2ac84 (2026-12-08: `NativeGameView` and `App::native_games_view` in crates/core, `list_native_games` in src-tauri/src/commands/launch.rs), checked on main at 82836a3 on 2026-12-23; front matter added 2026-12-23 (DOCREF-SAD-1, D-15), the decision text is unchanged
links: docs/02-architecture/adr/README.md; docs/02-architecture/ARCHITECTURE.md section 9; UI-09
---
Role: ta

# ADR-002: Show native games (the Road Rash port) on Home, and how the UI gets their play time
- Status: Accepted (2026-12-08); built, 5a2ac84 (2026-12-08)
- Date: 2026-12-08   Proposed by (role): ta   Decided by: the user 2026-12-08: option C   Links: docs/01-business-analysis/spec/ui-09-home.md (R72, R37, R38), docs/03-design/UI-09/tech-design.md (section 3, point 6), crates/core/src/model.rs:44-49, crates/core/src/service.rs:1963-1978, 2093-2100, 2166-2172, src-tauri/src/commands/launch.rs:156, 236-248

## Context (problem, forces, constraints)
Native games (programs of their own, such as the Road Rash port built from the user's disc) are not `GameView` rows. They are `Settings.native_games` (`NativeGame { id, name, exe, args, cover }`), listed by `list_native_games`, shown only in the "Programs" view, started by `launch_native(id)`, with pictures from `native_covers` keyed by id. The backend does track them: `launch_native` uses the key `native:<id>`, so `last_played` and `play_secs` (wall-clock, approximate) are saved in `library.json`; but no command returns them, so the UI cannot show "last played" or "time played" for a native game. Consequence for Home as specified: the Road Rash port is not on the shelf, can never be "the game you played last" and cannot be "Continue". The spec (R72) allows that outcome if it is recorded, but the goal of Home is "see what you played last and start it with two inputs".

## Options (each: pros, cons, cost)
| Option | What | Pros | Cons | Cost |
|---|---|---|---|---|
| A | Exclude native games from Home v1 (as the spec allows) | no change | Road Rash missing from the screen that is meant to hold the games you play; the user will notice | 0 |
| B | UI-only merge: Home adds `app.native` entries (already loaded) to the shelf as rows `{path: 'native:<id>', system: 'native', last_played: 0, play_secs: 0}`, cover from `app.nativeCovers`, start with `playNative` | no backend change, no ADR needed for the code; the game is reachable | always among the never-played games, never "Continue"; shows "Not played yet" although it was played (a wrong statement, against R38); no time | about 0.5 day |
| C | Additive fields: `list_native_games` returns `NativeGameView { ...NativeGame, last_played, play_secs }` read from `meta["native:<id>"]`; Home merges them with the same shelf function | Road Rash orders and resumes like any game; approximate time per DR-2; the Programs view can show times later; additive for the UI (extra fields) | a changed IPC response shape (additive); a small view struct and a core method with a test | about 1 day: view struct and `App::native_games_view` in core, test with the fake store, `api.js` unchanged (same command), `mock.js`, Home merge |
| D | Make native games full `GameView` rows in `Overview.games` | one list everywhere | large: scan, paths, covers by path, Library behaviour and every Library function would meet a row that is not a file | several days, high risk to the Library (R1) |

## Decision (one sentence)
Decided by the user 2026-12-08 (option C): additive fields on `list_native_games`), so a native game appears on Home with true last-played and approximate time; if the user prefers to postpone, option A, never B because it shows a false "Not played yet".

## Consequences (good, bad, follow-up work, remaining risks)
- Good: the project's own native game is a first-class tile; no new command; the UI treats a native row like a Windows game (approximate time, zero save slots, "Play Game").
- Bad: two sources for one shelf (rows from the overview and rows from `app.native`) that Home merges; native rows have no favourite flag, no "Show in folder" of a ROM, no patch, so the "..." menu for a native row is shorter (Favourite is not offered unless the favourite data is also added: out of scope here).
- Follow-up: `playNative` does not set `app.playing`, so the banner and the second-press guard are missing for native games (logged for the PM); the Engineer decides together with the Tester how Home shows "Starting..." for a native row.
- Risk: the response shape of `list_native_games` is used by the Programs view; the change is additive, but the Engineer must keep that view working (tests: it still renders from the old fields).

## Validation (spike, test, measurement) and results if run
Core test with the `Store`/`Launcher` fakes: after a native launch and exit, the view struct carries `last_played > 0` and `play_secs` equal to the measured time; a native game never launched has zeros. UI: `homeShelf` with a native row (order, tab Recent, Favorites excludes it). Not run yet; the code paths were read, not executed.

## Conditions for revisiting
If native games get favourites, tags or save slots of their own (then option D becomes worth its cost); if more native games are added than a shelf mixing two sources can handle cleanly.
