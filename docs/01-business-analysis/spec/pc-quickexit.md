---
id: SPEC-PC-QUICKEXIT
status: approved
date: 2026-12-21
approved: 2026-12-21 by the stakeholder (vuvn), "theo khuyến nghị, duyệt hết"
author-role: ba
sources: >
  backlog row PC-QUICKEXIT-1 (Selected by the stakeholder 2026-12-21, "theo khuyến nghị, chọn PC-QUICKEXIT-1 làm luôn");
  Domain-expert report docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md (RULE-WINE-01..06, confirming run 2026-12-21);
  BA read of the code at head 077a178 (not run): crates/core/src/service.rs watch()/finish() ~2387-2434; crates/core/src/ports.rs Exit/GameProcess;
  crates/library/src/adapters/launcher.rs Runner::poll, spawn_native; crates/library/src/adapters/wine_installer.rs spec() ~575-662 (WINEDEBUG "-all", wineserver -k stop);
  crates/library/src/archive/decide.rs ("onlinefix" scene folder token); crates/core/src/paths.rs native_log; src-tauri/src/commands/launch.rs watch();
  docs/02-architecture/INTERFACE-SPEC.md (game-exited payload `()`); docs/03-design/UI-LAUNCHCARD/screen-spec.md (no raw tool output); docs/09-user-guide/TROUBLESHOOTING.md
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); UI-LAUNCHCARD-TEXT; PLAY-LOCK-01 (docs/01-business-analysis/spec/play-lock.md); screen spec (Designer, to come)
---
# A Windows game that closes right after it starts is explained, not silent

Status approved by the stakeholder on 2026-12-21 ("theo khuyến nghị, duyệt hết": approve everything as recommended). That answer also closed Q-01 = A and Q-02 = A and set the level (see "Level" and "Open questions"). Q-03..Q-09 stay open; their answers may refine this spec through a revision. Sourcing labels: "observation" = what was seen on the stakeholder's Mac (Domain-expert report) or read in the code (nothing was run by the BA); "documentation" = community or vendor knowledge reported by the Domain expert; "decision" = the stakeholder's choice; "hypothesis" = not confirmed, with a question ID. No reference source with a restricted licence was used; nothing was read from any crack's code (only file names and the ini values the Domain expert listed).

## Problem (observation)
BlazBlue Cross Tag Battle, installed from an archive, is started with Play. The Windows program starts, ends by itself after about 4-5 s, and no window ever appears. The app says nothing: the Play button returns, play time grows by 5 s, and that is all. The cause (confirmed by one debug run on 2026-12-21) is that this release uses the OnlineFix crack, which needs the Windows Steam client running; with no Steam client, `steam_api.dll` reports `[S_API FAIL] SteamAPI_Init() failed` and the game ends with `c0000409`. With the default `WINEDEBUG=-all`, `logs/native.log` holds only MoltenVK lines, so even the log does not explain it.

## Words
- PC game: a Windows game started through Wine (`launch_pc` -> `spawn_native`), not a libretro game, not a native macOS program, not the demo.
- Run time: the seconds from the moment the game's process is started (after the setup card ends, after `spawn_native` returns) to the moment the app sees it ended. Setup time (winetricks, renderer download) is not part of it.
- Ended by itself: the process ended and the person did not ask it to stop (no Stop button, no stop keys `CommandOrControl+Alt+Q`, no Quit of the app).
- Quick exit: a PC game that ended by itself with a run time under the threshold T (REQ-QEXIT-01).
- Known cause: a cause the app can name from evidence on disk or in the log of that launch (REQ-QEXIT-04, -05).

