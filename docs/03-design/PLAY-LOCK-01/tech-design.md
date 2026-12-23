---
id: TD-PLAY-LOCK-01
status: review
date: 2026-12-23
author-role: ta
sources: docs/06-governance/decisions/CD-036.md (P-02 A, P-03 A, P-06 A, P-09 c); docs/01-business-analysis/spec/play-lock.md (REQ-LOCK-01..11); docs/03-design/PLAY-LOCK-01/screen-spec.md (sections 3, 4, 10); docs/03-design/PLAY-LOCK-01/tech-note.md; code read only, nothing run: main at b9e1d21 (crates/core/src/service.rs, crates/core/src/model.rs, src-tauri/src/commands/launch.rs, src-tauri/src/commands/pc.rs, ui/src/lib/store.svelte.js, ui/src/App.svelte, ui/src/lib/gameMenu.js, ui/src/components/Library.svelte, PcWizard.svelte, Backup.svelte) and branch feature/STEAM-1-slice3-play at 7464f82 (crates/core/src/service.rs, crates/core/src/service/steam_play.rs, src-tauri/src/commands/steam_play.rs, ui/src/lib/store.svelte.js, ui/src/lib/steamPlay.js, ui/src/lib/steamGames.js); docs/02-architecture/INTERFACE-SPEC.md
links: docs/04-wbs/backlog.md (PLAY-LOCK-01, STEAM-1), docs/02-architecture/INTERFACE-SPEC.md (get_overview), docs/03-design/STEAM-1/tech-design.md (6.2)
---
Role: ta

# Tech design: PLAY-LOCK-01, the installers while a game runs (P-09 c) and `Overview.playing` (P-06 A)

Line numbers: `main` = b9e1d21, `s3` = feature/STEAM-1-slice3-play at 7464f82. The build starts after slice 3 merges (CD-036), so the design targets the slice-3 code.

## 1. P-09 (c): are the installers refused while a game runs?

No. None of the three checks the playing slot. Only "Retry Windows components" does.

| Action | Backend entry (main) | What refuses it | Refused while a game runs? |
|---|---|---|---|
| Disc installer ("Run the disc's installer…", `Library.svelte:487`) | `App::run_pc_installer`, `service.rs:1768-1790`; command `launch.rs:186` | only `Busy::claim(&self.installing, "pc:{path}")` (`service.rs:1786`), that is the same game being set up | No |
| Wizard install from an installer | `App::install_pc_game`, `service.rs:1933-1957`; command `pc.rs:118` | `Busy::claim(.., "pc-install")` (`service.rs:1948`) | No |
| Wizard install from an archive | `App::unpack_pc_archive` (`service.rs:1969`) and `App::install_pc_archive` (`service.rs:2010-2042`, claim at 2031); command `pc.rs:201` | `"pc-install"` claim | No |
| (also) Road Rash disc install | `App::install_road_rash`, `service.rs:2225` | its own `native:road-rash` key | No |
| For contrast: Retry Windows components | `App::retry_pc_base`, `service.rs:1749` | `self.playing.lock().is_some()` -> `PC_BUSY` | Yes |

The page does not guard them either: `runInstaller` (`store.svelte.js:571-580`) and the wizard (`PcWizard.svelte:264-265`) call the backend with no `app.playing` check. Slice 3 does not touch any of these functions.

Scope: keeping them allowed is today's behaviour and matches P-03 A and REQ-LOCK-08 (the backend refusals and `PC_BUSY` stay unchanged). **It does not widen the scope.** Refusing them, in the backend or on the page, would be new behaviour that the spec does not ask for, so it would widen the scope and go back to the stakeholder.

Technical risk if they stay allowed (no evidence that it happened; not run): running the disc installer of the very game that is open writes into the prefix that game is using. Running two Wine programs at once costs CPU, but each prefix has its own wineserver. My recommendation is to keep them as they are. If the user wants a guard, it is a separate item: one `playing` check per function, returning `PC_BUSY`. That is about 3 lines each plus a test.

## 2. P-06 A: `playing` in `Overview`

### 2.1 Contract (IPC, additive)

```rust
// crates/core/src/model.rs, next to Overview
#[derive(Clone, Debug, Serialize)]
pub struct PlayingView {
    pub title: String,       // the name the slot holds (the one in "<title> is already open")
    pub key: Option<String>, // the game's key: library path, "steam:<appid>", "native:<id>"; None for the demo
    pub open: bool,          // false while it is starting (inside `begin`), true once handed over as `Running`
}
// Overview gains:
pub playing: Option<PlayingView>,
```

JSON: `"playing": null | {"title": string, "key": string | null, "open": boolean}`. The field is additive and `Overview` has no version, so the format version does not change. Listeners that ignore the field keep working. `key` is the exact string the page passed (`track`), so it equals `game.path` and `app.playingPath` on every OS, including Windows backslashes.

