---
id: SCREEN-PLAY-LOCK-01
status: approved (design and stakeholder, 2026-12-23; stakeholder: "theo khuyến nghị, cài bison, tải wine-10.0, duyệt PLAY-LOCK-01"; every decision P-01 to P-09 in CD-036, Q-07 = A in the CD-036 addendum; no point open), ready for build
date: 2026-12-23
author-role: designer
sources: docs/04-wbs/backlog.md (PLAY-LOCK-01 row); the real UI read in ui/src (store.svelte.js play(), app.playing / app.preparing / app.preparingPath; Library.svelte; Home.svelte; home/Actions.svelte; lib/homeInfo.js playAction; lib/gameMenu.js; components/ContextMenu.svelte, PlayingBanner.svelte, SaveSlots.svelte, PcWizard.svelte, ConfirmDialog.svelte with lib/ui.svelte.js confirmDialog; app.css tokens); docs/03-design/BASE-RETRY/screen-spec.md; stakeholder message of 2026-12-15 (the Home Play button must show a "Playing" state); stakeholder feedback of 2026-12-23 on a running Steam game ("Có game đang chạy nút play vẫn sáng hoặc chuyển thành stop game đang play theo kiểu force") and his decision of 2026-12-23 ("theo khuyến nghị, chọn nút Stop game ở Home, gộp F-2 F-3"); docs/03-design/reports/designer/2026-12-23-review-play-button-while-playing.md (options A/B/C, findings F-1 to F-4, criteria WP-*); docs/01-business-analysis/spec/play-lock.md (REQ-LOCK-05, REQ-LOCK-11, Q-06); docs/06-governance/PENDING-DECISIONS.md (P-01 to P-09); docs/03-design/STEAM-1/screen-spec.md 2.7 and 2.8; docs/03-design/UI-09/screen-spec.md (V33, `--u`); backlog UI-PLAYBANNER-CUT. No reference product used.
links: PLAY-LOCK-01 (docs/04-wbs/backlog.md), BASE-PROGRESS (separate item, wording only), UI-PLAYBANNER-CUT (closed by section 4.4), STEAM-1 2.8 (F-2 folded here); mockup.html + mockup/library.png, list.png, home.png, menu.png, states.png; mockup-while-playing.html + mockup/while-playing-b.png, while-playing-b-other.png, while-playing-b-confirm.png, while-playing-b-library.png (decided), while-playing-before.png (today), while-playing-a.png and while-playing-c.png (not chosen)
---
Role: designer

# Screen spec: PLAY-LOCK-01 the locked look while a game is open

No new screen and no new component file. Existing controls get one shared "locked" look and one reason line. The reason line is the "Playing" banner that already exists, plus the label of the Play button. There is also one plain line for the rare lost race. Dark theme only: the app has no light theme (`app.css` `color-scheme: dark`), so "light" criteria do not apply, and I say so rather than invent them. Mockups: `mockup.html` and `mockup-while-playing.html`. Both are hand-written, not generated; the PNGs are headless Chrome screenshots of them at 1280 x 800. They are not rendered from the real app and not measured.

## Revisions
| Date | What changed | Why |
|---|---|---|
| 2026-12-15 | First draft | backlog PLAY-LOCK-01 |
| 2026-12-23 | Section 4 rewritten for case (a). On Home the open game's pill reads `Stop game` and asks first. In the Library its buttons read `Playing` (inert). The Home banner loses its Stop button. A press on the open game's own Play never reaches the backend (F-2, VST-62h). The banner's second line becomes the stop keys only (F-3; closes UI-PLAYBANNER-CUT). Sections 2, 3, 5 (C5), 6, 7 (S12-S18), 8, 9, 10, 11 and 12 follow. New criteria are in 11.2 (WP-1 to WP-9, WP-B1 to WP-B14, VST-62h, WP-N1 to WP-N3). VW-PL-11, 19, 21, 23 and 37 are amended. Mockup sheet `b-library` added; sheet `b` now shows the shelf frame on the open game's tile | Stakeholder decision 2026-12-23: P-05, with F-2 and F-3 folded in |
| 2026-12-23 | PM: rows D1-D4 (section 3) and the section 10 table marked decided, with the stakeholder's words; the "open" notes in 4.1 (c), 4.5, C1 and S3 follow. No design change | Stakeholder decision 2026-12-23 "theo khuyến nghị, duyệt hết 8 câu PLAY-LOCK-01" (CD-036) |
| 2026-12-23 | 4.2: the Designer's own open gap closed. When the open game is not on the current shelf, the press widens the shelf in one step to the first of: Games tab (same search and system), then no search, then System All, and focuses the open game; on no shelf at all, one S3 toast. Pinning the game into the row was rejected. Criteria WP-R1 to WP-R10 added (11.2). Section 10's open point closed. Status set to approved-by-design, ready for build | PM request after CD-036; the design follows CD-036 D3 ("Home moves the focus to the open game") |
| 2026-12-23 | 4.6 added for the TA's tech design R1 and R4. R1: on Home the banner keeps its `Stop` (no confirm) only when the open game has no Home tile (the demo, a system turned off), and the demo's title is `Demo` (S19). R4 accepted: the card shows no time, and a restored Steam wait card appears at once in state W2b until the next line. Criteria WP-D1 to WP-D6 and WP-W1 to WP-W5 | PM request; `tech-design.md` section 5 |
| 2026-12-23 | PM: approved by the stakeholder; Q-07 decided A (the 4.2 shelf widening stands; play-lock.md REQ-LOCK-01 aligned). No design change | Stakeholder 2026-12-23 "theo khuyến nghị, cài bison, tải wine-10.0, duyệt PLAY-LOCK-01"; CD-036 addendum |
| 2026-12-29 | S20 added: the toast for a press on another game's Play while a game is still starting; S6 also names the menu note; VW-PL-11 and section 8 follow. No new control | The Engineer found that S3 fits only an open game; wording by the Designer |
| 2026-12-29 | Design review of the built page (82bc323), before the test. 4.6: on Home a message stands above a banner that has a Stop, and does not hide it (new WP-D7, WP-D8). C2: the badge in the list never shortens the game's name (new VW-PL-7b). Section 6: the menu note may wrap. VW-PL-18: 600u is a maximum, less in a narrow window. 4.4: equal side padding without a button (WP-B4b) | A Stop that cannot be seen is against this item's own aim; the list cut "Sample Shooter" to "Sample …" |

## 1. Purpose
While one game is open or being started:
- The person cannot start another game.
- The person sees at once why, and what to do.
- Nothing is hidden or removed.
- From Home, the person can stop the open game with the keyboard, the pointer or a gamepad.

When the game closes, everything is normal again at once. Nothing to configure.

