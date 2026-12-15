---
id: SCREEN-PLAY-LOCK-01
status: draft
date: 2026-12-15
author-role: designer
sources: docs/04-wbs/backlog.md (PLAY-LOCK-01 row); the real UI read in ui/src (store.svelte.js play(), app.playing / app.preparing / app.preparingPath; Library.svelte; Home.svelte; home/Actions.svelte; lib/homeInfo.js playAction; lib/gameMenu.js; components/ContextMenu.svelte, PlayingBanner.svelte, SaveSlots.svelte, PcWizard.svelte; app.css tokens); docs/03-design/BASE-RETRY/screen-spec.md; stakeholder message of 2026-12-15 (the Home Play button must show a "Playing" state). The BA spec docs/01-business-analysis/spec/play-lock.md did not exist when this was written: align when it appears. No reference product used.
links: PLAY-LOCK-01 (docs/04-wbs/backlog.md), BASE-PROGRESS (separate item, wording only), mockup.html, mockup/library.png, list.png, home.png, menu.png, states.png
---
Role: designer

# Screen spec: PLAY-LOCK-01 the locked look while a game is open

No new screen and no new component file. Existing controls get one shared "locked" look, one reason line (the "Playing" banner that already exists, plus the label of the Play button), and one plain line for the rare lost race. Dark theme only (the app has no light theme: `app.css` `color-scheme: dark`; "light" criteria are therefore not applicable and I say so rather than invent them). Mockup: `mockup.html` (hand-written, not generated; the PNGs are Chrome screenshots of it at 1280 x 800). Not rendered from the real app, not measured.

## 1. Purpose
While one game is open (or being started), the person cannot start another one, sees at once why and what to do, and nothing is hidden or removed. When the game closes, everything is normal again at once. Nothing to configure.

## 2. The decision in one paragraph (what I did and why)
- **The reason is already on screen.** `PlayingBanner.svelte` ("Playing <title>" + the stop keys + a Stop button) is shown on every screen while `app.playing` is set (bottom right in the Library, above Play on Home). I do not add a second banner or a bar. The reason lives there, and in the label of every locked Play button (so it is also read by a screen reader and seen without a tooltip).
- **Locked = inert, not hidden, and still browsable.** Covers, rows and tiles stay in place, selectable and focusable, so the person can still look, read details, favourite, rename, set covers (backlog criterion 3). Only the things that start a game are inert. Hiding the other games was rejected: it moves everything around, loses the person's place, and makes "where did my games go" a worse question than "why can't I press Play".
- **No lock icon on every tile.** 500 padlocks are clutter and the existing `lock` icon already means "this game cannot run" (missing BIOS/core, `g.blocked`). A global state gets a global cue: the other covers are dimmed to 60 % (the selected one is not), the open game wears a "Playing" badge (a dot plus the word, never colour alone), and the Play buttons say why.
- **One mental model for the Play button** (three cases, section 4).

## 3. Decisions that are the stakeholder's (recommendation first)
| # | Choice | Options | Recommendation |
|---|---|---|---|
| D1 | What the other games look like | A: stay visible and browsable, Play inert, covers dimmed to 60 % (this spec). B: stay at full brightness, only Play controls change. C: hidden while a game is open | A. The stakeholder said "locked", so something must look different; B is the least visual but nothing says "locked" on the grid; C removes the library the person is trying to browse. B is the fallback if the user finds the dimming heavy; it changes one rule (section 5, row C1) |
| D2 | Lock starts at the press of Play (while it starts or sets up) or only when the game is open | A: from the press (this spec). B: only when `app.playing` is set | A. Today the window between Play and the answer is minutes for a first Windows launch (`app.playing` is set only after `launchGame` resolves); locking there removes most races and answers "why is nothing happening". The Engineer needs a store field for it (for example `app.launching = { path, title }`, set at the top of `play()`, cleared in `finally`); no backend change |
| D3 | A press on a locked Play (Enter, double click, A) | A: a plain info toast (section 7, S3), deduped. B: silent | A. A silent no-op is what Home does today and it reads as "broken". Not an error toast, because nothing went wrong |
| D4 | Wording "is open" vs "is playing" | A: "<title> is open" on a locked button. B: "Playing <title>" | A. "Playing X" on the button of game Y reads as if Y is playing; "X is open" matches the backend's own words and the stakeholder's report. The banner keeps "Playing X" (it is about X) |

