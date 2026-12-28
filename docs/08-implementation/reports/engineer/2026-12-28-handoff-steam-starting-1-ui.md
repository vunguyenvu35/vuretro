---
id: HANDOFF-STEAM-STARTING-1-ui
status: draft
date: 2026-12-28
author-role: engineer
sources: the screen spec and the TA's design of STEAM-STARTING-1; ADR-013
links: STEAM-STARTING-1; docs/03-design/STEAM-STARTING-1/screen-spec.md; docs/03-design/STEAM-STARTING-1/tech-design.md; docs/02-architecture/adr/ADR-013-steam-opening-and-engine-notice-in-status.md
---
Role: engineer

# Handoff: STEAM-STARTING-1, the page's part

**The page is ready; the item is not.** The app's side (runs 1 and 2, Rust) is missing here and is added to this report later. Do not merge before it: with today's backend a start that fails would show nothing.

- Branch: `feature/STEAM-STARTING-1-ui`, worktree `.claude/worktrees/steam-starting-ui`. Code head `bafbd71`; on top of it only this report. Environment: one Mac, macOS arm64, headless Chrome.
- Clean handoff (PRO-34): `git status --porcelain` is empty after this commit. Checks ran on clean `git archive` extracts, see section 3.
- Tests came first in each run: `aa7eb70`, `a6d2463`, `ffc499c`, `48d233b` (failing), then the code.
- Estimate for this run 35 minutes; actual about 25. Child agents: none. Context note: not updated, as told; its notes are in the hand-backs and here.

## 1. Done
- The card "Opening Steam…", the failure card and the notice about the Dock fix, in the Library's place and on Home. One card at a time.
- The logic is `ui/src/lib/steamOpening.js` (pure), its Svelte side `steamOpening.svelte.js`, the card `ui/src/components/SteamOpeningCard.svelte`.
- This run: after a press in the Add games menu the focus is on the menu's button. When a card goes with the focus on its X, the focus goes to "…", to Add games in the narrow sidebar, or to Play on Home. The gamepad passes over the card.
- A game menu that is already open changes its row when the opening ends (open point 1).
- The unused text T1 is gone, and the test that asserted it now asserts that (open point 2).

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/steam-starting-ui
# packages: a link to the main checkout's node_modules, not committed
npm run build
node --test ui/src/lib/{steamOpening,mock.steamopen,gameMenu,gameMenu.library,gameMenu.steam,gamepadNav,gamepadNav.hooks,quickExit,steam,steamGames,steamPlay,appImports,mock.gone,mock.overrides,mock.registry,scope,launchcard,baseRetry,pcIcons.wiring,pcwizard.render,library,homeInfo,shellNav,homeNav,railtip}.test.js \
  ui/src/components/{SteamOpeningCard,QuickExitCard,SteamDialog,SteamWaitCard,gameSettings}.render.test.js ui/src/components/uiDefects.style.test.js \
  scripts/ui-shots{.gone,.steamplay,.steamopen,.windows,}.test.mjs
# measured on the page; "ok" or the list of problems for each
node scripts/ui-shots.mjs --out /tmp/so library:steam-opening:{checks,order,focus,access}
node scripts/ui-shots.mjs --out /tmp/so library:steam-opening{,:rail,:menu,:longer,:uninstall,:notice,:notice-other,:notice-game,:failed} home:steam-opening{,:notice,:failed}
node scripts/ui-shots.mjs --out /tmp/so-small --size 1000x640 library:steam-opening{,:rail,:failed,:focus,:access} home:steam-opening{,:notice}
```
Pictures from the real page, each looked at: `docs/03-design/STEAM-STARTING-1/real/` (12 at 1280 x 800, 5 in `1000x640/`).

## 3. Self-check results (not a PASS confirmation)
| Check | On | Result |
|---|---|---|
| `npm run build` | extract of `bafbd71` | built, no warning |
| The unit tests of section 2 | extract of `efa68ee` | 476 pass, 0 fail |
| The two ui-shots test files again | extract of `bafbd71` | 119 pass, 0 fail |
| 62 scenario runs: Steam, quick exit, sidebar, Home menu, pad | extract of `efa68ee` | 60 ok, 2 failed, both explained below |
| `focus` and `access` at both sizes | extract of `bafbd71` | 4 ok |
| Whole `npm test`; cargo | | skipped: scoped testing (CD-006); no Rust changed |

`bafbd71` changes only the check script. The two failures:
- `library:steam-opening:focus` at 1000 x 640: the script put the pointer below the small window. Fixed in `bafbd71`.
- `home:pad` ("a held Right skipped tiles"): unsteady, also without this run's change. Eight runs each, in turn: 3 failed on `bafbd71`, 5 failed on `ac50f61`. The machine was busy (load about 30). Cause not looked for; `main` was not tried. For the backlog.

| VSS | Checked by | Result |
|---|---|---|
| 1, 2, 7 to 13, 15, 17, 19 | `checks`; 12 with a pad: `focus` | as specified |
| 3 to 6 | the picture scenarios, both sizes | as specified |
| 14, 18 | `focus` | as specified |
| 16, 21 | `order` | as specified; 21 in part, see section 5 |
| 20, 26, 28, 29 | `checks`, 29 also `order`, with the mock's answers | the page's part only |
| 22 | `access`, from the computed colours | lowest 6.09:1 |
| 23, 24 | `access` | as specified |
| 25 | unit tests of the texts | as specified |
| 27 | nothing on the page: the times are the backend's | not checked |

## 4. Spec gaps
- VSS-14 says the focus goes to "…". The narrow sidebar has no "…", so it goes to Add games there.
- On Home, when Play cannot be pressed, the focus goes to "…".

## 5. Not verified, limits
- Nothing was run in the app or its own web view (WKWebView), with the real Steam, a screen reader or a real gamepad. The pad was a fake one, the clock was moved by the script.
- The backend's part: the times of VSS-20 (10 to 13 s), 26 and 27, what is refused in 28, and what is remembered over a reload in 29. The mock forgets everything on a real reload.
- VSS-21: the components notice, the download card and the setup dialog, and T5d of VSS-28, are covered by unit tests only.
- Reduced motion was measured in the Library, not on Home (the same component and rules).

## 6. App's side (runs 1 and 2)
To be added.