## 2. The decision in one paragraph (what I did and why)
- **The reason is already on screen.** `PlayingBanner.svelte` is shown on every screen while `app.playing` is set: bottom right in the Library, above Play on Home. It shows "Playing <title>" and the stop keys. Off Home it also has a Stop button; on Home it has none since 2026-12-23, because the pill is Home's Stop. I do not add a second banner or a bar. The reason lives in the banner and in the label of every locked Play button, so a screen reader reads it and it is seen without a tooltip.
- **Locked = inert, not hidden, and still browsable.** Covers, rows and tiles stay in place, selectable and focusable. The person can still look, read details, favourite, rename and set covers (backlog criterion 3). Only the things that start a game are inert. I rejected hiding the other games: it moves everything around and loses the person's place. "Where did my games go" is a worse question than "why can't I press Play".
- **No lock icon on every tile.** 500 padlocks are clutter, and the existing `lock` icon already means "this game cannot run" (missing BIOS or core, `g.blocked`). A global state gets a global cue:
  - the other covers are dimmed to 60 % (the selected one is not);
  - the open game wears a "Playing" badge (a dot plus the word, never colour alone);
  - the Play buttons say why.
- **One mental model for the Play button** (the cases are in section 4). **One Stop control per view.** On Home it is the open game's pill. Everywhere else it is the banner's button.

## 3. Decisions that are the stakeholder's (recommendation first)
| # | PENDING | Choice | Options | Recommendation / answer |
|---|---|---|---|---|
| D0 | **P-05** | What the open game's own Play does | Options in the review of 2026-12-23: A "Playing", inert; B on Home "Stop game" with a confirm, "Playing" in the Library, no Stop button on the Home banner; C "Back to game" (new backend) | **Decided 2026-12-23: B**, in the stakeholder's words: "theo khuyến nghị, chọn nút Stop game ở Home, gộp F-2 F-3". F-2 (no backend call and no toast for a press on the open game) and F-3 (the banner note) are part of this item. Labels: the review's option B is the choice that PENDING-DECISIONS P-05 calls "C offer Stop"; its "B bring the game window forward" was not chosen |
| D1 | P-07 | What the other games look like | A: stay visible and browsable, Play inert, covers dimmed to 60 % (this spec). B: stay at full brightness; only the Play controls change. C: hidden while a game is open | **Decided 2026-12-23: A**, in the stakeholder's words: "theo khuyến nghị, duyệt hết 8 câu PLAY-LOCK-01" (CD-036). Reasoning kept: the stakeholder said "locked", so something must look different. B is the least visual, but nothing on the grid says "locked". C removes the library the person is trying to browse. B is the fallback if the user finds the dim heavy; it changes one rule (section 5, row C1) |
| D2 | P-08 | Does the lock start at the press of Play (while the game starts or is set up), or only once the game is open? | A: from the press (this spec). B: only when `app.playing` is set | **Decided 2026-12-23: A**, in the stakeholder's words: "theo khuyến nghị, duyệt hết 8 câu PLAY-LOCK-01" (CD-036). Reasoning kept: between Play and the answer there can be minutes on a first Windows launch, because `app.playing` is set only after `launchGame` resolves. Locking in that window removes most races and answers "why is nothing happening". The Engineer needs a store field for it (for example `app.launching = { path, title }`, set at the top of `play()` and cleared in `finally`); no backend change |
| D3 | P-08 | A press on another game's locked Play (Enter, double click, A) | A: a plain info toast (section 7, S3), not shown twice at once. B: silent | **Decided 2026-12-23: A for the Library and the menu**, in the stakeholder's words: "theo khuyến nghị, duyệt hết 8 câu PLAY-LOCK-01" (CD-036). Reasoning kept: a silent press reads as broken. Not an error toast, because nothing went wrong. **On Home it is settled by D0 (B):** the press moves the focus to the open game's tile, with no toast (section 4.2) |
| D4 | P-08 | Wording "is open" or "is playing" | A: "<title> is open" on a locked button. B: "Playing <title>" | **Decided 2026-12-23: A**, in the stakeholder's words: "theo khuyến nghị, duyệt hết 8 câu PLAY-LOCK-01" (CD-036). Reasoning kept: "Playing X" on the button of game Y reads as if Y is playing. "X is open" matches the backend's own words and the stakeholder's report. The banner keeps "Playing X", because the banner is about X |

The other rows that touch this spec (P-01 to P-04, P-06 and P-09), all decided 2026-12-23, are listed in section 10.

## 4. The Play button (Home pill, Library details button, Continue card "Resume")
The same logic applies everywhere except case (a), which differs by view (D0). Only the size differs: the Home pill is 72u high, the Library `.btn` 34 px. One function decides the label. The Engineer extends `playAction` in `homeInfo.js` and applies the same rule in the Library; it is a tested pure function that takes the view as an input.

