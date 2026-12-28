---
id: SCREEN-STEAM-1
status: approved-for-build (the stakeholder, 2026-12-21, CD-028); built, slices 1-3 merged to main in 8ceb5d5 (2026-12-22), 5e3f3fc and 35150c3 (2026-12-23); slice 4 not merged; status updated under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-21
author-role: designer
sources: >
  docs/01-business-analysis/spec/steam.md (SPEC-STEAM, approved by the stakeholder 2026-12-21 "theo khuyến nghị, duyệt hết": Q-01 = A one shared Steam setup, Q-02 = A full S1 with a "setup + Open Steam" checkpoint, Q-03 = A imported Steam-dependent games later, Q-04 = A Remove opens Steam's uninstall, Q-05 = A Steam runs while vuretro is open and closes on quit, Q-06 = A no Steam for Mac, Q-07 = A macOS only, D-LOGIN login only in Steam's window; Q-18 given to the Designer);
  docs/06-governance/decisions/CD-027.md;
  real components read at head e27da39 (not changed): ui/src/components/Sidebar.svelte (Add games "..." menu), Library.svelte (tile sub-line, details panel, toolbar), Settings.svelte + Storage.svelte (Data tab, Disk space groups), ConfirmDialog.svelte, Modal.svelte, ContextMenu.svelte, DownloadBanner.svelte (setup card), PlayingBanner.svelte, QuickExitCard.svelte, home/Actions.svelte (Play "Starting…"), home/InfoBlock.svelte; ui/src/lib/gameMenu.js, removal.js, launchcard.js, homeInfo.js (captionLine), gamepadNav.js, settingsTabs.js; ui/src/app.css tokens;
  design rules: docs/03-design/UI.md; earlier specs UI-09 (Home slot V67/V104-V106), UI-LAUNCHCARD (no raw output, 350 px setup card), BASE-RETRY (notice anatomy), PLAY-LOCK-01 (Play labels, locked press = one toast), PC-QUICKEXIT-1 (message card, D-5 = A), WIZ-ARCHIVE (byte counts only when real, notice block), STO-18 (Disk space group + confirmation with warn block).
  Functional reference only (no layout, label or icon copied): the general pattern of launchers that hand a game to a store client. Valve's Steam logo is not used anywhere; the entry uses a new generic "store" glyph.
