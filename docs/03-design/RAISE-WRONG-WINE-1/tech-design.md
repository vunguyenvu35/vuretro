---
id: TD-RAISE-WRONG-WINE-1
status: ready (build after PC-HANDOFF-1 is merged)
date: 2026-12-29
author-role: ta
sources: main at e8e4520 (src-tauri/src/front.rs, src-tauri/src/commands/launch.rs, crates/core/src/service.rs, crates/core/src/ports.rs, crates/library/src/adapters/wine_installer.rs); design/PC-HANDOFF-1 at 8361a4d (crates/library/src/adapters/wine_procs/); feat/PLAY-LOCK-01 at f0a34a6; all read only
links: docs/04-wbs/backlog.md (RAISE-WRONG-WINE-1), docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md, docs/03-design/STEAM-KEYFOCUS-1/tech-design.md, docs/03-design/WIN-41/tech-design.md
---

Role: ta

# Only the game's own Wine comes to the front (RAISE-WRONG-WINE-1)

## 1. The cause (read in the code, not seen running)

| Place | What it does | What goes wrong |
|---|---|---|
| `launch.rs:200-213` | starts `raise_wine_game` after **every** game, a console game too | a console game has no Wine window, so for up to a minute any Wine app that is there or appears is raised |
| `front.rs:305-324` | raises the **first** normal app whose file ends in `/wine` | nothing says whose Wine it is. With Steam's window open, Steam is usually older and comes first in the list |
| `front.rs:331-337` | then flips the front and centres the windows of that PID | Steam's window may be moved as well |
| `front.rs:634-669`, called at `launch.rs:214` | the zoom takes the **last** such app | the same fault: Steam's window can be made as big as the screen |

Only an app with a Dock icon is a "normal app". Since STEAM-DOCK-2 Steam is one only while it shows a window, so the fault needs an open Steam window (or Steam on the stock engine), not Steam in the background. The same holds for a window left by another game.

`play_steam_game` does not raise anything. The yield of STEAM-KEYFOCUS-1 goes to every Wine app and stays: it takes nothing, and macOS offers it by bundle, which all Wine programs share.

## 2. The cure

**An app is raised, centred or zoomed only when it is proven to belong to the prefix of the game that was just started.** No proof, no action. A console game starts no search.

| Piece | Change |
|---|---|
| `crates/core/src/service.rs` | `Running` gets `wine_prefix: Option<PathBuf>` with a getter. `launch_pc` fills it from `WINEPREFIX` in `spec.env`, beside `zoom` and `program_dir`. Every other start leaves `None` |
| `crates/library/src/adapters/wine_procs/apps.rs` (new, about 40 lines; exported by `adapters/mod.rs`) | `PrefixApps::new(prefix)` and `of(&self, pids: &[u32]) -> Vec<u32>`: those of `pids` tied to the prefix now. It uses `RealProcs::new(Rule::Games)`, `processes_of`, `server_dir` and `tied_with`, and keeps one `Tie`, so that a walk that was cut goes on at the next call. At most 100 ms of walk per call |
| `src-tauri/src/front.rs` | a pure `choose(front, me, apps, ours) -> Round` with `Elsewhere`, `Wait` or `Raise(pid)`. `raise_wine_game` and `zoom_wine_window` both take their PID from it. `ours` is given by the caller |
| `src-tauri/src/commands/launch.rs` | both threads start only with a prefix, and get `ours` |

- **Several apps of the prefix:** the first in the list for the raise, the last for the zoom, as today.
- **Not proven yet:** wait for the next round (500 ms), up to today's limits of 60 s and 90 s.
- **The person is in another program:** nothing, as today.
- **On other systems:** the stubs only change their parameters. `wine_procs` is macOS only, so `launch.rs` must not name it outside `cfg(target_os = "macos")`.

**When no window was proven in 60 s**, one line goes to `logs/native.log`, the log of that game's start, with `quickexit::append_line`:

> `[vuretro] after 60 s no window was proven to be this game's, so none was brought to the front`

- It is written only when the search ran its full time in `Wait`; never when the person was in another program, and never for a console game.
- It is not written when another game was started meanwhile (a counter that each start raises), because the log is that game's then.
- Not `renderer.log`: that is for changes of the graphics parts. No message on the screen: the game runs, and its window is one click away.