## 4. The Play button, three cases (Home pill, Library details button, Continue card "Resume")
Same logic everywhere; only the size differs (Home pill 72u high; Library `.btn` 34 px). One function decides the label (Engineer: extend `playAction` in `homeInfo.js` and the same rule for the Library; tested pure function).

| Case | When | Label (exact) | Look | Inert | `aria` |
|---|---|---|---|---|---|
| (a) The button's game is the open one | `app.playing` equals this game's title (or `launching.path` equals its path while running) | `Playing` | Dark pill (`--surface-2`-family `#131724`) with a 2 px `--accent` outline and a leading solid dot (12u / 8 px, `--accent`). It is not the amber fill, so it does not look like an action; the dot plus the word carry the meaning, not colour. No spinner, no animation: the game is running, it is not "loading" | yes | `aria-disabled="true"`, text is the state; the Library button also has `aria-pressed` not used (it is not a toggle) |
| (b) A different game is open | `app.playing` is another game | `<open title> is open` with the existing `lock` icon in front (28u on Home, 14 px in the Library) | The existing `blocked` look of `Actions.svelte` (`#131724` fill, `--text-2` text, 1.5 px outline at 30 % `--text`); in the Library the existing `.btn` plus the same dark fill. Title part ellipsised (max width 420 px / 520u) | yes | `aria-disabled="true"`, label is the reason |
| (c) This game is starting or being set up | a press of Play is waiting for the answer (`launching.path` equals this game, not yet `playing`) | `Starting…` for a launch that is quick, `Setting up…` while `app.preparing` is non-null for this path | The existing `starting` look (accent at 42 % over `#131724`, `--text`), no spinner; the Windows setup card already shows progress. `Starting…` is the existing string (`playAction`); `Setting up…` is new and is the wording BASE-PROGRESS should reuse when it adds real progress | yes | `aria-disabled="true"`; `role="status"` is not added (the setup card already announces) |
| Other games while (c) is running | any other game | as (b) with the starting game's title: `<title> is open` is wrong here, so the label is `Starting <title>…` | as (b) | yes | as (b) |

While any of these holds, the game's own Play is the only thing that changes: nothing else on the screen moves (same box, same width at rest; only the label may widen the pill up to its max width).

The round "..." button beside the Home pill is **unchanged and enabled**: the menu opens as usual, with Play, Play from the start and Continue from slot N disabled (section 6). Reason: the menu also holds favourites, cover, remove, select; locking it would break backlog criterion 3.

What the person can do about case (a), and the questions (nothing invented):
- Stop it: exists today (banner Stop button, the stop keys). The pill does not become a Stop button: not requested, and it would make one button start or stop depending on state.
- Bring the game window forward: no such command exists in the app (the backend has `stopGame` only, as far as I read). Question for the PM/TA: should the pill or the banner offer "Show game"? Not designed.
- Question: should the game menu of the open game show "Stop"? Not designed (new behaviour); the banner has it.

## 5. Where it shows (mockup sheets)