### 2.2 Where it is set and cleared (backend)

The slot becomes `playing: Mutex<Option<InSlot>>` with `struct InSlot { title: String, key: Option<String>, open: bool }`. Today it is `Mutex<Option<String>>` (`main service.rs:284`, `s3 service.rs:287`). It is private to `vuretro-core`.

| Where | Change |
|---|---|
| `begin()` take (`s3 service.rs:2363-2369`) | `*playing = Some(InSlot { title: name, key: track.clone().or(demo_key), open: false })`. The refusal text uses `open.title`, so the text is unchanged (REQ-LOCK-08) |
| `begin()` hand-over (`s3 service.rs:2440`, `slot.1 = false`) | set `open = true` in the same place. Every way out before that point frees the slot through the slice-3 `Slot` drop guard, panics included. The guard's type changes from `&Mutex<Option<String>>` to `&Mutex<Option<InSlot>>` |
| `finish()` (`s3 service.rs:2542`) | unchanged (`= None`) |
| `overview()` (`main service.rs:706`) | `playing: self.playing.lock().unwrap().as_ref().map(PlayingView::from)`. One short lock and one clone |
| `retry_pc_base`, `stop_game`, `steam_game_open`, `steam_game_in_slot` | `.is_some()` stays as it is; there is no change in meaning |

Every game kind passes through `begin()`, so P-02 A is covered with no per-kind code:

| Kind | Caller (main) | `key` | Starting phase inside the slot (`open: false`) |
|---|---|---|---|
| libretro | `start()` from `launch_game`, `service.rs:1678` | `Some(path)` | up to `LAUNCH_GRACE` 1.5 s |
| Wine (disc/installed) | `launch_pc`, `service.rs:2067` | `Some(path)` | `prepare_pc_game` (fast; the slow `prepare_pc` runs before `begin`, outside the slot, `launch.rs:146`) |
| Steam | `play_steam_game`, `s3 steam_play.rs:169` | `Some("steam:<appid>")` | the whole wait for Steam (can be minutes) |
| native | `launch_native`, `service.rs:2289` | `Some("native:<id>")` | none (not waited for) |
| demo | `launch_demo` -> `start(.., track None)`, `service.rs:2308` | `None`. `track` stays `None`, so the demo still adds no play time | up to 1.5 s |

The `title` of the demo is the stem of its file, `demo` (`paths.rs:131`). This is a wording point for the Designer, raised in section 5.

### 2.3 Page (store) reconcile

`refresh()` (`store.svelte.js:341`) already runs at page start (`App.svelte` `onMount`), after every Play, and after every `game-exited`. It gains one call, `applyPlaying(app, overview.playing)`. That is a pure helper in a small module (for example `lib/playLock.js`, next to the `busy()` helper of tech-note section 2), so it can be tested in node.

| `overview.playing` | Effect |
|---|---|
| `null` | Clear `playing`, `playingPath`, and any restored start. A press in flight (`app.launching` set by a press on this page) is left alone: its `finally` owns it |
| `{open: true}` | `playing = title`, `playingPath = key` (null for the demo) |
| `{open: false}` and no press in flight | Restore the start: `launching = {path: key, title, restored: true}`. For a `steam:` key, also restore `steamWait = {path, title, since: now, restored: true}`, so that "Stop waiting" exists again. Without it, a reload during the wait leaves no way to stop: `STOP_KEYS` are registered only in `watch()`, `launch.rs:96` |

Stale answers. `overview()` is slow (it scans) and two calls can overlap, so an old answer can arrive after a newer event. Rule: keep one counter, `app.playEpoch`. Increase it on every Play press, every launch answer (ok or error), and every `game-exited`. `refresh()` reads it before the call and applies `playing` only if it has not changed. The rest of the overview is applied as today.

A restored start has no press whose answer will arrive, so it is re-checked on `pc-prepared` (emitted at the end of every Steam play, `s3 commands/steam_play.rs:29`), on `game-exited`, and by a `refresh()` every 5 s while `launching.restored` holds. That timer runs only in the rare case of a reload during a start.

The existing set in `play()` after `launchGame` stays, because it gives the fastest feedback; `refresh()` then confirms it. `playNative()` and `runDemo()` (`store.svelte.js:680, 690`) get the same set after their answer (`playingPath` `native:<id>` / `null`) plus a `refresh()`. The overview corrects them in any case. `playingNote` is not restored. After F-3 nothing reads it (screen spec 4.4).

What is not restored: the Windows setup phase (`prepare_pc`, minutes). It is outside the slot, so `playing` is `null` then. The next `pc-preparing` line after a reload brings the setup card back, as today (tech-note section 1). Starting is not locked until that line arrives.

