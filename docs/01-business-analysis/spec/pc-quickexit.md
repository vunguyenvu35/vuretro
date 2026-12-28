---
id: SPEC-PC-QUICKEXIT
status: >
  review for revision 3 (REQ-QEXIT-06 and REQ-QEXIT-18..25, item PC-HANDOFF-1; built: merged to main as 6283a17 on 2026-12-29 after Tester PASS r2): decided on recommendation, under the stakeholder's word of 2026-12-28 that approves the recommendations of that evening in advance (CD-046, section 8); the stakeholder has not seen this text, so it stays in the final review.
  Revision 2, everything else: approved (built: merged to main as 8cb013c on 2026-12-21 after Tester PASS r2, per the backlog row PC-QUICKEXIT-1; not Done until the stakeholder sees the card on a real quick exit)
date: 2026-12-28
revised: 2026-12-23, DOCREF-SPECFIX-1 (BA): status note and proposed priorities only; no requirement changed
approved: 2026-12-21 by the stakeholder (vuvn), "theo khuyến nghị, duyệt hết"
revision: 3 (2026-12-28, PC-HANDOFF-1; see "Revisions"). Revision 2 (2026-12-21) applied the stakeholder's decisions "theo khuyến nghị, duyệt hết"
author-role: ba
sources: >
  backlog row PC-QUICKEXIT-1 (Selected by the stakeholder 2026-12-21, "theo khuyến nghị, chọn PC-QUICKEXIT-1 làm luôn");
  Domain-expert report docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md (RULE-WINE-01..06, confirming run 2026-12-21);
  BA read of the code at head 077a178 (not run): crates/core/src/service.rs watch()/finish() ~2387-2434; crates/core/src/ports.rs Exit/GameProcess;
  crates/library/src/adapters/launcher.rs Runner::poll, spawn_native; crates/library/src/adapters/wine_installer.rs spec() ~575-662 (WINEDEBUG "-all", wineserver -k stop);
  crates/library/src/archive/decide.rs ("onlinefix" scene folder token); crates/core/src/paths.rs native_log; src-tauri/src/commands/launch.rs watch();
  docs/02-architecture/INTERFACE-SPEC.md (game-exited payload `()`); docs/03-design/UI-LAUNCHCARD/screen-spec.md (no raw tool output); docs/09-user-guide/TROUBLESHOOTING.md;
  revision 2: Domain-expert answers docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md (Q-03..Q-06, RULE-WINE-07..11);
  TA tech design docs/03-design/PC-QUICKEXIT-1/tech-design.md (Q-07, Q-08, D-1, D-2); ADR-007 docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md;
  Designer screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md (Q-09, strings QX1..QX7, D-5); stakeholder decisions 2026-12-21 "theo khuyến nghị, duyệt hết";
  revision 3: tech design docs/03-design/PC-HANDOFF-1/tech-design.md (sections 2, 4, 5, 6, 8, 9); backlog row PC-HANDOFF-1 (Selected 2026-12-28, CD-046 option A);
  the stakeholder's instruction of 2026-12-28 "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt"; BA read of service.rs and wine_installer.rs at 28cc905 (not run)
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); PC-HANDOFF-1 (docs/04-wbs/backlog.md); UI-LAUNCHCARD-TEXT; PLAY-LOCK-01 (docs/01-business-analysis/spec/play-lock.md); screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md; tech design docs/03-design/PC-QUICKEXIT-1/tech-design.md; ADR-007
---
# A Windows game that closes right after it starts is explained, not silent

Status approved by the stakeholder on 2026-12-21 ("theo khuyến nghị, duyệt hết": approve everything as recommended). That answer also closed Q-01 = A and Q-02 = A and set the level (see "Level" and "Open questions"). Revision 2 (2026-12-21) closes Q-03..Q-09 with the Domain expert's answers, the TA's tech design, the Designer's screen spec and the stakeholder's decisions on them ("theo khuyến nghị, duyệt hết": D-1 = A, D-2 = A, ADR-007 = A, screen spec approved, D-5 = A); the status stays approved (see "Revisions"). Sourcing labels: "observation" = what was seen on the stakeholder's Mac (Domain-expert report) or read in the code (nothing was run by the BA); "documentation" = community or vendor knowledge reported by the Domain expert; "decision" = the stakeholder's choice; "hypothesis" = not confirmed, with a question ID. No reference source with a restricted licence was used; nothing was read from any crack's code (only file names and the ini values the Domain expert listed).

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