## What I read in the code (observation; read only, nothing run)
- `App::watch()` (`service.rs`) polls the process; when it ends it breaks out of the loop, discards the `Exit { success, detail }` value, and calls `finish()`, which adds play time. The Tauri `watch()` (`launch.rs`) then emits `game-exited` with an empty payload `()` (INTERFACE-SPEC.md line 222). So today the page cannot know how long the game ran, how it ended, or why.
- `stop_requested` is the only signal of "the person asked it to stop"; it is cleared when used. A run that ends by itself never sets it.
- `spawn_native` creates `logs/native.log` fresh at each launch (stdout and stderr of `wine`). The log of a quick exit is therefore only valid until the next launch of any PC or native game.
- `wine_installer::spec` starts the game three ways: `wine <program>` (window of its own, `zoom`, the BBTAG case), `wine explorer /desktop=Game,<size> <program>` (DXMT), and `wine explorer /desktop=Game,<size> cmd /c <program>` (default). After `wine` ends, `wineserver -k` is run, which ends every Windows process of that prefix.
- `decide.rs` already knows `onlinefix` as a scene/crack folder name (archive layout only; it does not look for OnlineFix files next to a program).
- The game's window: the app can find it only through macOS Accessibility (`front.rs` `zoom_wine_window`), which needs a permission the person may not have given. So "a window was shown" is not reliably known today.

## Domain rules used (from the Domain-expert report 2026-12-21; to be moved by the Domain expert into `spec/domain-wine.md`, which does not exist yet)
- RULE-WINE-01: An OnlineFix release (`OnlineFix.dll` and/or `OnlineFix.ini` next to the program, a `winmm.dll` proxy, `FakeAppId=480`) needs a running, logged-in Windows Steam client; without one it may exit with no message. Confirmed for BBTAG (observation, run 2026-12-21); for every OnlineFix release: documentation.
- RULE-WINE-02: A release with a standalone Steam emulator (RUNE, Goldberg-style) needs no Steam client. Confirmed (observation, BBCF 7312 s played).
- RULE-WINE-05: With the default `WINEDEBUG=-all`, `logs/native.log` cannot explain a silent exit. Confirmed (observation).
- RULE-WINE-06: A game that exits within seconds right after `[S_API FAIL] SteamAPI_Init() failed` is failing on its Steam layer, not on Wine. Marker string: `[S_API FAIL]`. Confirmed (observation, one run, with `WINEDEBUG=err+all,+seh,+loaddll`).

## Requirements