| Id | Place (mockup) | Locked look |
|---|---|---|
| C1 | Library grid (`library.png`) | every cover except the selected one and the open game: cover box at 60 % opacity (a 150 ms fade; none under reduced motion); titles stay at full `--text`; no icon. The open game: cover at full brightness plus a badge "Playing" (dot + word, bottom-left of the cover, 6 px from the edges, 11 px / 600, text `--text` on `rgba(9,11,16,.85)`, 1 px `--accent` border). The selected cover keeps the existing 2 px `--accent` selection ring and full brightness |
| C2 | Library list (`list.png`) | thumbnails of the other rows at 60 %; names, columns unchanged; the open game's row has the same badge after its name; the round row Play button (shown on hover/select) is not drawn for any row while locked (`visibility: hidden`, the rule `.rplay.off` already exists) |
| C3 | Details panel (`library.png`, right) | the big button is case (a) or (b) or (c). Save slot buttons: `aria-disabled`, 55 % opacity (the existing `.btn:disabled` value), the "Continue from a save" label stays; no reason repeated (the button under them carries it); each slot has `title` = the reason |
| C4 | Continue card (`list.png`) | "Resume" follows the same three cases, in the card's own button; "Details" stays enabled |
| C5 | Home (`home.png`) | tiles unchanged (they are already at 78 % brightness; a second dim would be noise); only the pill changes (section 4); the banner is the reason line, already in the open band above Play |
| C6 | Game menu (`menu.png`) | see section 6 |
| C7 | PC wizard (`menu.png`, right) | the wizard stays usable; "Play now" on the result step is disabled at 45 % (the existing disabled style) and the footer's existing `.why` slot shows `<title> is open` (12 px, `--faint`, which is 4.45:1: the known gap in UI.md, not a new one). The install steps themselves: not changed by me, see section 10 |
| C8 | Welcome "Try the demo" and native games | the same button rule (case b); `title` = the reason |

## 6. The game menu (Library right-click and Home "...", shared `gameMenu.js`)
- A single muted note row directly under the menu title: `<open title> is open` (12 px, `--muted`, not focusable, not a `menuitem`, `role="presentation"`). This is the only new element type: a `{ note }` item in `ContextMenu.svelte`. Needed because tooltips do not exist on a pad and the reason would otherwise repeat on three rows.
- `Play`, `Play from the start`, `Continue from slot N` are `disabled` (the existing look: text `--faint`, no hover fill; arrow keys skip them). Labels do not change (the existing "Play (unavailable)" is for a game that cannot run at all, which is a different cause).
- Everything else is enabled. "Retry Windows components" keeps its existing disabled rule (BASE-RETRY).
- For the open game's own menu: same, with the note `This game is open` (it is the open one).

## 7. Strings (English, exact)
| # | Where | String |
|---|---|---|
| S1 | locked button, case (b), menu note | `<title> is open` |
| S2 | button, case (a) | `Playing` |
| S3 | toast when a locked Play is pressed (info, not error; deduped: not shown again while an identical one is on screen) | `<title> is open. Close it to play another game.` |
| S4 | button, case (c), quick | `Starting…` (existing) |
| S5 | button, case (c), first-time setup of a Windows game | `Setting up…` |
| S6 | other games' button while one is starting | `Starting <title>…` |
| S7 | the lost race (backend still says it is already open; UI did not know the title) | `A game is already open. Close it to play another one.` (info toast; replaces the raw `toast(String(e), 'error')` for that error only; the UI then sets the lock state if it can) |
| S8 | game menu note, the open game's own menu | `This game is open` |
| S9 | wizard footer reason | `<title> is open` |
| S10 | badge on the open game's cover or row | `Playing` |
| S11 | `title` (tooltip) of a locked button, slot or tile Play | the same text as S1 |
Titles longer than the room end in an ellipsis; the full text is in `title` and `aria-label`.

