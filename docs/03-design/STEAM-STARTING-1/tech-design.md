---
id: TD-STEAM-STARTING-1
status: ready
date: 2026-12-28
author-role: ta
sources: >
  docs/03-design/STEAM-STARTING-1/screen-spec.md; code at 5ca09cf: crates/core/src/{steam,steam_play}.rs, core/src/service/steam.rs,
  crates/library/src/adapters/steam/{client,command,matching,probe,play,setup}.rs, src-tauri/src/{main,front}.rs, src-tauri/src/commands/{steam,steam_library}.rs,
  ui/src/lib/{steam.svelte,steamPlay}.js; DEF-034 slice A at 1742cf9 and its design and spec section 15 (read only);
  vendor/wine-winemac/patches; Wine 10.0 dlls/winemac.drv/cocoa_{app,window}.m; Domain-expert reports 2026-12-21-spike-steam-games (189),
  2026-12-23-winemac-trial, 2026-12-23-steam-dock-and-tray-fix-paths. Nothing was run
links: STEAM-STARTING-1; DEF-034 (slice B); ADR-013; ADR-011; ADR-012; docs/04-wbs/context/STEAM-STARTING-1.md
---
Role: ta

# Tech design: Steam is opening, and the notice when it runs without the fix

**Approved by the user, 2026-12-28** (in chat, relayed by the coordinator): ADR-013, "Duyệt", to "Duyệt cách làm ADR-013: phần lõi app theo dõi việc mở Steam?"; the screens, "Duyệt, hiện suốt" (the card stays for the whole wait).

## 1. Summary
1. The backend owns the opening: it starts at the press, decides every time limit and how it ends. The page only draws it.
2. Steam's window is found in the Mac's window list: a normal window of a large enough size that belongs to **`steamwebhelper.exe` of our prefix**. Steam's update window belongs to `steam.exe`, so it does not count.
3. The list gives owner, layer, size and visibility. Titles and pictures are never asked for, so macOS asks for no permission (documentation).
4. `SteamStatus` gets three fields and there is one new command (ADR-013). Nothing is stored.
5. If the window cannot be told, the card goes after 30 s (section 2), and no failure is claimed.

## 2. Is Steam's window there?

**What is known**

| Fact | Standing |
|---|---|
| Each Windows program draws its own windows in its own Mac process (`winemac`) | read in the source |
| The sign-in window is 700 x 440 points | seen once (Domain expert, 2026-12-21) |
| The main `steamwebhelper.exe` becomes a Dock app when Steam's UI shows; `steam.exe` had its own Dock icon on the stock engine, so it shows a window too | seen (4 of 4 starts; the user's two icons) |
| That window of `steam.exe` is the update window | **inference** |
| The window list needs no permission without titles | Apple's documentation; the r3.1 driver already reads it inside Steam |

**The rule** (`Yes`, `No` or `CannotTell`), for windows of layer 0 that are not fully transparent:
- **Yes, on screen:** the owner is `steamwebhelper.exe`, tied to our prefix (ADR-011), and the window is at least 480 x 300 points. For Uninstall 240 x 120, because Steam may show only its small question.
- **Yes, not on screen** (minimised, or on another Space): such a window is in the full list, and its process is a Dock app (`activationPolicy` Regular), at two looks 1 s apart. On the patched copy that is exactly the driver's own rule. On the stock engine a Dock app stays one for good, so there this line counts only in a cold start.
- **CannotTell:** the list could not be read.
- **Odd window** (`No`, but noted): `steamwebhelper.exe` runs, and a window of it or of `steam.exe` is on screen that does not fit the rule.
- **Update window:** a window of `steam.exe` while no `steamwebhelper.exe` runs. Steam updates itself before it starts its UI.
- Toasts are kept out by layer and size, the menu-bar item by layer.

**Order of a look, to keep it cheap:** list first; only owners with a fitting window are then checked for program and tie. Budget: at most 10 ms a look, twice a second, only while an opening is in progress. Nothing runs otherwise.

**When it is wrong**

| Case | What the person sees |
|---|---|
| The list cannot be read | the card goes 30 s after `steamwebhelper.exe` was first seen; no message. On the user's one measured start that is about when the window came |
| Steam's window has another size, layer or owner than expected (spec Q-03) | an odd window that stays on screen for 30 s in a row ends the card, without a message. A slow but normal start is not cut short: it has no Steam window on screen after the UI process came up. At the moment of F2 an odd window counts at once, so no false failure is shown |
| Steam draws its update window from the helper one day | the card goes too early, as if Steam were open |
| The window is there but still black | the card is already gone. The app cannot tell black from drawn (as STEAM-1) |

**To be confirmed on the user's Mac.** Each opening writes to `steam.log` every new kind of window it sees, at most 20 lines: owner (`steam` or `helper`), size, layer, on screen or not, seconds since the press. No title. The first real start then confirms or corrects the sizes.

