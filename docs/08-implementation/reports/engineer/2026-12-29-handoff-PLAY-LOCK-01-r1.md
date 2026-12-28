---
id: HANDOFF-PLAY-LOCK-01-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/PLAY-LOCK-01/screen-spec.md; docs/03-design/PLAY-LOCK-01/tech-design.md
links: docs/08-implementation/reports/engineer/2026-12-29-plan-PLAY-LOCK-01.md; docs/04-wbs/context/PLAY-LOCK-01.md
---
Role: engineer

# Handoff — PLAY-LOCK-01 r1
- Branch: `feat/PLAY-LOCK-01`, with main 0e8a2c1 (PC-HANDOFF-1) merged in. Code under test: 1cfe220; after it only this report. Run on: macOS, one Mac.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The checks ran in the worktree, not on an extract (the build rule of 2026-12-29). Rust ran at bc84eb6 with its sources touched; the one commit after it changes `scripts/ui-shots.playlock.mjs` only.
- Estimate 3 h; actual about 65 min in two sittings. No child agents. Context note updated: yes.

## 1. Done
| Part | Where |
|---|---|
| `Overview.playing`: the open or starting game, also a Windows game that is set up for Play | `crates/core/src/service.rs`, `model.rs`; INTERFACE-SPEC `get_overview` |
| One question for every control (`busy`), the words of each case, what a reload takes in | `ui/src/lib/playLock.js`, `store.svelte.js` |
| Library, list, game menu, save slots, native games, demo, wizard | `Library.svelte`, `gameMenu.js`, `ContextMenu.svelte`, `LockLabel.svelte`, `PcWizard.svelte` and others |
| Home: the pill, the way to the open game, the question before Stop, the banner, the Steam wait after a reload | `Home.svelte`, `home/Actions.svelte`, `homeShelf.js`, `PlayingBanner.svelte`, `SteamWaitCard.svelte` |
| Messages never cover a Stop | `Toasts.svelte`, `App.svelte` |
| Design review of ef5e971: WP-D7, WP-D8, VW-PL-7b, WP-B4b | same files; each check was seen failing first |
| `npm test` no longer hangs | `vite.config.js`, section 6 |
| Guide, troubleshooting, changelog, UI.md, screen inventory | `docs/`, `CHANGELOG.md` |

## 2. How to build, run and check
```sh
npm test
npm run build
for v in grid list list-end menu starting native welcome wizard wizard-end; do node scripts/ui-shots.mjs --item PLAY-LOCK-01 --size 1280x800 --out <scratch> library:play-lock:$v; done
for v in open confirm other jump menu demo demo-message starting steam-wait welcome; do node scripts/ui-shots.mjs --item PLAY-LOCK-01 --size 1280x800 --out <scratch> home:play-lock:$v; done
```
Each scenario measures and presses first, then takes the picture; it fails with the row of the screen spec. Other sizes: `--size 1000x640`, `--size 1920x1080`.

Rust, one build at a time on this Mac:
```sh
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
B() { lockf -k /Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/.one-build taskpolicy -c utility env CARGO_BUILD_JOBS=3 cargo "$@"; }
B test -p vuretro-core --test service play_lock
B test -p vuretro-library --lib the_other_games_stay_locked
```

## 3. Self-check results — not a PASS confirmation
| Check | Result |
|---|---|
| `cargo fmt --all --check` | ok |
| clippy `-D warnings`, all targets: core, library, runner, play; then src-tauri | ok |
| tests: core, library, runner, play; then src-tauri | ok: 1690 passed, 0 failed, 35 ignored |
| `npm test`, five times in a row | 950 of 950 each time, 12 to 13 s, no hang |
| `npm run build` | ok |
| 19 scenarios of this item at 1280x800, 1000x640 and 1920x1080 | ok |
| 12 older scenarios of the parts that changed, 1280x800: `home:keys`, `home:open`, `home:system`, `home:steam-wait`, `home:steam-open:wait`, `home:quick-exit`, `library:quick-exit:toast`, `library:quick-exit:play`, `library:steam-open:playing`, `library:confirm-remove`, `library:menu:windows`, `library:menu:blocked` | ok |

I looked at the picture of every scenario of this item at the three sizes, on joined sheets; `list-end` only as it was before it got its own name.

With PC-HANDOFF-1: `the_other_games_stay_locked_until_the_game_that_a_launcher_started_has_ended` runs the real App with real processes and no Wine. The launcher ends, the game goes on: `playing` stays that game, a second Play is refused, and after the end the second game starts. It passed at once: it guards how the two items meet, no code was needed.

## 4. Spec gaps and deviations
- Existing tests changed: `ui/src/lib/quickExit.test.js` no longer expects `app.playingNote = ''` in `App.svelte` (the field had no reader and is gone), and `scripts/ui-shots.steamplay.mjs` reads `aria-disabled` for VST-45, as the corrected row says.
- A click beside any confirm dialog no longer takes the focus away afterwards. WP-B8 needed it; it holds for every dialog.
- For the BA: the status of this item in `play-lock.md`, SRS and USE-CASES (UC-27) still says "not built".

## 5. Not verified
- The real app, a real game, Steam, Wine, a real gamepad (the pad was simulated by keys), Windows and Linux.
- The quick-exit card on Home together with a message and the demo's Stop (`covered` in `App.svelte`): built, no scenario.
- Not measured in the page: the 300 ms rule (VW-PL-31), reduced motion (VW-PL-32, WP-B14), contrast (VW-PL-34, WP-B2, WP-B7).
- The app has a dark theme only, so there are no light pictures.
- For a person to try: start a console game, a Windows game and a Steam game; look at the other games on Home and in the Library; stop from the pill, the notice and `⌘⌥Q`; restore a backup during a game (the page loads again).

## 6. The hanging `npm test`
- Any test that starts a Vite server could hang, not only this item's. Seen in `launchcard`, `Shelf.render`, `ArtPlate`, `SteamWaitCard` and `baseRetry`, and in others under stress; never in one of this item's three. This item adds three such files, which makes it more likely.
- Before the fix: full suite 2 hangs in 15 on this branch, 0 in 15 on main; the Vite tests alone, side by side, 6 hangs in about 18 rounds on this branch.
- The hung process had no server or timer left in 6 of 7 cases under stress, only its pipes: it waited for something that never answers.
- The fix: under Node's test runner, `vite.config.js` starts no packages scan, no file watcher and no browser socket. After it: 0 hangs in 10 stress rounds and in 5 full runs. Which of the three was the cause is not known; the scan shares one folder between all test processes, so it is the likely one.
