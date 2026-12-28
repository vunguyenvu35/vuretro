---
id: TD-WIN-41
status: ready, not built (on hold by the user's word of 2026-12-29; build after RAISE-WRONG-WINE-1)
date: 2026-12-29
author-role: ta
sources: main at e8e4520 (src-tauri/src/front.rs, src-tauri/src/commands/launch.rs, crates/library/src/adapters/{wine_installer,game_fixes}.rs, crates/library/data/game_windows.json); docs/01-business-analysis/spec/pc-game-window.md; docs/08-implementation/reports/engineer/2026-12-10-handoff-win-41-ggst-window.md; tauri 2.12.6 source (Monitor::work_area)
links: docs/04-wbs/backlog.md (WIN-41), docs/06-governance/decisions/CD-014.md, docs/06-governance/PENDING-DECISIONS.md (P-25), docs/03-design/RAISE-WRONG-WINE-1/tech-design.md
---

Role: ta

# GUILTY GEAR -STRIVE-: the window in the middle of the screen (WIN-41, the open part)

Taken as given: P-25 = A (centred, normal title bar, the green button does not change the size) and CD-014 Q1 = A (this game only). Windowed stays one choice in the game's own options, because its settings file is encrypted.

## 1. What is there today

**The row says that centring is not implemented. That is not right:** `center_window` (`front.rs:421-538`) is on `main` since c6dc0fc (2026-12-07), for every Wine game. It is not enough for GGST, for these reasons, read in the code:

| # | Reason | Place |
|---|---|---|
| 1 | One try only, about 3.5 s after the app appears. A game that shows its real window later is missed | `front.rs:331-339` |
| 2 | It is reached only when vuretro raised the game. If the game takes the front by itself first, the function has ended | `front.rs:299-301` |
| 3 | It moves a window only from the top-left corner | `front.rs:511` |
| 4 | It leaves out the menu bar with a fixed 38 points and does not know the Dock | `front.rs:498`, `:512-517` |

The other thread, `zoom_wine_window`, waits up to 90 s for a window **with a zoom button**, lets it settle for 2 s and leaves it alone when it fits. That is the right moment for GGST: a splash or a borderless full-screen picture should have no such button.

## 2. The change

| Piece | Change |
|---|---|
| `crates/library/data/game_windows.json` | `"centre": true` for GGST only. `OwnWindow` gets `centre` with a serde default of `false`. Embedded data without a version: no migration |
| `game_fixes.rs`, `wine_installer.rs` `spec` | `centres_window(program)`; `NativeSpec.centre` is set when the game starts in its own window through that list |
| `crates/core/src/ports.rs`, `service.rs` | `NativeSpec.centre: bool` beside `zoom`; `Running` carries it as it carries `zoom` |
| `src-tauri/src/commands/launch.rs` | reads every display once, before the thread: `available_monitors()` of Tauri, each with its place, size and `work_area()`, divided by its own scale. With `centre`, the raise is told not to centre, so that two threads never move the same window |
| `src-tauri/src/front.rs` | in `zoom_wine_window`, in the branch "it fits": place the window. The place comes from a pure function |

**The rule**
1. Wait for the window as the zoom does today (the game's own app, with a zoom button, settled 2 s). With `centre` the wait is **10 minutes** instead of 90 s: every half second for the first 90 s, then every 2 s. It ends at the first such window, or when another game is started (a counter that each start raises).
2. The display is the one that holds the middle of the window. When none does (a display was unplugged meanwhile), nothing is moved.
3. `place(display, at, size) -> Place`, for a `centre` game only; the old limit of "the screen less 120 points" stays for every other game:
   - it fits in the work area: the middle of the work area (`Stay` when it is within 10 points already);
   - it fits only below the menu bar, not above the Dock: the middle from left to right, its top just below the menu bar. Its lower edge is then behind the Dock;
   - it does not fit below the menu bar either: zoomed once, as today, and not centred.
4. Look once more 5 s later. If the window is back **exactly** where it was before the move, the game put it there: place it once more, and stop. If it is anywhere else, the person or the game wants it there: leave it.

At the start nobody has moved the window yet, so the "corner only" condition is not needed for this game.

**The green button:** nothing is built. The app presses it by itself only when the window is bigger than the screen, and never on a window that fits. What the game does when the person presses it is the game's and Wine's. The app cannot take the button away without changing the window from outside, and it must not. If the size changes on a real run, that is a finding for the user, not a silent fix.

**No new permission and no new native call of ours.** Moving the window needs Accessibility, which the app already asks for. Without it, the window stays where the game put it. `work_area` is in the Tauri version we already use.

**Level 2** as in the row. No ADR: an internal field and an additive line in embedded data. Line for DATA-DICTIONARY section 17 (TA, after the merge).

**Other games are not changed** (REQ-WIN-09): without `centre` the old single try stays exactly as it is.

## 3. Tests, failing first

| # | Test | Where |
|---|---|---|
| W1 | `place`, 1280 x 828 on 1440 x 900: with the Dock hidden the middle, with a Dock of 70 points below just under the menu bar, never the zoom; a window of 1440 x 928 is zoomed. 1280 x 828 in a work area of 1512 x 944 at y 38 gives the middle; with a Dock at the side or below, the middle of what is left; already there within 10 points: `Stay` | `front.rs`, pure |
| W2 | The second look: back at the old place gives one more move and no third; moved elsewhere gives none | same, pure |
| W3 | GGST's `NativeSpec` has `centre`; KC Ultimate Masters, Sparking ZERO, an NFS recipe and a `zoom` recipe do not, and their arguments are as before | `wine_installer.rs` |
| W4 | The data file is read with and without `centre`; exactly one game has it | `game_fixes.rs` |
| W5 | With `centre` the raise does not centre; without it, as today | `launch.rs` |
| W6 | Displays with scales 2 and 1 become points; a window on the second display stays on it, also one to the left of the main display (negative place); on no display: not moved | `launch.rs`, `front.rs`, pure |
| W7 | The wait: 10 minutes with `centre`, 90 s without; it ends when another game is started | `front.rs`, with a stand-in for the clock |

The calls to the window itself cannot be tested without a game.

## 4. The guide note (REQ-WIN-12)

In `docs/09-user-guide/PC-INSTALL.md`, a short part after "The wizard":

> ### Guilty Gear -Strive- in a window (Mac)
> The game starts in full screen until you choose otherwise, once: in the game, open its display settings, set the screen mode to **Windowed** and choose a size smaller than your screen, for example 1280 x 720. The game remembers it. From the next start its window has the title bar of the Mac, and vuretro puts it in the middle of the screen.
>
> To move the window, vuretro needs **Accessibility** (System Settings ▸ Privacy & Security). macOS asks for it; without it the game works, and the window stays where the game opened it.

One line in `TROUBLESHOOTING.md:64` points to it. "Not yet checked on a real run" stands in the changelog until the user has seen it. The list `game_windows.json` is the record of the recipe.

**For the BA, second round (after its reading of 2026-12-29):**
- REQ-WIN-02: the display is the one the window is on, not the main one; "90 s" becomes "10 minutes"; add: a window that fits below the menu bar but not above the Dock is centred from left to right, with its top just below the menu bar.
- Q-04: for GGST "too big" means that it does not fit below the menu bar. So 1280 x 800 on 1440 x 900 is not too big and is not zoomed. For the other games the limit of 120 points stays.
- REQ-WIN-07 stays; it now holds for that window too.

**For the BA, first round (done in 4cdc2e4):** REQ-WIN-02 also counts from the moment the window has settled, not from its first frame, and holds with Accessibility given; REQ-WIN-03 allows this one move at the start; REQ-WIN-07 = A; Q-07 closed by the note and the data entry; Q-02 closed by P-25. Without Windowed chosen in the game the requirements do not apply.

## 5. Runs, order and overlaps

| Run | Minutes | Content |
|---|---|---|
| BA | 10 | the spec lines above |
| E1 | 35 | data, `NativeSpec`, `Running`; W3, W4 |
| E2 | 45 | `place`, the second look, `launch.rs`; W1, W2, W5, W6, W7; guide, changelog, handoff |
| T | 30 | fmt; clippy and tests of core, library, runner and the app crate; the guide by reading |

- **Order: PC-HANDOFF-1, then RAISE-WRONG-WINE-1, then this.** Both change `zoom_wine_window`, `raise_wine_game` and the same lines of `launch.rs`; the PID must be the right one before a window is moved.
- **PLAY-LOCK-01** does not touch `launch.rs` or `front.rs` (as of f0a34a6). In `service.rs` it changes other places. It merges first.
- `NativeSpec` is written out in `launcher.rs` (tests), which PC-HANDOFF-1 changes: one more reason to come after it.
- `wine_installer.rs`: not beside WIZ-ARCHIVE step 2 or WIZ-ARCHIVE-CRASH.

## 6. Risks

| Risk | What then |
|---|---|
| A person sees the window jump once, about 2 to 3 s after it opens | accepted: macOS gives no way to place another program's window before it is shown |
| The game moves its window again later (the jump the user saw; its cause was never captured, and it was seen on the old virtual desktop) | one correction, then left. More would fight the game |
| The window opens on a second display | it is centred there. The other Wine games keep today's rule, which is written for the main display |
| How long GGST's first start with its shader work takes is not known | the wait of 10 minutes; a window that comes later is centred at the next start. About 0.5 to 2 looks a second meanwhile, each a read of the running apps |
| The person chooses Windowed in the middle of a run | within 10 minutes of the start it is centred at once, later from the next start. The guide's "from the next start" stays true as the promise |
| A new build of the app loses the Accessibility permission | macOS asks again; the window stays uncentred meanwhile |

## 7. What only the real game shows

GGST was never seen in Windowed mode by the team. The user's try:
1. After choosing Windowed once and starting again: title bar with three buttons, in the middle, and it stays there for a minute.
2. The gamepad and the keyboard work without a click.
3. The green button: does the size change, and does the picture stay right?
4. Minimise and bring back; close with the red button: the game ends and vuretro shows the library.
5. The unexplained failure to start of 2026-12-10, if it comes back.

If the window has no title bar at all in Windowed mode, nothing here helps: the item then goes back to the PM.