Added in revision 2 (from the Domain expert's answers of 2026-12-21; same move to `spec/domain-wine.md` pending):
- RULE-WINE-07: In the direct start (`wine <program>`), `wine`'s exit status is the low byte of the Windows exit code. Confirmed (observation: `c0000409` -> 9, BBTAG).
- RULE-WINE-08: In a start through `explorer /desktop=...` (DXMT and default modes), `wine`'s exit status is explorer's (0), not the game's. Hypothesis (Wine source knowledge, not run); used here only to keep the status out of the quick-exit rule.
- RULE-WINE-09: In the direct start, a launcher that exits after starting the game ends the app's watch, and the app's `wineserver -k` then kills the game; in the desktop starts the game keeps the desktop and the watch alive. Confirmed (code reading) for the direct sequence; hypothesis for the desktop lifetime; no launcher game tried. History for the direct start once PC-HANDOFF-1 is merged: from then on REQ-QEXIT-06 and REQ-QEXIT-18..25 say what happens.
- RULE-WINE-10: `[S_API FAIL]` comes through `OutputDebugString` and reaches the Wine log only with the `seh` (or `debugstr`) channel on; with the default `-all` it never reaches `native.log`. Confirmed (observation) for the channel.
- RULE-WINE-11: Of the OnlineFix files, only names containing `OnlineFix` identify the crack; proxy DLL names (`winmm.dll`, `winhttp.dll`, `version.dll`, `dinput8.dll`), `StubDRM32/64.dll` and `dlllist.txt` do not. Confirmed (observation) for the names in one release; the rest documentation.

## Requirements

### Detecting a quick exit
- REQ-QEXIT-01 (observation + decision; source: DE report, BBTAG exit at ~4-5 s; DE answer to Q-03; stakeholder D-1 = A, 2026-12-21): A PC game whose run time is under T seconds and that ended by itself is a quick exit. T = 15 s, strict ("under" means less than 15.000 s), a fixed value in the code; it is not a setting and is not shown or changeable anywhere in the app (revision 2; was a proposed 10 s).
  - Given a PC game ends by itself after 4 s, Then it is a quick exit.
  - Given a PC game ends by itself after a run time of 14.999 s, Then it is a quick exit.
  - Given a PC game ends by itself after a run time of exactly 15.000 s, or later (16 s, 3600 s), Then it is not a quick exit and nothing new is shown (today's behaviour).
  - The boundary is pinned by a test at millisecond precision: 14 999 ms is a quick exit, 15 000 ms is not.
  - Review check: no setting, environment variable or UI control changes T.
- REQ-QEXIT-02 (observation; source: code reading, `stop_requested`): A run the person ended is never a quick exit, whatever its run time.
  - Given the person pressed Stop or the stop keys 3 s after Play, When the game ends, Then no quick-exit message is shown.
  - Given the person quit the app while the game ran, Then no quick-exit message is shown at the next start.
- REQ-QEXIT-03 (observation + documentation; source: code reading; DE answers to Q-04/Q-05, RULE-WINE-07, -08; Q-04 closed in revision 2): The exit status is recorded only; it is never a condition of a quick exit and never chooses the cause or the message. Reason: in the direct start the status is only the low byte of the Windows code (BBTAG: 9), and in the desktop starts it is explorer's (0), not the game's. The status is written in the log line (REQ-QEXIT-09) and is not given to the page.
  - Given a PC game ends by itself after 3 s with status 0, Then it is a quick exit.
  - Given the same with a non-zero status, Then it is a quick exit, with the same cause and message as with status 0.
  - A stop by the app ends the process by a signal, not an exit code (DE, code reading); such a run is excluded by REQ-QEXIT-02 whatever the status, and a game's own status 9 is never read as a stop.
- REQ-QEXIT-04 (observation; source: DE RULE-WINE-01, stakeholder's backlog row): The app looks for a known cause on disk, at least the OnlineFix files next to the program.
  - Given the program's own folder (the folder the game is started from, `program_folder`) holds a file named `OnlineFix.dll` or `OnlineFix.ini` (name compared case-insensitively), When that game has a quick exit, Then the cause is "OnlineFix release, needs the Windows Steam client".
  - Given neither file is in that folder, Then this cause is not given (files in other folders of the game, in the prefix or in Downloads are not looked at).
  - The names are exactly `OnlineFix.dll` and `OnlineFix.ini` (Q-06 closed in revision 2). `OnlineFix64.dll` is not detected: the Domain expert knows it from documentation only, and it is added by a later spec revision only once it is seen on a real release. `OnlineFix.url`, `dlllist.txt`, proxy DLLs (`winmm.dll` and the like) and `StubDRM32/64.dll` are never a cause (RULE-WINE-11).
  - Given the folder holds only `OnlineFix64.dll`, or only `winmm.dll` and `dlllist.txt`, Then this cause is not given.
  - The check reads only the names of files in one folder; it never opens, runs, copies or changes them, and it costs no noticeable time (one directory listing).
- REQ-QEXIT-05 (observation; source: DE RULE-WINE-06): When the log of that launch holds the marker `[S_API FAIL]`, the cause is "the game could not reach the Steam client", even with no OnlineFix file.
  - Given the log of the launch contains `[S_API FAIL] SteamAPI_Init() failed` and the game had a quick exit, Then the Steam-client cause is given.
  - With the default `WINEDEBUG=-all` the marker never reaches the log (Q-07 closed in revision 2: RULE-WINE-10, TA tech design 8.1). Decision D-2 = A (stakeholder, 2026-12-21): the default stays `-all`; this requirement is an optional match that only fires on a diagnostic run (the person set `VURETRO_WINEDEBUG`). The file-based check of REQ-QEXIT-04 is the minimum and must work alone. A failing Steam game with no OnlineFix files and the default log therefore gets "no known cause"; this is accepted.
  - The app reads only its own `native.log` for the marker, never a game file.
  - When both REQ-QEXIT-04 and -05 match, one message is shown (the OnlineFix one).
- REQ-QEXIT-06 (revision 3, decided on recommendation, for the final review; source: backlog row PC-HANDOFF-1, code reading, TD-PC-HANDOFF-1 section 6; replaces the text that accepted the fault): A launcher that starts the game and then ends is not the end of the game, and the app does not stop the game because of it. A quick exit is judged on the time from Play to the end of the last program (REQ-QEXIT-21), not to the end of the launcher. The full rule is in "How long a session lasts" (REQ-QEXIT-18..25).
  - Given a launcher that ends after 2 s and a game that runs for 30 min, Then the game is not stopped, no message is shown, and 30 min of play time are added.
  - Given a launcher that ends after 2 s and a game that ends by itself 8 s after Play, Then it is a quick exit of 8 s, and the message does not claim the game crashed (the wording says it closed, REQ-QEXIT-07).
  - Given a launcher that ends after 2 s and nothing follows, Then it is a quick exit of 2 s, as before.
- REQ-QEXIT-17 (observation + decision; source: code reading, `front.rs`; TA tech design 8.2; Q-08 closed in revision 2): A quick exit is decided on time alone (REQ-QEXIT-01, -02). Whether a window was shown is not used, because the app cannot know it reliably without the Accessibility permission, and in the desktop starts the Wine desktop is itself a window whether or not the game draws. A person who opens a game and closes it by the game's own menu within 15 s sees the message once (accepted: it is informational, REQ-QEXIT-11).
  - Review check: no window, Accessibility or screen-capture check takes part in the decision.

### How long a session lasts (revision 3, PC-HANDOFF-1; decided on recommendation, for the final review)
A session is the time the app shows "Playing" for a PC game on macOS. "The game's Windows" is the prefix of that library entry. The exact classes and names are in the table of TD-PC-HANDOFF-1 section 2, how the processes are seen is in its section 3; neither is repeated here. H1 to H22 are the tests of its section 8, I1 to I11 those of its section 9. Source of all of these, unless said otherwise: that design (code reading, and the Domain expert's runs with Wine's own programs; no real launcher game run).

- REQ-QEXIT-18 (session rule): While the process Play started runs, nothing changes. Once it has ended, the session lasts until no program of the game's Windows that was started since Play is left, or Stop.
  - Given the launcher has ended and the game runs, Then "Playing" stays, Stop works, Play of other games stays locked, and `wineserver -k` has not run (H1).
  - Given a chain of launchers, or a game that restarts itself, Then the session does not end in between (H8).
  - Given a launcher that starts the game by its bare name, so that the process shows `game.exe`, `Game.exe -dx11` or a name in quotes and no Windows path, Then it holds the session and Stop ends it, like any game (H17; observation, RULE-WINE-82).
  - Given a new game process that for a moment shows no arguments, or those of its launcher (`cmd.exe`), Then the session does not end, and it counts as a game once its own name shows (H18).
  - Given the last program ends and nothing else is left, Then the session ends within 1 s, `game-exited` comes once, and `wineserver -k` runs once (H2, H15).
  - Given an ordinary game with no launcher ends, Then no wait is added before `wineserver -k` (H5, H14; one ordinary game on a real Mac).
  - Given a launcher that stays open after the game, Then the session lasts until it is closed or Stop, as before (reading; no test in the design).
- REQ-QEXIT-19 (what does not hold a session): Wine's own services never hold a session, with or without a running wineserver. Crash reporters, anti-cheat services and Wine's helper programs are waited for at most 5 s after the launcher or the last program ended. An updater holds the session until another program has been seen, then counts like a crash reporter.
  - Given only services are left, Then the session ends at the first look (H5). Given up to five services left from an earlier server, Then the same, and they are gone afterwards (H20).
  - Given a bare name that is one of Wine's own programs (list in the design, section 2; for example `cmd`, `start.exe`, `CMD.EXE`), Then it is waited for at most 5 s. Any other bare name, also `command.exe` or `starter.exe`, holds the session like a game (H19).
  - Given only a crash reporter is left, Then the session is still open just before 5 s, is over at 5 s, and the reporter is ended (H6).
  - Given an updater that runs before the game, Then the session is held; given it is still there after the game, Then it is over after 5 s (H7).
  - Given a game program named `CrashBandicoot.exe`, `Patchwork.exe` or `GameConfig.exe`, Then it holds the session like any game (H12).
  - Given the list of processes could not be read completely, Then a program started since Play that may be the game holds the session, also past 5 s, until it is decided, ends or Stop is pressed, and its time counts as play time. With no such program the app tries again for at most 5 s, then ends the session and says so in the log; if a program from before Play is still undecided, `wineserver -k` does not run (H11).
  - Limit: such a program can keep "Playing" on although it is not the game. Stop frees it, and REQ-QEXIT-25 applies to it like to any other.
  - Limit: a game that still cannot be tied to its Windows after 65,536 reading steps, or whose memory list cannot be read, is taken for not ours and can still be stopped, as before (TD-PC-HANDOFF-1, R1; not seen on a real game).
- REQ-QEXIT-20 (Stop): Stop, by the button or the stop keys, ends every program of the game's Windows, also after a hand-off and also a program that ignores the first request. It touches no other prefix.
  - Given a game that was handed off and ignores a normal end, When Stop is pressed, Then the game is gone within 3 s more than Stop takes today, and a process of another prefix still runs (H3).
  - Given Stop after a hand-off, Then no quick-exit message is shown, whatever the time (REQ-QEXIT-02).
- REQ-QEXIT-21 (times): Play time and the time used for the quick exit run from the start of the game's process to the end of the last program that held the session. The app's own waiting (the 5 s of REQ-QEXIT-19) is never in it. T and its boundary do not change (REQ-QEXIT-01).
  - Given the launcher ends at 2 s and only a crash reporter follows, Then the time is 2 s, although the session ended up to 5 s later (H9).
  - Given the last program ends at 14 999 ms and 5 s were then waited, Then it is a quick exit; at 15 000 ms it is not (H9).
  - Given a game that ends by itself 8 s after Play, Then the card says 8 s; at 30 min there is no card and 30 min are added (H15).
- REQ-QEXIT-22 (exit status): After a hand-off the exit status is "not known", because the launcher's status says nothing about the game. The log line of REQ-QEXIT-09 says so and does not give the launcher's status. With no hand-off nothing changes.
  - Given a launcher that ends with status 0 or 1 and a game that ends at 8 s, Then the last line of the log says 8 s and "not known" (H2 for the value; the log text as in test 8 below).
- REQ-QEXIT-23 (a launcher that ends within 0.6 s): The same rule holds from the first moment. Today the app forgets such a game: it runs with no Stop, no play time and no lock.
  - Given a launcher that ends within 0.6 s, with status 0 or not, and a game that runs, Then the app shows "Playing" and REQ-QEXIT-18 to -22 hold; it says neither "already finished" nor an error (H4; H4 names no status, so both are to be tried).
  - Given a program that ends within 0.6 s and nothing is left at the first look, Then the answer is the one of today (REQ-QEXIT-14).
- REQ-QEXIT-24 (a program from before this session): A program of the same prefix that is older than this session does not hold it, and a session that ends by itself does not end it. Stop ends it too (REQ-QEXIT-20).
  - Given vuretro was quit during a game and Play is pressed again, When the new session ends by itself, Then the older program still runs and `wineserver -k` has not run (H10).
  - Given the same, When Stop is pressed, Then both are ended (H10).
  - Given only an older service is left, Then `wineserver -k` runs as usual (H10).
  - Given the Mac's clock is set back an hour during the session, Then a program started after Play is not taken for an older one (H22).
- REQ-QEXIT-25 (option B of TD-PC-HANDOFF-1 section 9, taken on the TA's recommendation; the limits are chosen, not measured: hypothesis): When, after the launcher ended, only programs that never did any work hold a session for 10 minutes, the app ends the session and leaves them alone. A game that did real work or showed its window is never let go, however long it is paused (what is left: the last limit below).
  - **Busy** is judged for each program by itself, in minutes counted from the end of the launcher. A program is busy, for the rest of its life, once it used 1 % of one core or more (0.6 s of processor time, user and system) in one minute. The first minute after its own start does not count. A program is busy too when, at the first look after the launcher ended, it had used more than 60 s of processor time, or at least 6 s that are 1 % or more of the time since Play.
  - **A window** makes a program busy as well, for the rest of its life: at the first look, or at the end of a minute, it has a window on the screen that is not fully transparent and at least 200 x 150 points. This needs no permission from the person.
  - Given every program that holds the session was there for 10 minutes in a row, past its own first minute, and never busy, Then the session ends. For a program first seen when the launcher ends, that is 11 min after the launcher's end and not a moment earlier, because its first minute is not judged (I1).
  - Given a program that uses 0.1 % of a core and whose window is on the screen at one look only, Then the session does not end. Given its window is hidden, fully transparent or 100 x 100 points, Then it ends at 11 min. Given the list of windows cannot be read, Then it does not end (I11).
  - Given a game that was busy for one minute and is then paused for 3 hours, Then the session does not end (I2).
  - Given a game played for an hour ends and a quiet program known since before that stays, Then the session ends 10 min after the game, and the play time runs to the end of the game (I3).
  - Given a program that worked only in its first minute, Then it is still let go. Given one with, at the first look, more than 60 s of processor time, or 6 s that are 1 % of the time since Play, Then never. Given one that used 2 s beside a launcher of 90 s, Then it is let go (I4).
  - Given a new program, or one whose processor time cannot be read, Then the 10 minutes start again. A new process of another prefix does not start them again (I5).
  - Given the Mac slept for an hour with the game open, Then that hour ends nothing, does not count towards the 10 minutes and is not in the play time (H21, I9).
  - Given the process Play started still runs, Then this rule never applies: a game with no hand-off can stay paused for ever (I6).
  - Given the session ended this way, Then no program was ended or signalled, not even a service, and `wineserver -k` did not run (I1); another game can be started at once, and the last line of the log says how many quiet programs were left alone, with no path (I10).
  - Given the same, Then no quick-exit message is shown, whatever the counted time, because the program has not closed (I7).
  - Given the same, Then the 10 quiet minutes are not in the play time; the time before them is (I3, I7).
  - The processor time is measured right: a program that works for 2 s is measured as 2 s, within 20 % (I8).
  - Afterwards the program counts as an older one (REQ-QEXIT-24): the next Play of that game does not stop it, Stop does. A setup step that fails at that Play can end it too, as today.
  - Limit: a leftover that was busy once, or showed a window once, holds the session until it ends or Stop.
  - Limit: a played game that stays under 1 % in every minute, and whose window was on the screen at none of the looks (about eleven), is let go. It runs on unharmed, but its play time stops, and Stop reaches it only after the next Play (TD-PC-HANDOFF-1, R8).

### What the person sees
- REQ-QEXIT-07 (decision; source: backlog row, UI-LAUNCHCARD-TEXT; Designer screen spec approved 2026-12-21): On a quick exit the app shows one plain message, in English (the app's UI language), that says the game closed right after it started. Exact wording (strings QX1..QX7), placement, lifetime, dismissal (including D-5 = A: on Home the first Esc/B closes the message and the next one acts as today) and look are those of the screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md (Q-09 closed in revision 2); this spec does not repeat them.
  - Given a quick exit with no known cause, Then the message says the game closed right after starting (it may give the seconds) and gives the log path (REQ-QEXIT-08). It does not guess a cause.
  - Given a quick exit with the OnlineFix cause (REQ-QEXIT-04), Then the message also says that this copy of the game needs the Windows Steam client running, and that a release with a built-in Steam emulator runs without it. It may name the OnlineFix files found next to the game (for example "OnlineFix files were found next to the game"), stated as a fact about the folder, with no link and no advice on where to get a release (decision Q-02 = A, 2026-12-21; REQ-QEXIT-12 still applies).
  - Given a quick exit with only the Steam marker (REQ-QEXIT-05) and no OnlineFix file, Then the message says the game could not reach the Steam client and that this copy needs the Windows Steam client running. It names no crack, and it does not contain the sentence about a release with a built-in Steam emulator, nor any other suggestion to use a different release or copy (revision 2, BA ruling on the Designer's point QX4). Reason: without OnlineFix files the copy may be a bought Steam game that only needs Steam running, so advice to replace it would be wrong for that person and would go beyond the limit of REQ-QEXIT-12. The emulator sentence belongs to the OnlineFix cause only.
    - Check: the Steam-marker-only string (QX4) does not contain the words "emulator" or "release"; the OnlineFix strings (QX3, QX3b) do contain the emulator sentence.
  - The message is shown when the person is back in the app (the game had no window, so the app is in front); it is not shown in a game window.
  - Accessibility: the message text is reachable by a screen reader (for example a polite live region or a status role; Designer's choice), and it is text, not colour or icon only.
- REQ-QEXIT-08 (decision; source: backlog row): The message gives the path of the log of that launch (`<data>/logs/native.log`, shown with the home folder abbreviated or as the Designer rules), and says, in the Designer's words, that the next launch replaces it.
  - Given a quick exit, Then the path shown is the file that holds that launch's output, and the file exists.
  - A way to open or reveal the file (a button) is the Designer's choice; if offered, it reveals the file and does nothing else.
- REQ-QEXIT-09 (observation; source: DE RULE-WINE-05): The log explains itself. After a quick exit the app adds to the end of that launch's log one plain line with the run time in seconds, the exit status as the app saw it, and the cause found (or "no known cause"). With `WINEDEBUG=-all` this line is the only explanation in the log. The log line is the only place the exit status appears (REQ-QEXIT-03); when the app has no exit code it says so in the line instead of inventing one (exact text: TA).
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
- REQ-QEXIT-15 (observation; source: code reading): Nothing else changes for a quick exit: play time is counted as today, the lock lifts as today, `game-exited` still comes exactly once per started game (INTERFACE-SPEC.md rule 2). The quick-exit data travels as a payload on `game-exited` (ADR-007, option A, approved by the stakeholder 2026-12-21; no new event); the existing listeners that ignore the payload keep working, and a run that is not a quick exit carries no quick-exit data.
- REQ-QEXIT-16 (decision; source: CLAUDE/AGENT docs rule): The user guide says what the message means: `docs/09-user-guide/TROUBLESHOOTING.md` gets a short entry "A Windows game closes right after it starts" (the OnlineFix / Steam-client case and the advice of REQ-QEXIT-07, the log path, and that `VURETRO_WINEDEBUG` gives more detail), under the same no-source rule (REQ-QEXIT-12).

## Tests required (the Tester derives the cases; the Engineer writes them first)
Each requirement above is covered by at least one automated test, without Wine and without a real game:
1. Threshold (REQ-QEXIT-01): a pure function of (run time, stopped by person) gives quick exit or not; cases 0 ms, 4 s, 14 999 ms (quick), 15 000 ms, 16 s, 3600 s (not quick); any case stopped by the person is not quick.
2. Stop (REQ-QEXIT-02): with the fake game process of `crates/core/tests/service.rs`, a stop requested at 1 s gives no quick exit; a run that ends by itself at 1 s gives one.
3. Status (REQ-QEXIT-03): status 0 and non-zero, both under T, are both quick exits.
4. Detection with fixture folders (REQ-QEXIT-04): a temp folder with `OnlineFix.dll`; one with `OnlineFix.ini`; one with `onlinefix.DLL` (case); one with neither but with `steam_api.dll` (no cause); one where `OnlineFix.dll` sits in a sub-folder, not next to the program (no cause); one with only `OnlineFix64.dll` (no cause); one with only `winmm.dll` and `dlllist.txt` (no cause). Fixture files are empty files with those names; no real crack file is put in the repository.
5. Marker (REQ-QEXIT-05): a log fixture with the `[S_API FAIL] SteamAPI_Init() failed` line gives the Steam cause; a log with only `[mvk-info]` lines gives no cause; both files and marker give the OnlineFix cause, once.
6. Normal exit not flagged (REQ-QEXIT-01, -13, -14): a PC run ended by itself after 15 s or more; a native program and a libretro game ended after 2 s; a launch rejected before running: none gives the message.
7. Message mapping (REQ-QEXIT-07, -08, -10): each cause (none, OnlineFix, Steam marker) maps to its Designer string and the log path; the raw-line fixture of REQ-QEXIT-10 never appears in it; the Steam-marker-only text has no emulator sentence and the OnlineFix text has it (REQ-QEXIT-07, QX4 ruling).
8. Log line (REQ-QEXIT-09): after a fake quick exit the log's last line holds the seconds, the status and the cause; after a normal run the log is unchanged.
9. UI (REQ-QEXIT-07, -11): a component test that, given the quick-exit data from the backend, the message renders with the path, is reachable by role or live region, and that Play is not disabled by it.
10. Session rule (REQ-QEXIT-06, -18 to -24): H1 to H15 and H17 to H22 of TD-PC-HANDOFF-1 section 8, as named at each criterion. H1 is seen failing first. H13 and H16 protect how the processes are seen and Steam; they belong to no single requirement.
11. Quiet programs (REQ-QEXIT-25): I1 to I11 of its section 9, as named at each criterion.
Scope of checks follows CD-006 (the changed crates and their dependents, the touched components, `npm run build`).

## Out of scope
- Making OnlineFix games work (installing or starting the Windows Steam client in the prefix, emulating Steam, editing `OnlineFix.ini` or any game file).
- Installing Steam for the person, or downloading anything.
- Changing the default `WINEDEBUG` (`-all`) (decision D-2 = A, 2026-12-21). Possible later item: "measure a cheap debug channel and turn it on by default so the log explains silent exits"; the PM may log it as New for the user to prioritise; not created here.
- Detecting `OnlineFix64.dll` or any other name until seen on a real release (Q-06).
- A warning before the first launch when OnlineFix files are found (decision Q-01 = A, 2026-12-21: the person is told only after a quick exit).
- Picking a game up again after vuretro was quit during it, and saving the play time of that session (TD-PC-HANDOFF-1 section 5; a possible row of its own).
- A game that starts more than 5 s after its launcher ended: it is still stopped (TD-PC-HANDOFF-1, R3).
- A `game_fixes.json` change for BBTAG's `Language=russian` (DE report; the stakeholder's choice, separate).
- Quick exits of native macOS programs, libretro games and the demo.

## Why the architecture changes (decided in revision 2: ADR-007, option A, approved by the stakeholder 2026-12-21: the quick-exit data is a payload on `game-exited`; no new event, no stored data)
The layers stay: detection is in the core/library (where the run ends and where the game's folder is known), the message is in the page. But the page is told today only `game-exited` with an empty payload, and `App::watch()` throws away the exit value and the run time. To show the message, the backend must hand the page the quick-exit result (run time, cause, log path): either a payload on `game-exited` or a new event. That is a change of the event interface in INTERFACE-SPEC.md, so the TA must decide it and say whether it needs an ADR (process.md: "changes an API"). Outcome (revision 2): the TA proposed ADR-007 and the stakeholder chose option A, a payload on `game-exited`. No stored data format, recipe or profile format changes; no dependency is needed (a directory listing and a text search in a file).

Revision 3: the architecture does not change (TA, TD-PC-HANDOFF-1 section 6: no command, event, stored format or port changes; no ADR). REQ-QEXIT-25 needs no change in the core either: `App::watch` already has an end that is not "ended by itself" (design, section 9).

## Level (for the PM)
I see reasons to raise this item to level 2 (process.md escalation conditions): it changes what the person sees by default (a new message after a launch), it changes an interface (the `game-exited` payload or a new event), and the criteria do not fit in 1-3 sentences. It also needs the Designer (wording, placement) and the TA (event contract, Q-04, Q-05, Q-07, Q-08). The work itself is small. My recommendation was level 2 with a light flow (Designer screen spec and TA note in parallel after this spec is approved).

Decision (stakeholder, 2026-12-21, "theo khuyến nghị, duyệt hết"): level 2 with a light flow; the TA (event contract, Q-04, Q-05, Q-07, Q-08) and the Designer (wording, placement, Q-09) work in parallel from this approved spec.

## Open questions

### Revision 3 (closed by the TA, 2026-12-28; TD-PC-HANDOFF-1 section 9; decided on recommendation)
- Q-10 (what is "almost idle", and what happens at that end?): CLOSED. Judged per program and per minute, not as an average; sleep does not count; nothing is ended or signalled; no card, through an end that `App::watch` already knows. The limits (1 %, first minute, 60 s, 10 min) are chosen, not measured. Applied in REQ-QEXIT-25.
- Q-11 (does a paused game lose anything?): CLOSED. A game that was busy once is never let go, so it loses nothing. What is left is a game so light that it never reaches the limit, and whose window was never on the screen at a look: it would be let go while it runs, keep its progress, and lose Stop and its play time from then on. Removing a game while it runs is not refused, today or after this item; the TA proposes a row of its own.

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

### For the Domain expert, the TA or the Designer (all closed in revision 2, 2026-12-21)
- Q-03: CLOSED. T = 15 s, strict (14.999 s quick, 15.000 s not), fixed in code. Source: DE answer (recommendation 15 s, range 10-20 s, hypothesis beyond the measured 4 s case); TA D-1; stakeholder decision D-1 = A ("theo khuyến nghị, duyệt hết"). Applied in REQ-QEXIT-01.
- Q-04: CLOSED. The status is reliable only as the low byte in the direct start, and is explorer's 0 in the desktop starts (DE; RULE-WINE-07 observation, RULE-WINE-08 hypothesis). The status is recorded only. Applied in REQ-QEXIT-03, -09.
- Q-05: CLOSED. `wineserver -k` kills a handed-off game in the direct start; in the desktop starts the game keeps the watch alive (DE; RULE-WINE-09). No change in PC-QUICKEXIT-1; follow-up PC-HANDOFF-1, which changes REQ-QEXIT-06 in revision 3.
- Q-06: CLOSED. Exactly `OnlineFix.dll` and `OnlineFix.ini`; `OnlineFix64.dll` not added until seen on a real release (DE, RULE-WINE-11; the spec's own rule). Applied in REQ-QEXIT-04.
- Q-07: CLOSED. With `-all` the marker never reaches the log (DE observation, TA 8.1); stakeholder D-2 = A keeps `-all`; REQ-QEXIT-05 stays an optional match. Applied in REQ-QEXIT-05.
- Q-08: CLOSED. Time only; a window is not used (TA 8.2). Applied in REQ-QEXIT-17.
- Q-09: CLOSED. Placement, lifetime and dismissal are those of the Designer's screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md (approved by the stakeholder 2026-12-21, with D-5 = A). Applied in REQ-QEXIT-07.

Record of the questions as asked:
- Q-03 (Domain expert, TA): Is T = 10 s right? Basis: BBTAG ended at ~4-5 s including Wine start-up; a slow Mac or the first run after a Wine update may make start-up longer. Too high a T flags people who quit a game quickly on purpose. Sourcing: observation of one game.
- Q-04 (Domain expert): In the `explorer /desktop ... cmd /c` and DXMT start modes, does the exit status of `wine` reflect the game's? (Only the `zoom` mode was seen: status 9.)
- Q-05 (Domain expert, TA): Does `wineserver -k` after `wine` ends really end a game that a launcher handed off to, in every start mode? (Code reading says yes; no real launcher game was tried.)
- Q-06 (Domain expert): Which file names mark an OnlineFix release besides `OnlineFix.dll` and `OnlineFix.ini` (for example a 64-bit dll name)? Only names confirmed on a real release are added.
- Q-07 (TA): With `WINEDEBUG=-all`, does `[S_API FAIL] SteamAPI_Init() failed` reach `native.log` (it is a debug-string output that Wine showed under `warn:seh`)? If not, which cheapest channel would carry it, and at what cost?
- Q-08 (TA): Can the app tell, without the Accessibility permission, that the game showed a window (REQ-QEXIT-17)?
- Q-09 (Designer): Placement and lifetime of the message (toast that stays until dismissed, or a line on the Home/Library detail of the game).

## Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The BA's proposal only; not decided, and the approval of 2026-12-21 is not changed by it.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-QEXIT-01..04, 06..15, 17 | M | The approved behaviour: a quick exit is told in plain words, with no raw output, no source, and nothing else changed |
| REQ-QEXIT-05 | S | Made optional by D-2 = A (the marker is absent with the default `WINEDEBUG=-all`) |
| REQ-QEXIT-16 | M | The guide explains the message (docs change with the feature) |
| REQ-QEXIT-18..24 | M | Revision 3: a running game is not stopped, and the app does not lose sight of it |
| REQ-QEXIT-25 | S | Revision 3: Stop already gives a way out |

## Domain expert
Not consulted live by me in this task; the rules above come from the Domain expert's report of 2026-12-21, which already holds the confirming run. Q-03..Q-06 were answered by the Domain expert through the PM (docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md) and applied in revision 2.

## Not verified
- Nothing was run: no app, no tests, no Wine. All code facts are from reading at head 077a178; line numbers may move.
- That the BBTAG run through the app's Play behaves as the rebuilt command line did (DE report "Not verified").
- How other OnlineFix releases behave (documentation only), and whether any of them show a window before quitting.
- I did not read ARCHITECTURE.md in full, nor the page code that handles `game-exited` beyond `api.js`.
- Revision 2 rests on hypotheses the Domain expert names as not run: the desktop-mode exit status (RULE-WINE-08), the desktop lifetime after a hand-off (RULE-WINE-09), and the 10-20 s range behind T = 15 s (only the 4 s BBTAG case is measured). None of them changes a requirement if wrong: the status is recorded only, the hand-off was out of scope then, and T is the stakeholder's decision.
- Revision 3: the BA ran nothing. The Domain expert saw on both engines (Wine Staging and Sikarugir) how the processes show themselves, with Wine's own programs only. No real game or launcher was tried, and the limits of REQ-QEXIT-25 were not measured (TD-PC-HANDOFF-1 section 10).
- The TA notes the same rule would apply to the Windows build (game run without Wine); REQ-QEXIT-13 speaks of Wine, and that path is untested (tech design). Not ruled on here; the PM may raise it if it matters.

## Revisions
- Revision 1 (2026-12-21): approved by the stakeholder, "theo khuyến nghị, duyệt hết" (Q-01 = A, Q-02 = A, level 2 light flow).
- Revision 3 (2026-12-28, BA, PC-HANDOFF-1): REQ-QEXIT-06 no longer accepts that a hand-off ends the game; REQ-QEXIT-18..25 added (session rule, what does not hold it, Stop, times, exit status, launcher under 0.6 s, older programs, quiet programs); RULE-WINE-09 marked as history for the direct start; Q-10 and Q-11 opened. Corrected the same day to the TA's design at df50f5a: REQ-QEXIT-25 judges each program by itself and never lets a played game go; criteria for a game shown by a bare name added to REQ-QEXIT-18 and -19; Q-10 and Q-11 closed. On 2026-12-29, after the TA's corrected design: a program that may be the game now holds the session when the list of processes is cut short (REQ-QEXIT-19, with two limits); H21, H22, I9 and I10 named. The same day, after the TA's review of run 3 (design at ed4c20c): REQ-QEXIT-25 lets go 11 min after a launcher or 10 min after a game, never lets a program go that showed a window, and counts 1 % at the first look only from 6 s on (I11 named). Decided on recommendation. The stakeholder wrote in chat on the evening of 2026-12-28: "Tôi duyệt mọi khuyến nghị của bạn trong tối nay. Mục tiêu là làm xong tính năng này xong mai report cho tôi" (CD-046, section 8). They have not seen this text, so it stays in the final review.
- Revision 2 (2026-12-21, BA): applies the stakeholder's answer to the TA's and Designer's decision points, quoted: "theo khuyến nghị, duyệt hết" (D-1 = A: T = 15 s strict; D-2 = A: keep `WINEDEBUG=-all`, REQ-QEXIT-05 optional; ADR-007 = A: payload on `game-exited`; screen spec approved; D-5 = A: on Home the first Esc/B closes the message). Changes: REQ-QEXIT-01 (T = 15 s, strict, fixed in code, boundary 14 999 / 15 000 ms); REQ-QEXIT-03 (status recorded only); REQ-QEXIT-04 (exact names, `OnlineFix64.dll` excluded for now); REQ-QEXIT-05 (marker absent by default; optional match); REQ-QEXIT-06 (PC-HANDOFF-1); REQ-QEXIT-07 (screen spec referenced; BA ruling on QX4: the Steam-marker-only message has no emulator sentence); REQ-QEXIT-09 (status only in the log line); REQ-QEXIT-15 (ADR-007); REQ-QEXIT-17 (time only); RULE-WINE-07..11 recorded; Q-03..Q-09 closed; tests 1, 4, 6, 7 adjusted. Status stays approved: no requirement was widened beyond what the stakeholder approved; the QX4 ruling narrows the wording to the approved REQ-QEXIT-12 limit.