**The line for `TROUBLESHOOTING.md`, section 3 (the BA's file):**

> | A Windows game runs but you do not see its window (Mac) | vuretro brings a window to the front only when it is sure that it is the game's. If it is not sure, or if you went to another program meanwhile, the window can stay behind | Click the game's icon in the Dock. If it happens at every start, look for "no window was proven to be this game's" in `logs/native.log` and report it (section 5) | `front.rs` |

**No new native call and no macOS permission.** The proof reads which files the user's own processes have open, as Steam's does today. The window list of PC-HANDOFF-1 is **not** used: "a normal app" already tells what is needed, and the list would add nothing to the choice.

**Level 1 stays.** No command, event, stored format or dependency changes. No ADR: this is the proof of ADR-011 used in one more place.

**Rejected:** comparing the path of the `wine` file (Steam and a game can use the same engine); the PID of the started process (the window can belong to a child or to `explorer.exe`); leaving Steam out by name (another game's Wine would still be taken).

## 3. Tests, failing first

Commit the seam first, with today's choice inside, so the tests compile and fail for the right reason.

| # | Test | Where | Fails today |
|---|---|---|---|
| R1 | Steam's app first in the list, the game second: the game is chosen | `front.rs`, pure | yes |
| R2 | Only Steam's app: `Wait`, at every round | same | yes |
| R3 | The zoom's choice with Steam last: the game's app | same | yes |
| R4 | A console game: neither thread is started (the decision is a small function, as `renewal_for`) | `launch.rs` | yes |
| R5 | The person in another program: `Elsewhere`; our app in front and nothing there yet: `Wait` | `front.rs` | no, guard |
| R6 | A Windows game's `Running` names its prefix; console, native and demo games have none | `crates/core/tests/service.rs` | yes (new field) |
| R7 | `PrefixApps`: a process tied to the prefix is given back, one of another prefix is not, a cut walk ends at a later call, a prefix that is not there gives nothing | `wine_procs/apps.rs`, with the fakes of `wine_procs/tests.rs` | yes |
| R8 | The search ends without a proof: the line is in the log once. It is not there when a game was raised, the person was elsewhere, or another game was started | `launch.rs`, with a stand-in for the search | yes |

T7 of STEAM-KEYFOCUS-1 (`the_raise_renews_the_yield_only_for_a_windows_game`) stays unchanged.

## 4. Runs, order and overlaps

| Run | Minutes | Content |
|---|---|---|
| E1 | 40 | core field, `apps.rs`, R6 and R7 |
| E2 | 45 | `choose`, both callers, `launch.rs`, R1 to R5, R8; changelog, handoff |
| T | 30 | fmt; clippy and tests of core, library and the app crate, and what depends on them |

- **After PC-HANDOFF-1**, which brings `wine_procs/`. Do not copy the proof to start earlier.
- **PLAY-LOCK-01** (as of f0a34a6) does not touch `launch.rs` or `front.rs`; its open runs are planned for the page only. Both change `service.rs`, in different places: theirs is the playing slot, `overview` and `begin`; ours is `struct Running` and `launch_pc`. PLAY-LOCK-01 merges first; ours joins `main` after it.
- **WIN-41 comes after this item**: it changes the same two functions.

## 5. Budget and risks

| What | Limit |
|---|---|
| Added to Play | nothing: all of it is on the two threads |
| One round | at most one `of` call, only when a normal `/wine` app is there; 100 ms of walk at most |

| Risk | Guard |
|---|---|
| A game is never proven, so it is not raised and stays behind vuretro's window | a line in `native.log` and one in the guide (section 2); a click on its Dock icon, as before the feature existed; the yield still lets the game take the front itself. PC-HANDOFF-1 saw the proof work on both engines (Staging 11.21, Sikarugir 10.0) |
| A leftover window of an earlier run of the **same** game is raised | accepted: it is that game |
| The proof is slow for a game with many mapped files | the walk goes on at the next round; only the raise comes later |

**Way back:** revert the item; nothing is stored.

## 6. What only a real game shows

1. Criterion (3) of the row: Steam's window open, start a Windows game: the game comes to the front, and Steam's window stays where it is.
2. The same with a console game: its window keeps the front.
3. A game that needs the zoom, with Steam's window open.

These are the user's tries; agents start no Wine or Steam for this. The fault itself was never seen, only read.

## 7. Found beside it, not part of this item

**The raise can end before it did its work.** If the game takes the front by itself (which STEAM-KEYFOCUS-1 made possible) before the loop looks, the loop reads "the person is in another program" and stops. The window then gets neither the flip that gives it its frame nor the centring. This is from reading; how often it happens is not known. For GGST the design of WIN-41 does not depend on it. For the other games it is a row of its own for the PM (New): changing it would make the front flip at more starts, which a person sees.

## 8. For the BA

REQ-FRONT-05: "No message tells the person" stays true for the screen; add that one line in `native.log` says it, with test R8, and that the guide has the line of section 2. Limit: without the proof, a window that is too big or not centred stays so; only the log says why.

## 9. Conformance of the build (58cd833, read 2026-12-29, nothing run)

The build follows the design. Rulings:

| Point | Ruling |
|---|---|
| `choose_for_zoom` of its own | Accepted. The old zoom never looked at who is in front either; one function for both would have changed it |
| `still_free` | Accepted: the proof takes a moment, and the person's choice comes first. **One correction (C1)** |
| Activation by PID | **As strong as before.** The old code sent `activateWithOptions:` (3) to the `NSRunningApplication` from the list; the new one sends the same message to the object of the same kind for that PID. macOS judges by who asks and by the yield, not by how the object was found. The yield still comes just before it. The frame step always looked the app up by PID. **One correction (C2)** |
| A game that ended within the 60 s gets the log line | Untrue for the person who reads it; cured by **C3** |
| The line in the next game's log | Closed by C3 as well, but for the instant between the end of the game and the count: the next game can start only after this one ended |

**To change in code before the merge**

| # | Where | Change |
|---|---|---|
| C1 | `src-tauri/src/front.rs:333-335`, test `:1026` | When macOS names no app in front for a moment (it can happen while the front changes hands, just after the yield), `still_free` is `true`. Today it ends the search for good, where the old code would have raised the game |
| C2 | `front.rs:122-124` (`number`), used for `processIdentifier` in `front_pid` and `wine_pids` | Read the PID with its real type, a 32-bit `i32`, in a function of its own. It is read as 64 bits now, whose upper half the calling convention does not promise, and `u32::try_from` would then drop the app without a word. The old code read the front app the same way, but cut the game's PID to 32 bits. Not seen to happen; a precaution, because the fault would be silent. `activationPolicy` and `count` stay `isize` |
| C3 | `src-tauri/src/commands/launch.rs`: `watch`, after `core.watch(..)` returns (`:131-133`); `launch_game`, `:205` and `:218` | Raise `STARTS` once more when the game has ended. Take `let start = STARTS.load(..) + 1;` **before** `watch(..)`, not after it, so that a game that ends at once is not missed. The comment of `STARTS` says "starts and ends" |

Tests: C1 changes one line of `the_front_is_looked_at_again_after_the_proof`; C3 is covered by R8 for its rule, and by reading for the two places. C2 cannot be tested without an app.

**Is there a start that was raised before and is not now?**

| Start | Answer (by reading) |
|---|---|
| The game's app in another process tree (a launcher, `start.exe`) | proven: the tie does not use parents |
| Virtual desktop | the window belongs to the prefix's `explorer.exe`; it is tied like any other, and services are not left out here |
| Sikarugir with DXMT or D3DMetal | the same engine and Wine server; the graphics parts change only libraries. The tie was seen on Sikarugir 10.0 and Staging 11.21, **not** with a D3DMetal game |
| An engine whose program is `wine64` | not raised before either (the filter `/wine` is the old one) |
| A game whose regions cannot be read once, or need more than 65 536 calls | **not raised, unlike before.** Rare, not seen; the log line says it. The game can still take the front itself through the yield |
| The game takes the front by itself before it is proven (one app, or the other of two) | keys reach it, but the search ends (`Elsewhere`), so the frame step and the centring are left out. The same happened before when the game was quicker than the first look; a proof that needs a second round makes that time longer. Accepted as a limit: look at the frame in the user's try |
| Every start | later by the time of the proof: normally within the same round, at most the next ones of 500 ms |

No agent has seen a real game come to the front with this build: that is the user's try (section 6), and it should include one D3DMetal game.