### 4.1 Cases
| Case | When | Label (exact) | Look | What a press does | `aria` |
|---|---|---|---|---|---|
| (a-Home) The pill's game is the open one, on Home | `app.playing` is set and its game is this tile's game (key: `app.playingPath` equals the game's path or Steam key) | `Stop game` (S12) | Dark pill: `--surface-2` `#131724` fill, `--text` label, 2 px `--bad` `#ff7a7a` outline, and a leading square of 20u (14 px at u 0.7) with a 4u corner radius, filled `--bad`. Never the amber fill. The word and the square carry the meaning, not the colour. No animation | Opens the Stop confirm (4.3). Never stops at once | Not disabled and no `aria-disabled`: it is an action. Accessible name `Stop {title}` |
| (a-Library) The button's game is the open one, in the Library (details button, Continue card button) | as above | `Playing` (S2) | Dark button: `--surface-2` fill, a 1 px `--accent` border, and a leading 8 px round dot in `--accent`. No spinner, no animation: the game is running, it is not loading | Nothing: no backend call, no toast, no dialog (F-2). The banner's Stop is in the same view | `aria-disabled="true"`, focusable; the text is the state |
| (b) A different game is open | `app.playing` is another game | `<open title> is open`, after the existing `lock` icon (28u on Home, 14 px in the Library) | The existing `blocked` look of `Actions.svelte`: `#131724` fill, `--text-2` text, 1.5 px outline at 30 % `--text`. In the Library: the existing `.btn` with the same dark fill. The title part is ellipsised (max width 420 px / 520u) | Home: the focus moves to the open game's tile (4.2), no toast. Library and menu: S3 toast (D3, open) | `aria-disabled="true"`; the label is the reason |
| (c) This game is starting or being set up | a press of Play is waiting for the answer (`launching.path` equals this game, `playing` not yet set) | `Starting…` for a quick launch; `Setting up…` while `app.preparing` is non-null for this path | The existing `starting` look (accent at 42 % over `#131724`, `--text`), no spinner. The Windows setup card already shows progress. `Starting…` is the existing string (`playAction`). `Setting up…` is new, and BASE-PROGRESS should reuse it when it adds real progress | Nothing (no Stop for a start: P-04 = A, decided 2026-12-23) | `aria-disabled="true"`. `role="status"` is not added, because the setup card already announces |
| Other games while (c) is running | any other game | `Starting <title>…` (`<title> is open` would be wrong here) | as (b) | as (b) | as (b) |

**One rule for every game kind**: libretro, Windows through Wine, and Steam. Native games and the demo follow it only if P-02 = A, because today they do not set `app.playing`. For a Steam game, Stop ends the game's own processes and leaves Steam running (already built, STEAM-1 tech design 6); only the confirm text differs (4.3).

The pill and the buttons **keep their place, size and focusability** in every case. The Home pill never gets the `disabled` attribute: Home's pad stops skip disabled elements, so the focus would fall off the action row. In every case only the label may change, and it may widen the pill up to its max width. Nothing else on the screen moves.

The round "..." button beside the Home pill is **unchanged and enabled**. Its menu opens as usual, with Play, Play from the start and Continue from slot N disabled (section 6). The menu also holds favourites, cover, remove and select, so locking it would break backlog criterion 3.

### 4.2 Home: getting to Stop
- Open game focused (tile or pill): the pill reads `Stop game`. Pad Down from the shelf, Tab, or a click reaches it. A press is one action plus the confirm.
- **Another game focused:** its pill is case (b). A press on that pill (click, Enter, A), or A / Enter / double click on that game's tile, does three things:
  - it moves the focus to the open game's tile, and the shelf scrolls it into view with the shelf's existing scroll;
  - the shelf's last-focus memory is updated as for any focus move;
  - no backend call and no toast.
  The pill then reads `Stop game`. Stop is therefore at most two presses away anywhere on Home, never zero.
- **The open game's own tile:** A, Enter or double click moves the focus to its pill and does nothing else. It neither opens the confirm nor reaches the backend. Reason: A on a tile means "play" on Home, and turning it into "stop" would put a destructive action on the one-press path.
- **The open game is not on the current shelf (decided by design 2026-12-23).** Home's one shelf is narrowed by three things: the tab (Games, Recent, Favorites, Recently added), the search text and the System filter (UI-40). The open game can be outside it, for example on Favorites when the game is not a favourite, under a search that does not match it, or under another system. The same press (on another game's locked pill, or A / Enter / double click on its tile) then **widens the shelf just enough to hold the open game, in one step, and focuses it**. The target is the first of these that lists the open game:
  1. the current shelf as it is (the case above: nothing changes but the focus);
  2. the **Games** tab, with the same search text and system;
  3. the Games tab, with the search text cleared (the search closes as when the person clears it);
  4. the Games tab, no search, System **All**.

  Games is the superset of every other tab, so step 2 always beats a pick between tabs. The shelf goes straight to the target: the tab, the search and the system each change at most once, with the existing tab-change motion, and no in-between list is drawn. The top bar shows the result as it already does (the selected tab, the empty search, "System: All"), so the move is visible without a toast. Then the focus, the scroll and the memory are as in the case above. The tile that was focused on the tab the person left stays in that tab's last-focus memory (R78), so going back to that tab lands on it again. After Stop, Home stays where the press brought it; nothing is put back.
  - **The open game is on no Home shelf** (its system is turned off in Settings, or it is not a library game): no step lists it. The focus, the tab, the search and the system do not change. One S3 info toast shows (not shown again while one is on screen), because a silent press reads as broken; this is the D3 = A answer, used on Home only in this case. Stop is on the keys and, since this game has no Home tile, on the Home banner's own `Stop` (4.6).
  - **Not chosen: pinning the open game into the current row.** It would put a non-favourite on Favorites and a non-match under a search, so the row would no longer mean what its tab and filters say, and the list would change under the person without a visible cause. Jumping to a shelf that truly holds the game keeps every shelf honest.
  - For the Engineer (a suggestion; the TA decides the shape): one tested pure function next to `homeShelf` that takes the overview, the current tab, search and system, and the open game's key, and returns the target tab, search and system, or nothing.

### 4.3 The Stop confirm (Home pill only)
The existing `ConfirmDialog` (`confirmDialog({...})` in `lib/ui.svelte.js`) with `danger: true`:
- title `Stop {title}?` (S13);
- message `The game closes at once. Anything it has not saved is lost.` (S14);
- `note` `Steam stays open.` (S15), only for a Steam game;
- cancel label `Keep playing` (S16), which has the focus when the dialog opens (the component already focuses the cancel button);
- confirm label `Stop game` (S12).

The icon must not be the trash-can glyph that `danger` shows today, because nothing is deleted. Use the component's warning glyph (the circle with "!"). The Engineer adds the smallest option to `ConfirmDialog` for this; a new component is not wanted.

Esc, pad B and a click on the scrim mean `Keep playing`: the dialog closes, the game stays open, and the focus goes back to the pill.

Stopping without a question stays as today in two places:
- `⌘⌥Q` (`Ctrl+Alt+Q` off macOS). It is deliberate, and it is not where the focus rests by default.
- The banner's Stop button off Home. It is small, off to the side, and not the default focus.

After `stopGame` and `game-exited`, the pill reads `Play Game` or `Resume` again (the existing rule) and keeps the focus.

### 4.4 The banner (every view)
- First line unchanged: `Playing <title>`.
- **Second line (F-3)**: `⌘⌥Q stops it from anywhere` on macOS, `Ctrl+Alt+Q stops it from anywhere` elsewhere (S17), for every game kind.
  - The clause "Runs in wine (the Dock shows “wine”)" is removed. It is false for some games: the Dock shows Pentasma's own icon, and the app rewrites a Windows game's exe icon for the Dock (UI-PCART).
  - `playingNote` then has no reader; whether to remove it is the Engineer's call.
  - The shorter line fits without an ellipsis at every size in 11.2, which closes **UI-PLAYBANNER-CUT**: its wanted outcome, "the shortcut is fully visible", is met without wrapping to two lines.
- **On Home the banner has no button** (D0): it holds the status and the keys only, and its width shrinks to its text, with the same 24u padding left and right. The one exception is an open game with no Home tile (4.6, R1). **Off Home** it keeps its one `Stop` button, with no confirm.

### 4.6 A game with no Home tile, and the page after a reload (TA tech design R1, R4; added 2026-12-23)
**R1: the open game has no Home tile (the demo, and any game on no Home shelf).**
- The rule: on Home, the banner keeps its one `Stop` button only when the open game **has no tile on any Home shelf**. This is the same test as WP-R8: the game is listed by no tab with no search and System All.
  - The cases: the demo (it has no library entry, key `null`), a game whose system is turned off in Settings, and any running game that is not in the library.
  - The button is then the view's only Stop, because no pill can be the open game's. "One Stop per view" holds (WP-B6).
  - Every game with a Home tile keeps the 2026-12-23 rule: no button on the Home banner, and the pill is the Stop.
- The button is the off-Home one: the same label `Stop`, no confirm (it is small, off to the side and never the default focus), the same `stopGame` call. On Home it takes the size it had there before 2026-12-23 (the real `home:keys` shot at bffab5c shows it).
- Reach: pointer and Tab. It is not a pad stop: the demo is played on the keyboard (arrow keys, Esc quits), and adding a stop above Play would put Stop on the pad's Down path from the shelf. ⌘⌥Q works as everywhere.
- **A message never hides this Stop (2026-12-29).** While the Home banner has its `Stop`, a toast on Home stands above the banner (its bottom 12u above the banner's top) and the banner stays drawn. A message card that would stand in that place is hidden for the toast's life, as it is today when no game is open. When the Home banner has no button, nothing changes: the toast takes the banner's place. On the first-run page in a low window the toast can lie over the Import buttons for its few seconds; it takes no click, so they still work.
- **The demo's title is `Demo` (S19)** wherever a title is shown: the banner (`Playing Demo`), the locked label (`Demo is open`), the S3 toast and the menu note. It reads the same after a Play press and after a page reload. It is never the file stem `demo`. Who supplies it (the backend's `name`, or the page for key `null`) is the TA's choice.

