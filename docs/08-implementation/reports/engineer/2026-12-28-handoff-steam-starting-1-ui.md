---
id: HANDOFF-STEAM-STARTING-1-ui-r2
status: draft
date: 2026-12-28
author-role: engineer
sources: the screen spec at cfbe316; the spec steam-starting.md with Q-05 closed; the TA's design; ADR-013; the page test r1
links: STEAM-STARTING-1; docs/03-design/STEAM-STARTING-1/screen-spec.md; docs/01-business-analysis/spec/steam-starting.md; docs/05-quality/reports/tester/2026-12-28-test-STEAM-STARTING-1-page.md; docs/02-architecture/adr/ADR-013-steam-opening-and-engine-notice-in-status.md
---
Role: engineer

# Handoff: STEAM-STARTING-1, the page's part, r2

**P1 to P6 of the page test are fixed, Q-05 is built, and the page is ready to be tested again; the item is not ready.** The app's side (runs 1 and 2, Rust) is not here. Do not merge before it: with today's backend a start that fails would show nothing.

- Branch: `feature/STEAM-STARTING-1-ui`, worktree `.claude/worktrees/steam-starting-ui`. Code head `8e5c4dd`; on top of it only the spec's Q-05 lines and this report. Environment: one Mac, macOS arm64, headless Chrome.
- Clean handoff (PRO-34): `git status --porcelain` is empty after this commit. The checks ran on clean `git archive` extracts, see section 3.
- Failing tests first: `de30ab6`. Fix: `d415700`. Pictures: `0f761f0`. `6d00022` changes only the check script. Q-05 came after it: failing checks `dc98fee`, code and pictures up to `8e5c4dd`. The BA's spec is `3fd9322`, committed as told.
- P1 to P6: estimate 40 minutes, actual about 25. Q-05: about 15 of the 35 allowed. Child agents: none. Context note: not updated, as told earlier.
- The contract with the backend (ADR-013: the status fields, `steam_sign_shown`) did not change.

## 1. Done in r2
| Point | Now |
|---|---|
| P1 | The dialog "Sign in to Steam" says itself that Steam is opening, takes longer, or did not open, with Try again. It no longer says that Steam's window is open. Closed during the opening, the card takes over; closed on a failure, no message card follows |
| P2, H | With a game open the card, the notice and the failure card stand above the Playing banner, on Home and elsewhere; on Home the card now shows too. Stop can always be clicked |
| P3 | A press while the failure card shows draws the opening card at once, for at least 1 s, also when Steam runs |
| P4 | "Steam is running" becomes "Steam is closed now" when Steam has stopped |
| P5 | When the card goes and neither "…" nor Add games (Play on Home) can be pressed, the focus goes to the first button of the sidebar (of the top bar) |
| P6 | With a wide sidebar the card stands above a message card or the Playing banner instead of over it |
| Q-05 | While the setup card or the core download card shows, the opening card stands 10 px above it, in the Library and on Home. The notice still waits; the failure card is unchanged |

- Also: the pressed button of the dialog takes the focus by script, because WebKit gives a clicked button none.
- The rules are in `ui/src/lib/steamOpening.js` (`dialogSign`, `cardLift`); r1's parts are as before.
- P7 (two presses within milliseconds, the second refused) is not changed: the Tester calls it trivial and the spec does not name it.
- Expected values changed only where the spec did: the dialog's text, and a card on Home while a game is open.
- The mock's course for an unreadable window list is 80 s now (60 s after Steam's interface process).

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/steam-starting-ui
# packages: a link to the main checkout's node_modules, not committed
npm run build
node --test ui/src/lib/{steamOpening,mock.steamopen,gameMenu,gameMenu.library,gameMenu.steam,gamepadNav,gamepadNav.hooks,quickExit,steam,steamGames,steamPlay,appImports,mock.gone,mock.overrides,mock.registry,scope,launchcard,baseRetry,pcIcons.wiring,pcwizard.render,library,homeInfo,shellNav,homeNav,railtip}.test.js \
  ui/src/components/{SteamOpeningCard,QuickExitCard,SteamDialog,SteamWaitCard,gameSettings}.render.test.js ui/src/components/uiDefects.style.test.js \
  scripts/ui-shots{.gone,.steamplay,.steamopen,.windows,}.test.mjs
# measured on the page; run them at both sizes
for size in 1280x800 1000x640; do
  node scripts/ui-shots.mjs --out /tmp/so-$size --size $size library:steam-opening:{dialog,lift,above,retry,everywhere,focus,access,checks,order}
  node scripts/ui-shots.mjs --out /tmp/so-$size --size $size library:steam-opening{,:rail,:menu,:longer,:uninstall,:notice,:notice-other,:notice-game,:failed,:failed-game,:wide,:setup,:dialog-signin,:dialog-opening,:dialog-failed} home:steam-opening{,:notice,:failed,:game,:failed-game,:setup}
