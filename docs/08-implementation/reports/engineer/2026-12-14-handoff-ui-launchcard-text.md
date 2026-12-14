Role: engineer

# Handoff: UI-LAUNCHCARD-TEXT (branch `ui-launchcard-text`, worktree `.claude/worktrees/eng-launchcard`)

## What changed
- `ui/src/lib/launchcard.js`: pure `stepText(line)`, the spec section 4 table (case-insensitive substring, first match wins; non-string, empty or over 200 chars gives "Getting things ready").
- `ui/src/components/DownloadBanner.svelte` (setup card only): title, `role=progressbar` (no aria-value*, `aria-label`), status line `<small class="status">` and footnote `<small class="note">` as separate elements, `aria-live` only on the wrapper, reduced-motion static 35% block at 60% opacity, `overflow-wrap: anywhere; min-width: 0; box-sizing: border-box`, setup card width `min(640px, calc(100vw - 40px))`.
- `ui/src/lib/launchcard.test.js` (new, added to `npm test`): mapping with the real lines (banner with hash, corefonts, runtimes, vcrun, renderer, Making the Windows, Running, 200 x "A", empty/undefined/null, over-200 with keyword) and a server-side render of the card (VW-LC-5, 6, 9, 10, 11, 17).
- Commits: red tests, `package.json` wiring, then code (see `git log`).

## Card width (answer)
Real width today is 320 px: `.banner` is `position: fixed; left: 20px; bottom: 20px; width: 320px` with content-box sizing, so the outer box is 320 + 2x14 padding + 2x1 border = 350 px. Nothing in the file or `App.svelte` makes it 640. The "about 640 px" in the backlog is not what this CSS renders (screenshot may come from another build; not checked). I implemented the spec's `min(640px, 100vw - 40px)` on the setup card only (class `prep`), as VW-LC-3 (360 at 400 px) needs. Designer should confirm 640 is wanted: it is a real visual change from 350 to 640. Section 9 of the spec suggests a 300 px run (card 260); that holds with the formula.
Side effect: `box-sizing: border-box` is on the shared `.banner`, so the "download a core" card shrinks from 350 to 320 px outer. If that is unwanted, move it to `.prep`; say so.

## Raw line and the log
The raw line is NOT in any log view. `launch.rs` only emits it on `pc-preparing`; `App.svelte` stores it in `app.preparing`, and nothing else keeps it. So after this change the raw text is not shown anywhere in the UI (still available in the store, and the wine command output goes to `wine-command.log` in the prefix directory, but the plain `log(...)` lines do not). Spec section 3 assumes an existing log; it does not exist for these lines. Backend or a UI log view would be a new item; logged here for the PM, not done.

## Checks
- Run (from repo root, worktree): `npm test` : 574 pass, 0 fail (one earlier red was my test selector class name `status`; I renamed the component class, expected values untouched). `npm run build`: built.
- Skipped: cargo (no Rust touched), `npm run check`, `node scripts/ui-shots.mjs`.
- Red state confirmed before the code: `launchcard.js` missing (module not found).

## Not verified
No real window and no screenshots; VW-LC-1..4, 12..16 (layout, contrast, animation, positions) not measured, only written in CSS. The 3-line cap of section 6 is not implemented (guard for a future string; overflow-wrap handles wrapping). `node_modules` is a symlink to the main checkout's (ignored by git). Spec file itself is untracked in main and was not copied into the branch.

## Round 2 (Designer ruling; supersedes round 1 where they differ)
- Setup card width is now `min(350px, calc(100vw - 40px))` with `box-sizing: border-box` on `.banner.prep` only. The 640 px of round 1 is gone.
- `box-sizing` removed from the shared `.banner`: the download-a-core card is 350 px outer again (320 content + 28 padding + 2 border).
- Raw line: shown nowhere in the UI (the "card renders only the mapped string" test checks it). The round 1 remark that it stays "in the log view" was wrong: no such log exists for these lines; unchanged, logged for the PM.
- No 3-line cap (ruled out).
- Tests (added, red first in commit "Tests first: the setup card is 350 px wide..."): CSS-source reads for VW-LC-3 (width formula, border-box, no 640) and VW-LC-3b (shared rule keeps 320 px, no box-sizing); the raw-line test. A server-side render has no layout, so the actual 350/260 px results and VW-LC-4 at 300 px are NOT measured, only derived from the CSS.
- Checks run from the repo root: `npm test` 577 pass, 0 fail; `npm run build` built. Skipped: cargo, `npm run check`, ui-shots.
