---
id: REVIEW-STEAM-1-slice2-r1
status: final (review complete; slice 2 merged to main in 5e3f3fc on 2026-12-23; status set from draft under DOCREF-DSPEC-1, 2026-12-23)
date: 2026-12-22
author-role: designer
sources: >
  docs/03-design/STEAM-1/screen-spec.md (main checkout; 2.5, 2.6, 7, 8, 9.1 VST-55..62c); docs/03-design/STEAM-1/mockup/library-steam-menu.png;
  docs/03-design/STEAM-1/before/library-menu-windows.png;
  worktree .claude/worktrees/eng-steam2 at ba5c515 (read only): handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice2.md,
  docs/03-design/STEAM-1/real/library-menu-steam-game.png and library-menu-steam-updating.png (1280x800);
  ui/src/lib/steamGames.js, gameMenu.js, homeInfo.js, store.svelte.js, api.js, mock.js, pcIcons.js; ui/src/components/Library.svelte, Home.svelte, App.svelte, Toasts.svelte;
  src-tauri/src/commands/library.rs (reveal_path); scripts/ui-shots.menu.mjs, ui-shots.lib.mjs.
  720x800 shots re-made by the Designer from a `git archive` copy of ba5c515 in the scratchpad (`npm run build`, `node scripts/ui-shots.mjs --item STEAM-1 --size 720x800 --out <scratchpad>`), not kept in the repo.
links: STEAM-1; branch feature/STEAM-1-slice2-library; CD-029
---
Role: designer

# Design review: STEAM-1 slice 2 (Steam games in the library), r1