## 8. Gamepad, keyboard, pointer
- **Gamepad decision: locked items stay focusable and the shelf is not skipped**; only the Play action is inert. Reason: skipping tiles would make the shelf jump, make most of the library unreachable (everything except the open game is locked), and break the memory-of-last-tile rule. The disabled pill cannot hold focus (the existing code moves focus to the tile); `A` on a tile runs the guard and shows S3. `X`/menu button opens the "..." menu as usual. `B` unchanged.
- **Keyboard:** Enter on a selected cover or row, double click, and any shortcut that starts a game (all go through `play()`): guard, S3 toast, nothing starts. Tab reaches the locked Library button (it uses `aria-disabled`, not `disabled`, so keyboard and screen-reader users can land on it and read the reason; a click or Enter on it shows S3). The Home pill keeps `disabled` (existing focus logic); its reason is in its label and in the banner.
- **Pointer:** hover on a locked button: cursor `not-allowed`, border `--faint` in the Library, no change on Home; no hover fill, no press scale. Hover on a dimmed cover: the existing hover (lift 2 px, border to the system colour) still works; Play is not offered.
- Selecting, browsing, favourites, rename and cover keep working (backlog criterion 3).
- Focus ring: unchanged (2 px `--accent`, 2 px gap in the Library; Home's ring rules).

## 9. Motion and time
- Dim, badge and label changes: opacity only, 150 ms; reduced motion: none.
- **The first 300 ms are invisible:** the lock applies at once (controls inert from the press), but the dimming of covers appears only if the start has not finished after 300 ms, so a console game that starts in under a second does not flash the whole grid. The pill label changes at once (it is the answer to the press).
- Unlock: all at once on `game-exited` (also crash or stop keys), same 150 ms fade back.
- The lost race: no state change besides the toast; if the Engineer can derive the open title, the UI locks as in case (b).

## 10. Open points, not verified
- Not rendered from the real app, not measured; the mockup is hand-drawn. Contrast values are from token hexes on paper: `--text-2` on `#131724` is about 9:1 by my estimate, not computed; `--faint` hint text is 4.45:1 (existing gap).
- The BA spec was not available; if it says "from the press" differently (D2), change section 4(c) and 9.
- Not checked: whether `run_pc_installer`, "Run the disc's installer" and the wizard's install step are refused by the backend while a game runs (`PC_BUSY` says "being set up"); if so they need the same rule, a question for the BA/TA. Not designed.
- Not checked: `app.playing` after a page reload (the backlog's escalation condition); if it is lost, the lock cannot show and S7 is the only answer; then the item is level 2.
- The window of the game is in front of the app while it runs: the person sees the lock mostly when switching back.
- Gamepad and screen reader behaviour not tried on a device.
- The Home "..." menu was not mocked (it is the same list as `menu.png` in Home's larger rows).

## 11. Measurable criteria (Tester; viewport 1280 x 800 unless said; Home `--u` = 0.7; dark only)
Locked = `app.playing` set to another game. "Open game" = the game being played.

| ID | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| VW-PL-1 | grid: a cover of a non-selected, non-open game | `opacity` of `.cover` after 300 ms of the lock | 0.6 | +/- 0.02 |
| VW-PL-2 | grid: the selected cover; the open game's cover | `opacity`; selection ring | 1; selected keeps its 2 px `--accent` ring | exact |
| VW-PL-3 | grid: titles of dimmed covers | computed colour | `--text` `#e8eaf0` | exact |
| VW-PL-4 | grid: lock icons in the grid | count of `.lock` added by this item | 0 | exact |
| VW-PL-5 | the "Playing" badge | present only on the open game; text; box | text `Playing`; left 6 px and bottom 6 px inside its cover; contains a dot of 7 x 7 px (round, `--accent`); border 1 px `--accent` | +/- 1 px |
| VW-PL-6 | the badge | contrast of text over its fill | at least 4.5:1 | computed |
| VW-PL-7 | list rows | `.rplay` of every row while locked | not visible (`visibility: hidden`) | exact |
| VW-PL-8 | details Play button, case (b) | text, `aria-disabled`, icon | `<title> is open`; `true`; lock icon 14 px before the text | exact; +/- 1 px |
| VW-PL-9 | details Play button, case (a) | text, dot | `Playing`; 8 x 8 px dot `--accent`; border 1 px `--accent` | exact; +/- 1 px |
| VW-PL-10 | details Play button, any locked case | box | same width as the unlocked button (full panel width) and 34 px high | +/- 1 px |
| VW-PL-11 | locked button, any | click, Enter, double click | `launchGame` not called; one S3 toast; a second press within the toast's life adds no second toast | exact |
| VW-PL-12 | locked Library button | reachable by Tab; `disabled` attribute | focusable; the attribute is absent, `aria-disabled=true` present | exact |
| VW-PL-13 | locked button hover | cursor; border colour; fill | `not-allowed`; `--faint` `#737b94`; fill unchanged | exact |
| VW-PL-14 | locked button pressed (mouse down) | transform; filter | none; none | exact |
| VW-PL-15 | locked button focus (keyboard) | outline | 2 px `--accent`, offset 2 px | +/- 1 px |
| VW-PL-16 | save slot buttons while locked | `aria-disabled`, opacity, `title` | true; 0.55; the S1 text | +/- 0.02 |
| VW-PL-17 | Home pill, case (b) | text; icon; fill; outline; height; min width | `<title> is open`; lock icon 28u (19.6 px); `#131724`; 1.5 px at 30 % `--text`; 72u (50.4 px); 280u (196 px) | +/- 1 px |
| VW-PL-18 | Home pill, any case | max width; text overflow | 600u (420 px); long title ends in an ellipsis, `scrollWidth - clientWidth` of the pill is 0 | +/- 1 px; 0 |
| VW-PL-19 | Home pill, case (a) | text; dot; outline | `Playing`; 12u (8.4 px) round dot `--accent`; 2 px `--accent`; fill `#131724`; no spinner or animation (`animation-name` none on pill and children) | +/- 1 px; exact |
| VW-PL-20 | Home pill, case (c) | text; fill | `Starting…` or `Setting up…`; accent 42 % over `#131724` (the existing `starting` look); no `animation` | exact |
| VW-PL-21 | Home pill, label vs state | the label must never be `Play Game` or `Resume` while a game is open or being launched | exact |
| VW-PL-22 | Home "..." button while locked | enabled; opens menu; box | `disabled` false; opens; 72u (50.4 px) round, same box as unlocked | +/- 1 px |
| VW-PL-23 | Home: everything else | tile boxes, banner box, pill left/bottom | unchanged versus unlocked (pill left 5vw, bottom as UI-09); only the pill's label/width changes | +/- 1 px |
| VW-PL-24 | Home: banner and pill | gap between the banner bottom and the pill top | 8 px minimum (they already sit in the open band; any overlap is a defect to report) | measured |
| VW-PL-25 | game menu | rows while locked | exactly three Play rows disabled (`Play`, `Play from the start`, `Continue from slot N`); colour `--faint`; no hover fill; arrow keys skip them | exact |
| VW-PL-26 | game menu | note row | directly after the title row; text S1; 12 px; colour `--muted`; not a `menuitem`; not focusable; present only while locked | exact; +/- 1 px |
| VW-PL-27 | game menu | other rows | enabled (Select, favourite, cover, remove) | exact |
| VW-PL-28 | game menu note | height | its own padding 4 / 10 / 6 px, no change to the menu's width | +/- 1 px |
| VW-PL-29 | wizard result step | "Play now" and footer | disabled, opacity 0.45; `.why` shows S9; `Close` enabled | +/- 0.02 |
| VW-PL-30 | unlock | after `game-exited` | every locked rule above is gone at once: opacity back to 1 within 150 ms, labels back to `Play` / `Resume`, no toast | 150 ms +/- 50 |
| VW-PL-31 | the 300 ms rule | start that resolves in under 300 ms | no cover is ever at opacity below 1 during it; the pill changed label at once | exact |
| VW-PL-32 | reduced motion | opacity changes | no transition on covers, badge, pill | exact |
| VW-PL-33 | lost race (fake `launchGame` rejecting with the backend text) | toast | exactly S7, kind info, no raw backend text, no `PC_BUSY` text; not an error toast | exact |
| VW-PL-34 | any locked text over its fill | contrast | at least 4.5:1 | computed |
| VW-PL-35 | colour not alone | each state (a, b, c, dimmed, badge) | has a text change and a shape (dot, lock icon) or dim plus text; none is only a colour | exact |
| VW-PL-36 | narrow window 720 px | locked Library button, banner | no horizontal scroll; text ellipsis; banner and details unchanged | 0 |
| VW-PL-37 | gamepad (Home) | `A` on a tile of another game; D-pad over tiles | S3 toast; focus keeps moving over all tiles (none skipped) | exact |
| VW-PL-38 | light theme | not applicable (the app has only dark) | n/a | n/a |

## 12. Screenshot review (before/after)
No real screenshots were taken (nothing is built). When the build exists the Tester takes `real/` shots of library, list, home, menu and states and the Designer records here what differs from `mockup/`. Known mockup shortcuts: the Home hero and tiles are plain gradients; the "..." menu of Home is not drawn; the badge font is not Inter-exact.