### 2.4 Documents to update (Engineer, in the same change)

- INTERFACE-SPEC `get_overview` row (line 61): add "`playing: {title, key, open} | null`, the game in the one playing slot; `open: false` while it starts". Add the type next to the `GameView` note (line 315).
- `ui/src/lib/mock.js`: the overview has `playing: null` by default, and a route `#playing=<key>|starting-<key>` for the reload shots.
- SAD: no change. It already places the single slot in `vuretro-core::App`.
- DATA-DICTIONARY: it does not list `Overview`, so there is no change.
- ADR: my role rule says that a contract change needs an ADR. The user's decision is CD-036 P-06 A, and the change is additive with no version. I propose no separate ADR and record it here and in INTERFACE-SPEC. If the PM wants it on the ADR register, I write a short ADR-013 that cites CD-036.

## 3. Rebase on STEAM-1 slice 3

Slice 3 changes the same lines: the `begin()` take/free, the `Slot` guard, `finish()`, and `play()` routing to `playSteam`. Because the build starts after slice 3 merges, there is no rebase of code, only targeting:
- Rust: change the `Slot` guard's type and add the `open = true` line where slice 3 sets `slot.1 = false`. Keep `steam_watch.open` as it is. Merging it into `InSlot.key` is a later clean-up and is not in this item, so slice 3's tests (`crates/core/tests/steam_play/service.rs`) stay unchanged.
- UI: `steamOpened()` (`s3 steamPlay.js:167`) already sets `playing`/`playingPath`. `isOpen()` (`s3 steamGames.js:51`) already counts `steamWait`, so a restored `steamWait` locks that game's own Play with no further change. The restored wait must not match a press `id` from `createSteamPlays`.
- If slice 3 changes again before it merges, re-check the two `begin()` lines and `steamOpened`. The rest is untouched.

## 4. Performance and cross-platform

- Cost: one extra mutex lock (held for well under 1 µs) and a clone of under 200 bytes per `get_overview`. There is no new command, event or timer except the 5 s re-check in the restored-start case. Measure by inspection; no benchmark is needed.
- Reconcile: a pure function over 3 fields. Svelte updates only the pill, banner and buttons, and WP-9 (250 ms) is met through the existing `game-exited` path.
- Cross-platform: the keys are the page's own strings, so there is no path normalisation. Steam is macOS-only (`steam:` keys never appear elsewhere). Linux and Windows run the same core code; the reload case is the same on all three.

## 5. Risks and open points (to the PM)

| # | Point | Owner |
|---|---|---|
| R1 | The demo has `key: null` and no tile, so on Home, where the banner has no Stop (CD-036), the demo has no Stop control. Esc and ⌘⌥Q remain. Its banner title after a reload is `demo` | Designer: wording, and whether this is acceptable |
| R2 | Backup restore reloads the page while a game may run (`Backup.svelte:49`, no guard). This design makes that safe for the lock. Whether Restore should be refused while a game runs is a separate question | PM: backlog if wanted |
| R3 | A reload during the Windows setup phase (`prepare_pc`) is not locked until the next `pc-preparing` line | accepted limit (tech-note) |
| R4 | A restored Steam wait card shows its timings from the reload, not from the press | Designer: confirm that this is acceptable |

## 6. Tests

Unit tests with fakes, deterministic, run in CI:
- `crates/core/tests/service.rs`:
  - `overview().playing` is `None` at start;
  - after a libretro `launch_game` it is `{title "a", key "/data/roms/snes/a.sfc", open true}`, and `None` after `wait_for_exit`;
  - native gives `key "native:<id>"`;
  - the demo gives `key None` and no play time added;
  - a failed spawn and an early exit give `None`;
  - `only_one_game_can_be_open_at_a_time` passes unchanged, so the text is unchanged.
- `crates/core/tests/steam_play/service.rs`: during the wait (a fake host blocked on a channel, read from the test thread) `playing` is `{key "steam:620", open false}`; after hand-over it is `open true`; after a failed or cancelled wait it is `None`.
- A serde test of the JSON shape (`"playing": null` and the object).
- UI node tests (`playLock.test.js`): `applyPlaying` for null, open, starting (libretro and steam), a press in flight not clobbered, and a stale epoch ignored.
- A render test: with `#playing=<key>` the Home pill reads `Stop game`, and the Library button reads `Playing`.

Real machine (Tester, macOS): start a libretro game and a Steam game, restore a backup (page reload), and check that the pill, lock and banner come back. Reload during a Steam wait shows the wait card with Stop waiting. Quit the game while the page is reloading, and the lock lifts at the next refresh.

## Honesty note
Nothing was run (no build, no app, no tests). Line numbers are from the two commits named above and will move. I did not check whether a release build allows a devtools reload. P-09 (c) is read from the code only: no installer was run beside a game.
