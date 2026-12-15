---
id: TECH-NOTE-PLAY-LOCK-01
status: review
date: 2026-12-15
author-role: ta
sources: code at head ce764ba (read only, nothing run): ui/src/lib/store.svelte.js, ui/src/App.svelte, ui/src/components/Backup.svelte, src-tauri/src/commands/launch.rs, src-tauri/tauri.conf.json, crates/core/src/service.rs (begin, stop_game, finish, overview), crates/core/src/model.rs (Overview), docs/02-architecture/ARCHITECTURE.md
links: docs/01-business-analysis/spec/play-lock.md
---
Role: ta

# PLAY-LOCK-01 technical note

## 1. Q-05: can the page lose "a game is open"?

Yes, in two real cases. A third is not possible today.

| Case | Verified | Result |
|---|---|---|
| Reload after Backup restore | `Backup.svelte:49` calls `location.reload()` 900 ms after `restoreBackup`. I found no check there that no game is open. | A game can run while the page reloads. `app.playing` is a plain in-memory field (`store.svelte.js:86`), so it is lost and nothing refills it. |
| Dev reload (Vite HMR, devtools reload) | Debug builds only; not checked in a release build. | Same loss. Affects developers and the Tester, not users. |
| Second window | `tauri.conf.json` declares one window; I found no `WebviewWindowBuilder` in `src-tauri/src`. | Not possible today. |
| App restart while a game process lives on | Not checked in the code of the runner or the Wine launch (not read). | Assumed: `App.playing` is in memory, so a new app starts with an empty slot and `begin()` would not refuse. This is a backend matter (an orphan process), outside this item. |

Today the page has no way to ask. `Overview` (`model.rs:492`) has no field for the open game, and no command returns it. The backend slot is `App.playing: Mutex<Option<String>>`, holding the name of the open game.

A reload also loses a `game-exited` that arrives while the page is down. After that the lock would stay on for a game that has ended. So the page needs a way to reconcile with the truth, not only to restore.

Recommendation, smallest change: add one additive field to `Overview`, `playing: Option<String>`, filled from `App.playing`.
- `refresh()` already runs at page start (`App.svelte` `onMount`) and after every `game-exited`, so it needs no new call, no new command and no new event.
- The page sets `openGame` from `overview.playing` in `refresh()`. That repairs both losses: the reload and a missed `game-exited`.
- Size: about 5 lines in Rust (field, one line in `overview()`, one test in `crates/core/tests/service.rs`), about 3 lines in the store, one line in INTERFACE-SPEC and DATA-DICTIONARY if the Overview is listed there.
- It is additive and the page ignores unknown fields, so no format version change.

Alternative: a command `open_game() -> Option<String>`. It costs the same, but needs a second call at start and after each exit. I do not recommend it.

Level and decision: this changes an IPC contract (the shape of `Overview`), so ADR rule 1 of my role applies. I judge it too small for its own ADR; it fits the PM's escalation rule, so it is level 2 and the user must decide between:
- A (recommended): add `playing` to `Overview`. The lock survives a reload.
- B: no backend change. A reload during a game loses the lock until the next press; the backend refusal plus the plain line (REQ-LOCK-07) is the net. The Backup reload would also need a guard (do not offer Restore while a game is open) to avoid a stuck or missing lock. This is the cheaper option only if the user accepts that gap.

Honest limit: "starting" is not in the backend at all. The backend slot is taken only inside `begin()`, after the core download and `prepare_pc` (`launch.rs` order: `core_to_install`, `prepare_pc`, then `core.launch_game`). A reload during a start loses "starting" in both options; `pc-preparing` lines that come after the reload bring the card back for a Windows game. A and B differ only for "open".

## 2. Where the state lives, and what the backend must do

Single owner: the store (`store.svelte.js`), one field group on `app`, next to `playing`, `preparing` and `downloading`:
- `app.openGame`: title or null (replaces the role of `playing`; keep `playing` as the name for the banner, or alias it, so the existing PlayingBanner keeps working).
- `app.starting`: the path or id of the game being started, or null.
- One pure helper in a small module (for example `lib/playLock.js`): `busy(app)` returns `{ kind: 'open' | 'starting' | null, title }`; each entry point asks it and shows the reason. No entry point reads `playing`, `preparing` or `downloading` on its own.

Feeding it, all in the store and `App.svelte`, none in the components:

| Input | Effect |
|---|---|
| Start of `play()`, `playNative()`, `runDemo()` (first line, synchronous, before the first `await`) | set `starting`. The synchronous set closes the two-fast-presses race on the page: the second press sees `starting` and stops. |
| `core-downloading`, `pc-preparing` | keep `starting` set (they are signs that a start is going on; they also cover a start the page did not begin, such as a second press from a stale page). Do not use them as the only source: the first await happens before any event arrives. |
| Launch answer OK | `openGame = title`, `starting = null`. Do this for all three entry points (this is the gap the BA found: `playNative` and `runDemo` never set `playing`). |
| Launch answer error | `starting = null`, no `openGame`. This is the failure path; the `await` rejects, so the `finally` of each entry point is enough. If the text is the "is already open" answer, set `openGame` from the text or from a `refresh()` (see section 1) and show the plain line (REQ-LOCK-07). |
| `game-exited` | `openGame = null`, `playingNote = ''`, `starting = null`, then `refresh()` (already there). |
| `refresh()` (Overview, if the user takes option A) | `openGame = overview.playing`. This also corrects a missed `game-exited`. |

Ordering risk to the Engineer: the launch answer and `game-exited` can arrive close together for a game that dies at once (`begin()` waits up to its first moments, so a crash in that window comes back as an error, not as an exit; a later crash gives `game-exited` after OK). Because `play()` today sets `playing` after the `await`, a `game-exited` that arrives between the backend `Ok` and the page's continuation would be overwritten by the late set. The Engineer must guard this: set `openGame` only when no `game-exited` has been seen since the press (a counter or token), or rely on `refresh()`. Not verified by running; this is from reading the order of events in `launch_game` (`watch()` starts its thread before the command returns).

## 3. Backend change or new event for a failed start?

No. A failed start returns an `Err` from the command, and each entry point already has a `catch`. The page can lift `starting` there. An event would add nothing, and `game-exited` must stay "a game that was open ended".

Two small notes, not required:
- Stop during "starting" is not offered (Q-04); `stop_game` returns `false` when `playing` is empty, which is correct and needs no change.
- `PC_BUSY` and the "already open" text stay as they are (REQ-LOCK-08).

Backend change in total: none if the user picks B; the `Overview.playing` field if A.

## 4. Does the architecture change?

- Layers, ports, crates, runner protocol, stored files: no change. Verified: `ARCHITECTURE.md` places the one `playing` slot in `vuretro-core::App` ("one game at a time") and the events in `src-tauri`; this item adds page state only.
- With option A: an additive field in `Overview`. INTERFACE-SPEC (and DATA-DICTIONARY if it lists the Overview) needs one line; ARCHITECTURE.md needs none. No ADR is needed in my view for an additive field; if the user wants it on record, one short ADR can be written (I would not).
- Assumed, not verified: the exact place INTERFACE-SPEC lists `Overview`; that Backup restore can run while a game is open; behaviour in a release build for devtools reload; what an app restart does to a running Wine or native process.

## Not verified
Nothing was run. I did not read `gamepadNav.js`, `homeInput`, the runner or Wine launch code, or `INTERFACE-SPEC.md`.