done
```
Pictures from the real page, each looked at: `docs/03-design/STEAM-STARTING-1/real/`. New: the dialog in three states, a failure with a game open (Library and Home), the card on Home with a game open, the 440 px sidebar (in `1000x640/`), and the card above the setup card (Library and Home). `library-steam-opening-failed.png` was taken again: the black specks are gone, also in a second new picture, so they belonged to that one screenshot.

## 3. Self-check results (not a PASS confirmation)
| Check | On | Result |
|---|---|---|
| New checks before the fix | `de30ab6` | P1 to P6 and H all seen failing |
| `npm run build` | extract of `6d00022` | built, no warning |
| The unit tests of section 2 | extract of `0f761f0` | 488 pass, 0 fail |
| `steamOpening` and the two ui-shots test files again | extract of `6d00022` | 189 pass, 0 fail |
| 83 scenario runs at 1280 x 800 and 1000 x 640: Steam, quick exit, sidebar, Home menu | extract of `0f761f0` | 82 ok, 1 failed (below) |
| `dialog` and `retry`, twice at each size | extract of `6d00022` | 8 ok |
| `everywhere` | extract of `6d00022` at 1280 x 800; worktree at 1000 x 640 | 2 ok |
| Q-05: new checks before the code | `dc98fee` | 3 unit tests and the scenario `above` seen failing |
| Q-05: `npm run build`; the unit tests of section 2 | extract of `8e5c4dd` | built, no warning; 488 pass, 0 fail |
| Q-05: 58 scenario runs: Steam opening, Play's wait card, quick exit; 12 of them at 1000 x 640 | extract of `8e5c4dd` | 58 ok |
| Whole `npm test`; cargo | | skipped: scoped testing (CD-006); no Rust changed |

The failure was `dialog` at 1000 x 640: the check looked 950 ms after the press plus its own delay, too late on a busy machine. It now measures the sign's life on the page's clock; with the first second cut to half in a copy, it fails as it should.

| Criterion | Checked by |
|---|---|
| VSS-30, 31, 31b; AC-ST-16 | `dialog` |
| VSS-32, 33, 36; AC-ST-17 | `lift` |
| VSS-37 (Q-05) | `above` |
| VSS-34, 35; AC-ST-15, AC-ST-18 | `retry` |
| AC-ST-14 | `everywhere`, and `dialog` for the dialog |
| VSS-14, 18, and 12 with a pad | `focus` |
| VSS-1, 2, 7 to 13, 15, 17, 19, 20, 26, 28, 29 | `checks` (the page's part) |
| VSS-16, 21 | `order`; the components notice and T5d by unit tests only |
| VSS-22, 23, 24 | `access` |
| VSS-3 to 6, 25 | the picture scenarios; 25 by unit tests |
| VSS-27 | not checked: the times are the backend's |

## 4. Looked at, not changed: Play's sign-in card (W2)
Yes, it can say "Steam's window is open" before that is known. The card's text comes from `ui/src/lib/steamPlay.js:46` when the backend sends "Waiting for Steam sign-in". `wait_and_launch` (`crates/core/src/steam_play.rs:173`) sends that line as soon as Steam's process runs and the registry says that nobody is signed in. It never looks for a window. So the text is untrue:
- from that answer until the window comes, when Play started Steam;
- for as long as the wait goes on, when Steam ran already and its window was closed.

Read in the code, not measured on a real start. For the backlog.

## 5. Spec gaps
- REQ-STEAMSTART-09 still says that the setup and download cards come before this one and that the wait goes on behind them. With Q-05 that holds for Play's own card only. Not changed here: it was not among the lines named; for the BA.
- From a menu, with Steam running and no failure on screen, nothing shows for the first 3 s. This is A0 as specified, and within the 3 s of REQ-STEAMSTART-12.

## 6. Not verified, limits
- Nothing was run in the app or its own web view (WKWebView), with the real Steam, a screen reader or a real gamepad. The pad was a fake one, and the clock was moved by the script.
- The backend's part: the times of VSS-20, 26 and 27, what is refused in 28, and what is remembered over a real reload in 29. The mock forgets everything on a reload.
- The core download card of Q-05 was made with a mock launch that waits for its core.
- The disabled buttons of P5 were disabled by the script, not by a real import.
- `home:pad` is unsteady on `main` too (page test r1); not run again.

## 7. App's side (runs 1 and 2)
To be added.