**R4: a Steam wait restored after a reload. Accepted, with two rules.**
- The wait card shows no time (STEAM-1 2.7: no countdown, no minutes in any string). The time limits run in the backend from the press. So "from the reload" changes only the page's own 1 s "appear late" delay, and nothing the person sees.
- Rule 1: a restored wait card appears **at once** when the first overview after the reload is applied. There is no 1 s delay: the press is already more than 1 s in the past, and a second blank second would read as "nothing is happening".
- Rule 2: the page has lost the last `pc-preparing` line, so the state is unknown. The card shows **W2b** (`Waiting for Steam…`, with W2b's body, which also covers a sign-in) with `Open Steam` · `Stop waiting`, until the next line arrives. Then it maps the line as usual (W1, W2, W3). It never guesses W1 or W3.
- Everything else is as STEAM-1 2.7: the same place, the same Stop waiting, and the Play pill reads `Starting…`.

### 4.5 What is not designed (and why)
- "Bring the game window forward": P-05 C was not chosen. No command exists for it, and it would be a separate item if wanted (P-09 a).
- A Stop row in the open game's menu: not added. It would be a second Stop in the view (P-09 b = no, decided 2026-12-23).

## 5. Where it shows (mockup sheets)

| Id | Place (mockup) | Locked look |
|---|---|---|
| C1 | Library grid (`library.png`, `while-playing-b-library.png`) | Every cover except the selected one and the open game's: the cover box at 60 % opacity, with a 150 ms fade (none under reduced motion). Titles stay at full `--text`; no icon. The open game's cover: full brightness plus a "Playing" badge: <ul><li>a dot plus the word, bottom-left of the cover, 6 px from the edges;</li><li>11 px / 600 text in `--text` on `rgba(9,11,16,.85)`;</li><li>a 1 px `--accent` border.</li></ul>The selected cover keeps the existing 2 px `--accent` selection ring and full brightness. (Dim: P-07 = A, decided 2026-12-23) |
| C2 | Library list (`list.png`) | The thumbnails of the other rows at 60 %; names and columns unchanged. The open game's row has the same badge after its name; when the two do not fit on one line, the badge (and the star after it) goes to a second line under the name, and the row keeps its height. The round row Play button (shown on hover or select) is not drawn for any row while locked (`visibility: hidden`; the rule `.rplay.off` already exists) |
| C3 | Details panel (`library.png`, `while-playing-b-library.png`, right) | The big button is case (a-Library), (b) or (c). Save slot buttons: `aria-disabled`, 55 % opacity (the existing `.btn:disabled` value), and the "Continue from a save" label stays. The reason is not repeated, because the button under them carries it; each slot has a `title` with the reason |
| C4 | Continue card (`list.png`) | "Resume" follows the same cases in the card's own button (the open game: `Playing`, inert); "Details" stays enabled |
| C5 | Home (`home.png` for (a), (b) and (c), re-rendered 2026-12-23 to 4.4: case (a) "Stop game", the banner without a button; `while-playing-b.png`, `while-playing-b-other.png`, `while-playing-b-confirm.png` for the open game) | Tiles unchanged: they are already at 78 % brightness, and a second dim would be noise. Only the pill changes (section 4). The banner is the reason line, in the open band above Play. **Since 2026-12-23 it has no button on Home** (4.4) |
| C6 | Game menu (`menu.png`) | see section 6 |
| C7 | PC wizard (`menu.png`, right) | The wizard stays usable. "Play now" on the result step is disabled at 45 % (the existing disabled style). The footer's existing `.why` slot shows `<title> is open` (12 px, `--faint`, which is 4.45:1: the known gap in UI.md, not a new one). The install steps themselves are not changed by me; see section 10 |
| C8 | Welcome "Try the demo" and native games | The same button rule (case b); `title` = the reason |

## 6. The game menu (Library right-click and Home "...", shared `gameMenu.js`)
- A single muted note row directly under the menu title: `<open title> is open` (12 px, `--muted`, not focusable, not a `menuitem`, `role="presentation"`). This is the only new element type: a `{ note }` item in `ContextMenu.svelte`. It is needed because tooltips do not exist on a pad, and the reason would otherwise repeat on three rows. A long title wraps and is not cut: cut, it would lose "is open".
- `Play`, `Play from the start` and `Continue from slot N` are `disabled`, with the existing look: text `--faint`, no hover fill, and the arrow keys skip them. Labels do not change. The existing "Play (unavailable)" is for a game that cannot run at all, which is a different cause.
- Everything else is enabled. "Retry Windows components" keeps its existing disabled rule (BASE-RETRY).
- The open game's own menu: the same, with the note `This game is open`. It gets no Stop row (4.5).

## 7. Strings (English, exact)
| # | Where | String |
|---|---|---|
| S1 | locked button, case (b), menu note | `<title> is open` |
| S2 | the open game's button in the Library (case a-Library); badge | `Playing` |
| S3 | toast when another game's locked Play is pressed in the Library or the menu (info, not error, not shown again while an identical one is on screen; D3 = A, decided 2026-12-23) | `<title> is open. Close it to play another game.` |
| S4 | button, case (c), quick | `Starting…` (existing) |
| S5 | button, case (c), first-time setup of a Windows game | `Setting up…` |
| S6 | other games' button, and the menu note, while one is starting | `Starting <title>…` |
| S7 | the lost race (the backend still says a game is open, and the UI did not know the title) | `A game is already open. Close it to play another one.` (info toast). It replaces the raw `toast(String(e), 'error')` for that error only; the UI then sets the lock state if it can |
| S8 | game menu note, the open game's own menu | `This game is open` |
| S9 | wizard footer reason | `<title> is open` |
| S10 | badge on the open game's cover or row | `Playing` |
| S11 | `title` (tooltip) of a locked button, slot or tile Play | the same text as S1 |
| S12 | the open game's Home pill; the confirm button of the Stop dialog | `Stop game` |
| S13 | Stop dialog title | `Stop {title}?` |
| S14 | Stop dialog message | `The game closes at once. Anything it has not saved is lost.` |
| S15 | Stop dialog note, Steam games only | `Steam stays open.` |
| S16 | Stop dialog cancel (default focus) | `Keep playing` |
| S17 | banner second line, every game | `⌘⌥Q stops it from anywhere` (macOS) / `Ctrl+Alt+Q stops it from anywhere` (other systems) |
| S18 | accessible name of the Home Stop pill | `Stop {title}` |
| S19 | the demo's title wherever a title is shown (4.6) | `Demo` |
| S20 | the toast in place of S3 while the other game is only starting; same places, kind and "not twice at once" as S3 | `<title> is still starting. Only one game can be open.` |

**S20 (2026-12-29).** `Starting <title>…` (S6) is a button's text: as the answer to a press on game B it reads as if A had just been started, and gives no reason. S20 names no action, because there is none for every game: "close it" is not possible yet, and cancelling a start is not in this item (P-04 A). The person can go on browsing and wait until the game opens (then Stop) or does not start (then Play works again). Only a Steam game's start can be given up, with `Stop waiting` on its card, which is on the screen already. A long title wraps in the Library toast, uncut. On Home the toast is one line with an ellipsis at its end (existing); the reason may be cut there, and the whole text is in its `title`.

Titles longer than the room end in an ellipsis; the full text is in `title` and `aria-label`.

## 8. Gamepad, keyboard, pointer
- **Gamepad: locked items stay focusable, and the shelf is not skipped.** Only starting a game is inert. Skipping tiles would make the shelf jump, make most of the library unreachable (everything except the open game is locked), and break the memory-of-last-tile rule.
  - On Home, A on another game's tile or its pill moves the focus to the open game's tile (4.2). A on the open game's tile moves the focus to its pill. A on the pill opens the confirm.
  - B closes the confirm (= Keep playing); otherwise B is unchanged. X / the menu button opens the "..." menu as usual.
- **Keyboard:** Enter on a selected cover or row, a double click, and any shortcut that starts a game all go through `play()`.
  - For another game: the guard runs, S3 shows (S20 while that game is only starting), and nothing starts.
  - For the open game: the guard runs silently. No call, no toast, no T14b (F-2).
  - Tab reaches the locked Library button, which uses `aria-disabled`, not `disabled`, so keyboard and screen-reader users can land on it and read the reason.
  - The Home pill never has `disabled`, in any case. This replaces the 2026-12-15 text "the Home pill keeps `disabled`", which contradicted the pad rule.
- **Pointer:**
  - Hover on a locked button: cursor `not-allowed`, border `--faint` in the Library, no change on Home; no hover fill, no press scale.
  - Hover on the Home Stop pill: cursor `pointer`, the pill's existing hover (no colour change to amber).
  - Hover on a dimmed cover: the existing hover (lift 2 px, border to the system colour) still works; Play is not offered.
- Selecting, browsing, favourites, rename and cover keep working (backlog criterion 3).
- Focus ring: unchanged. In the Library, 2 px `--accent` with a 2 px gap. On Home, Home's ring rules (`--gap` + `--ring` in `--accent`, scale 1.04), the same on the Stop pill as on the Play pill.

## 9. Motion and time
- Dim, badge and label changes: opacity only, 150 ms; none under reduced motion. The pill's label swap (`Resume` to `Stop game` and back) is not animated at all.
- **The first 300 ms are invisible.** The lock applies at once: the controls are inert from the press. But the dimming of covers appears only if the start has not finished after 300 ms, so a console game that starts in under a second does not flash the whole grid. The pill label changes at once, because it is the answer to the press.
- Unlock: everything at once on `game-exited` (also a crash, a Stop or the stop keys), with the same 150 ms fade back. The labels are back within 250 ms.
- The Stop dialog keeps its existing 150 ms fade, and its existing reduced-motion behaviour.
- The lost race: no state change besides the toast. If the Engineer can derive the open title, the UI locks as in case (b).

## 10. Open points, not verified
**Stakeholder decisions for this item** (from `docs/06-governance/PENDING-DECISIONS.md`). All decided 2026-12-23 as recommended, in the stakeholder's words: "theo khuyến nghị, duyệt hết 8 câu PLAY-LOCK-01" ([CD-036](../../06-governance/decisions/CD-036.md)):

| Row | Question | Recommendation | Decision |
|---|---|---|---|
| P-01 | Other games while one is open: visible and inert, or hidden | A, visible and inert (BA). This is the same question as P-07 at the requirement level | Decided 2026-12-23: A |
| P-02 | Do native games and the demo count as "a game is open" (lock, banner, Stop) | A, yes to both (BA), so the Stop pill on Home works for every game kind | Decided 2026-12-23: A |
| P-03 | Does a Windows setup that starts no game lock Play | A, no; they keep their own busy answer (BA) | Decided 2026-12-23: A |
| P-04 | Cancel a game that is only starting | A, not in this item; keep the lock until the start ends (BA) | Decided 2026-12-23: A |
| P-06 | The page loses "a game is open" after a reload | A, add `playing` to `Overview` (TA). Without it, the Stop pill cannot appear after a reload | Decided 2026-12-23: A (makes the item level 2) |
| P-07 (D1) | Look of the other games | A, dim to 60 % (B is the fallback) | Decided 2026-12-23: A |
| P-08 (D2, D3, D4) | Lock from the press; a press on a locked Play in the Library; the label | D2 A, D3 A (the Library and menu only; Home is settled by D0), D4 A | Decided 2026-12-23: D2 A, D3 A, D4 A |
| P-09 | (a) a "Show game window" command; (b) Stop in the open game's menu; (c) installers refused while a game runs | (a) a separate item, not now (P-05 C was not chosen). (b) No: it would be a second Stop in the view. (c) The TA checks the code first | Decided 2026-12-23: (a) separate item, not now; (b) no; (c) the TA checks the code first |

**Requirement alignment (for the BA, not changed by me):**
- `play-lock.md` REQ-LOCK-11 and scenario 15 say the open game's button "reads Playing and does nothing (or what Q-06 says)". Q-06 is now answered "offer Stop" on Home.
- The BA records the answer and the confirm in the requirement, and adds a scenario for the Library "Playing" button.
- REQ-LOCK-05 (Stop never locked) is met: on Home the pill is the Stop, off Home the banner's.

**Not verified:**
- Not rendered from the real app and not measured; the mockups are hand-written.
- Contrast values are computed from token hexes on paper:
  - `--bad` `#ff7a7a` on `#131724`: about 7.1:1;
  - `--text` on `#131724`: about 15:1;
  - `--text-2` on `#131724`: about 10.9:1;
  - the `--faint` hint text is 4.45:1 (an existing gap).
- Not checked: whether `run_pc_installer`, "Run the disc's installer" and the wizard's install step are refused by the backend while a game runs (P-09 c).
- Not checked: `app.playing` after a page reload (P-06). If it is lost, the lock and the Stop pill cannot show, and S7 is the only answer.
- While it runs, the game's window is in front of the app, so the person sees the lock mostly when switching back.
- Gamepad and screen-reader behaviour not tried on a device.
- The Home "..." menu was not mocked; it is the same list as `menu.png` in Home's larger rows.
- 4.2, when the open game is not on the current shelf: closed by design 2026-12-23 (the shelf widens to the first of Games / no search / System All that holds the game; checks WP-R1 to WP-R10). No new mockup sheet: every element of the end state is an existing state (sheet `b`, `while-playing-b.png`, plus the top bar's existing tab, search and System looks). Not mocked as a sequence and not tried on the real app.

**Design status:** no design point is open. The spec/design difference below was settled on 2026-12-23: the stakeholder chose Q-07 = A (4.2's shelf widening stands) and approved the spec and this screen spec (CD-036 addendum); play-lock.md REQ-LOCK-01 is aligned. Kept for the record:
- `play-lock.md` (BA, being updated on 2026-12-23) REQ-LOCK-01's Home scenario says "If A is not on the current shelf, nothing visible happens (see Q-07)". Its Q-07 recommends accepting that, and says a shelf switch "would be a new design and needs the user's choice".
- 4.2 now widens the shelf. I read CD-036 D3 ("Home moves the focus to the open game") as covering this: the rule only says how the focus reaches the game when a filter hides it. It adds no control, no setting and no new state.
- The PM decides: either the BA aligns REQ-LOCK-01 and Q-07 to 4.2 (my recommendation), or the PM asks the user. If the user prefers "nothing visible", 4.2's last bullet goes back to the 2026-12-15 text, WP-R1 to WP-R4, R6, R7 and R10 are dropped, and WP-R8 applies to every off-shelf case.

## 11. Measurable criteria (Tester; dark only)
"Locked" means `app.playing` is set. "Open game" means the game whose key equals `app.playingPath`.
- Viewport: 1280 x 800 unless said. Home `--u` = 0.7 at that size; at other sizes, scale the u values with `--home-u`.
- Run 11.2 on Home and in the Library:
  - with the sidebar expanded and as a rail;
  - at 1280x800, 1000x640 and 720x800 (Home also at 1920x1080);
  - for a libretro game, a Windows game and a Steam game (mock).

### 11.1 The locked look (2026-12-15, amended 2026-12-23)
| ID | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| VW-PL-1 | grid: a cover of a non-selected, non-open game | `opacity` of `.cover` after 300 ms of the lock | 0.6 | +/- 0.02 |
| VW-PL-2 | grid: the selected cover; the open game's cover | `opacity`; selection ring | 1; the selected cover keeps its 2 px `--accent` ring | exact |
| VW-PL-3 | grid: titles of dimmed covers | computed colour | `--text` `#e8eaf0` | exact |
| VW-PL-4 | grid: lock icons | count of `.lock` added by this item | 0 | exact |
| VW-PL-5 | the "Playing" badge | where it is; text; box | only on the open game; text `Playing`; left 6 px and bottom 6 px inside its cover; contains a 7 x 7 px round dot in `--accent`; 1 px `--accent` border | +/- 1 px |
| VW-PL-6 | the badge | contrast of its text over its fill | at least 4.5:1 | computed |
| VW-PL-7 | list rows | `.rplay` of every row while locked | not visible (`visibility: hidden`) | exact |
| VW-PL-7b | list, the open game's row, details panel open, at 1280x800 and 1000x640 | the name's `scrollWidth - clientWidth` for a name that fits the column without the badge ("Sample Shooter"); row height | 0; the same as the other rows | 0; +/- 1 px |
| VW-PL-8 | details Play button, case (b) | text; `aria-disabled`; icon | `<title> is open`; `true`; a 14 px lock icon before the text | exact; +/- 1 px |
| VW-PL-9 | details Play button, case (a-Library) | text; dot | `Playing`; 8 x 8 px dot in `--accent`; 1 px `--accent` border | exact; +/- 1 px |
| VW-PL-10 | details Play button, any locked case | box | the same width as the unlocked button (full panel width); 34 px high | +/- 1 px |
| VW-PL-11 (amended) | Library locked button of **another** game, case (b) or (c) | click, Enter, double click | `launchGame` not called; one toast, S3 in case (b), S20 in case (c); a second press during the toast's life adds no second toast. (The open game's own button: WP-8. Home: WP-B12) | exact |
| VW-PL-12 | locked Library button | reachable by Tab; `disabled` attribute | focusable; the attribute is absent and `aria-disabled=true` is present | exact |
| VW-PL-13 | locked button hover (Library) | cursor; border colour; fill | `not-allowed`; `--faint` `#737b94`; fill unchanged | exact |
| VW-PL-14 | locked button pressed (mouse down) | transform; filter | none; none | exact |
| VW-PL-15 | locked button focus (keyboard, Library) | outline | 2 px `--accent`, offset 2 px | +/- 1 px |
| VW-PL-16 | save slot buttons while locked | `aria-disabled`; opacity; `title` | true; 0.55; the S1 text | +/- 0.02 |
| VW-PL-17 | Home pill, case (b) | text; icon; fill; outline; height; min width | `<title> is open`; lock icon 28u (19.6 px); `#131724`; 1.5 px at 30 % `--text`; 72u (50.4 px); 280u (196 px) | +/- 1 px |
| VW-PL-18 | Home pill, any case | max width; text overflow | the smaller of 600u (420 px) and the room that leaves "…" left of the info panel (`--home-slot` - 88u); a long title ends in an ellipsis, and `scrollWidth - clientWidth` of the pill is 0 | +/- 1 px; 0 |
| VW-PL-19 (amended) | Home pill, the open game | look | as WP-B1 (replaces the 2026-12-15 "Playing" pill on Home) | as WP-B1 |
| VW-PL-20 | Home pill, case (c) | text; fill | `Starting…` or `Setting up…`; accent 42 % over `#131724` (the existing `starting` look); no `animation` | exact |
| VW-PL-21 (amended) | Home pill and Library Play buttons | label while a game is open or being launched | never `Play Game` or `Resume` | exact |
| VW-PL-22 | Home "..." button while locked | `disabled`; opens the menu; box | false; opens; 72u (50.4 px) round, the same box as unlocked | +/- 1 px |
| VW-PL-23 (amended) | Home: everything else | tile boxes; banner left and bottom; pill left and bottom | unchanged versus unlocked: pill left 5vw, bottom as UI-09 V33; banner left and bottom unchanged. The banner's width shrinks by its removed button (WP-B4); only the pill's label and width change | +/- 1 px |
| VW-PL-24 | Home: banner and pill | gap from the banner's bottom to the pill's top | at least 8 px (any overlap is a defect to report) | measured |
| VW-PL-25 | game menu | rows while locked | the Play rows that the menu has are disabled, and no other row because of the lock (`Play`, `Play from the start`, `Continue from slot N`); colour `--faint`; no hover fill; the arrow keys skip them | exact |
| VW-PL-26 | game menu | note row | directly after the title row; text S1 (S8 in the open game's own menu); 12 px; colour `--muted`; not a `menuitem`; not focusable; present only while locked; a long title wraps, the whole text is visible | exact; +/- 1 px |
| VW-PL-27 | game menu | other rows | enabled (Select, favourite, cover, remove); no `Stop` row in any menu | exact |
| VW-PL-28 | game menu note | padding; menu width | its own padding 4 / 10 / 6 px in the Library, 4u / 12u / 10u on Home; no change to the menu's width | +/- 1 px |
| VW-PL-29 | wizard result step | "Play now" and the footer | "Play now" disabled at opacity 0.45; `.why` shows S9; `Close` enabled | +/- 0.02 |
| VW-PL-30 | unlock | after `game-exited` | every locked rule above is gone at once: opacity back to 1 within 150 ms; labels back to `Play` / `Resume`; no toast | 150 ms +/- 50 |
| VW-PL-31 | the 300 ms rule | a start that resolves in under 300 ms | no cover is ever below opacity 1 during it; the pill changed its label at once | exact |
| VW-PL-32 | reduced motion | opacity changes | no transition on covers, badge or pill | exact |
| VW-PL-33 | lost race (a fake `launchGame` rejecting with the backend text) | toast | exactly S7, kind info; no raw backend text, no `PC_BUSY` text; not an error toast | exact |
| VW-PL-34 | any locked text over its fill | contrast | at least 4.5:1 | computed |
| VW-PL-35 | colour not alone | each state (a-Home, a-Library, b, c, dimmed, badge) | has a text change plus a shape (square, dot, lock icon), or a dim plus text; none is only a colour | exact |
| VW-PL-36 | narrow window, 720 px | locked Library button; banner | no horizontal scroll; text ellipsis; banner and details unchanged | 0 |
| VW-PL-37 (amended) | gamepad on Home | A on another game's tile; D-pad over the tiles | the focus moves to the open game's tile (WP-B12), with no toast; the focus keeps moving over every tile (none skipped) | exact |
| VW-PL-38 | light theme | not applicable (the app has only dark) | n/a | n/a |

### 11.2 The open game's own Play, Stop and the banner (2026-12-23, D0 = B, F-2, F-3)
**Every game kind (WP-1 to WP-9; WP-1 to WP-3 are F-3)**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-1 | banner second line (`.banner small`), every game kind | text | `⌘⌥Q stops it from anywhere` (macOS) / `Ctrl+Alt+Q stops it from anywhere` (others) | exact |
| WP-2 | the banner's text and every `title` in it | contains "Dock" or "wine" (case-insensitive) | no | exact |
| WP-3 | banner second line | `scrollWidth - clientWidth` (not cut) at every size of 11, Home and Library | 0 | +1 px |
| WP-4 | Home pill of the open game | computed `background-color` | `rgb(19, 23, 36)` (`--surface-2`), never `rgb(255, 179, 71)` | exact |
| WP-5 | Home pill | box at rest | height 50.4 px (72u); left 64 px (5vw); gap from its bottom to the window bottom 79.2 px (5vh + 56u). The same values before Play, while the game is open, and after `game-exited` | +/- 1 px each |
| WP-6 | Home pill | `disabled` attribute, while its game or another game is open | absent (case b uses `aria-disabled`; case a-Home has neither); pad Down from the shelf focuses it | exact |
| WP-7 | Home pill label | contrast of its text to its fill | at least 4.5:1 (expected about 15:1, `#e8eaf0` on `#131724`) | not below 4.5 |
| WP-8 | the open game's own Library controls (details button, Continue card button, menu Play rows) and its Home tile, pressed by click, Enter, A or double click | backend calls (`launchGame`, `play_steam_game`, `stopGame`); toasts; dialogs | 0 calls; no toast (no T14b, no raw error, no S3); no dialog | exact |
| WP-9 | every control of WP-8 and the Home pill, after `game-exited` (end, crash, Stop, ⌘⌥Q) | label; fill; state | `Play Game` or `Resume` (the existing rule), amber, enabled, within 250 ms, no reload | exact label; 250 ms max |

**Home Stop and the confirm (WP-B1 to WP-B14)**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-B1 | Home pill, open game | text; leading square; outline | `Stop game`; a square of 20u (14 px) with a 4u (2.8 px) corner radius, fill `--bad` `#ff7a7a`; outline 2 px `--bad` | exact; +/- 1 px |
| WP-B2 | Home pill outline | contrast of `--bad` to the pill fill `#131724` | at least 3:1 (about 7.1:1) | not below 3 |
| WP-B3 | Home pill, pad or keyboard focus | focus ring; scale | the existing ring (`--gap` + `--ring`, `--accent`); scale 1.04 | as the Play pill today, +/- 1 px; +/- 0.01 |
| WP-B4 | Playing banner on Home | buttons in it | 0 (except an open game with no Home tile: WP-D1, WP-D2) | exact |
| WP-B4b | Playing banner on Home, without a button | padding left; right | 24u; 24u (16.8 px) | +/- 1 px |
| WP-B5 | Playing banner off Home (Library, Settings, …) | buttons; a press | 1 (`Stop`, unchanged); a press calls `stopGame` once, with no dialog | exact |
| WP-B6 | any one view | visible buttons named `Stop` or `Stop game` (the dialog excluded) | at most 1 on Home; exactly 1 off Home | exact |
| WP-B7 | a press on the Home Stop pill (click, Enter, A) | dialog | the existing `ConfirmDialog`, danger tone; icon not the trash glyph (the warning glyph); title S13; message S14; note S15 **only** for a Steam game; buttons `Keep playing` (left) and `Stop game` (right) | exact |
| WP-B8 | that dialog | focus at open; Esc; pad B; a click on the scrim | the focus is on `Keep playing`. Esc, pad B and a scrim click each close the dialog with 0 `stopGame` calls; the game stays open and the focus is back on the pill | exact |
| WP-B9 | that dialog, `Stop game` | `stopGame` calls; after `game-exited` | 1; WP-9 holds, and the focus is on the Home pill | exact |
| WP-B10 | ⌘⌥Q (Ctrl+Alt+Q) while a game is open, any view | dialog | none (it stops at once, as today) | exact |
| WP-B11 | Home, another game focused | pill | as VW-PL-17 (`{open title} is open`, lock icon 28u, the `blocked` look, title ellipsised at 520u / 364 px max) | exact; +/- 1 px |
| WP-B12 | a press on that locked pill, or A / Enter / double click on that game's tile | focus; calls; toasts | `document.activeElement` is the open game's tile, scrolled into view (its box fully inside the shelf's visible area); its pill then reads `Stop game`; 0 backend calls; 0 toasts | exact |
| WP-B13 | Library details button and Continue card button of the open game | text; `aria-disabled`; `disabled` | `Playing` (as VW-PL-9); `true`; absent | exact |
| WP-B14 | reduced motion on | the label swap; the dialog | no animation of the pill (`transition` and `animation` none on the label change); the dialog keeps its existing reduced-motion behaviour | exact |

**Home: the open game is not on the current shelf (WP-R1 to WP-R10, 4.2; added 2026-12-23)**

"The press" is any of: a click, Enter or pad A on another game's locked pill; A, Enter or a double click on another game's tile. "Tab", "search" and "system" are what the top bar shows (the tab with `aria-selected="true"`, the search input's value, the System pill's text). Run each row with a libretro game and a Steam game (mock) as the open game, at 1280x800 and 1920x1080.

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-R1 | Home on **Favorites**, the open game not a favourite, no search, System All; the press | tab; `document.activeElement`; pill text | tab `Games`; the open game's tile, its box fully inside the shelf's visible area; the pill reads `Stop game` | exact |
| WP-R2 | Home on **Games**, a search text that does not match the open game; the press | search; tab; system | search value `""` (the search closed as by its own clear); tab still `Games`; system unchanged; focus as WP-R1 | exact |
| WP-R3 | Home on **Favorites**, a search text that matches the open game's title, the game not a favourite; the press | tab; search | tab `Games`; the search value unchanged (character for character); focus as WP-R1 | exact |
| WP-R4 | Home with **System** set to a system that is not the open game's, any tab, any search; the press | system; tab; search | the System pill reads `System: All`; tab `Games`; search `""`; focus as WP-R1 | exact |
| WP-R5 | Home where the current shelf already lists the open game (any tab, search, system); the press | tab; search; system | all three unchanged; focus as WP-R1 (the WP-B12 case) | exact |
| WP-R6 | any of WP-R1 to WP-R4 | number of changes per press | `home.tab`, the search text and the system each change at most once; no frame shows a list other than the start list and the target list (screen frames every 16 ms over 400 ms) | exact |
| WP-R7 | after WP-R1, the person chooses the tab they came from in the top bar | focused tile | the tile that was focused on that tab before the press (same game key) | exact |
| WP-R8 | the open game on no Home shelf (its system turned off, or not a library game); the press | focus; tab; search; system; toasts; backend calls | focus, tab, search and system unchanged; exactly 1 S3 toast, kind info, and none added by a second press while it is on screen; 0 calls to `launchGame`, `play_steam_game`, `stopGame` | exact |
| WP-R9 | any of WP-R1 to WP-R4, with WP-R8 | backend calls; toasts | 0 backend calls; 0 toasts (WP-R8 excepted) | exact |
| WP-R10 | any of WP-R1 to WP-R4 | layout and time | the tile is in view and focused within 250 ms of the press (the existing 220 ms shelf slide); under reduced motion the move is instant (no `transition` or `animation` on the shelf); a pad Down sent 50 ms after the press reaches the `Stop game` pill (input never queued or dropped); the pill keeps WP-5 (left 64 px, bottom gap 79.2 px at 1280x800); the top bar's tab boxes keep their position and size | 250 ms max; exact; +/- 1 px |

**No Home tile, and the reload (WP-D1 to WP-D6, WP-W1 to WP-W5; 4.6, TA R1 and R4; added 2026-12-23)**

The reload is the mock route `#playing=<key>` or `#playing=starting-<key>` (tech design 2.4), or a real page reload. The demo has key `null`.

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-D1 | Home, the demo open | buttons in the Playing banner; their label; a press | 1; `Stop`; `stopGame` called once, no dialog | exact |
| WP-D2 | Home, a library game open whose system is turned off (on no Home shelf) | buttons in the banner | 1 (`Stop`), as WP-D1 | exact |
| WP-D3 | Home, an open game that has a tile on any Home shelf, including one not on the current shelf | buttons in the banner | 0 (WP-B4 holds) | exact |
| WP-D4 | Home, WP-D1 and WP-D2 | visible `Stop` or `Stop game` controls (dialogs excluded); `Stop game` pill | exactly 1; none on any pill | exact |
| WP-D5 | the banner's Stop on Home (WP-D1) | box; reach | height and width equal the banner button in the real `home:keys` shot at bffab5c (before its removal); the banner's right edge at least 5vw from the window's right edge and no overlap with the info panel (WP-N2); reached by Tab; not reached by any pad direction from the shelf, Play or "…" | +/- 1 px; exact |
| WP-D6 | the demo, after a Play press and after a reload, in every view | the banner's first line; S1 label; S3 toast; menu note | `Playing Demo`; `Demo is open`; `Demo is open. Close it to play another game.`; `Demo is open`. No text node anywhere equals or starts with lowercase `demo` | exact |
| WP-D7 | Home, WP-D1 or WP-D2, while a toast is on screen, at 1280x800, 1000x640 and 1920x1080 | banner `opacity`; gap from the toast's bottom to the banner's top; a click in the middle of `Stop`; toast against the title block and the info panel | 1; 12u (8.4 px at u 0.7); reaches `Stop`; no overlap | exact; +/- 1 px |
| WP-D8 | Home, an open game with a Home tile, while a toast is on screen | banner `opacity`; toast place | 0; the banner's place, as before | exact |
| WP-W1 | a reload during a Steam wait (`#playing=starting-steam:<appid>`) | the wait card | in the DOM within 100 ms after the first overview is applied (no 1 s delay) | +100 ms |
| WP-W2 | that card before any new `pc-preparing` line | title; body; buttons | `Waiting for Steam…`; the W2b body (STEAM-1 section 7); `Open Steam` · `Stop waiting` | exact |
| WP-W3 | that card when the next line L1 / L2 / L3 arrives | state | W1 / W2 / W3 (VST-62c) | exact |
| WP-W4 | the restored card | place; text; Play pill | as VST-34 (off Home) and VST-42 (Home); contains no duration or countdown (no digits other than those in `{title}`); the Home pill reads `Starting…` | +/- 1 px; exact |
| WP-W5 | `Stop waiting` on the restored card | `stopGame` calls; card; lock | 1; removed at once; every Play is unlocked within 6 s (the next 5 s refresh plus its answer) | exact; 6 s max |

**F-2 (folded in from STEAM-1 2.8)**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| VST-62h | a Play press on the **open Steam game** from any Library entry (tile double click or Enter, the details button, the Continue card, a menu Play row) and from its Home tile | `play_steam_game` calls; toasts; message cards | 0; none (never T14b, never a raw error); none | exact |

**The banner note (F-3), in addition to WP-1 to WP-3**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-N1 | banner second line, Home, at 1280x800 and 1920x1080 | lines | 1 (box height = one line height of the `small` style) | +/- 1 px |
| WP-N2 | banner on Home | right edge to the window's right edge | at least 5vw (safe margin); it never overlaps the info panel | +/- 1 px |
| WP-N3 | banner second line | font size; colour | unchanged from today (Home 20u, `--text-2`; Library 11 px, the existing `small` colour); contrast at least 4.5:1 to the banner's fill | +/- 0.5 px; computed |

Light theme: not applicable (dark only). States of the sidebar (expanded, rail) and narrow (720 px) are in the run list above; hover: VW-PL-13 and section 8.

## 12. Screenshot review (before/after)
**2026-12-15:** no real screenshots were taken, because nothing was built. When the build exists, the Tester takes `real/` shots of library, list, home, menu and states, and the Designer records here what differs from `mockup/`. Known mockup shortcuts:
- the Home hero and the tiles are plain gradients;
- the Home "..." menu is not drawn;
- the badge font is not Inter-exact.

**2026-12-23 (from the review of that day; real shots of the STEAM-1 slice 3 worktree at bffab5c, mock backend, 1280x800):**

| Picture | What differs from the decided mockup |
|---|---|
| real `home:keys` (a libretro game open) | The pill is the amber `Resume`; `while-playing-b.png` shows the dark `Stop game`. The banner still has its Stop button and the Dock clause. The banner is hidden under the "Started" toast for a few seconds (the designed V104 to V106 behaviour, not a defect) |
| real `library:steam-open:playing` | The Continue card's `Resume` is amber and enabled, and the menu's `Play` row is enabled for the open game. `while-playing-b-library.png` and section 4: `Playing`, inert; menu Play rows disabled. Uninstall in Steam… is already disabled (as specced) |
| `mockup/while-playing-b-confirm.png` versus the real `ConfirmDialog` | The mockup's box is left-aligned and 440 px wide. The real component is centred, 400 px, and has an icon. The component's look wins; WP-B7 measures the texts, the icon and the button order, not the mockup's box |
| `mockup/while-playing-before.png` | It reproduces the stakeholder's report for comparison; it is not a real screenshot |

When the item is built, the Tester takes `real/` shots for `while-playing-b`, `b-other`, `b-confirm` and `b-library` at 1280x800, and I add a row each here.