### Detecting a quick exit
- REQ-QEXIT-01 (observation + hypothesis Q-03; source: DE report, BBTAG exit at ~4-5 s): A PC game whose run time is under T seconds and that ended by itself is a quick exit. Proposed T = 10 s, a fixed value in the code (not a setting).
  - Given a PC game ends by itself after 4 s, Then it is a quick exit.
  - Given a PC game ends by itself after T + 1 s or later, Then it is not a quick exit and nothing new is shown (today's behaviour).
  - The boundary is pinned by a test: run time T - 1 s is a quick exit, run time T s is not (or the reverse, as the TA fixes it; the test states which).
- REQ-QEXIT-02 (observation; source: code reading, `stop_requested`): A run the person ended is never a quick exit, whatever its run time.
  - Given the person pressed Stop or the stop keys 3 s after Play, When the game ends, Then no quick-exit message is shown.
  - Given the person quit the app while the game ran, Then no quick-exit message is shown at the next start.
- REQ-QEXIT-03 (hypothesis Q-04, Q-05; source: code reading): The exit status is not a condition of a quick exit, because through `explorer /desktop ... cmd /c` the status of `wine` may not be the game's (BBTAG exited with status 9 in the `zoom` mode; other modes unverified). The status is recorded (REQ-QEXIT-09) but a quick exit with status 0 is still a quick exit.
  - Given a PC game ends by itself after 3 s with status 0, Then it is a quick exit.
  - Given the same with a non-zero status, Then it is a quick exit.
  - If the Domain expert or the TA show that the status is reliable in every start mode, this requirement may be narrowed by a spec revision; not before.
- REQ-QEXIT-04 (observation; source: DE RULE-WINE-01, stakeholder's backlog row): The app looks for a known cause on disk, at least the OnlineFix files next to the program.
  - Given the program's own folder (the folder the game is started from, `program_folder`) holds a file named `OnlineFix.dll` or `OnlineFix.ini` (name compared case-insensitively), When that game has a quick exit, Then the cause is "OnlineFix release, needs the Windows Steam client".
  - Given neither file is in that folder, Then this cause is not given (files in other folders of the game, in the prefix or in Downloads are not looked at).
  - Other names used by the same crack (for example a 64-bit variant of the dll) are added only on the Domain expert's word (hypothesis Q-06).
  - The check reads only the names of files in one folder; it never opens, runs, copies or changes them, and it costs no noticeable time (one directory listing).
- REQ-QEXIT-05 (observation; source: DE RULE-WINE-06): When the log of that launch holds the marker `[S_API FAIL]`, the cause is "the game could not reach the Steam client", even with no OnlineFix file.
  - Given the log of the launch contains `[S_API FAIL] SteamAPI_Init() failed` and the game had a quick exit, Then the Steam-client cause is given.
  - Whether the marker reaches the log with the default `WINEDEBUG=-all` is not known (hypothesis Q-07). This requirement only says what the app does when the marker is there; the file-based check of REQ-QEXIT-04 is the minimum and must work alone. How the marker is made to appear (a cheap default debug channel or not) is for the TA and the Engineer, and changing the default `WINEDEBUG` is out of scope unless the TA shows it is safe (see Out of scope).
  - When both REQ-QEXIT-04 and -05 match, one message is shown (the OnlineFix one).
- REQ-QEXIT-06 (observation + hypothesis Q-05; source: code reading): A launcher that starts the real game and then ends is bounded, not special-cased. Today, when `wine` ends, the app runs `wineserver -k`, which ends every Windows process of the prefix, so a launcher hand-off already ends the game as the app sees it (observation from the code; not seen on a real launcher game). A quick exit after a hand-off is therefore reported like any other quick exit (with no known cause, unless REQ-QEXIT-04/-05 match).
  - Given a PC game's program ends by itself in 2 s after starting a child process, Then it is a quick exit, and the message does not claim the game crashed (the wording says it closed, REQ-QEXIT-07).
  - This item does not change how a hand-off is handled (no waiting for children, no change to `wineserver -k`). If the Domain expert or the TA find games that hand off and today keep playing, the PM logs a separate backlog item.
- REQ-QEXIT-17 (hypothesis Q-08; source: code reading, `front.rs`): If the app can tell without a new permission that the game showed a window, a run that showed a window is not a quick exit. If it cannot, REQ-QEXIT-01 is applied on time alone, and a person who opens a game and closes it within T seconds sees the message once (accepted: it is informational, REQ-QEXIT-11). The TA states which applies; the test of REQ-QEXIT-01 covers the time-only rule in either case.

### What the person sees
- REQ-QEXIT-07 (decision; source: backlog row, UI-LAUNCHCARD-TEXT): On a quick exit the app shows one plain message, in English (the app's UI language), that says the game closed right after it started. Exact wording, placement (toast, card, banner) and look: Designer.
  - Given a quick exit with no known cause, Then the message says the game closed right after starting (it may give the seconds) and gives the log path (REQ-QEXIT-08). It does not guess a cause.
  - Given a quick exit with the OnlineFix cause (REQ-QEXIT-04), Then the message also says that this copy of the game needs the Windows Steam client running, and that a release with a built-in Steam emulator runs without it. It may name the OnlineFix files found next to the game (for example "OnlineFix files were found next to the game"), stated as a fact about the folder, with no link and no advice on where to get a release (decision Q-02 = A, 2026-12-21; REQ-QEXIT-12 still applies).
  - Given a quick exit with only the Steam marker (REQ-QEXIT-05), Then the message says the game could not reach the Steam client (same intent, without naming a crack).
  - The message is shown when the person is back in the app (the game had no window, so the app is in front); it is not shown in a game window.
  - Accessibility: the message text is reachable by a screen reader (for example a polite live region or a status role; Designer's choice), and it is text, not colour or icon only.
- REQ-QEXIT-08 (decision; source: backlog row): The message gives the path of the log of that launch (`<data>/logs/native.log`, shown with the home folder abbreviated or as the Designer rules), and says, in the Designer's words, that the next launch replaces it.
  - Given a quick exit, Then the path shown is the file that holds that launch's output, and the file exists.
  - A way to open or reveal the file (a button) is the Designer's choice; if offered, it reveals the file and does nothing else.
- REQ-QEXIT-09 (observation; source: DE RULE-WINE-05): The log explains itself. After a quick exit the app adds to the end of that launch's log one plain line with the run time in seconds, the exit status as the app saw it, and the cause found (or "no known cause"). With `WINEDEBUG=-all` this line is the only explanation in the log.
  - Given a quick exit of BBTAG-like fixture (OnlineFix files, 4 s), Then the last line of the log names the run time, the status and the OnlineFix cause.
  - Given a run that is not a quick exit, Then no such line is added.
- REQ-QEXIT-10 (decision; source: UI-LAUNCHCARD-TEXT, AGENT.md): The message never shows raw tool output: no Wine or MoltenVK lines, no `[S_API FAIL]` line, no exception codes such as `c0000409`, no hashes. The only technical text allowed is the log path.
  - A test feeds a log made of the real kinds of lines (MoltenVK `[mvk-info]`, `warn:seh`, `err:seh ... c0000409`, `[S_API FAIL] ...`) and checks that the message contains none of them.
- REQ-QEXIT-11 (decision; source: AGENT.md "no manual configuration"; backlog row): The message is information only.
  - It asks for no setting, no choice and no confirmation; there is no setting to turn it on or off.
  - It does not block anything: Play of the same game is usable at once (the PLAY-LOCK lock lifts on `game-exited` as today, REQ-LOCK-06), and pressing Play again starts the game again normally (and, if it quits again, the message is shown again).
  - It is dismissable or goes away by itself (Designer); it does not stay over other screens after the person starts another game.
- REQ-QEXIT-12 (decision; source: AGENT.md "Non-negotiable"): No crack, no source. The message, the docs and the log line never link to or name a download site, a release group to get, or a way to obtain a crack, and the app downloads nothing because of this item. "A release with a built-in Steam emulator" is the furthest the advice goes.
  - Review check: the final strings (Designer) and the doc text contain no URL and no site or group name (other than the names of the files found, allowed by Q-02 = A).

### Scope and consistency
- REQ-QEXIT-13 (decision; source: backlog row): Only PC games (Windows through Wine) are covered. libretro games, native macOS programs and the demo keep today's behaviour exactly.
  - Given a native program or a libretro game ends by itself after 2 s, Then no quick-exit message is shown.
- REQ-QEXIT-14 (observation; source: code reading): A launch that fails before the game runs (`launch_game` rejected: Wine not set up, missing program, setup error) is not a quick exit; it keeps its current error path and text. Only a launch that resolved and then ended by itself can be a quick exit.
- REQ-QEXIT-15 (observation; source: code reading): Nothing else changes for a quick exit: play time is counted as today, the lock lifts as today, `game-exited` still comes exactly once per started game (INTERFACE-SPEC.md rule 2). If the TA adds data to `game-exited` or a new event, the existing listeners that ignore the payload keep working.
- REQ-QEXIT-16 (decision; source: CLAUDE/AGENT docs rule): The user guide says what the message means: `docs/09-user-guide/TROUBLESHOOTING.md` gets a short entry "A Windows game closes right after it starts" (the OnlineFix / Steam-client case and the advice of REQ-QEXIT-07, the log path, and that `VURETRO_WINEDEBUG` gives more detail), under the same no-source rule (REQ-QEXIT-12).

## Tests required (the Tester derives the cases; the Engineer writes them first)
Each requirement above is covered by at least one automated test, without Wine and without a real game:
1. Threshold (REQ-QEXIT-01): a pure function of (run time, stopped by person) gives quick exit or not; cases 0 s, 4 s, T - 1, T, T + 1, 3600 s.
2. Stop (REQ-QEXIT-02): with the fake game process of `crates/core/tests/service.rs`, a stop requested at 1 s gives no quick exit; a run that ends by itself at 1 s gives one.
3. Status (REQ-QEXIT-03): status 0 and non-zero, both under T, are both quick exits.
4. Detection with fixture folders (REQ-QEXIT-04): a temp folder with `OnlineFix.dll`; one with `OnlineFix.ini`; one with `onlinefix.DLL` (case); one with neither but with `steam_api.dll` (no cause); one where `OnlineFix.dll` sits in a sub-folder, not next to the program (no cause). Fixture files are empty files with those names; no real crack file is put in the repository.
5. Marker (REQ-QEXIT-05): a log fixture with the `[S_API FAIL] SteamAPI_Init() failed` line gives the Steam cause; a log with only `[mvk-info]` lines gives no cause; both files and marker give the OnlineFix cause, once.
6. Normal exit not flagged (REQ-QEXIT-01, -13, -14): a PC run ended by itself after T + 1 s; a native program and a libretro game ended after 2 s; a launch rejected before running: none gives the message.
7. Message mapping (REQ-QEXIT-07, -08, -10): each cause (none, OnlineFix, Steam marker) maps to its Designer string and the log path; the raw-line fixture of REQ-QEXIT-10 never appears in it.
8. Log line (REQ-QEXIT-09): after a fake quick exit the log's last line holds the seconds, the status and the cause; after a normal run the log is unchanged.
9. UI (REQ-QEXIT-07, -11): a component test that, given the quick-exit data from the backend, the message renders with the path, is reachable by role or live region, and that Play is not disabled by it.
Scope of checks follows CD-006 (the changed crates and their dependents, the touched components, `npm run build`).

## Out of scope
- Making OnlineFix games work (installing or starting the Windows Steam client in the prefix, emulating Steam, editing `OnlineFix.ini` or any game file).
- Installing Steam for the person, or downloading anything.
- Changing the default `WINEDEBUG` (`-all`). Possible later item, if the TA finds a channel that costs nothing and reliably carries `[S_API FAIL]`: "turn on a cheap debug channel by default so the log explains silent exits". The PM may log it as New; not created here.
- A warning before the first launch when OnlineFix files are found (decision Q-01 = A, 2026-12-21: the person is told only after a quick exit).
- Changing how a launcher hand-off is handled (REQ-QEXIT-06).
- A `game_fixes.json` change for BBTAG's `Language=russian` (DE report; the stakeholder's choice, separate).
- Quick exits of native macOS programs, libretro games and the demo.

## Why the architecture may change (for the TA to confirm)
The layers stay: detection is in the core/library (where the run ends and where the game's folder is known), the message is in the page. But the page is told today only `game-exited` with an empty payload, and `App::watch()` throws away the exit value and the run time. To show the message, the backend must hand the page the quick-exit result (run time, cause, log path): either a payload on `game-exited` or a new event. That is a change of the event interface in INTERFACE-SPEC.md, so the TA must decide it and say whether it needs an ADR (process.md: "changes an API"). No stored data format, recipe or profile format changes; no dependency is needed (a directory listing and a text search in a file).

## Level (for the PM)
I see reasons to raise this item to level 2 (process.md escalation conditions): it changes what the person sees by default (a new message after a launch), it changes an interface (the `game-exited` payload or a new event), and the criteria do not fit in 1-3 sentences. It also needs the Designer (wording, placement) and the TA (event contract, Q-04, Q-05, Q-07, Q-08). The work itself is small. My recommendation was level 2 with a light flow (Designer screen spec and TA note in parallel after this spec is approved).

Decision (stakeholder, 2026-12-21, "theo khuyến nghị, duyệt hết"): level 2 with a light flow; the TA (event contract, Q-04, Q-05, Q-07, Q-08) and the Designer (wording, placement, Q-09) work in parallel from this approved spec.

## Open questions

### For the stakeholder (closed 2026-12-21)
- Q-01: CLOSED, decision A (stakeholder, 2026-12-21, "theo khuyến nghị, duyệt hết"): tell only after a quick exit; no notice before the first launch. The table is kept for the record.
- Q-02: CLOSED, decision A (stakeholder, 2026-12-21, same answer): the message may name the OnlineFix files found, as a fact, with no link and no advice on where to get a release. Applied in REQ-QEXIT-07 and REQ-QEXIT-12.

Record of the questions as asked:
- Q-01: When should the person hear about an OnlineFix release?

  | Option | What happens | Pros | Cons |
  |---|---|---|---|
  | A | Only after a quick exit (this spec as written) | No false alarm: a person who runs Steam in the prefix, or a release that works, sees nothing | The first launch still fails once before the person learns why |
  | B | Also before the first launch, as a one-line notice when OnlineFix files are found | The person knows before trying | A notice for games that may work; more UI; changes what is shown by default for more games |

  Recommendation: A. The message comes only when something went wrong, the launch costs the person a few seconds, and it matches "nothing by hand, no clutter".

- Q-02: May the message name what was found ("OnlineFix files were found next to the game")?

  | Option | Wording intent | Pros | Cons |
  |---|---|---|---|
  | A | Names the files found, as a fact | The person can check the folder and recognise which copy to replace | The app shows a crack's name |
  | B | Generic: "this copy of the game needs the Windows Steam client" | Neutral | The person does not know how the app decided, or what to look for in another release |

  Recommendation: A, named only as the files found (a fact about the folder), with no link and no advice where to get anything (REQ-QEXIT-12).

### For the Domain expert, the TA or the Designer (not the stakeholder)
- Q-03 (Domain expert, TA): Is T = 10 s right? Basis: BBTAG ended at ~4-5 s including Wine start-up; a slow Mac or the first run after a Wine update may make start-up longer. Too high a T flags people who quit a game quickly on purpose. Sourcing: observation of one game.
- Q-04 (Domain expert): In the `explorer /desktop ... cmd /c` and DXMT start modes, does the exit status of `wine` reflect the game's? (Only the `zoom` mode was seen: status 9.)
- Q-05 (Domain expert, TA): Does `wineserver -k` after `wine` ends really end a game that a launcher handed off to, in every start mode? (Code reading says yes; no real launcher game was tried.)
- Q-06 (Domain expert): Which file names mark an OnlineFix release besides `OnlineFix.dll` and `OnlineFix.ini` (for example a 64-bit dll name)? Only names confirmed on a real release are added.
- Q-07 (TA): With `WINEDEBUG=-all`, does `[S_API FAIL] SteamAPI_Init() failed` reach `native.log` (it is a debug-string output that Wine showed under `warn:seh`)? If not, which cheapest channel would carry it, and at what cost?
- Q-08 (TA): Can the app tell, without the Accessibility permission, that the game showed a window (REQ-QEXIT-17)?
- Q-09 (Designer): Placement and lifetime of the message (toast that stays until dismissed, or a line on the Home/Library detail of the game).

## Domain expert
Not consulted live by me in this task; the rules above come from the Domain expert's report of 2026-12-21, which already holds the confirming run. Q-03..Q-06 go to the Domain expert through the PM.

## Not verified
- Nothing was run: no app, no tests, no Wine. All code facts are from reading at head 077a178; line numbers may move.
- That the BBTAG run through the app's Play behaves as the rebuilt command line did (DE report "Not verified").
- How other OnlineFix releases behave (documentation only), and whether any of them show a window before quitting.
- Q-04, Q-05, Q-07, Q-08 as listed. I did not read ARCHITECTURE.md in full, nor the page code that handles `game-exited` beyond `api.js`.