## 3. The opening

New pure module `crates/core/src/steam_opening.rs`: a state machine fed with looks and a clock.

| Stage | When |
|---|---|
| `quiet` | Steam already ran, less than 3 s since the press |
| `opening` | cold start, at once; or 3 s passed. A look is made right at 3 s, before the change |
| `slow` | 120 s |

- **Begin:** at the entry of `open_steam` and `steam_uninstall_game`, before any lock, wait or engine work. The first stage comes from the last known state; it is corrected to `opening` as soon as the start is found to be cold.
- **A press during an opening** joins it: same number, same time. An Uninstall during an Open Steam changes the text to S3.
- **End:**

| End | When |
|---|---|
| `window` | section 2 says Yes, after the request was handed over |
| `unknown` | the 30 s rule: the list cannot be read and `steamwebhelper.exe` was first seen 30 s ago; or an odd window was on screen for 30 s in a row. The card goes, no failure |
| `closed` (F1) | the start failed; or, after the hand-over, `steam.exe`, the app's child and the Wine server were all gone for 10 s in a row with no window seen |
| `noWindow` (F2) | 300 s without a window, not counting the time with the update window; **never later than 900 s after the press**. If the list cannot be read and Steam's UI process has not come, at 900 s, because an update cannot be seen then. Once the UI process was seen with an unreadable list, F2 is never claimed: the 30 s rule ends the opening, even after 900 s (UI process at 890 s: `unknown` at 920 s). The watch goes on every 2 s, for at most 30 minutes, and turns this end into `window` if it comes |
| none | vuretro quits, or the start was cancelled: `opening` is emptied, nothing shows |

- **A Steam that restarts itself** (its own update): the 10 s of "gone" cover the gap, as in Play. A leftover service does **not** count as Steam here; only the three named above do.
- **Steam's update window on screen:** the 300 s stand still, because a slow download is not a failure. 15 minutes from the press is the whole limit, as the user was told (spec Q-02). The text S4 still comes at 120 s.
- **A sleeping Mac:** the backend's clock (`SystemClock`, Rust's `Instant`) does not count sleep on macOS. All limits live there, so no failure appears on waking. The page never compares wall-clock times.
- `notSetUp` and `busy` are not an opening that failed: `opening` is emptied and one toast shows. A card the page had already drawn goes at once; its 1 s minimum does not hold here (VSS-28).