links: STEAM-1 (docs/04-wbs/backlog.md); spec docs/01-business-analysis/spec/steam.md; tech design docs/03-design/STEAM-1/tech-design.md (TA, approved for build 2026-12-21; section 10 rechecked against it and INTERFACE-SPEC 2.8 on 2026-12-21); docs/02-architecture/INTERFACE-SPEC.md 2.8; ADR-008, ADR-009, ADR-010 (Accepted 2026-12-21); mockup.html + mockup/*.png; before/*.png (real UI today)
---
Role: designer

# Screen spec — STEAM-1 Steam: setup, Open Steam, Steam games, Play through Steam, Remove Steam

Update 2026-12-23 (DOCREF-DSPEC-1): slices 1-3 are built and on `main` (8ceb5d5 on 2026-12-22, 5e3f3fc and 35150c3 on 2026-12-23); slice 4 is not merged; the line below is the status at approval.

Status: **approved for build, 2026-12-21; not built.** The stakeholder (vuvn), in his own words "theo khuyến nghị, duyệt spec màn hình Steam" (relayed by the PM), approved this screen spec as recommended, including the new Steam dialog (design gate). Saved in `docs/03-design/STEAM-1/`: this spec, `mockup.html` (hand-written), `mockup/<state>.png` (rendered from it by `render-mockup.sh`: Chrome headless; change the HTML and re-run, never edit a PNG), `before/` (the real UI today, made with `node scripts/ui-shots.mjs --item STEAM-1 --out docs/03-design/STEAM-1/before ...`, mock data; the mockups draw the new parts over these). The real-page screenshots go to `real/` once built (section 11).

### Decisions (2026-12-21)
| Point | Decision | Effect here |
|---|---|---|
| 12.1 entry point and the new dialog | **A**: one "Set up Steam…" row in the Add games "…" menu (it reads "Open Steam" after setup); the new Steam dialog is approved | 2.1, 2.2 as written |
| 12.2 a game Steam is still downloading for the first time | **A**: not listed until Steam has installed it | 2.5 as written; matches TA 5.1 (no bit 4, not listed) |
| 12.4 a quit warning while Steam downloads | **not in S1** | 2.11 as written; no quit confirmation |
| 12.3 Steam quick-exit wording vs REQ-STEAM-20 | open, for the BA | 2.9 stays as written until the BA answers |

### Revisions
- **2026-12-29 (Designer, criterion only, after PLAY-LOCK-01):** VST-45 and 2.7: while Steam starts, Home's Play is `aria-disabled` and never `disabled`, so a gamepad does not lose the focus. Its look and text do not change.
- **2026-12-22 (Designer, criterion only, after DEF-STEAM2-01; no design change):** VST-61b restated to the Library only. Home has no Delete key for any game and its "…" menu shows no `⌫` hint (only the Library grid has one, `Library.svelte`); the earlier VST-61b wrongly said "Library and Home". Home keeps no Delete shortcut: a one-key destructive action on the 10-foot, pad-first Home would be new behaviour for every game and easy to hit by accident; Uninstall stays one step away in the "…" menu. T5c and its string are unchanged.
- **2026-12-22 (Designer, wording gap closed, no design change):** the Delete key (`⌫`) on a Steam game that is starting or open had no string (2.4 "Blocked cases" asked for a toast, 2.6 only said the row is disabled). New toast T5c `Close {title} first, then uninstall it in Steam.` (info), the Engineer's proposed text kept as is: it follows T5's pattern ("Close {title} first, then remove Steam."). 2.4, 2.6 and section 7 updated; new criterion VST-61b. Nothing else changed.
- **2026-12-22 (Designer, criterion only, no design change):** VST-3 restated. The Tester's test plan (D2) found that "Install a Windows game…" measures 55.69 px high on `main` e57ff12 at 1280x800, because its text wraps to two lines at the default sidebar width (224 px), so "equal height" with a one-line Steam row was unreachable by construction. VST-3 now checks the shared anatomy (padding, font, line-height, gap, icon, left edges, width) as equal, and the height per line count (one line at the default sidebar width for all three Steam labels). VST-3b added for the narrowest sidebar. Section 4.1, R-5 and 12.5 updated to match. The wrap of the existing row is an existing defect, proposed for the backlog in 12.5 (not fixed here). The approved design, strings and the other criteria are unchanged; 12.3 (D6) is still open for the BA.
- **2026-12-22 (Designer, after the slice 2 design review `reports/designer/2026-12-22-review-steam1-slice2.md`; detail inside the approved screen, no stakeholder choice):** F-1: the details panel's File row is not shown for a Steam game (2.6; new VST-62d). F-2: T3/T3b kind is `info` (the app's toasts have two looks, `error` and the rest with the green check; section 7, wording only, no code change). F-3: "Open Cores & BIOS" is not shown for a blocked Steam game (2.6; new VST-62e; as built). F-4: "Uninstall in Steam…" answered `notSetUp` shows the T13 text, not T10 (2.6, section 7 T10/T13; new VST-62f). Section 9: new ui-shots scenarios `home:steam-game`, `home:steam-updating`, `library:details:steam-game`, `library:details:steam-updating` (VST-57, VST-59, VST-62, VST-62b, VST-62d, VST-62e). Section 11: real-vs-mockup table for slice 2. The other strings, layout and criteria are unchanged.
- **2026-12-22 (Designer, after the slice 3 design review `reports/designer/2026-12-22-review-steam1-slice3.md`; wording and behaviour detail inside the approved screen, no stakeholder choice):** `busy` has three causes on Play (setup running, the game updating in Steam, another game open or starting) and two on "Uninstall in Steam…" (this game starting or open, setup running), but the spec had one string (T14, setup) and none for Uninstall. New toasts T14u (updating) and T14b (another game), T5d (Uninstall while setup runs); T5c now also answers an Uninstall `busy`; the page picks the string from its own state, in the backend's order of checks (2.6, 2.8 "busy routing"; no contract change). New rule in 2.7: a Play press on the game whose Steam wait is on does nothing, and a refused press never removes the card of a wait that is still running (finding F-1 of the review). PF log label named: `Log` (SD20), not QX5 (the PF log is the Steam log, which the next launch does not replace). Section 9.1: new VST-47b, 47c, 47d, 49b, 52b, 62g; VST-42 restated to read `--home-slot` (its figures depend on the panel). Section 11: real-vs-mockup table for slice 3. The other strings, layout and criteria are unchanged; 12.3 (D6) is still open for the BA.

## 1. Purpose
A person with Windows games on their Steam account sets Steam up once from vuretro, signs in **only in Steam's own window**, installs games there, and then finds and plays those games in vuretro's library like any other Windows game (play time, the one-game lock, Stop, the quick-exit card). They can see the space Steam takes and remove it.

A person who never sets Steam up sees exactly **one** Steam thing: one row in the Add games "…" menu. Nothing else about Steam exists for them (no tab, no group, no badge, no sidebar row, no empty state).

## 2. Design decisions (Q-18)

### 2.1 The one entry point: a row in the Add games "…" menu
The row sits in the sidebar's Add games "…" menu, directly after "Install a Windows game…" (mockup `menu-setup`). Its label follows the state; the place never moves:

| Steam state | Row label | What it does |
|---|---|---|
| not set up (or removed, or the last setup failed or was interrupted) | `Set up Steam…` | opens the Steam dialog (2.2) on its intro, or on its failure state when the last setup failed |
| setup running | `Setting up Steam…` | opens the dialog on its progress (no second setup, REQ-STEAM-06) |
| set up | `Open Steam` | starts Steam or brings its window forward (REQ-STEAM-14); no dialog |

Why there: Steam is a way to *get* games, and this menu is where every way of getting games already lives (ROM files, a folder, a Windows installer, a linked folder). It costs a non-user nothing (the menu is closed until asked for; one 37 px row when open). Rejected, with reasons in 2.12: a toolbar button, a Settings tab or section, a sidebar row, the PC wizard, the Welcome screen.

Icon: a new generic **store** glyph (a carrier bag, 16 px, stroke 1.4, `Icon.svelte` name `store`), drawn in the mockup's `<symbol id="store">`. Not Valve's logo (trademark; and the project rule against copying another product's icons).

In the rail the "…" button is hidden today (`aside.rail .more { display: none }`), so the rail shows no Steam UI; this is unchanged (the same holds for "Install a Windows game…").

### 2.2 The Steam dialog (new; one dialog, five states)
One modal dialog (`Modal`-style scrim, a 480 px box, left-aligned content) carries the whole setup. It asks no question (REQ-STEAM-04): the intro states the facts the person should know before 3 GB of Valve's software is fetched and a background program is installed, and has one action.

| State (mockup) | Title | Content | Buttons (left to right) |
|---|---|---|---|
| intro (`setup-intro`) | Set up Steam | lead sentence; three facts: sign-in only in Steam's window + "Vuretro never sees your password", the space needed and free, the time | Cancel · **Set up Steam** |
| intro, not enough space (`setup-nospace`; **deferred, not in S1**: the accepted contract has no space figures before setup (section 10, request 1), so too little space shows as SF6 right after the press) | Set up Steam | the space fact becomes a warning (triangle + bold "Not enough free space." + figures) | **Cancel** · Set up Steam (disabled) |
| working (`setup-working`, `setup-narrow`) | Setting up Steam | 5 steps (done ✓ / current spinner + detail + bar / to do ○); footnote "You can close this window…" | Stop setup (quiet, left) · **Close** (right) |
| sign in (`setup-signin`) | Sign in to Steam | steps 1-4 done, step 5 current; an accent callout with the sign-in sentence, the QR sentence, "Vuretro never sees your password" and where a Steam Guard code comes from | Open Steam · **Close** |
| ready (`setup-ready`) | Steam is ready | all steps done; how games arrive in the library | **Close** (primary) |
| failed (`setup-failed`) | Setting up Steam | the failed step marked ✕ and bold; a notice block (`--bad` border, ⚠, title, one line); "Log" + Show in folder + path when there is a log | Close · **Try again** |

(**bold** = the button that has the focus when the state appears.)

The five steps are the person's view of REQ-STEAM-04, never the raw tool output (REQ-STEAM-06):
1. Preparing a Windows for Steam (TA steps `space`, `engine`, `prefix`, `windows10`). Detail only while the engine downloads: "Getting the Windows engine: 40 %" with a determinate bar, **only from the real percentage the backend sends** (WIZ-ARCHIVE rule: never a number the app does not know); when `percent` is null: "Getting the Windows engine" and the indeterminate bar.
2. Downloading Steam from Valve (TA `download`; detail "{percent} %" only when sent; the installer is about 8 MB, so this step is usually a blink).
3. Installing Steam (TA `install`).
4. Starting Steam for the first time (TA `firstStart`, limit 300 s). Detail: "Steam updates itself first. This can take a few minutes." (E1: about 70 s.)
5. Sign in in Steam's window (`setup_steam` resolved with state `signedOut`; when it resolves `ready` because a login was already saved, the dialog goes straight to "ready").

Closing never stops the setup; the dialog can be reopened from the same menu row and shows the live state. Esc and pad B = Close (Cancel on the intro). "Stop setup" stops at once (no confirmation: nothing is deleted and the next setup picks up where it stopped, REQ-STEAM-07) and closes the dialog with toast T9.

Ready detection (REQ-STEAM-09 / Q-14) is a hypothesis: when the app can tell that Steam is signed in, the dialog moves from "sign in" to "ready" by itself; when it cannot, the dialog stays on "sign in" (still true: the next Play waits for Steam as in 2.7, state W2b). Nothing in the design breaks either way.

When the dialog is closed and setup reaches the sign-in step, Steam's own window appearing is the signal, plus toast T7. When it fails while closed: toast T8, and the menu row opens the failure state.

### 2.3 Open Steam
Three places, all only for someone who has Steam: the Add games menu row (2.1), a Steam game's menu (2.6), and the buttons on the Steam wait and message cards (2.7, 2.8) and the dialog's sign-in state. It runs `open_steam` (TA): starts Steam, or brings its window forward through Steam itself (no UI automation). When Steam was not running: toast T1 (Steam takes some seconds to show a window). When it fails (`open_steam` or `steam_uninstall_game` rejects, any kind but `cancelled`): error toast T10. (`busy` cannot reach it from the menu row: during setup the row reads SM2 and opens the dialog.)

**Planned change (STEAM-STARTING-1, approved 2026-12-28, not built):** a card replaces T1, and a message card replaces T10 for Open Steam and Uninstall in Steam; see [its spec](../STEAM-STARTING-1/screen-spec.md). Until it is built, the text above holds.

### 2.4 Space and Remove Steam: Settings > Data > Disk space
A **Steam** group in the existing Disk space list (`Storage.svelte`), present only when a Steam setup exists (the list already hides empty groups). Sorted by size with the other groups (the existing rule). One hint line and one row: "Steam and 3 games", its bar and size, and a **Remove Steam…** button in the place of "Clean" (mockup `data-steam`). REQ-STEAM-23 (space shown) and REQ-STEAM-25 (remove) in the one place where the app already says what takes room and where things are removed; no new tab or page.

The data is the TA's storage item (group `steam`, not cleanable; its backend label "Steam (with its games)" is not shown, the page shows SR3 with `SteamStatus.games`); the button calls `remove_steam`, not the generic clean. The size is the whole Steam setup, games included, as one figure (the games live inside it; listing them one by one with no action of their own would be clutter; the hint says how to remove one game).

Remove Steam asks first with the existing confirmation box (`ConfirmDialog`, danger tone, red `warn` block and green `note` block; mockup `confirm-remove`): what is deleted, the space given back, that Steam is closed first, that **every game installed through Steam here is deleted too** with the saves they keep on this Mac (TA's shared setup, Q-01 = A), that Steam Cloud saves stay online, that the Steam account and owned games are not touched. While it runs, the button reads "Removing…" and is disabled; then toast T6, the group goes, the Steam games leave the library (play time kept, REQ-STEAM-25), and the menu row reads "Set up Steam…" again.

Blocked cases answer a press with one plain toast (PLAY-LOCK rule; never a silently disabled button): a Steam game starting or open (T5); setup running (T5b); the Delete key (`⌫`) on a Steam game that is starting or open (T5c, 2.6).

### 2.5 Steam games in the library and on Home
- **System**: a Steam game is a Windows game (`system: 'windows'`, REQ-STEAM-12 "listed under the Windows (PC) games"): same blue, same sidebar count, same Home system filter entry, same tile art rule (UI-PCART); in S1 there is no exe icon for a Steam key (TA 5.2), so a Steam game without a manual cover shows the generated monogram plate, never an empty box. Steam's own art is S2.
- **Marking: text, not a badge.** The source is said once per view, as words after the system name: Library tile sub-line `PC (Windows) · Steam`; Library details line `PC (Windows) · Steam · 12.3 GB`; Home title-block line `PC (Windows) · Steam · Last played 2 h ago`. No corner badge on tiles (tiles stay clean, the star and lock corners keep their meaning; the source matters only for the few actions in 2.6). Never colour alone.
- **A game Steam is downloading for the first time is not shown** until Steam reports it installed (TA 5.1: no manifest bit 4, not listed; the stakeholder chose this, 12.2 = A, 2026-12-21): vuretro is not where downloads are watched (Steam's window shows that), and an unplayable new tile would be clutter. The "ready" text tells the person a game appears "when Steam has finished installing" it, so the wait is expected.
- **An installed game that Steam is updating** (TA: listed with `steam.playable = false`) **stays listed and is locked with the existing "blocked" look**, reason `Updating in Steam` (U1): Library tile lock corner, details button `🔒 Updating in Steam`, Home `Unavailable Updating in Steam` and the locked Play; its menu shows `Play (unavailable)` and keeps `Open Steam`, where the progress is. Hiding it would make a game the person knows vanish and come back; no new state is added (REQ-STEAM-12: not shown as playable). It unlocks by itself at the next detection (`steam-games-changed`).
- **Tools that are not games** (redistributables, runtimes, servers) never appear (REQ-STEAM-12, the rule is the DE's Q-21).
- **New games**: when detection adds Steam games, one toast T3 / T3b ("… is in your library now"); Home's existing "New" badge applies as for any added game.
- **Gone from Steam**: a game uninstalled in Steam leaves the library at the next detection, its play time kept (REQ-STEAM-13). No message for that (the person did it in Steam). If Play finds the game gone first: toast T12.

### 2.6 A Steam game's menu and details panel
`gameMenu.js` gets a Steam branch (one definition for the Library right-click and Home "…", as today):

| Library menu | Home "…" menu |
|---|---|
| Play `⏎` | (no Play row, as today) |
| Add to favorites `F` | Set a cover… |
| Rename… | Add to favorites |
| — | Rename… |
| Show in folder | — |
| Open Steam | Show in folder |
| — | Open Steam |
| Uninstall in Steam… `⌫` (danger) | — |
| | Uninstall in Steam… (danger) |

- **Uninstall in Steam…** replaces "Remove from library…" (Q-04 = A): it opens Steam's own uninstall for that app (`steam_uninstall_game {key}`, TA), and shows toast T2; vuretro deletes nothing itself. Danger style (red) because the outcome is a removal; the ellipsis because Steam asks a question next. Disabled while this game is starting or open (PLAY-LOCK); the Delete key (`⌫`, Library only; Home has no Delete key) pressed on the game then shows toast T5c, once per press, and opens nothing in Steam.
- **Not shown for Steam games** (each would act on the shared Steam Windows or on the game's files): Apply patch… (REQ-STEAM-03: vuretro never edits a game's files), Select… (Steam games are not imported, it could never be enabled), Program and Windows settings…, Retry Windows components, Wine tools, Open folder (Show in folder covers the game's folder). Per-game settings for Steam games are S2 (REQ-STEAM-21).
- **Details panel** (Library): the system line as in 2.5; "Run the disc's installer…" is not shown; "Uninstall in Steam…" (`btn wide danger`) takes the place of "Remove from library" (which only imported games have). The **File** row is not shown (revision F-1, 2026-12-22): its value would be vuretro's internal key `steam:<appid>`, which means nothing to a person and differs from the folder "Show in folder" opens; the " · Steam" words on the system line and "Show in folder" already say where the game lives. When the game is blocked (U1 or any other reason), "Open Cores & BIOS" is not shown (revision F-3): no core or BIOS can unlock a Steam game. Everything else unchanged.
- **Uninstall answers** (revision F-4): success -> T2; `notInstalled` -> no toast, the library refreshes (the game already left); `notSetUp` (a stale list) -> the T13 text; `busy` (revision 2026-12-22, slice 3) -> T5d when the page's Steam state is `settingUp`, otherwise T5c (the backend refuses an uninstall of the game that holds the playing slot; the page's disabled row makes this a race); `steamDidNotStart`, `other` and any unknown kind -> T10. `busy` never gives T10.
- Locked by another open game (PLAY-LOCK-01): Play rows disabled as for any game; "Open Steam" stays enabled (it starts no game).

### 2.7 Play through Steam: the Steam wait card
Play stays **one press** (REQ-STEAM-15). The Play button reads `Starting…` (existing label; it does nothing, but keeps the focus: `aria-disabled`, PLAY-LOCK-01 4.1) for the whole wait; the detail is in one **Steam wait card**, a variant of the existing setup card (`DownloadBanner .banner.prep`). The card appears **1 s after Play** if the game is not running yet (no flash for a fast start) and changes state in place:

The states come from the `pc-preparing` lines the TA's Play path sends (tech design 6.2, 7.2); the page maps each constant line to a state **before** `stepText()` (whose rule "starting" -> "Starting the game" would otherwise catch them). The constants' text is set here (section 7, L1-L3) and never shown as such.

| State | When (backend phase) | Title | Text | Buttons |
|---|---|---|---|---|
| W1 | line `LINE_STEAM_STARTING`: Steam is not running and is being started | `Starting Steam…` | small, muted: "Steam may update itself first. {title} starts when Steam is ready." | Stop waiting |
| W2 | line `LINE_STEAM_SIGN_IN`: running, not signed in | `Waiting for Steam sign-in…` | body: the sign-in sentence (W2 in section 7) | Open Steam · Stop waiting |
| W2b | reserved: only if G-1 shows the signed-in check cannot work and the TA adds a "waiting" line (not sent by the current tech design) | `Waiting for Steam…` | body: "If Steam's window asks you to sign in, …" | Open Steam · Stop waiting |
| W3 | line `LINE_STEAM_LAUNCHING`: Steam is ready and was asked to start the game; the game's process is not up yet | `Starting {title}…` | small, muted: "Steam is starting the game. If it installs or updates something first, Steam shows it in its own window." | Open Steam · Stop waiting |

- After sign-in the game **starts by itself** (decision for the Designer with the TA, REQ-STEAM-15: one press, no second Play); the card goes when the game runs and the Playing banner appears as today.
- **Stop waiting**: the existing stop request (`stopGame`), which the TA's waits check (`cancelled`, tech design 6.2, 7.5 (3)); the lock lifts, Play works again; Steam stays open (Q-05 = A); no message (`cancelled` shows nothing). In W3 Steam may already be starting the game; if it comes up later, the app does not follow it (no play time, no lock). That is the honest cost of letting the person stop a wait that can last 3 minutes; the button stays in W3.
- Placement: off Home, the setup card's place: left 20, bottom 20, `min(350px, 100vw - 40px)`, growing upward. **On Home, the banner slot** (as the Playing banner and the quick-exit card: left 5vw, bottom = Play top - 24u, width `--home-slot`, grows upward, never over the shelf frame + 16u, Play, "…" or the panel). The bottom-left 20/20 place would collide with Home's Play and "…" (BASE-RETRY open point VW-BR-26); a sign-in wait can last minutes, so this card must not.
- It never takes focus and has no scrim; the rest of the app is usable (other Play buttons are locked by PLAY-LOCK, which already explains itself).
- **A second press on the same game** (revision 2026-12-22, slice 3 review F-1): while a Steam wait is on for a game (from the press until the answer, whether the card is shown or still in its 1 s delay), a Play press on **that same game** from any entry (Library tile double-click or Enter, the Continue card's Resume, the details Play, a menu Play row, Home Play) does nothing: no backend call, no toast, the card stays exactly as it is (it already says what is happening; Stop waiting is on it). The card belongs to the press that made it: an answer to any **other** press (another game refused with `busy`, a race) never removes or changes it; only the answer of its own press, Stop waiting or the game running ends it. Until PLAY-LOCK-01 is built, a press on **another** game during the wait reaches the backend and is answered by T14b (2.8).
- Time limits are the TA's with the DE (tech design 6.5: Ready 210 s, sign-in 600 s, game start 180 s); the card shows no countdown (a timer adds pressure and changes nothing the person can do), and no string names a number of minutes, so the limits can change without a string change.

### 2.8 Failures: plain messages, never raw output (REQ-STEAM-24)
- **Setup failures** (`setup_steam` rejects with a `SteamIssue`): in the dialog's failure state (2.2) when it is open, else toast T8 and the failure state on the next open. One title and one line per `kind` (SF1-SF7), plus the log row when `log` is not null. `busy` gives T4; `cancelled` gives nothing; kinds the setup is not expected to send (`notReady`, `notSignedIn`, `notInstalled`, `gameDidNotStart`, `notSetUp`) give SF7. `notMac` is never shown: off macOS `steam_status().available` is false and no Steam UI renders (2.10).
- **Play failures** (`play_steam_game` rejects with a `SteamIssue`, after the wait card): the **message card** of PC-QUICKEXIT-1 (same component, place, lifetime and dismissal rules: off Home bottom right 20/20, 380 px; on Home the slot; stays until X, Esc/B, the next launch, or a newer message; never takes focus; never over Play), not the plain error toast the Play path uses today. Strings PF1-PF5 by `kind`; `notInstalled`, `notSetUp` and `busy` are toasts (T12, T13, and T14 / T14u / T14b by the busy routing below); `cancelled` shows nothing; `noWindow` on Play (not expected: the Play waits report `notReady` / `steamDidNotStart`) gives PF2; any other kind gives PF5. The card gains one optional row: an **Open Steam** button under the body, when Steam's window is where the answer is. The log row appears only when there is a log.
- **Busy routing on Play** (revision 2026-12-22): `play_steam_game` answers `busy` for three causes, checked by the backend in this order: Steam setup running, the game updating in Steam (`playable` false), another game holding the playing slot (open or starting). The payload carries no cause, and none is needed: the page words it from its own state when the answer arrives, in the same order, first match wins:
  1. the page's Steam state is `settingUp` -> **T14**;
  2. the pressed game's `steam.playable` is `false` in the page's list -> **T14u**;
  3. another game is open (`app.playing` is set) or another Play is waiting for its answer -> **T14b**;
  4. otherwise -> **T14u**, and the page reloads the library (the update was detected after the page's last list; the reload shows U1 on the game).
  A Play press on the **open** Steam game itself never reaches the backend (no call, no toast, never T14b): folded into PLAY-LOCK-01 on 2026-12-23 (its section 4, criterion VST-62h).
  A `busy` for the game whose own Steam wait is on (a race past the 2.7 rule) shows nothing and leaves the wait card. `busy` never shows a message card, T10 or the raw answer. If the TA ever adds a cause to `busy`, it replaces steps 1-4 with the same strings.
- **Log label on the message card for PF2, PF4, PF5**: `Log` (SD20), not QX5 "Log (the next launch replaces it)": the log of a failed Play through Steam is Steam's log, which the next launch does not replace.
- **Wrong password, Steam Guard**: Steam's own window says it; vuretro adds nothing (REQ-STEAM-24).
- Small, self-explanatory outcomes are toasts (T1-T12).
- No string contains a URL, a site, a release group, a crack word, an exit code, a hash or a tool line (REQ-STEAM-03, -24).

### 2.9 Quick exit of a game started through Steam (REQ-STEAM-20)
The PC-QUICKEXIT-1 card with the Steam wording (mockup `library-quickexit-steam`): title QX1 unchanged; body QXS1 ("It ran for {n} seconds. Steam's window may say why, for example an update to finish or an agreement to accept."); the Open Steam row; the log row unchanged. It never says to start the Steam client (Steam was running). For a Steam game the body is QXS1 **whatever the cause** the backend found (a Steam client marker means nothing when Steam started the game; OnlineFix wording would talk about copies for a game bought on Steam). See 12.3 for the BA.

### 2.10 What is never shown
- No field for an account name, password or code, anywhere (REQ-STEAM-08). The only words about credentials are "Vuretro never sees your password" and where a Steam Guard code comes from.
- No raw Wine, Steam, winetricks or MoltenVK output, no exit code, no hash (REQ-STEAM-06, -24).
- No Steam UI on Windows and Linux builds (REQ-STEAM-01): the menu row, the dialog, the Disk space group and every string here are macOS-only.
- No Steam running indicator, no account name, no "signed in as" (S2's status line, not now; REQ-STEAM-10a).

### 2.11 Steam and quitting
Q-05 = A: Steam closes when vuretro quits (TA 4.5: the windows hide at once, up to 35 s in the background). No quit confirmation: the stakeholder set a quit warning while Steam downloads as not in S1 (12.4, 2026-12-21).

### 2.12 Rejected alternatives
| Alternative | Why not |
|---|---|
| A "+ Steam" toolbar button next to "+ Windows game" | Always visible to everyone, the clutter the spec forbids (Q-18) |
| A Settings tab or a "Steam" section on the Data tab as the entry | Setting up Steam is getting games, not configuring the app; people look for it where games are added; and it would sit there for non-users |
| A "Steam" row in the sidebar (Native games or Systems) | Permanent clutter; Steam games are Windows games and already live under PC (Windows) |
| The PC wizard | It installs a program the person already has; Steam has no installer step for the person to choose |
| A button on the Welcome screen | Clutter on the first screen of every retro user; the Add games menu is also reachable from the Welcome state |
| A separate system "Steam" | Splits Windows games in two, a second colour and count, against REQ-STEAM-12 |
| A tile badge | Busy tiles for a fact needed by three menu rows; text in the sub-line says it once |
| Asking the person to press Play again after sign-in | Two presses for one intent; Steam is already starting the game |
| A countdown on the wait card | Pressure without a choice |

## 3. States (mockup files)
All dark theme (the app has no light theme, section 5). 1280x800 unless noted.

| State (file) | Window | What differs |
|---|---|---|
| menu-setup | 1280x800 | Add games menu open, "Set up Steam…" hovered |
| menu-open-steam | 1280x800 | same row after setup: "Open Steam" |
| setup-intro | 1280x800 | dialog intro, primary focused |
| setup-nospace | 1280x800 | intro with not enough space, primary disabled, Cancel focused (deferred, not in S1; section 10 request 1) |
| setup-working | 1280x800 | step 4 current (indeterminate) |
| setup-signin | 1280x800 | step 5 current, sign-in callout |
| setup-ready | 1280x800 | all done |
| setup-failed | 1280x800 | step 4 failed, notice, log row |
| setup-narrow | 720x800 | step 1 current with a real percentage (determinate bar); "Stop setup" hovered |
| data-steam | 1280x1000 | Disk space with the Steam group; "Remove Steam…" hovered |
| confirm-remove | 1280x800 | Remove Steam confirmation |
| library-steam-menu | 1280x800 | a Steam game's tile sub-line and its menu |
| library-wait-signin | 1280x800 | wait card W2 bottom left |
| wait-cards | 1280x800 | specimen of W1, W2, W3, W2b; hover and focus on W2b's buttons |
| home-wait-signin | 1280x800, u 0.70 | W2 in the Home slot; Play "Starting…"; Steam caption line |
| home-compact-wait | 1000x640, u 0.70 | W3 in the Home slot, slot 491.2 |
| library-failed-signin | 1280x800 | message card PF1 with Open Steam |
| library-quickexit-steam | 1280x800 | quick-exit card, Steam wording, Open Steam + log |

## 4. Layout (px)
Designed for 1280x800; also drawn at 720x800 (narrow) and 1000x640 (Home compact). Measured in the mockup (Chrome, fallback fonts, so heights may differ by a line in the real page).

### 4.1 Add games menu row
The existing `.menu > button` anatomy, no new CSS: padding 9 10, gap 10, icon 16, text 13 px, radius 8, hover fill `--accent` 12 % with `--accent` text. Row 4 of the menu (after "Install a Windows game…", before the first separator). Menu height grows by one row: 9 + 18.85 + 9 = **36.85 px** for a one-line row (13 px text, body line-height 1.45 → 18.85 px), plus the menu's 2 px gap. The row's text wraps like the other rows' (no `nowrap`, no ellipsis): the menu is as wide as the sidebar, so at the default sidebar width (224 px) the text column is 144 px wide (224 - 2 × 10 sidebar padding - 2 × 1 border - 2 × 6 menu padding - 2 × 10 row padding - 16 icon - 10 gap). All three Steam labels fit on one line there; "Install a Windows game…" does not (an existing defect, 12.5). A two-line row is 9 + 2 × 18.85 + 9 = 55.7 px.

### 4.2 Steam dialog
```
 +-- 480 (min(480, 100vw - 40)) ---------------------+  centred; padding 24; radius 14; 1 px --border; --surface
 | [bag]  Set up Steam                                |  chip 36x36 r10 (accent 15 %), gap 12, title 18/24 600 --font-head
 |                                                    |  16
 | Vuretro installs Steam for Windows from Valve ...  |  lead 14/21 --text-2
 |                                                    |  16
 | [lock] You sign in only in Steam's window ...      |  facts: icon 18 --muted | text 13/19 --text-2, col gap 10, row gap 10
 | [disk] Needs about 3 GB of free space ...          |
 | [clock] Takes a few minutes ...                    |
 |                                                    |  24
 |                           [ Cancel ] [Set up Steam]|  buttons 36 high, r10, padding 0 16, 13 px 600, gap 10, right-aligned
 +----------------------------------------------------+
```
- Scrim `rgba(5,7,12,.6)` (Modal's), no blur. Box `max-height: 86vh; overflow-y: auto`.
- Steps list (`ol`): margin-top 16, rows `padding: 6px 0`, row gap 4; grid `20px | 1fr`, column gap 10; label 13/20. Done: ✓ 16 px `--ok`, label `--muted` 400. Current: ring spinner 16 px (2.5 px, `--accent` top arc on 25 % accent), label `--text` 600, `aria-current="step"`; detail 12/17 `--muted` 2 px under; bar 6 px, radius 99, track `--text` 12 %, fill `--accent`, 8 px under the detail. To do: 8 px hollow circle (1.5 px `--muted`), label `--muted` 400. Failed: ✕ 16 px `--bad`, label `--text` 600. States differ by glyph shape and weight, not colour alone; each row also has a visually hidden state word (section 6).
- Sign-in callout: margin-top 16, padding 12 14, radius 10, 1 px `color-mix(--accent 40%, --border)`, fill `color-mix(--accent 8%, --surface)`; text 13/19 `--text`; second line 12/17 `--text-2`, 6 px under.
- Failure notice: margin-top 16, padding 12 14, radius 10, 1 px `--bad`, fill `color-mix(--bad 6%, --surface)`; grid `18px | 1fr`, gap 10; "⚠" `--bad` 700 spanning both rows; title 13/19 600 `--text`; line 13/19 `--text-2`. Log row 12 px under the notice: label "Log" 12/17 `--muted` left, "Show in folder" (the card button 28 high: padding 0 12, radius 8, 1 px `--border`, fill `--text` 8 %, 12 px 500) right; path 4 px under, `--font-mono` 12/17 `--text`, wraps anywhere, selectable.
- Footnote (working): margin-top 16, 12/17 `--muted`.
- Buttons: row margin-top 24, gap 10, right-aligned; primary fill `--accent`, text `#090b10`; secondary fill `--surface-2`, 1 px `--border`, text `--text`; quiet ("Stop setup"): no fill, no border, `--muted`, padding 0 10, alone at the left (a spacer pushes the rest right). Disabled primary: fill `color-mix(--accent 30%, --surface-2)`, text `--muted`, no border.
- Measured heights at 1280x800: intro 375, working 421, sign-in 477, ready 417, failed 515 (with a 2-line path). The box is centred, so its top moves between states; the width and the left edge never do.

### 4.3 Steam wait card
Off Home (`.banner.prep` + a Steam modifier): `left: 20px; bottom: 20px; width: min(350px, 100vw - 40px)`, padding 12 14, gap 8, radius 12, 1 px `--border`, `--surface`, the banners' shadow, z-index 40. Children: title 13/19 600 `--text`; the 6 px track with the existing indeterminate `.busy` bar; text either `small` 12/17 `--muted` (W1, W3) or body 13/19 `--text-2` (W2, W2b: the sentence the person must act on); actions row `margin-top: 2px`, flex end, gap 8, buttons 28 high (the card button of 4.2). Measured: W1/W3 139 high, W2/W2b 181.

On Home (scaled by `--u`): `left: 5vw; bottom: calc(5vh + 152u); width: var(--home-slot)`, radius 20u, padding 16u 16u 20u 24u, gap 12u, border as `inset 0 0 0 1px --border`, z-index 4. Title 24u/30u 600; track 8u; text 20u/28u `--text-2` in every state; buttons 40u high, padding 0 16u, radius 10u, inset 1 px `--border`, text 20u 600, gap 12u. Upper limit and overflow exactly as the quick-exit card on Home (PC-QUICKEXIT-1 3.2). Measured: 532 x 163.7 (W2, 1280x800), 491.2 x 144.1 (W3, 1000x640). Smallest text 20u = 14 px at u 0.70.

### 4.4 Message card (Play failures, Steam quick exit)
The PC-QUICKEXIT-1 card unchanged (its section 3), plus one optional row after the body: the "Open Steam" button (card button, 28 high; Home 40u), left edge on the text column, `margin-top: 4px` (10 px from the body with the grid's row gap 6; Home 4u + 8u). The log row and path, when present, follow 10 px under it. Measured: PF1 140 high, QXS1 with log 235.

### 4.5 Disk space group
Existing `Storage.svelte` anatomy, nothing new: group header (`.gh`, title "Steam", size mono right), hint (`.gd`), one row (`.row.item`: label 13 px 500, 4 px bar, size mono 12, button). The button is the existing `.btn` of the "Clean" button with the label "Remove Steam…". The hint shows on this group only.

### 4.6 Library and Home text
No new layout: the existing sub-line, details line and Home caption line get the words " · Steam" (2.5). The game menu uses the existing `ContextMenu` anatomy.

## 5. Colours and tokens
Only tokens of `ui/src/app.css`; no new colour, no new token. Ratios computed from the token values (WCAG):

| Use | Token on background | Ratio |
|---|---|---|
| titles, step current, callout text, path | `--text` on `--surface` | 15.56 |
| lead, facts, bodies | `--text-2` on `--surface` | 11.40 |
| step done / to-do labels, details, footnote, log label, quiet button | `--muted` on `--surface` | 6.09 |
| callout text / second line | `--text` / `--text-2` on accent 8 % | 13.62 / 9.98 |
| notice title / line | `--text` / `--text-2` on bad 6 % | 14.47 / 10.60 |
| ✓ glyph, ✕ glyph, spinner arc (non-text, 3:1) | `--ok` / `--bad` / `--accent` on `--surface` | 12.12 / 7.41 / 10.51 |
| primary button text | `#090b10` on `--accent` | 11.05 |
| card button text, rest / hover | `--text` on `--text` 8 % / 16 % | 13.02 / 10.26 |
| menu row hover text | `--accent` on accent 12 % over `--surface-2` | 7.96 |
| focus ring | `--accent` vs `--surface` / `--bg` | 10.51 / 11.05 |
| callout border (decoration only; the text carries the meaning) | accent 40 % on `--surface` | 2.99 |
| disabled primary text (exempt, inactive) | `--muted` on accent 30 % | 2.91 |

`--faint` (4.45:1) is not used for any new text.

Light theme: the app has none (`app.css` `color-scheme: dark`); there is no light state to draw or check. Every new part uses tokens only, so a future light theme follows with no change here.

Blur: none. The dialog scrim is flat (Modal's), the cards are opaque `--surface`; nothing new costs GPU on a weak Mac, so no fallback is needed.

## 6. Keyboard, focus, pointer, pad, screen reader, motion
- **Add games menu**: unchanged behaviour (the existing menu: click, Enter/Space on the focused row, Esc closes). The new row is a normal `menuitem` in DOM order.
- **Dialog**: focus trapped inside (Modal). Initial focus: intro "Set up Steam"; not enough space "Cancel"; working and sign-in "Close"; ready "Close"; failed "Try again". Tab order = DOM order (Show in folder, then the buttons left to right). Enter/Space press the focused button. Esc = Cancel on the intro, Close elsewhere (setup continues). Focus returns to the "…" button when the dialog closes. Focus ring: 2 px `--accent` outline, offset 2.
- **Pad**: the app-wide spatial navigation (`gamepadNav.js`) moves between the dialog's buttons; A presses, B = Esc. The wait card and message card add no pad stop (as the quick-exit card): on Home, Play keeps the focus; B on Home with a wait card goes to the Library as today (the wait goes on; the card moves to the non-Home place). With a message card on Home, the first B closes it (D-5 = A). Signing in needs Steam's window, so the pad is not a sign-in path; a pad-only person waits for the time limit to stop a wait (Stop waiting is pointer/Tab).
- **Wait card**: never takes focus; Tab reaches "Open Steam" then "Stop waiting" (after the page, as the other floating cards). Esc does nothing to it (a stray Esc must not drop a launch).
- **Screen reader**: dialog `role="dialog"`, `aria-modal`, `aria-labelledby` its title. Steps: an `ol` with `aria-label="Steps"`; each row's state also as visually hidden text ("done", "in progress", "not started", "failed"); the current row `aria-current="step"`. A polite live region announces the current step's label (and detail) when it changes, never the byte counts on every tick (at most when the step changes). Failure notice `role="alert"`. Wait card `role="status"`, `aria-live="polite"` (title changes are read). Message card as PC-QUICKEXIT-1. The store glyph is `aria-hidden`.
- **Pointer**: hover on dialog secondary buttons `color-mix(--surface-2 70%, --text 6%)`; primary `brightness(1.08)`; quiet "Stop setup" hover `--text` and fill `--text` 8 %; card buttons hover fill 16 %; Disk space "Remove Steam…" the page's button hover (border `--faint`).
- **Motion** (150-250 ms, only opacity/transform, never blocks input): the wait card and message card fade in 200 ms (no slide) and go at once; state changes in the card and dialog are text swaps (no animation); the dialog appears as Modal does today. The spinner turns (0.9 s per turn) and the indeterminate bar slides (existing 1.2 s); under `prefers-reduced-motion: reduce` the spinner is a still ring and the bar is still, centred, 60 % opacity (existing setup-card rule), and the cards appear at once.

## 7. Final strings (English, exact)
Placeholders: `{title}` the library title; `{need}`, `{free}`, `{size}` from the backend, formatted with the app's `formatBytes` ("3.0 GB"; the mockup rounds to "3 GB"); `{percent}` the integer the backend sends (never computed by the page); `{n}` a count or seconds as stated.

**Menu (2.1)**
| # | Where | String |
|---|---|---|
| SM1 | row, not set up | `Set up Steam…` |
| SM1t | row tooltip | `Play your Windows Steam games here. You sign in and install them in Steam’s own window.` |
| SM2 | row, setup running | `Setting up Steam…` |
| SM3 | row, set up | `Open Steam` |
| SM3t | row tooltip | `Install, update and uninstall games in Steam’s window. Installed games appear in your library by themselves.` |

**Dialog (2.2)**
| # | Where | String |
|---|---|---|
| SD1 | title, intro | `Set up Steam` |
| SD2 | lead | `Vuretro installs Steam for Windows from Valve and runs it on this Mac. You then sign in and install your games in Steam’s own window, and they appear in your library by themselves.` |
| SD2r | extra line under the lead (12/17 `--muted`, 8 px under) when a previous setup stopped before the end | `The last setup stopped before it finished. It picks up where it stopped.` |
| SD3 | fact 1 | `You sign in only in Steam’s window, with your password or with the QR code in the Steam mobile app. Vuretro never sees your password.` |
| SD4 | fact 2 (deferred: only if `steam_status` ever returns `needed`/`free`) | `Needs about {need} of free space, and more for games. {free} is free.` |
| SD4b | fact 2, free space unknown (it does not block, REQ-STEAM-05) | `Needs about {need} of free space, and more for games.` |
| SD4s | fact 2 **in S1** (the accepted contract sends no figures before setup; the page shows the TA's worst case, `SETUP_NEEDS` 4 GB + 1 GB engine, as a page constant that must follow the TA's constant; the real check is setup step 0, SF6) | `Needs about 5 GB of free space, and more for games.` |
| SD4c | fact 2, too little space (bold part, then the rest; deferred with SD4) | **`Not enough free space.`** ` Steam needs about {need} and {free} is free. Free some space, then open this again.` |
| SD5 | fact 3 | `Takes a few minutes. You can keep using Vuretro meanwhile.` |
| SD6 | buttons, intro | `Cancel` · `Set up Steam` |
| SD7 | title, working and failed | `Setting up Steam` |
| SS1..SS5 | steps | `Preparing a Windows for Steam` · `Downloading Steam from Valve` · `Installing Steam` · `Starting Steam for the first time` · `Sign in in Steam’s window` |
| SD8 | step 1 detail, engine download | `Getting the Windows engine: {percent} %` (`percent` null: `Getting the Windows engine`) |
| SD9 | step 2 detail, only when `percent` is sent | `{percent} %` |
| SD10 | step 4 detail | `Steam updates itself first. This can take a few minutes.` |
| SD11 | footnote, working | `You can close this window. Setup keeps going, and Steam’s window opens when it is ready.` |
| SD12 | buttons, working | `Stop setup` · `Close` |
| SD13 | title, sign in | `Sign in to Steam` |
| SD14 | callout, line 1 | `Steam’s window is open. Sign in there with your Steam account name and password, or scan the QR code with the Steam mobile app.` |
| SD15 | callout, line 2 | `Vuretro never sees your password. If Steam asks for a code, it is in your email or in the Steam mobile app.` |
| SD16 | buttons, sign in | `Open Steam` · `Close` |
| SD17 | title, ready | `Steam is ready` |
| SD18 | text, ready | `Install your games in Steam’s window. When Steam has finished installing a game, it appears in your library by itself, under PC (Windows).` |
| SD19 | button, ready | `Close` |
| SD20 | failed: log label; button; buttons | `Log` · `Show in folder` · `Close` · `Try again` |
| SD21 | hidden state words | `done` · `in progress` · `not started` · `failed` |

**Setup failures (notice title / line)**
| # | Cause | Title | Line |
|---|---|---|---|
| SF1 | `installerDownload` | `Steam could not be downloaded` | `Check the internet connection, then try again.` |
| SF2 | `installerUnverified` (never run) | `The Steam installer did not pass the safety check` | `It was not run, and it was deleted. Try again later. If this keeps happening, Vuretro may need an update.` |
| SF3 | `engineDownload` | `The Windows engine could not be downloaded` | `Check the internet connection, then try again.` |
| SF4 | `steamDidNotStart` | `Steam closed right after it started` | `Try again; setup picks up where it stopped. The log below may say more.` |
| SF5 | `noWindow` | `Steam’s window did not appear` | `Steam started but showed no window in time. Try again; the log below may say more.` |
| SF6 | `noSpace` (`needed`, `free`) | `Not enough free space` | `Steam needs about {need} and {free} is free. Free some space, then try again.` (when `needed` or `free` is missing: `Free some space, then try again.`) |
| SF7 | `installFailed`, `other`, any unknown kind | `Steam could not be installed` | `Try again; setup picks up where it stopped. The log below may say more.` |
"The log below may say more" appears only when there is a log; without one the line ends at the sentence before it.

**Wait card (2.7)**
| # | State | Title | Text |
|---|---|---|---|
| W1 | Steam starting | `Starting Steam…` | `Steam may update itself first. {title} starts when Steam is ready.` |
| W2 | sign-in | `Waiting for Steam sign-in…` | `Steam’s window is open. Sign in there with your account name and password, or scan the QR code with the Steam mobile app. {title} starts when you are signed in.` |
| W2b | not known | `Waiting for Steam…` | `If Steam’s window asks you to sign in, sign in there with your account name and password, or scan the QR code with the Steam mobile app. {title} starts when Steam is ready.` |
| W3 | game starting | `Starting {title}…` | `Steam is starting the game. If it installs or updates something first, Steam shows it in its own window.` |
| W4 | buttons | `Open Steam` · `Stop waiting` (W1: `Stop waiting` only) | |
| W5 | progressbar `aria-label` | the title without the ellipsis | |

**Play failures, message card (2.8)**
| # | Cause | Title | Body | Rows |
|---|---|---|---|---|
| PF1 | `notSignedIn` | `Steam was not signed in` | `{title} did not start. Sign in in Steam’s window, then press Play again.` | Open Steam |
| PF2 | `steamDidNotStart` | `Steam did not start` | `{title} could not start because Steam closed or showed no window. Press Play to try again. The log below may say more.` | log row |
| PF3 | `gameDidNotStart` | `{title} did not start` | `Steam did not start the game in time. Steam’s window may say why, for example a download still running or a question for you.` | Open Steam |
| PF4 | `notReady` (Steam running, never ready) | `Steam was not ready` | `{title} did not start because Steam did not get ready in time. Open Steam to see what it is doing, then press Play again.` | Open Steam; log row if `log` |
| PF5 | `other`, any unknown kind | `{title} did not start` | `Something went wrong while starting it through Steam. Press Play to try again.` (+ ` The log below may say more.` with a log) | log row if `log` |

**Quick exit, Steam game (2.9)**
| # | Where | String |
|---|---|---|
| QXS1 | body, `{n}` 2..14 | `It ran for {n} seconds. Steam’s window may say why, for example an update to finish or an agreement to accept.` |
| QXS1b | `{n}` = 1 | `It ran for 1 second. Steam’s window may say why, for example an update to finish or an agreement to accept.` |
| QXS1c | `{n}` = 0 | `It ran for less than a second. Steam’s window may say why, for example an update to finish or an agreement to accept.` |
| | title, log label, button, X | QX1, QX5, QX7, QX8 of PC-QUICKEXIT-1, unchanged; plus the `Open Steam` row |

**Library, Home, menus (2.5, 2.6)**
| # | Where | String |
|---|---|---|
| SL1 | source words after the system name | ` · Steam` (Library sub-line `PC (Windows) · Steam`; details `PC (Windows) · Steam · {size}`; Home `PC (Windows) · Steam · Last played …`) |
| SL2 | menu row | `Open Steam` |
| SL3 | menu row and details button | `Uninstall in Steam…` |
| U1 | blocked reason of an installed game Steam is updating (`steam.playable` false) | `Updating in Steam` |

**`pc-preparing` line constants (TA `core::steam`; matched by the page, never shown raw)**
| # | Constant | Text | Card state |
|---|---|---|---|
| L1 | `LINE_STEAM_STARTING` | `Starting Steam` | W1 |
| L2 | `LINE_STEAM_SIGN_IN` | `Waiting for Steam sign-in` | W2 |
| L3 | `LINE_STEAM_LAUNCHING` | `Starting the game through Steam` | W3 |

**Disk space and Remove Steam (2.4)**
| # | Where | String |
|---|---|---|
| SR1 | group title | `Steam` |
| SR2 | hint | `Steam for Windows and the games it installed. To remove one game, use “Uninstall in Steam…” in the game’s menu.` |
| SR3 | row label | `Steam and {n} games` · `Steam and 1 game` · `Steam` (no games) |
| SR4 | button; busy | `Remove Steam…` · `Removing…` |
| RC1 | confirm title | `Remove Steam?` |
| RC2 | confirm message | `Steam for Windows and everything Vuretro set up for it will be deleted.` + newline `• Gives back about {size}.` + newline `• Steam is closed first.` |
| RC3 | warn, n ≥ 2 | `The {n} games Steam installed here are deleted too, with the saves they keep on this Mac. Saves in Steam Cloud stay online. This cannot be undone.` |
| RC3b | warn, n = 1 | `The game Steam installed here is deleted too, with the saves it keeps on this Mac. Saves in Steam Cloud stay online. This cannot be undone.` |
| | warn, n = 0 | no warn block |
| RC4 | note | `Your Steam account and the games you own are not touched. You can set up Steam again at any time.` |
| RC5 | buttons | `Cancel` · `Remove Steam` |

**Toasts**
| # | When | String | Kind |
|---|---|---|---|
| T1 | Open Steam when Steam was not running | `Starting Steam. Its window opens in a moment.` | info |
| T2 | Uninstall in Steam… | `Confirm the uninstall in Steam’s window.` | info |
| T3 | one Steam game added | `{title} from Steam is in your library now.` | info (green check; revision F-2) |
| T3b | several added | `{n} games from Steam are in your library now.` | info (green check; revision F-2) |
| T4 | a second setup asked while one runs (race only; the row opens the dialog) | `Steam is already being set up.` | info |
| T5 | Remove Steam while a Steam game is starting or open | `Close {title} first, then remove Steam.` | info |
| T5c | Delete key (`⌫`) on a Steam game that is starting or open; also "Uninstall in Steam…" answered `busy` when setup is not running (2.6, revision 2026-12-22) | `Close {title} first, then uninstall it in Steam.` | info |
| T5d | "Uninstall in Steam…" answered `busy` while the page's Steam state is `settingUp` (2.6) | `Steam is being set up. Uninstall {title} when the setup has finished.` | info |
| T5b | Remove Steam while setup runs | `Steam is being set up. Stop the setup first, then remove Steam.` | info |
| T6 | Remove Steam done | `Steam was removed. Gave back {size}.` | ok |
| T7 | setup reached sign-in, dialog closed | `Steam is set up. Sign in in Steam’s window.` | ok |
| T8 | setup failed, dialog closed | `Steam could not be set up. Open “Set up Steam…” in the Add games menu to see why.` | error |
| T9 | Stop setup | `Steam setup stopped. Set it up again at any time; it picks up where it stopped.` | info |
| T10 | Steam could not be started for Open Steam or Uninstall (Uninstall: `steamDidNotStart`, `other`, any unknown kind; not `notSetUp`, F-4) | `Steam could not be started. Try again; if it keeps failing, remove Steam and set it up again.` | error |
| T11 | Remove Steam failed | `Steam could not be removed completely. Try again.` | error |
| T12 | `notInstalled`: Play on a Steam game that Steam no longer has | `{title} is no longer installed in Steam, so it left your library. Its play time is kept.` | info |
| T13 | `notSetUp` on Play or on Uninstall in Steam… (stale list; Uninstall since revision F-4) | `Steam is not set up any more. Set it up from the Add games menu.` | info |
| T14 | `busy` on Play, routing step 1: setup running (2.8) | `Steam is being set up. Play {title} when the setup has finished.` | info |
| T14u | `busy` on Play, routing steps 2 and 4: the game is updating in Steam (2.8) | `Steam is updating {title}. Play it when the update has finished.` | info |
| T14b | `busy` on Play, routing step 3: another game is open or starting (2.8) | `Another game is open or starting. Close it, then play {title}.` | info |

`{title}` in T5c, T5d, T14, T14u and T14b is the pressed game's library title. T14b names no other game on purpose: the slot can be held by a game the page knows only by its in-flight press, and PLAY-LOCK-01 (when built) will stop most of these presses before the backend with its own named wording (its S3).

**Message card log label (2.8)**: PF2, PF4, PF5 with a log -> `Log` (SD20). Never QX5.

Rules: no string contains a URL, `://`, a site, a release group, "crack", an exit code, a hash or a raw tool line. `Vuretro` is capitalised as in the existing strings ("in the Vuretro data folder"). Curly apostrophes and quotes as written.

## 8. Empty, error and long-content cases
- No Steam setup: only the menu row (SM1). No Disk space group, no Steam strings anywhere else, no Steam games.
- Steam set up, no games: the menu row reads "Open Steam"; the Disk space row reads "Steam" (SR3, no games); the confirmation has no warn block.
- Long game title: wraps in the wait card, the message card and the confirmation, never an ellipsis (the card text rules of PC-QUICKEXIT-1); in the Library sub-line and Home caption the existing ellipsis rules apply (the source words come after the system, so a cut hides " · Steam" last — acceptable, the menu still says it).
- Long or unbreakable path in the dialog's log row: wraps anywhere (mockup `setup-failed`: 2 lines).
- Narrow window: dialog `min(480px, 100vw - 40px)` (480 at 720, 360 at 400); the wait card `min(350px, 100vw - 40px)`; the message card `min(380px, 100vw - 40px)`; Home follows `--home-slot`. Short window: the dialog scrolls inside (`max-height: 86vh`); cards follow PC-QUICKEXIT-1's rules.
- Steam not set up but a Steam game is somehow listed (stale list): Play gives T12 after the refresh; no special UI.
- Non-macOS builds: none of this renders (REQ-STEAM-01).

## 9. How it is checked
Real-page screenshots: the Engineer adds ui-shots scenarios fed by the mock (`mock.js`) with a Steam status and Steam games, at least: `library:menu:steam-setup`, `library:menu:steam-open`, `steam:intro`, `steam:nospace`, `steam:working`, `steam:signin`, `steam:ready`, `steam:failed`, `settings:data:steam`, `settings:data:steam-confirm`, `library:menu:steam-game`, `library:steam-wait` (W1, W2, W2b, W3), `home:steam-wait`, `library:steam-failed`, `library:quick-exit:steam-game`, `library:menu:steam-updating`, and (added 2026-12-22 after the slice 2 review, to close what it could not judge) `home:steam-game` (Home, `#home,steamgames`, Sample Puzzle Lab focused: caption line, then its "…" menu open), `home:steam-updating` (Sample Outpost focused: the "Unavailable" tile chip, `Unavailable Updating in Steam` in the panel, the locked Play, its "…" menu), `library:details:steam-game` and `library:details:steam-updating` (Library, the game selected, the details panel scrolled to its end so the system line and every button from Play to "Uninstall in Steam…" are in the picture), run at 1280x800, 720x800 and 1000x640 (Home also 1920x1080), sidebar expanded and rail; saved under `real/`. Without them the Look checks are "unrun". VST-47b, 47c, 47d and 62g (added 2026-12-22) are behaviour checks: a store or component test with a scripted `busy` answer is enough (no picture); 47c needs the wait held open (the `#steamplay=w2` mock route does that).

### 9.1 Measurable criteria (VST = visual, Steam). Tester; headless viewport, `getBoundingClientRect`, `getComputedStyle`. Dark theme only (section 5).

Entry point and no clutter:

| ID | State / window | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VST-1 | no Steam setup; Library, Home, Settings (every tab), sidebar expanded and rail | whole DOM | visible text containing "Steam" | none, except the Add games menu row when the menu is open | exact |
| VST-2 | Add games menu open, 1280x800 | the Steam row | index among `menuitem`s; previous row's text | 4th; `Install a Windows game…` | exact |
| VST-3 | same, sidebar at its default width (224 px; `localStorage` `vuretro.sidebar` unset), each Steam state (SM1, SM2, SM3) | the Steam row vs the "Install a Windows game…" row (the reference) | (a) padding (all four sides), `font-size`, `font-family`, `font-weight`, `line-height`, `gap`, `border-radius`; icon `svg` width and height; (b) row `left` and `width`; icon `left`; text `<span>` `left`; (c) Steam row height | (a) equal to the reference (9 10 9 10; 13 px; 1.45 → 18.85 px; 10; 8; 16 x 16); (b) equal to the reference; (c) one line: `padding-top + padding-bottom + 1 × line-height` = 36.85 px; the text `<span>`'s height = 1 × line-height = 18.85 px (one line; the span is a flex item, so count lines by its height, not by `getClientRects()`) | (a) exact; (b) +/- 0.5; (c) +/- 1 |
| VST-3b | same, sidebar at `SIDEBAR_MIN` (180 px), SM2 ("Setting up Steam…", the longest label) | the Steam row | height vs its own line count | `18 + n × 18.85`, where n = round(the text `<span>`'s height / 18.85) (wrapping is allowed here, like every row of this menu; no ellipsis, no clipping: `scrollWidth` <= `clientWidth` of the span) | +/- 1 |
| VST-4 | same, hover | the Steam row | background; colour | `--accent` at 12 % over `--surface-2`; `--accent` | exact |
| VST-5 | state not set up / running / set up | the Steam row | text | SM1 / SM2 / SM3 | exact |
| VST-6 | rail | sidebar | any Steam row or icon | none | exact |
| VST-7 | non-macOS build (component test with the platform flag) | Add games menu, Storage, game menu | Steam rows | none | exact |

Dialog:

| ID | State / window | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VST-8 | every dialog state, 1280x800; 720x800; 400x800 | dialog box | width | 480; 480; 360 | +/- 1 |
| VST-9 | every state | dialog box | horizontal centre vs window centre; vertical centre vs window centre | equal; equal | +/- 1 |
| VST-10 | every state | dialog box | `padding`; `border-radius`; border; `background-color`; `backdrop-filter` of scrim | 24; 14; 1 px `--border`; `--surface` alpha 1; `none` | exact |
| VST-11 | every state | chip; title | chip 36 x 36, chip left = box left + 25 (1 + 24), chip top = box top + 25; title left = chip right + 12; title font | 18/24 600 | +/- 1 |
| VST-12 | intro | lead top - header bottom; facts top - lead bottom; buttons top - facts bottom | px | 16; 16; 24 | +/- 1 |
| VST-13 | every state | every child of the box | left edge; right edge | = box left + 25; <= box right - 25 | +/- 1; 0 |
| VST-14 | every state | buttons row | right edge of the last button | box right - 25 | +/- 1 |
| VST-15 | every state | buttons | height; radius; gap between neighbours; font | 36; 10; 10; 13 px 600 | +/- 1 |
| VST-16 | working | "Stop setup" | left edge | box left + 25 | +/- 1 |
| VST-17 | intro; nospace (deferred, not in S1); working; sign in; ready; failed | `document.activeElement` on appearance | the button | Set up Steam; Cancel; Close; Close; Close; Try again | exact |
| VST-18 (deferred, not in S1; S1 checks the intro's fact 2 = SD4s) | nospace | primary | `disabled`; fact 2 icon | true; the warning triangle, `--bad` | exact |
| VST-19 | working, sign in, ready, failed | steps | count; texts | 5; SS1..SS5 | exact |
| VST-20 | working | step rows | done glyph ✓ `--ok`, label `--muted` 400; current spinner + label `--text` 600 + `aria-current="step"`; to-do hollow circle + `--muted` 400 | as stated | exact |
| VST-21 | every step state | each row | visually hidden state word | SD21 for its state | exact |
| VST-22 | working, `percent` = 40 for `engine` | step 1 | detail text; bar `width` / track width | `Getting the Windows engine: 40 %`; 0.40 | exact; +/- 0.01 |
| VST-23 | working, `percent` null | current step | text matches `/\d+ ?%/`; bar | false (no invented progress); the indeterminate bar | exact |
| VST-24 | sign in | callout | top - steps bottom; padding; radius; text | 16; 12 14; 10; SD14 + SD15 | +/- 1 |
| VST-25 | failed | failed row | glyph ✕ `--bad`; label weight | as stated; 600 | exact |
| VST-26 | failed | notice | border colour; top - steps bottom; role | `--bad`; 16; `alert` | exact; +/- 1 |
| VST-27 | failed, a 110-character path | path | wraps; `scrollWidth - clientWidth`; `user-select` | yes; 0; `text` | exact |
| VST-28 | every state | box | `scrollWidth - clientWidth` | 0 | 0 |
| VST-29 | 1280x500 (short) | box | height; `overflow-y` | <= 86vh (430); `auto` | +1 |
| VST-30 | focus via keyboard | any dialog button | outline | 2 px solid `--accent`, offset 2 | exact |
| VST-31 | hover | secondary button; quiet button | background | `color-mix(--surface-2 70%, --text 6%)`; `--text` at 8 % with colour `--text` | +/- 0.01 alpha |
| VST-32 | Esc | intro; working | dialog; setup state | closed, no setup started; closed, setup still running (the menu row reads SM2) | exact |
| VST-33 | close | focus | `document.activeElement` | the Add games "…" button | exact |

Wait card:

| ID | State / window | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VST-34 | Library 1280x800, expanded and rail | card | left; window height - bottom; width | 20; 20; 350 | +/- 1 |
| VST-35 | 720x800; 300x800 | card | width | 350; 260 | +/- 1 |
| VST-36 | W1..W3 | card | padding; gap between children; title font; track height | 12 14; 8; 13/19 600; 6 | +/- 1 |
| VST-37 | W2, W2b | body; W1, W3 text | font / colour | 13/19 `--text-2`; 12/17 `--muted` | exact |
| VST-38 | W2 | buttons | height; right edge vs card content right; gap; order | 28; equal; 8; Open Steam, Stop waiting | +/- 1 |
| VST-39 | W1 → W2 → W3 | card | left and bottom while the state changes | unchanged | +/- 1 |
| VST-40 | Play pressed, game running after 0.8 s (mock) | card | ever in the DOM | no | exact |
| VST-41 | Play pressed, still waiting at 1.0 s | card | in the DOM | yes, from 1000 ms | +/- 100 ms |
| VST-42 | Home 1920x1080, 1280x800, 1000x640 | card | left; bottom; width | 5 % of width; Play top - 24u; the value of `--home-slot` on `document.documentElement` at that moment (restated 2026-12-22: the figure depends on the progress panel; with the `#steamplay` mock: 760, 532, 532; the mockup's 491.2 at 1000x640 is for a panel with a thumbnail) | +/- 1 |
| VST-43 | Home, same windows | card | intersection with Play, "…", the panel, the shelf frame + 16u, the top bar | none | 0 |
| VST-44 | Home 1280x800 | title; body; buttons | font-size | 16.8; 14; 14 (24u, 20u, 20u) | +/- 0.1 |
| VST-45 | Home, while waiting | Play | text; `aria-disabled`; `disabled` | `Starting…`; `true`; absent (PLAY-LOCK-01 4.1: a gamepad keeps the focus) | exact |
| VST-46 | card shown | page | `document.activeElement` | unchanged from before it appeared | exact |
| VST-47 | Stop waiting pressed | card; Play; lock | presence; Play enabled; another game's Play | removed; enabled; enabled | exact |
| VST-47b | `play_steam_game` answers `busy` with the page in each routing state of 2.8: (1) Steam state `settingUp`; (2) the game's `steam.playable` false; (3) another game in `app.playing`; (4) none of these | toast; message card; overview reload | text and kind; presence; called | (1) T14 info; (2) T14u info; (3) T14b info; (4) T14u info and the overview reloaded once; in every case exactly one toast, no message card, no text containing "busy", T10 or a raw answer | exact |
| VST-47c | Steam wait on for game G (W1, W2 and W3 each; Library 1280x800 and Home 1280x800); a second Play on G by tile double-click, Enter on the tile, the Continue card's Resume, the details Play, the menu Play row (Library) and Play (Home) | `play_steam_game` calls; toasts; card | count; count; presence, left, bottom, title | 1 (unchanged); 0 new; still present, same left/bottom, same title | exact; exact; exact, +/- 1 |
| VST-47d | Steam wait on for game G; Play on another game H answered `busy` | G's card; toast | presence, title; text | unchanged; T14b with `{title}` = H's title | exact |
| VST-48 | Esc with the card shown (Library) | card | presence | still shown | exact |
| VST-49 | `prefers-reduced-motion: reduce` | track bar; spinner | animation | none (bar still, centred, opacity 0.6) | exact |
| VST-49b | card appears (Library and Home), motion allowed; then with `prefers-reduced-motion: reduce` | card | `animation-name`, `animation-duration`, animated property; the same under reduce | a fade on `opacity` only, 200 ms (no `transform`, no slide), as the quick-exit card's `qx-in`; `none` | exact; +/- 10 ms |

Message card, quick exit, Library and menus:

| ID | State / window | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VST-50 | PF1, PF3, QXS1 | Open Steam row | top - body bottom; left vs body left; height | 10 (Home 12u); equal; 28 (Home 40u) | +/- 1 |
| VST-51 | QXS1 with log | log row top - Open Steam bottom | px | 10 | +/- 1 |
| VST-52 | PF1 | log row | presence | absent | exact |
| VST-52b | PF2, PF4, PF5 with a `log`; the same without | log label; log row | text; presence | `Log` (SD20, never QX5); present with a log, absent without (and then no "The log below may say more." in the body) | exact |
| VST-53 | all PC-QUICKEXIT-1 checks VQ-1..VQ-46 | the card with Steam strings | as there | as there | as there |
| VST-54 | Steam game quick exit, every `cause` value | body | text | QXS1 / QXS1b / QXS1c by `runSecs`; never contains "start the Steam client", "running" + "Steam client", "OnlineFix", "emulator" | exact |
| VST-55 | Library grid, Steam game | tile sub-line | text | `PC (Windows) · Steam` | exact |
| VST-56 | Library grid, Steam game | tile | any badge element other than star/lock | none | exact |
| VST-57 | Home, Steam game focused | caption line | text starts with | `PC (Windows) · Steam` | exact |
| VST-58 | Library menu of a Steam game | rows | labels in order | Play, Add to favorites, Rename…, —, Show in folder, Open Steam, —, Uninstall in Steam… | exact |
| VST-59 | Home "…" menu of a Steam game | rows | labels in order | Set a cover…, Add to favorites, Rename…, —, Show in folder, Open Steam, —, Uninstall in Steam… | exact |
| VST-60 | same menus | rows absent | Apply patch…, Select…, Program and Windows settings…, Retry Windows components, Wine tools, Open folder, Remove from library… | none present | exact |
| VST-61 | Steam game open or starting | Uninstall in Steam… | `disabled` | true | exact |
| VST-61b | Steam game open or starting; Delete key pressed on its tile in the Library grid (Home has no Delete key for any game, by design; not checked there) | toast; `steam_uninstall_game` calls | text, kind; count | T5c with `{title}` = the game's shown title, info; 0 (one toast per press, no T2) | exact |
| VST-62 | details panel, Steam game | buttons | "Run the disc’s installer…" absent; "Uninstall in Steam…" present, class danger | as stated | exact |
| VST-62b | Steam game with `steam.playable` false | tile lock; details Play; Home Play and panel; menu Play row | the existing blocked look with reason U1; `Play (unavailable)` disabled; `Open Steam` enabled | exact |
| VST-62d | details panel, Steam game (F-1) | `dt` "File" and its `dd` | presence; any visible text matching `/^steam:\d+$/` in the panel | absent; none | exact |
| VST-62e | details panel, Steam game blocked with U1 (F-3) | "Open Cores & BIOS" button | presence | absent (a blocked non-Steam game still shows it) | exact |
| VST-62f | Uninstall in Steam… rejected with `notSetUp` / `steamDidNotStart` / `other` / `notInstalled`; resolved (F-4) | toast | text, kind | T13 info / T10 error / T10 error / none (overview refreshed) / T2 info | exact |
| VST-62g | Uninstall in Steam… rejected with `busy`: page Steam state `settingUp`; any other state (revision 2026-12-22) | toast | text, kind; count | T5d info; T5c info; one toast, never T10 | exact |
| VST-62c | a `pc-preparing` line L1 / L2 / L3 | wait card | state | W1 / W2 / W3 (never `stepText`'s "Starting the game") | exact |

Disk space and Remove:

| ID | State / window | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VST-63 | Steam set up, Data tab, 1280x1000 | Steam group | header text; hint text; row label | SR1; SR2; SR3 for the count | exact |
| VST-64 | same | "Remove Steam…" button | height, padding, radius, font vs the "Clean" button of another group | equal | +/- 0.5 |
| VST-65 | same | group order | by size, as the other groups | the existing sort | exact |
| VST-66 | no Steam setup | Disk space | a Steam group | none | exact |
| VST-67 | Remove Steam… pressed | dialog | title, message, warn, note, buttons | RC1, RC2, RC3/RC3b (none at 0 games), RC4, RC5; danger tone | exact |
| VST-68 | Steam game open; setup running | press Remove Steam… | toast; confirmation | T5 / T5b; no confirmation box | exact |

Strings and safety:

| ID | State | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VST-69 | every state of this spec | all new strings | text equals section 7 | exact | exact |
| VST-70 | every state, including a raw-log fixture | all text of the dialog, cards, toasts | contains none of `http`, `://`, `wine`, `err:`, `fixme:`, `[S_API`, `c0000`, `exit code`, a 32+ hex run | none | exact |
| VST-71 | every component of the feature | DOM | `input`, `textarea`, `[contenteditable]` for credentials | none | exact |
| VST-72 | all | text over backgrounds (section 5 pairs) | contrast | at least the section 5 values | never below 4.5 (text), 3.0 (glyphs, ring) |

## 10. What the page needs from the backend (mapped to the accepted contract)
I designed first to assumed names; the TA's `tech-design.md` (sections 5.4, 6.2, 7.1, 7.2, 7.5) arrived while this spec was written, and I adopted its names. Rechecked on 2026-12-21 against the accepted tech design (approved for build) and `docs/02-architecture/INTERFACE-SPEC.md` 2.8: names, payloads, kinds and events match; two command names in 2.3 and 2.6 of this spec were wrong (`steam_open`, `steam_uninstall`) and are now `open_steam` and `steam_uninstall_game`. Mapping:

| What the page needs | TA contract | Used for | Match |
|---|---|---|---|
| show the entry at all | `steam_status().available` (false off macOS) | 2.1, VST-7 | yes |
| entry label and dialog state | `SteamStatus.state`: `notSetUp` -> SM1 + intro; `incomplete` -> SM1 + intro with SD2r; `settingUp` -> SM2 + working; `stopped` / `starting` / `signedOut` / `ready` / `stopping` -> SM3; plus event `steam-state` | 2.1, 2.2 | yes |
| setup steps and progress | event `steam-setup-progress {step, percent}`: `space` / `engine` / `prefix` / `windows10` -> step 1; `download` -> 2; `install` -> 3; `firstStart` -> 4; `setup_steam` resolved `signedOut` -> 5 (sign in), `ready` -> ready | SS1-SS5, SD8, SD9 | yes (percent instead of byte counts: the strings use the percentage) |
| setup failure | `setup_steam` rejects `SteamIssue {kind, needed?, free?, log, logShown}` (`needed`/`free` only for `noSpace`) | SF1-SF7, log row | yes; every one of the 16 kinds is now mapped (2.8) |
| Stop setup | `cancel_steam_setup` | 2.2, T9 | yes |
| Open Steam | `open_steam` (errors as `SteamIssue`) | 2.3, T1, T10 | yes |
| Steam games | `GameView` with `source: "steam"`, `steam: {app_id, playable}`, `path: "steam:<appid>"`, `system: "windows"`, `imported: false`, `size`; first downloads not listed | 2.5, 2.6, U1 | yes |
| new games | event `steam-games-changed` -> the page reloads the overview; the page diffs the `steam:` keys to word T3/T3b | T3 | yes (the diff is the page's) |
| Play and its waits | `api.launchGame(path)` routes `steam:` keys to `play_steam_game`; `pc-preparing` lines L1-L3, `pc-prepared`, `game-exited` | 2.7, W1-W3 | yes; the line texts are set in section 7 |
| Play failures | `play_steam_game` rejects `SteamIssue` | PF1-PF5, T12-T14 | yes |
| Stop waiting | the existing stop request, seen by the waits as `cancelled` | 2.7 | yes |
| quick exit through Steam | ADR-007 payload unchanged; `game` starts with `steam:` | QXS1 | yes |
| uninstall one game | `steam_uninstall_game {key}` | 2.6, T2 | yes |
| space, Remove | `steam_space() -> {bytes}`, `remove_steam() -> {freed}` (refuses `busy`), `SteamStatus.games` | 2.4, SR3, RC2, RC3, T6 | yes |

Requests to the TA (small; none blocks this spec, each has a fallback that is already designed). Answers as read in the accepted contract, 2026-12-21:
1. **Space before setup**: `steam_status` (or a new cheap call) returns `needed` and `free` bytes so the intro can say them (SD4) and disable Set up Steam (SD4c). Fallback: the intro shows SD4b without figures (the need as the TA's constant: 4 GB, or 5 GB without the engine), and too little space appears as SF6 right after the press (step 0 is instant). **Not in the accepted contract** (`SteamStatus` is `{available, state, games}`): S1 uses the fallback, fact 2 = SD4s; `setup-nospace`, SD4, SD4c and VST-18 are deferred.
2. **Signed in after setup**: while the dialog shows the sign-in state, the supervisor keeps asking the signed-in question (the 2 s `reg query` of the Ready wait, bounded by `SIGN_IN_LIMIT`) and emits `steam-state` `ready`, so the dialog can move to "ready" by itself. Fallback: the dialog stays on the sign-in state (still true). **Not stated in the accepted contract**: `steam-state` comes from the supervisor's probe, and the signed-in `reg query` runs "only when asked (Ready wait in setup or Play, never while idle)" (TA 4.2), so whether the supervisor ever sends `ready` after a sign-in made with the dialog open is open; S1 designs for the fallback (the dialog may stay on "Sign in to Steam"; the next Play waits as in 2.7). A question for the TA, not a blocker.
3. **Disk space**: the Steam setup appears in the Disk space list as its own group (either a `storage_report` item `{group: 'steam', label, bytes}` or the page adds it from `steam_space` and `games`), and is not also counted under another group ("Other" or a leftover). The TA chooses which. **Answered**: a `storage::report` item, group `steam`, "not cleanable (removal is `remove_steam`)" (TA section 1); the page renders it as 2.4 says.
4. `remove_steam` returning `busy`: the page needs to know whether the cause is a game or the setup to word T5 / T5b; it can tell from its own state (a Steam game in `app.playing` / starting, or `SteamStatus.state == settingUp`), so no payload change is required.

## 11. Screenshot review (before vs mockup) and known differences
The feature is not built; there is no `real/` folder yet. Review of `before/` (the real UI at e27da39) against the mockups:

| # | Where | Before (real) | Mockup | Kind |
|---|---|---|---|---|
| R-1 | Add games menu | 6 rows: Import ROM files…, Import a folder…, Install a Windows game…, Link a folder…, Data and backup… (+ separators) | one row added after "Install a Windows game…" | the change |
| R-2 | Data tab, Disk space | groups Windows games, Left behind… | a Steam group first (largest) and a larger total | the change; the total "23.4 GB" is a patch over the real "9.2 GB" |
| R-3 | Library tile sub-line of a Windows game | `PC (Windows)` | `PC (Windows) · Steam` | the change (patched over the real text) |
| R-4 | Home caption, Play | Sample Shooter, Neo Geo, "Resume" | Sample Runner (the mockup still draws its old name, Mega Man X8), Steam line, "Starting…" | mockup shortcut: the caption and Play are patches; **the shelf frame and the progress panel still show Sample Shooter** (a real Steam game would be in the frame, and a never-played Windows game shows no play-time row and no thumbnail) |
| R-5 | Add games menu | — | "Install a Windows game…" wraps to two lines in the mockup | **confirmed in the real page** (Tester test plan D2, 2026-12-22: 55.69 px on `main` e57ff12 at 1280x800, default sidebar): the wrap is real, not a font shortcut. An existing defect, outside STEAM-1 (12.5); VST-3 restated to not depend on it |
| R-6 | Wait card on Home | the setup card is at left 20 / bottom 20 on Home today (would overlap Play and "…", BASE-RETRY VW-BR-26) | the Steam wait card is in the Home slot | a deliberate difference from the existing setup card; the general setup card on Home is an existing open point, not fixed here (section 12.5) |
| R-7 | Fonts | bundled fonts | machine fallbacks | heights in section 4 may move by a line |

**Slice 2 (Steam games in the library), reviewed 2026-12-22** on branch `feature/STEAM-1-slice2-library` at ba5c515 (`real/library-menu-steam-game.png`, `real/library-menu-steam-updating.png` at 1280x800; the same two re-made by the Designer at 720x800, not kept). Full review: `docs/03-design/reports/designer/2026-12-22-review-steam1-slice2.md`.

| # | Element | Mockup (`library-steam-menu`) | Real | Verdict |
|---|---|---|---|---|
| S2-1 | tile sub-line (VST-55) | `PC (Windows) · Steam` | the same text and style; a non-Steam PC game keeps `PC (Windows)` | matches |
| S2-2 | tile badges (VST-56) | star and lock only | none added; the updating game has the existing lock corner, title U1 | matches |
| S2-3 | tile art | monogram plate | monogram plates (no exe icon asked for `steam:` keys) | matches |
| S2-4 | Library menu (VST-58, VST-60) | 6 rows, 2 separators, hints ⏎ F ⌫, red "Uninstall in Steam…" | identical; no Wine, drive or retry rows | matches |
| S2-5 | updating menu (VST-62b) | not drawn | `Play (unavailable)` disabled, first focus "Add to favorites" (existing blocked behaviour), Open Steam enabled | matches 2.5 |
| S2-6 | details system line (SL1) | `PC (Windows) · Steam · {size}` | `PC (Windows) · Steam · 12.8 GB` | matches |
| S2-7 | details File row | not drawn | `steam:620` in mono | spec gap, fixed by F-1 (row hidden; VST-62d), for the Engineer |
| S2-8 | framing | menu at the right edge, panel closed, Sample Runner as the Steam game | panel open, Sample Puzzle Lab / Sample Outpost from `#steamgames` | test data, not design; pictures made before 2026-12-23 show the old names (Mega Man X8, Portal 2, Half-Life 2) |
| S2-9 | 720x800 | not drawn | menu inside the window, nothing clipped; the squeezed Library with the panel open is today's layout | no new issue |
| S2-10 | Home caption, Home menu, Home U1 look, details buttons, toasts T2/T3/T3b/T10 | — | no picture (code and unit tests only) | unjudged; the new scenarios in section 9 close it |

**Slice 3 (Play through Steam), reviewed 2026-12-22** on branch `feature/STEAM-1-slice3-play` at 6f8e497 (`real/library-steam-wait-w1|w2|w3.png`, `real/home-steam-wait.png`, `real/library-steam-failed.png`, `real/library-quick-exit-steam-game.png` at 1280x800; re-made by the Designer from a `git archive` copy at 720x800, 1000x640 and Home 1920x1080, not kept). Full review: `docs/03-design/reports/designer/2026-12-22-review-steam1-slice3.md`.

| # | Element | Mockup | Real | Verdict |
|---|---|---|---|---|
| S3-1 | W1 / W2 / W3 card, Library (VST-34..38) | `wait-cards`, `library-wait-signin`: 350 wide, left 20, bottom 20; W1/W3 139 high, W2 181 | 350 x 181 at (20, 599) for W2 at 1280x800, 720x800 and 1000x640; W1/W3 about 137; titles, texts, button sets and order exact; 1 s delay measured 1010-1022 ms | matches (height within a line of fallback fonts) |
| S3-2 | W2 on Home (VST-42..45) | `home-wait-signin`: 532 x 163.7, Play "Starting…" | 532 x 163.7 at (64, 489.9) at 1280x800; 760 x 234 at 1920x1080; 532 at 1000x640 (the mock's panel has no thumbnail, so `--home-slot` is 532, not the mockup's 491.2; VST-42 restated); no overlap with Play, "…", the panel or the frame; Play `Starting…` disabled | matches |
| S3-3 | PF1 message card (VST-50, 52) | `library-failed-signin`: 380 wide, Open Steam 10 under the body, no log row | 380 x 140; Open Steam 10 px under the body, 28 high; no log row | matches |
| S3-4 | QXS1 quick exit (VST-50, 51, 54) | `library-quickexit-steam`: QXS1 body, Open Steam, log row 10 under | identical anatomy; 380 x 248 (the longer title wraps to two lines; mockup 235 with a one-line title) | matches |
| S3-5 | tile sub-line and details panel in the shots | `PC (Windows) · Steam`, no File row | `PC (Windows)` and File `steam:1245620` | the branch is cut before slice 2 (c0e7190); these come with slice 2 at merge, not a slice 3 difference |
| S3-6 | Continue card "Resume" during the wait | Sample Shooter in the Continue card (not the waiting game) | the waiting Steam game is in the Continue card with an enabled-looking "▶ Resume"; pressing it removes the wait card (code read) | **must-fix F-1** (2.7 rule added); the look itself is PLAY-LOCK-01's (not built) |
| S3-7 | card appearance | fade in 200 ms (section 6) | appears at once, no fade | later, F-3 (VST-49b) |
| S3-8 | Home at 720x800 (u 0.5) | not drawn | card 380 x 117; smallest text 10 px | the Home scale's existing floor (as the quick-exit card and banner on Home); not new here |

To be filled for slice 1 (dialog, Disk space, menu row): real vs mockup, per state, as PC-QUICKEXIT-1 section 11.

## 12. Open points
### 12.1 For the stakeholder: approve this screen spec (new dialog), and the entry point — DECIDED 2026-12-21: A ("theo khuyến nghị, duyệt spec màn hình Steam")
| Option | Where "Set up Steam" lives | What a non-Steam person sees | Pros | Cons |
|---|---|---|---|---|
| **A (recommended)** | one row in the Add games "…" menu, which becomes "Open Steam" after setup | nothing until they open that menu; then one row | no clutter; where every other way of adding games is | one click to discover (the "…" button) |
| B | a "+ Steam" button in the Library toolbar | a button on every Library visit | most visible | permanent clutter for everyone who does not use Steam |
| C | a Steam section on Settings > Data | nothing on the main screens | out of the way | wrong place to look for "get my games"; feels like a setting |

### 12.2 For the stakeholder: a game still downloading in Steam — DECIDED 2026-12-21: A
| Option | What the person sees | Pros | Cons |
|---|---|---|---|
| **A (recommended)** | not in the library until Steam has finished installing it | no unplayable tiles; no progress the app cannot show truthfully | the game "appears later"; the setup's ready text says so |
| B | in the library, dimmed, with "Installing in Steam" and Play disabled | the person sees it is coming | a new tile state for a first download (TA 5.1 does not list such games today, so the backend would change too); the progress would be a second copy of what Steam's window shows |

### 12.3 For the BA (wording vs REQ-STEAM-20) — OPEN
For a game started through vuretro's Steam, the quick-exit body is QXS1 for every cause, including `onlineFix` and `steamClient` (2.9). I read "the cause rules are otherwise unchanged" as the backend's detection, not the wording. If the BA wants the OnlineFix files named for a Steam game too, QXS1 gets the files sentence of QX3 without its last two sentences; no other change.

### 12.4 For the PM/stakeholder later: quitting while Steam downloads — DECIDED 2026-12-21: not in S1
Q-05 = A closes Steam on quit, which also stops a download running in Steam. This design adds no quit warning. If wanted later: a confirmation on quit only while Steam is downloading (needs the backend to know that). Recommendation: not in S1.

### 12.5 Existing gap seen while designing (for the PM's backlog, not fixed here)
The setup card (`DownloadBanner.svelte`) is `left: 20px; bottom: 20px` in every view, including Home, where Play and "…" sit at the bottom left within 5 % margins (BASE-RETRY VW-BR-26 left it to be measured). The Steam wait card avoids it by using the Home slot; the generic setup card on Home should get the same rule. To be logged by the PM if the Tester's measurement shows the overlap.

Second gap (added 2026-12-22, from the Tester's D2): at the default sidebar width (224 px) "Install a Windows game…" wraps to two lines, so that one row is 55.7 px high while every other row of the menu is 36.85 px; rows of one menu should be one line at the default width. Proposed backlog text for the PM (state "New", level 1, Designer then Engineer):
> Add games "…" menu: "Install a Windows game…" wraps to two lines at the default sidebar width (row 55.7 px vs 36.85 px for the others); make every row one line at the default width (the Designer specs how: let the menu grow to its content beyond the sidebar's width, or a shorter label).

A shorter label is a user-visible wording change and would go to the stakeholder as an options table; not decided here.

## 13. Not verified
- Nothing of the real page was rendered with these parts (not built); no ui-shots scenario exists yet.
- The mockup's fonts are machine fallbacks for Inter and JetBrains Mono, so line breaks and heights (section 4) may differ by a line.
- Contrast values are computed from the tokens, not measured on screen.
- Steam's own windows (sign-in, QR, Steam Guard, uninstall confirmation) were not seen past E1's sign-in form; the wording about the QR code, codes by email or the mobile app, and Steam asking to confirm an uninstall is from documentation-level knowledge (spike), not seen in this app.
- Section 10 maps to the accepted tech design and INTERFACE-SPEC 2.8 as read on 2026-12-21; points marked [G-1] there may still change the adapter, not these contracts. Of the four requests: 1 not granted (fallback used), 2 unclear (fallback used), 3 answered, 4 needed no change.
- SD4s ("about 5 GB") is a page constant mirroring the TA's `SETUP_NEEDS` + engine; it must change if that constant changes.
- No pad, screen reader or reduced-motion run.
