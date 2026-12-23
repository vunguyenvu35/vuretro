Role: designer

---
id: REVIEW-PLAY-WHILE-PLAYING-2026-12-23
status: answered 2026-12-23 (option B, with F-2 and F-3 folded into PLAY-LOCK-01; recorded in docs/03-design/PLAY-LOCK-01/screen-spec.md section 3 D0)
date: 2026-12-23
author-role: designer
sources: >
  stakeholder feedback 2026-12-23 on the STEAM-1 slice 3 app ("Có game đang chạy nút play vẫn sáng hoặc chuyển thành stop game đang play theo kiểu force"; the Dock showed Pentasma's own icon, not "wine");
  docs/03-design/PLAY-LOCK-01/screen-spec.md (draft, section 4 case (a), sections 3 and 9); docs/01-business-analysis/spec/play-lock.md (status review; REQ-LOCK-05, REQ-LOCK-11, Q-02, Q-06);
  docs/06-governance/PENDING-DECISIONS.md (P-02, P-05, P-07, P-08, P-09: not answered in any file I read);
  docs/03-design/STEAM-1/screen-spec.md (1, 2.6, 2.7, 2.8 busy routing, T14b); docs/03-design/STEAM-1/tech-design.md 6 (Stop of a Steam game: SIGTERM, SIGKILL after 3 s, the game's PIDs only, no `wineserver -k`, Steam keeps running);
  docs/03-design/PC-QUICKEXIT-1/screen-spec.md (the Home banner slot); docs/03-design/UI-LAUNCHCARD/screen-spec.md line 91 and backlog UI-PLAYBANNER-CUT (the cut note line); docs/03-design/UI-PCART/tech-design.md (the app rewrites a Windows game's exe icon for the Dock);
  code read (not changed) in the worktree .claude/worktrees/eng-steam3 at bffab5c: ui/src/components/PlayingBanner.svelte, home/Actions.svelte, Home.svelte (139, 175, 253), Library.svelte, ui/src/lib/homeInfo.js (playAction), store.svelte.js (play 529-540), steamPlay.js (busyToast, 158, steamOpened 167-171);
  real screenshots (mock backend, built ui/dist of the worktree): `node scripts/ui-shots.mjs library:steam-open:playing home:keys` at 1280x800.
  No reference product was used.
links: PLAY-LOCK-01 and STEAM-1 (docs/04-wbs/backlog.md); mockup docs/03-design/PLAY-LOCK-01/mockup-while-playing.html and mockup/while-playing-{before,a,b,b-other,b-confirm,c}.png
---

# Review: the Play button while a game is open (and the Dock note)

## 1. What the stakeholder saw, and what the files say

**What the build does (code reading at bffab5c, plus two mock-backend screenshots; the real Pentasma run was the stakeholder's):**
- Home: `playAction()` (`homeInfo.js` 71) has no "open" case, so the pill of the open game stays the amber "Play Game" / "Resume". A press is silently ignored (`Home.svelte` 253, R75). Screenshot `home:keys` after Play shows an amber "Resume" for the game that is running.
- Library: the details Play button, the Continue card "Resume" and the menu "Play" row of the open game stay enabled (screenshot `library:steam-open:playing`: "Resume" amber, menu "Play" enabled). A press goes to the backend. For a Steam game the backend answers `busy`. The page then routes it to **T14b** "Another game is open or starting. Close it, then play {title}." That wording is wrong when the open game is the pressed game itself (`steamPlay.js` 158: `otherOpen = !!state.playing`). For other games the press shows the raw backend error (PLAY-LOCK-01 backlog row). I found this by reading the code and did not run it.
- Stop exists in only two places: the Playing banner's button and the ⌘⌥Q keys. On Home the banner has no `data-zone`, so a gamepad cannot reach Stop on Home (`Home.svelte` 175 builds its pad stops from `[data-zone]`).
- Banner note: `Runs in wine (the Dock shows “wine”). ⌘⌥Q stops it from anywhere`. It appears for every Windows game, Steam games included (`store.svelte.js` 540, `steamPlay.js` 170). It is cut with an ellipsis on Home (backlog UI-PLAYBANNER-CUT, New).

**What the specs say:**
- STEAM-1 hands the lock to PLAY-LOCK-01 (1: "the one-game lock, Stop"; 2.6: "Locked by another open game (PLAY-LOCK-01)"). STEAM-1 never specced the open game's own Play button, so **the STEAM-1 build matches STEAM-1**.
- The stakeholder already asked for this on 2026-12-15: "when a game is running this button must show a Playing state" (play-lock.md REQ-LOCK-11). PLAY-LOCK-01 specs it as case (a): `Playing`, dark, inert, with Stop left on the banner. That item is **Selected**, but its spec is still **draft** and is not built. Its open decisions P-05 (does pressing "Playing" do anything: A inert / B bring the window forward / C offer Stop), P-07, P-08 and P-09 have had no answer since 2026-12-15.

**Verdict:**
- This is **not a new request and not a STEAM-1 defect**. It is the unbuilt, Selected PLAY-LOCK-01. Today's message answers part of P-05: the pill must not look active, so it should be either inert "Playing" (P-05 A) or "Stop" (P-05 C).
- One real gap that is mine, in STEAM-1 2.8: the busy routing has no step for "the pressed game is the open game", so it shows T14b with the wrong meaning (finding F-2 below).

**Scope: all games, not only Steam.** The rule is about the slot that is open, whatever runs the game:
- libretro games: same button, same banner.
- Windows games started through Wine directly: same.
- Steam games: same. The only difference is that Stop leaves Steam running (already built that way: tech design 6).
- Native games and the demo do not set `app.playing` today, so they get no banner and no state (BA, play-lock.md Q-02 = P-02, still open). Whatever option is chosen applies to them only if P-02 = A.

## 2. Options for the stakeholder (Play button while its game is open)

The same rules hold in every option:
- Another game's Play shows PLAY-LOCK-01 case (b), the locked "{title} is open".
- The Play pill **keeps its place, size and focusability**. It must never get the `disabled` attribute, because Home's pad stops skip disabled elements, and the focus would fall off the action row.
- The Dock note is fixed as in section 3.

Mockups: `docs/03-design/PLAY-LOCK-01/mockup/while-playing-*.png` (hand-written HTML `mockup-while-playing.html`, approximate, 1280x800).

| | A. "Playing", inert | B. Play becomes "Stop game" on Home (recommended) | C. "Back to game" + Stop on the banner |
|---|---|---|---|
| Home pill, open game focused | `● Playing`: dark `--surface-2`, 2 px `--accent` outline, dot. `aria-disabled`, focusable, a press does nothing | `■ Stop game`: dark `--surface-2`, 2 px `--bad` outline, a square in `--bad` (never amber). A press asks first (confirm) | `Back to game`: amber (it is an action). Brings the game window forward |
| Home banner | unchanged: status + keys + **Stop** button | status + keys, **no button** (the pill is Home's one Stop) | unchanged, with Stop |
| Home, another game focused | locked `{open title} is open`; a press = PLAY-LOCK D3 toast | same locked look; a press **moves the focus to the open game's tile**, where the pill reads Stop game (Stop is 2 presses away, never 0) | as A |
| Library (details button, Continue card, menu Play rows) | `Playing`, inert; Stop = banner | as A (the banner Stop is always on screen off Home, so there is one Stop per view) | as A |
| Stop on a Steam game | the game's processes only; Steam stays open (built) | the same, plus the confirm line "Steam stays open." | the same |
| Confirm before Stop | no (unchanged) | yes, for the pill only: `Stop {title}?` / "The game closes at once. Anything it has not saved is lost." [+ "Steam stays open."] / **Keep playing** (focused) · Stop game (danger). Esc / pad B = Keep playing. ⌘⌥Q and the off-Home banner Stop do not ask (deliberate, not the default focus position) | no |
| Pad can stop the game from Home | no (banner not a pad stop) | yes, in one press + confirm | no |
| Stop controls on screen | 1 | at most 1 per view | 1 |
| Cost / risk | smallest; already specced (PLAY-LOCK-01 (a)); page-only | page-only (a confirm reuses `ConfirmDialog`). Risk: a destructive action at the default focus position, which the confirm covers | needs a **new backend command** to raise a Wine window (another wineserver for Steam), possibly a macOS permission; level 2, TA first (P-09 a) |

**Recommendation: B.**
- It is the stakeholder's own second idea ("chuyển thành stop").
- On the 10-foot Home it gives the pad and the keyboard a Stop in the primary position, which A and C do not.
- It keeps one Stop per view.
- Because a confirm protects the pill, a stray Enter or A on returning to the app cannot kill the game.
- The Library keeps "Playing" (inert) because the banner's Stop is always visible there. A second Stop beside it would be clutter.
- A is the fallback if the stakeholder finds a confirm too heavy (it is PLAY-LOCK-01 (a) as already written). C is a separate backlog item if wanted.

Whichever option is chosen, it settles P-05 and goes into PLAY-LOCK-01's screen spec (a revision of section 4 by me). The other PLAY-LOCK decisions (P-07 dim, P-08 D2-D4, P-02 native/demo) still need their answers before that item can be built.

## 3. The Dock note (all options; my wording, no stakeholder choice)

- "the Dock shows “wine”" is not reliable. The stakeholder saw Pentasma's own icon. The app also rewrites a Windows game's exe icon for the Dock (UI-PCART tech design), so other games may differ too. A line that is sometimes false is worse than no line.
- New note for every game: **`⌘⌥Q stops it from anywhere`** (`Ctrl+Alt+Q stops it from anywhere` off macOS). Drop the "Runs in …" clause. `playingNote` then has no reader, and whether to remove it is the Engineer's call.
- The shorter line fits, so the same change closes **UI-PLAYBANNER-CUT** (its wanted outcome, "the shortcut is fully visible", is met without wrapping to two lines).

## 4. Findings for the PM to route

| # | Finding | Kind | Where |
|---|---|---|---|
| F-1 | The open game's own Play looks active and pressable on Home and in the Library (all game kinds) | the unbuilt PLAY-LOCK-01 (Selected), REQ-LOCK-11; waits for P-05 (this report's options) and P-07/P-08 | PLAY-LOCK-01 |
| F-2 | Library Play / Resume / menu Play on the **open Steam game** reaches the backend, which answers `busy`, and the page shows T14b "Another game is open or starting. Close it, then play {title}.", which is wrong for the same game. By code reading (`store.svelte.js` 530, `steamPlay.js` 158); not run | defect (minor) in STEAM-1 2.8, my spec gap | STEAM-1 2.8: add step 0, "the pressed game is the open game (`app.playingPath` equals its key): no backend call, no toast" (the same rule as the 2.7 "second press on the same game"). PLAY-LOCK-01 later makes these controls inert anyway. Can go into slice 3 or be logged as New |
| F-3 | The banner's Dock clause is false for some games, and the line is cut | defect (minor), wording | the banner note of section 3; closes UI-PLAYBANNER-CUT |
| F-4 | On Home a pad cannot reach Stop at all (the banner has no `data-zone`) | observation; it is solved by B only | PLAY-LOCK-01 |

## 5. Measurable visual and behaviour criteria (for the Tester)

There is no light theme (`app.css` `color-scheme: dark`), so light-theme criteria do not apply. Home sizes are at 1280x800, u = 0.70 (the mock's value; at other sizes scale with `--home-u`). "Open game" means the game whose key equals `app.playingPath`. Run on Home and in the Library, with the sidebar expanded and as a rail, at 1280x800, 1000x640 and 720x800 (Home also 1920x1080), for a libretro game, a Windows game and a Steam game (mock).

**All options (WP-1 to WP-9)**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-1 | banner second line (`.banner small`), every game kind | text | `⌘⌥Q stops it from anywhere` (macOS) / `Ctrl+Alt+Q stops it from anywhere` | exact |
| WP-2 | the banner's text and every `title` in it | contains "Dock" or "wine" | no | exact |
| WP-3 | banner second line | `scrollWidth - clientWidth` (not cut) at every size above, Home and Library | 0 | +1 px |
| WP-4 | Home pill of the open game | computed `background-color` | `rgb(19, 23, 36)` (`--surface-2`), never `rgb(255, 179, 71)` | exact |
| WP-5 | Home pill | box at rest | height 50.4 px (72u); left 64 px (5vw); gap from its bottom to the window bottom 79.2 px (5vh + 56u); same values before Play, while open, and after `game-exited` | +/- 1 px each |
| WP-6 | Home pill | `disabled` attribute while its game or another game is open | absent (`aria-disabled` is used instead); pad Down from the shelf focuses it | exact |
| WP-7 | Home pill label | contrast of its text to its fill | at least 4.5:1 (expected about 15:1, `#e8eaf0` on `#131724`) | not below 4.5 |
| WP-8 | the open game's own Play controls (Home pill, Library details button, Continue card button, menu Play rows), pressed by click, Enter, A or double-click | backend calls (`launchGame`, `play_steam_game`) and toasts | 0 calls; no T14b, no raw error | exact |
| WP-9 | every control of WP-8 after `game-exited` (end, crash, Stop, ⌘⌥Q) | label and fill | `Play Game` or `Resume` (the existing rule), amber, enabled, within 250 ms, no reload | exact label; 250 ms max |

**Option A (if chosen)**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-A1 | Home pill, open game focused | text; leading dot; outline | `Playing`; dot 12u (8.4 px) `--accent`; outline 2 px `--accent` | exact; +/- 1 px |
| WP-A2 | Library details button and Continue card button of the open game | text; `aria-disabled` | `Playing`; `true` | exact |
| WP-A3 | Playing banner, every view | buttons | 1 (`Stop`) | exact |

**Option B (recommended)**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| WP-B1 | Home pill, open game focused | text; leading square; outline | `Stop game`; square 20u (14 px) with corner radius 4u, fill `--bad` `#ff7a7a`; outline 2 px `--bad` | exact; +/- 1 px |
| WP-B2 | Home pill outline | contrast of `--bad` to the pill fill `#131724` | at least 3:1 (about 7:1) | not below 3 |
| WP-B3 | Home pill, pad or keyboard focus | focus ring | the existing ring (`--gap` + `--ring`, `--accent`), scale 1.04 | as the Play pill today |
| WP-B4 | Playing banner on Home | buttons in it | 0 | exact |
| WP-B5 | Playing banner off Home (Library, Settings, …) | buttons | 1 (`Stop`, unchanged, no confirm) | exact |
| WP-B6 | any one view | visible buttons whose name is `Stop` or `Stop game` (dialogs excluded) | at most 1 on Home; exactly 1 off Home | exact |
| WP-B7 | press on the Home Stop pill (click, Enter, A) | a dialog | the existing `ConfirmDialog`, danger tone; title `Stop {title}?`; body line 1 `The game closes at once. Anything it has not saved is lost.`; line 2 `Steam stays open.` **only** for a Steam game; buttons `Keep playing` · `Stop game` | exact |
| WP-B8 | that dialog | focus at open; Esc; pad B | on `Keep playing`; closes with 0 `stopGame` calls and the game still open; same | exact |
| WP-B9 | that dialog, `Stop game` | `stopGame` calls; after `game-exited` | 1; WP-9 holds, and the focus is back on the Home pill | exact |
| WP-B10 | ⌘⌥Q while a game is open | dialog | none (stops at once, as today) | exact |
| WP-B11 | Home, another game focused | pill | text `{open title} is open` with the `lock` icon 28u (19.6 px); the existing `blocked` look; title part ellipsised at 520u (364 px) max | exact; +/- 1 px |
| WP-B12 | press on that locked pill (click, Enter, A) | focus; calls; toasts | `document.activeElement` is the open game's tile (the shelf scrolls it into view); its pill then reads `Stop game`; 0 backend calls; 0 toasts | exact |
| WP-B13 | Library details button and Continue card button of the open game | text; `aria-disabled` | `Playing` (as WP-A2) | exact |
| WP-B14 | reduced motion on | the label swap and the dialog | no animation of the pill; the dialog's existing reduced-motion behaviour | exact |

**STEAM-1 2.8 fix (F-2, any option)**

| Id | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| VST-62h (proposed) | a Play press on the open Steam game from any Library entry, until PLAY-LOCK-01 is built | `play_steam_game` calls; toasts | 0; none (never T14b) | exact |

## 6. Screenshot review (before vs mockup)

| Picture | What differs from the mockup |
|---|---|
| real `home:keys` (mock, 1280x800, a libretro game open) | Pill amber "Resume" (mockup A: dark "Playing"; B: dark "Stop game"). The banner is hidden under the "Started" toast for its few seconds (that is the designed V104-V106 behaviour, not a defect) |
| real `library:steam-open:playing` (mock, 1280x800) | The Continue card's "Resume" is amber and enabled, and the menu "Play" row is enabled for the open game (mockup and PLAY-LOCK-01: "Playing", inert, menu Play rows disabled). Uninstall in Steam… is already disabled (as specced) |
| `mockup/while-playing-before.png` | It reproduces the stakeholder's report (amber pill, cut Dock note) for comparison. It is not a real screenshot |

Not verified:
- I did not run the stakeholder's real Pentasma session, and no real-app screenshot of the Home banner with a Steam game was taken (the mock's `home:steam-open` has only the wait state).
- F-2 comes from code reading only.
- The mockup is hand-written and approximate. The real page is measured by section 5, not by the picture.
- Native games and the demo depend on P-02.