## 4. The notice (DEF-034 slice B)
- Set in the cold branch of `start`, from the engine that was chosen: patched or `override` gives `none`; `NO_COPY` gives `leftover`; any other reason gives `other`. A hand-off or a joined press never sets it. A Steam found running at vuretro's start gives nothing (Q-25).
- **Per Steam run:** a run begins at a cold start and ends when `steam.exe` and the app's child were gone for 10 s, counted from the first look without them. The Wine server does not count here (it lingers for some seconds), unlike in section 3.
- The page reports when it **draws** the notice; the field is then `shown` until the run ends, then `none`. A reload that finds `shown` draws nothing. A drawn notice goes when the field becomes `none`, or a due value again (a new run).
- **Steam is watched for the whole run while the field is not `none`** (Designer's request, 2026-12-28), so also for as long as the notice stays on screen. It costs next to nothing: every 2 s one `alive(pid, start time)` call on the known `steam.exe`. Only when that fails are the processes looked at, every 1 s, until Steam is back or the 10 s are over. So the notice goes 10 to 13 s after Steam stopped, and a gap of 9 s leaves it (VSS-20).
- **B1 or B2 by "is a game open now": agreed.** It is safer than the button: Open Steam during a game must not say "quit" either. The page knows it already (`app.playing`). One limit stays under both rules: a game started from Steam's own window is unknown to vuretro, so B1 may show while it runs.

## 5. Contract (ADR-013)
```ts
type SteamStatus = { /* as today */
  opening: null | { id: number; action: "open" | "uninstall"; stage: "quiet" | "opening" | "slow" };
  openEnd: null | { id: number; result: "window" | "unknown" | "closed" | "noWindow"; log: string | null; logShown: string | null };
  engineNotice: "none" | "leftover" | "other" | "shown";   // leftover, other: due; shown: drawn in this run
};
steam_sign_shown({ sign: "notice" | "failure", id: number | null }): void
```
- `openEnd` stays until the next opening, or until the page says that its failure card was closed **or replaced by another message**. A failure therefore comes back after a reload (VSS-29).
- `unknown` is not a failure: the card goes, and the notice follows as after `window`. After `closed` and `noWindow` it does not; it follows when `noWindow` turns into `window`.
- For Open Steam and Uninstall the page takes the result from the status, not from the rejected call, except `notSetUp` and `busy`.
- On other systems the fields are `null`, `null`, `none`.

## 6. Components

| Where | What |
|---|---|
| `core/src/steam_opening.rs` | the state machine and its limits |
| `core/src/ports.rs` `SteamHost` | `open` and `uninstall` answer `Started { cold, engine }`; new `window_look(action)`, by default `CannotTell` |
| `core/src/service/steam.rs` | begin, tick, end; the Steam run and its notice; `steam_sign_shown` |
| `library/.../steam/window_macos.rs` | CoreGraphics and AppKit by `extern "C"`, no new crate; everything else behind `SteamSys` |
| `src-tauri/src/commands/steam.rs` | one opening thread at a time; one `publish` for it and the supervisor, holding a lock over "compute and send", so that states arrive in order |
| `ui/src/lib/steamOpening.js` | which card shows, texts, order of section 6 of the screen spec; pure |
| `ui/src/components/SteamOpeningCard.svelte` | sign A and notice B, one place |
| `ui/src/lib/mock.js` | `#steamopen=<case>` scripts for the measurable criteria |

The page draws A1 at the press by itself when the last status says that Steam does not run (VSS-1). Times that belong to the page: the 1 s minimum, B's 12 s, fades.

**Needed from DEF-034 slice A**
1. The lock `starting` and the joined press (REQ-STEAMPATCH-39).
2. From a start: was it cold, and with which engine. `NO_COPY` as the fixed reason exists already.
3. **A cold start by Uninstall in Steam must be followed as the app's child too.** Today `start` detaches it, so Steam looks absent until it is tied.
4. `cancelled` when vuretro quits during a start.

A `winedevice.exe` that outlives a quit (PID 10080, today) changes nothing here: it has no window and does not count as Steam.

## 7. Risks

| # | Risk | Guard |
|---|---|---|
| R1 | the owner or size rule does not fit the real Steam | the log lines of section 2; "any size" before F2; a first look on the user's Mac before the screens are built |
| R2 | macOS asks for a permission after all | V-M2; then `CannotTell` for good |
| R3 | cost beside a running game | only while opening; 10 ms budget, measured by the ignored test |
| R4 | two threads send states in the wrong order | one `publish` |

Privacy: owners and sizes of other apps' windows pass through memory and are dropped; only Steam's go to the log. Way back: revert; nothing is stored.

## 8. Work for the Engineer and tests

| Run | Content | Tests | Minutes |
|---|---|---|---|
| 0 | `window_macos.rs`, the ignored read-only test and the log lines | S1: the rule on given lists (sign-in, main, update by `steam.exe`, toast, minimised, other Space, another prefix, odd size, unreadable). S2, ignored: prints the kinds of windows on this Mac | 40 |
| | *The user opens Steam once with that build; sizes and owner are read from the log* | | 5 (user) |
| 1 | state machine, fields, run and notice | S3: every row of section 3 with a fake clock (2.9 s, 3 s, 120 s, 300 s, a 9 s gap, a 10 s gap, late window, update window for 340 s and without end (640 s, 900 s), an odd window for 29 s and 31 s, no window for 200 s after the UI process came, `CannotTell` without the UI process, and with it at 60 s, 870 s and 890 s). S4: the notice per reason, once per run, not on a hand-off, kept through a gap of 9 s, ended after 10 s, also long after it was drawn | 45 |
| 2 | adapter and shell: `Started`, thread, `publish`, command | S5: begin is sent before the engine is chosen; a joined press keeps its number; a quit empties it; order of states | 40 |
| 3 | `steamOpening.js`, mock scripts | S6: `node --test`: each row of the screen spec's sections 3, 5, 6; a reload in every stage; B1 and B2 | 35 |
| 4 | the card, both places, failure card | VSS-1 to 13, 15 to 17, 19 to 21, 25, headless | 45 |
| 5 | focus, front-app timing, screen reader, motion, pictures, handoff | VSS-14, 18, 22 to 24 | 35 |

All runs wait for the merge of slice A; run 4 also for the log of run 0. Only on a real Mac: V-M1, V-M2, sleep during an opening, Steam's own update.

## 9. For the BA
- **REQ-STEAMPATCH-38:** the second sentence is chosen by "is a game open in vuretro now"; "replaces *Starting Steam…*" becomes "comes after the opening card".
- **AC-25:** the same change, plus "not again after a page reload".
- **Spec 15.4, table:** "one field is added" becomes "as ADR-013".
- **New requirements for sign A:** sections 3 and 4 of the screen spec with the limits of section 3 here, the fallback of section 2, and REQ-STEAM-24 for F1 and F2.

## 10. Not verified
- Nothing was run. No list of Steam's windows was ever recorded: the owner of the update window, the size of every window but the sign-in one, and the uninstall question are open until run 0.
- That vuretro may read the list without a prompt; that `activationPolicy` of the helper reads right from outside.
- All limits rest on one measured start.