Not a PASS (only the Tester declares one). Verdict from the design side: **no must-fix finding; the as-built Library parts match the screen spec and the mockup.** Four "later" findings (one is the spec's own gap, which I fix in the screen spec) and a list of things I could not judge.

## 1. What was looked at
| Picture | Window | Source |
|---|---|---|
| library-menu-steam-game | 1280x800 | worktree `real/` (Engineer) |
| library-menu-steam-updating | 1280x800 | worktree `real/` (Engineer) |
| the same two | 720x800 | re-made by me from ba5c515 (both scenarios report `ok`, their DOM checks passed: sub-line text, badges, lock title, rows, hints, two separators, Open Steam enabled) |
| library-steam-menu | 1280x800 | the approved mockup |
| library-menu-windows | 1280x800 | `before/` (a non-Steam Windows game today) |

## 2. Screenshot review (real vs mockup)
| # | Element | Mockup | Real | Verdict |
|---|---|---|---|---|
| D-1 | Tile sub-line (VST-55) | `PC (Windows) · Steam` under the title, `--muted`, same size as the other sub-lines | identical text and style (Portal 2, Half-Life 2); non-Steam PC game (Mega Man X8) keeps `PC (Windows)` | matches |
| D-2 | Tile badges (VST-56) | none besides star and lock | none; Half-Life 2 (updating) has the existing lock corner, Portal 2 has none | matches |
| D-3 | Tile art | monogram plate | monogram plates "P2" and "HL" (no exe icon is asked for `steam:` keys) | matches 2.5 (never an empty box) |
| D-4 | Library menu rows (VST-58) | Play ⏎, Add to favorites F, Rename…, —, Show in folder, Open Steam, —, Uninstall in Steam… ⌫ | the same 6 rows, 2 separators, same hints, same order | matches |
| D-5 | Danger row | red label, ellipsis, ⌫ hint | red label, `…` (U+2026), ⌫ hint | matches |
| D-6 | Menu anatomy | existing ContextMenu | the same component (header in caps, row height, hover fill, separators) as `before/library-menu-windows` | matches; no new CSS |
| D-7 | Absent rows (VST-60) | no Apply patch, Select, Windows settings, Wine tools, Open folder, Remove | none of them (also no "Open X: drive" and no "Retry Windows components": `addDriveEntries`/`addRetryEntry` skipped for Steam) | matches |
| D-8 | Updating game menu (VST-62b) | (not drawn) | `Play (unavailable)` greyed and disabled; first focus on "Add to favorites" (the existing blocked behaviour); Open Steam enabled | matches 2.5 |
| D-9 | Details system line (SL1) | `PC (Windows) · Steam · {size}` | `PC (Windows) · Steam · 12.8 GB` / `· 6.5 GB` | matches |
| D-10 | Scenario framing | menu at the right edge, details panel closed, Mega Man X8 as the Steam game | details panel open, Portal 2 / Half-Life 2 from the `#steamgames` mock | a difference of test data, not of design |
| D-11 | 720x800 | (not drawn) | the menu fits inside the window (right edge 572 of 720), no clipping; the narrow Library with the details panel open is today's layout (search field and "+ Windows game" squeezed), not touched by this item | no new issue |

## 3. Code read against the spec (things a picture cannot show)
- SL1 is one helper (`sourceWords`) used by the tile, the details line and Home's `captionLine`: the three places cannot drift. Good.
- U1: `withSteamLocks` turns `steam.playable === false` into `blocked: "Updating in Steam"` only when the backend gave no other reason; every existing blocked look follows from `blocked` (tile lock with its title, details `🔒 Updating in Steam`, Home `Unavailable Updating in Steam`, Home tile chip, menu `Play (unavailable)`). Good.
- Details panel: "Run the disc’s installer…" hidden, "Uninstall in Steam…" `btn wide danger` in place of Remove, disabled while open (VST-62). "Open Cores & BIOS" is also hidden for a blocked Steam game: not in my spec's words ("everything else unchanged"), but right (that button can do nothing for U1). I record it in the screen spec (F-3).
- Strings T2, T3, T3b, T10, SL2, SL3, U1 equal section 7, curly apostrophes included.
- "Show in folder" for a `steam:` key reveals the install folder (backend `reveal_path`), not the key: good.
- Delete key on a selected Steam game = Uninstall in Steam (2.6 hint ⌫), skipped silently while the game is open (the row is disabled then; acceptable).

## 4. Findings
| # | Severity | Spec section | Finding | Who |
|---|---|---|---|---|
| F-1 | later | 2.6 (details panel, "Everything else unchanged") | The details panel's **File** row shows the internal key `steam:620` in mono. It is faithful to my spec (the row is unchanged), but the key is a vuretro identifier that means nothing to a person, and it contradicts "Show in folder", which opens the real install folder. Proposed spec change (mine, no stakeholder impact): for a Steam game the File row is not shown (the Steam words on the system line and "Show in folder" already say where it lives). Not a merge blocker. | Designer (spec revision), then Engineer in a later round or slice |
| F-2 | later | 7 (toasts T3/T3b "ok"), 2.6 | T3/T3b are raised with the default kind `info`; the spec says `ok`. The app has only two looks (`error`, and everything else with the green check, `Toasts.svelte`), so the toast looks exactly as designed. Spec wording to align (kind `info`, green check). No code change. | Designer (spec revision) |
| F-3 | later | 2.6 (details panel) | "Open Cores & BIOS" hidden for a blocked Steam game: correct, not written in the spec. I add it to 2.6. No code change. | Designer (spec revision) |
| F-4 | later | 2.6, 7 (T10), 10 | `uninstallSteam` maps every error except `notInstalled`/`cancelled` to T10 ("Steam could not be started… remove Steam and set it up again"). For `notSetUp` (stale list) that advice is wrong-ish; T13's wording ("Steam is not set up any more. Set it up from the Add games menu.") fits better. The spec has no line for uninstall + `notSetUp`, so this is my spec gap, not an Engineer defect. Proposal: uninstall `notSetUp` -> T13 text. Rare (stale list only). Merge with slice 1's `for_page` mapping is the natural moment. | Designer (spec revision), Engineer at the slice 1 merge |

No must-fix finding.

## 5. The Engineer's two spec-gap notes: my view
1. **U1 on the page while the backend keeps `blocked: None` (TD 5.4).** Acceptable from the design side. The spec asks for a look, not for where it is computed, and deriving it in `api.overview` means every page path (Library, Home, menus, details, pad) sees one value, so the look cannot be half-applied. Two cautions for the TA, not blockers: (a) the backend would still start `play_steam_game` for an updating game if something called it outside the page (Steam then shows the update itself, so the outcome is not harmful); (b) the TA should record in TD 5.4 that U1 is derived by the page from `steam.playable`, so the contract and the design say the same thing. If the TA prefers the backend to set `blocked`, the page helper becomes a no-op; the look does not change.
2. **"Uninstall in Steam…" disabled while this game is starting or open, page only.** Acceptable. The rule's purpose is the person's clarity (do not offer to uninstall the game you are playing), which is a page concern; Steam itself refuses or defers an uninstall of a running game, so the backend has nothing to protect. One fragility to note: `isOpen` matches `app.playing` by **title**; both come from the same overview field, so it holds today, but a rename while the game runs would break the match (the row would be enabled). Rare and harmless (Steam guards it); if `app.playing` later carries the key, use it. Later, not a blocker.

## 6. What I could not judge (no picture)
- **Home** (VST-57 caption `PC (Windows) · Steam · …`, VST-59 Home "…" menu, U1 on Home: `Unavailable Updating in Steam`, the locked Play, the "Unavailable" tile chip). Checked in code and in the Engineer's unit tests only (`homeInfo.test.js` VST-57, `gameMenu.steam.test.js` VST-59), no rendering. A `home:steam-game` ui-shot (Home, `#home,steamgames`, Steam game focused, and the updating one) would close it.
- **Details panel buttons** (VST-62: "Uninstall in Steam…" danger button, `🔒 Updating in Steam` Play): below the fold in both shots; code read only. A shot with the panel scrolled to the bottom would close it.
- **Toasts T2, T3, T3b, T10**: no shot; text and kind read in code (`steamGames.js`, `store.svelte.js`); T10 for Uninstall is the only path the build can reach today (no uninstaller until slice 1, handoff 5.3).
- **VST-61** rendered (a Steam game open while its menu is open): unit test only.
- Rail sidebar, 1000x640, 1920x1080 for these scenarios: not run. Light theme: none exists (spec 5).
- Nothing on a real Steam library (mock data only), as the handoff says.

## 7. Spec and UI.md follow-up (mine)
F-1..F-4 are revisions of `docs/03-design/STEAM-1/screen-spec.md` (2.6, 7) that I will make when the PM routes them; section 11 of the screen spec gets the real-vs-mockup table of section 2 above. They change no approved behaviour except F-1 (hiding a row) and F-4 (a toast's wording on a rare error), both internal design detail within the approved screen, not stakeholder choices. `docs/03-design/UI.md` needs no change for this slice (no new rule, no new screen).
