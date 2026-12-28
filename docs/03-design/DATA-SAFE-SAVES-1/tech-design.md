---
id: TD-DATA-SAFE-SAVES-1
status: review
date: 2026-12-28
author-role: ta
sources: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1); docs/06-governance/decisions/CD-046.md; code of main at 5a1bedc, read only (crates/runner/src/core.rs, files.rs, real.rs, main.rs, headless.rs; crates/play/src/session.rs, ports.rs; crates/library/src/adapters/launcher.rs; crates/core/src/service.rs, paths.rs; scripts/smoke.sh); docs/01-business-analysis/spec/game-saves.md; docs/01-business-analysis/reports/domain-expert/2026-12-28-research-core-own-saves.md (D1 to D7)
links: docs/01-business-analysis/spec/game-saves.md; docs/02-architecture/adr/ADR-016-close-request-to-the-runner.md; docs/04-wbs/context/DATA-SAFE-SAVES-1.md; the design of SEC-AUDIT-1.3 (branch design/SEC-AUDIT-1.3, not on main yet)
---
Role: ta

# Tech design: DATA-SAFE-SAVES-1, a game's save is whole or the old one stays

**Battery save**: `saves/<game>.srm`, what the game itself saves. **Save state**: `saves/<game>.state1` to `.state10`, and `.stateauto` to carry on from. The choices are taken on recommendation, for the user's final review. Revision 2 (2026-12-28) answers Q-01 to Q-05 and Q-07 of the BA's spec `game-saves.md` (section 11). Revision 3 (2026-12-28) adds the proper Stop (S12, section 2b, built first), the cores that write their own files (D1 to D7 of the Domain expert) and Q-08. The coordinating session gave its recommendations and reports that the user approved tonight's recommendations in advance.

## 1. Is the fault real? Yes, and there are more ways to lose a save

Read from the code, not run.

| # | Finding | Where |
|---|---|---|
| F1 | Both writes empty the file, then write | `core.rs:245`, `files.rs:14` (`std::fs::write`) |
| F2 | **Stop kills the runner at once** (`child.kill()`; SIGKILL on Mac). A kill during a write leaves a cut file. Nothing is saved on the way out, so what the game saved since the last automatic save is lost: up to 30 s | `launcher.rs:77-80`, `session.rs:31` |
| F3 | A crash of the core ends the runner in the same way, without the last save | the core runs in the runner's process |
| F4 | **A save that cannot be read is replaced by an empty one.** `load_sram` turns every read error into "no save"; the game starts blank, and 30 s later the blank memory is written over the file | `core.rs:229`, `session.rs:720` |
| F5 | **A save longer than the core's memory is cut.** Another core for the same game can have a smaller one; the rest is dropped at the first automatic save, though nothing was played | `core.rs:232`, `:245` |
| F6 | The file is written every 30 s, changed or not | `session.rs:720-727` |
| F7 | A failed battery save goes to the log only; a failed save state shows "save failed" in the title bar | `session.rs:724`, `:429` |
| F8 | When a newer core rejects `.stateauto`, the game starts over, and closing it overwrites the rejected state | `session.rs:239-245`, `:954` |
| F9 | **"Carry on where I left off" can bring back an older save.** Stop and a crash write no carry-on state, so an old one stays. The next start loads the newer battery save and then the old state, with its older battery memory, which is then saved | `session.rs:239`, `:931` |
| F10 | A start error of the runner reaches the person only in the first 1.5 s. Later it is lost: `watch` drops the reason, and the page does not show it | `service.rs:36`, `watch`; `SaveSlots.svelte:18` is the only listener |
| F11 | **Five default cores write their save only when the game is unloaded** (Saturn, Neo Geo Pocket, Lynx, the machine memory of FBNeo and MAME 2003-Plus). Stop kills the runner before that, so **everything saved in the session is lost** | Domain expert, section 2; `launcher.rs:77` |
| F12 | A core without save memory writes its own files, and for seven default cores a state holds that card. Dreamcast shares one card between all games | Domain expert, sections 2 and 4 |
| F13 | `genesis_plus_gx` reports 64 KiB before the first frame, then only up to the last byte that is not 0xFF, and 0 for a blank save | Domain expert, D6 |

## 2. The rules

| # | Rule |
|---|---|
| S1 | **Whole or not at all.** Battery saves and save states use the safe write of SEC-AUDIT-1.3 (temporary file, sync, rename). After a kill, a crash, a full disk or an error, the old file is there, whole. |
| S2 | **Written only when the game changed it.** Every 2 s the memory is compared with what was last written. It is written once it has changed and then stayed the same for one check; if it never rests, every 30 s, as today. It is also checked while paused and at the end. |
| S3 | **Two earlier copies.** `saves/<game>.srm.bak` is the save as it was when the game was started, made before the first write of a session. The `.bak` before it moves to `.srm.bak2`. A start save equal to `.bak` moves nothing. |
| S4 | **A bad save does not push out a good copy.** A blank start save (no bytes, all 0x00 or all 0xFF) makes no copy. A `.bak2` that is longer than the `.bak` that would replace it stays; longer means both with and without the 0xFF at the end (section 12). |
| S5 | **A save that is there but cannot be read stops the start of the game**, with a message. The app looks **before it starts the runner**, so the message always comes, however slow the core is. The runner looks once more before it loads the core. Nothing is written. A missing file is a new game, as today. |
| S6 | **A blank memory, or one with too little room, over a good save** is written only when `.bak` is byte for byte the save being replaced. If it is not, that save is copied first (S3), also in the middle of a session. "Too little room": the save being replaced, without the 0xFF at its end, is longer than the memory was at the start. No copy: not written, and told (S10). In all other cases a failed copy is logged and the new save is still written: new progress is worth more than the copy. |
| S7 | **Only a file of 0 bytes loads the copy** (`.bak`, else `.bak2`), and it is logged. A file full of 0x00 or 0xFF is loaded as it is: a save erased on purpose stays erased. No file: a new game; the copies are not touched or loaded. |
| S8 | **A save state keeps its exact bytes.** No header, no version, no conversion: states made earlier or by another core version are handed to the core as today, and the core decides. |
| S9 | **A carry-on state that the core rejects or that cannot be read** is renamed to `.stateauto.bak` before a new one is written. If it cannot be renamed, no new one is written. |
| S10 | **A failed battery save is told** in the title bar and stays there until a save works again, so it is seen at the latest when the person leaves full screen. It is tried again every 30 s and at the end, without a new change in the game. Each failure is logged. |
| S11 | **Carrying on never puts an older state over a newer save**, whoever writes the save. Section 2a. |
| S12 | **Stop closes the game properly, and kills it only when it does not answer.** Section 2b. |
| S13 | **0xFF at the end does not count (F13).** For "changed", "blank" and "shorter", two saves are compared without the run of 0xFF at their end. What is written is still exactly what the core gives, with one exception: a core that had save memory at the start and now gives 0 bytes **with** a pointer has an erased save, and it is written as 0xFF, as long as the memory was at the start; a file of 0 bytes would bring the copy back (S7). 0 bytes **without** a pointer says nothing: nothing is written. |
| S14 | **A core that writes `<game>.srm` itself** (`yabause`): vuretro never writes that file, so S1, S2 and S6 cannot hold. The bytes read before the core is loaded (S5) become `.bak` by S3 and S4 at the end of the session, before the core is unloaded, if the core never offered save memory. |
| S15 | **Save memory that a core offers only after the start** is written, as before this item, but never at the cost of what is there. While it is blank, nothing is written. Once it is not: a **good** save from the start must be in `.bak` first, whatever its length; no copy: not written, and told (S10). A blank or missing one needs no copy and is written over. For such a core a good `.bak2` stays: only `.bak` is replaced. The log says once that the save was not loaded. A core that never offers any is left alone (S14). |

## 2a. Carrying on (S11, Q-01)

**No clock decides, order does.** A `.stateauto` may exist only if nothing was saved after it. The runner sees at the start, before the first frame, whether the core offers save memory:

| Core | When an existing `.stateauto` is renamed to `.stateauto.old` |
|---|---|
| 1. Offers save memory | before the first battery write of the session |
| 2. Offers none (it may write its own files, unseen) | once the first frame has run, whether it was loaded or not (a Stop before that changes nothing) |
| 3. `flycast`, `dolphin` | once the first frame has run, **without loading it**; a close writes no new one |

- This also happens when carry on is switched off (it may be switched on again later: 07g).
- A normal close, and now Stop too (2b), writes the battery save first and then a new `.stateauto`. So 2 costs something only after a crash or a kill: the person starts from the game's last save, and the state is still there as `.stateauto.old`.
- 3 is needed because another game can write to the shared Dreamcast card in between. For GameCube it is not known whether a state holds other games' saves, so it is treated the same until somebody looks. The two names are a constant in the runner.

**Why this and not D2 and D3 (a list of files and their times):** it needs no list of folders for ten cores and trusts no clock. **Why not D4:** it takes carrying on from six cores, Neo Geo among them; this takes it from two.

**A second look, for what the order cannot know** (states left by today's version, a rename that failed): if `.srm` was changed more than 10 s after `.stateauto`, it is not carried on and is set aside. File times can be wrong, so this is only the second look. `yabause` writes its `.srm` a moment after the state; 2b ends within 10 s of the request, so it stays inside.

**A save put back or taken away by hand (Q-08).** The BA is right: a renamed file keeps its old time and the second look misses it.
- **Now:** the message of S5 and TROUBLESHOOTING say to move `<game>.stateauto` out too.
- **After option A (run E4):** a close also keeps a plain copy of the save file beside the state, `<game>.stateauto.srm` (0 bytes: there was no save file). At the start the state is used only if `<game>.srm` equals that copy, or both say "none". No clock and no new format. Without a copy (older version) the second look decides. It does not help the cores of rows 2 and 3.

**What the person gets instead:** the game starts from its own last save. The title bar says, at each start that finds a set-aside state and no newer one: "started from the game's own last save, not from where you left off". (Changed: "newer" is not known for rows 2 and 3.)

**To put a set-aside state back** (for TROUBLESHOOTING): rename `<game>.stateauto.old` to a free slot, for example `<game>.state10`, start the game and load that slot. It brings back the save of that moment too, so copy `<game>.srm` first. Under its old name it may be set aside again.

Rejected: loading the state and then putting the battery memory back (the game may hold the old save in its own memory and write it again); a header or a stamp in the state (S8).

**Cost:** only after a crash or a kill does a person with carry on switched on start from their last save in the game. After Stop they carry on from the moment of Stop.

## 2b. Stop (S12, D1; ADR-016)

1. The app starts a console game with a pipe on its standard input. Stop writes one line there, `{"vuretro":1,"command":"close"}`, and returns at once.
2. A thread in the runner reads the lines and sets a flag. The session looks at it at every frame, where it looks whether the window is open. So it works while paused and while "Quit the game?" is open, and asks nothing.
3. The game then closes as if its window was closed: play time, battery save, `.stateauto`, core unloaded.
4. **Two limits, both in `Runner::poll`:** the `exit` event must come within **3 s** of Stop (the game loop was left), and the process must end within **10 s** of Stop. Otherwise it is killed, as today. A hung core costs 3 s; a slow core gets time to write.
5. **Stop pressed again does nothing** (Q-09): the two limits alone decide. Nothing on the screen says that the game is closing, so a second press is likely, and it must not cut a save that is being written.
6. If the line cannot be written (the runner is gone), it is killed.

| Case | What happens |
|---|---|
| Stop while the core or the game is still loading | the runner cannot answer: killed at 3 s. If loading ends first, no frame is run and **nothing is saved**: a state made before the first frame is no place to carry on from |
| The core hangs in the game, or a save made during play hangs | killed at 3 s; S1 keeps the old battery save and state whole |
| A write hangs at the end, after the game was left | `exit` was sent before it, so it is killed at 10 s, not at 3 s; S1 keeps the old file whole (corrected 2026-12-28 from the code) |
| The core hangs while it unloads | battery save and state are written already; killed at 10 s; its own file is lost |
| The window's close button, Esc twice, Cmd+Q in the game | as today: already a proper close |
| **Quitting vuretro during a console game** | as today: the game stays open, and the person closes it by its window. Nothing is lost. The end of the pipe is not a request to close. The play time of that session is lost, as today |
| The game's own Dock icon > Quit, or logging out of the Mac | not checked: the system ends the runner by another way (`applicationWillTerminate`), probably without the last save. Row for the PM |
| Windows, Steam and native games; previews | not touched |

**What the person sees while Stop waits:** the game stands still, its window goes, then the "Playing" banner goes. The window is dropped before the core, so only the banner waits for a slow unload. Usually well under a second (not measured). Nothing new is drawn. If a trial shows long waits, "Closing..." on the button is a small later item for the Designer.

**What each event does, after the change**

| Event | Battery save | Save state |
|---|---|---|
| Stop | whole, up to the moment of Stop | whole: a new `.stateauto` if carry on is on |
| The core crashes, or is killed at the limit | whole; at most about 4 s of changes missing (30 s if the memory never rests). The cores of F11 lose the session | whole: old or new |
| Kill during a write | the old one; the leftover temporary file goes at a later start once it is a day old (for a state: at the next save of that slot), and is never in a backup | the old one |
| Full disk | the old one; title bar | the old one; "save failed", as today |
| Power cut | old or new; if the file came out empty, the earlier copy (S7) | old or new |
| Half-written file from an older version | loaded as far as it goes, as today; the first write keeps it as `.bak` | the core rejects it |

**No earlier copy for save states:** there are ten slots, and saving over one is the person's own act. The files can be tens of MB.

**Words** (the Designer or the PM may change them)
- S5, as the start error the page shows today: "vuretro cannot open the saved game of {title}, so the game was not started. Nothing was changed. The file is {path, with ~ for the home folder}. Let your account read it, then press Play again. To start the game new, move the file to another folder, and also {game}.stateauto if it is there."
- S10, in the title bar, where "running slowly" shows today: "the game's save could not be written: {the disk is full / no permission}".

## 3. Where the safe write lives

`vuretro-runner` already depends on `vuretro-library` (`crates/runner/Cargo.toml`), and nothing depends on the runner. So the module stays in `vuretro-library`; it only becomes public: `adapters/safe_file.rs` (being written in E1, visible to `adapters` only) moves to `crates/library/src/safe_file.rs`, `pub mod`. **No new dependency, no new crate.** `play` and `core` do not learn of it: they reach the disk through their ports.

If the `config/` files are done later, `controls` and `settings` need it too; they are below `library`, and then it moves into a small crate of its own. Not now.

| Part | Change |
|---|---|
| `crates/library/src/safe_file.rs` | moved, public. Its interface is E1's; adapted here if needed |
| `crates/library/src/saves.rs` (new) | reading a save, and the words of S5, for the runner and the launcher |
| `crates/runner/src/battery.rs` (new) | `Battery`: what was read, what was last written, the two checks, the copy. Takes bytes and a clock, knows no core: testable without one |
| `crates/runner/src/core.rs` | `load_sram` and `save_sram` go through `Battery`; a read error is an error |
| `crates/runner/src/files.rs` | `DiskFiles::write` calls `safe_file::replace` |
| `crates/play/src/ports.rs`, `session.rs` | `Emulator::autosave_sram(path, now)`, by default `save_sram`; `Emulator::has_save_memory()`; the 2 s check, S9, S10, S11; `Files` gains `rename`. R1: nothing is saved when no frame was run |
| `crates/core/src/protocol.rs` (R1) | the line of S12: written by the app, read by the runner |
| `crates/runner/src/close.rs` (new, R1) | the reading thread and the flag (an atomic of its own, not the frontend's lock). On only with `--events` |
| `crates/runner/src/screen.rs`, `gl_screen.rs`, `headless.rs` (R1) | `is_open` and the headless loop look at the flag |
| `crates/library/src/adapters/launcher.rs` | S5 at the top of `spawn`, for console games only: the file is read once; an error is returned as the start error, which the page already shows. R1: `Runner` gets the pipe, the time of Stop and "exit was seen" (set by the reading thread); `stop` asks, `poll` holds the limits, `wait` too. With no pipe, `stop` is as today |
| `crates/runner/src/main.rs`, `headless.rs` | S5 again before the core is loaded; headless saves by the same path |

Not touched: `service.rs` (its `watch` already asks every 100 ms after Stop), `core/src/ports.rs`, `src-tauri`, the page.

## 4. Cost

Python stand-in on this Mac **while other builds were running**, made-up data, 12 to 30 writes each:

| Size | Plain write, today | Safe write with sync |
|---|---|---|
| 32 KiB | 0.5 ms median, 9 ms max | 14 ms, 29 ms |
| 128 KiB | 0.3 ms, 12 ms | 8 ms, 13 ms |
| 4 MiB | 5 ms, 10 ms | 12 ms, 30 ms |
| 16 MiB | 16 ms, 28 ms | 25 ms, 50 ms |
| 64 MiB | 48 ms, 91 ms | 74 ms, 153 ms |

- A frame lasts 16.7 ms and the write is on the game's thread, so one save can cost a frame or two. It now happens when the game saves, not every 30 s: fewer writes in all for most games.
- **Budget:** battery save up to 128 KiB: at most 16 ms p95 on a quiet Mac, measured by the Engineer. If it is over, the 30 s write of memory that never rests goes without sync; the others keep it.
- Comparing 128 KiB every 2 s costs microseconds (not measured). Memory: one copy of the save RAM.
- Save states: about 1.5 times today's time at 16 MiB and more, on a key the person pressed.

## 5. Tests

Made-up files in temporary folders. All can run in CI, except where said.

| # | Test | Rule |
|---|---|---|
| B1 | The write stops halfway ("disk full"): old `.srm` byte for byte, no temporary file, error returned. The same for a state. **Red today** | S1 |
| B2 | A child process that saves in a loop is killed 50 times: every file read back is one whole version (unix) | S1 |
| B3 | Unchanged memory for 10 minutes of made-up clock: no write. **Red today** | S2 |
| B4 | One change, then rest: written within 4 s; changing at every check: every 30 s; paused after a change: written | S2 |
| B5 | First write of a session makes `.bak` equal to the old file; a second, ordinary write does not touch it; a new session moves it on | S3 |
| B6 | Two sessions with blank memory after a good save: `.bak` still holds the good one. With a shorter save: the long one is in `.bak`, then stays in `.bak2` | S4 |
| B7 | `.srm` that cannot be read (a folder; mode 000 on unix): error with the words of S5, no write, file unchanged. **Red today** | S5 |
| B8 | A file of 128 KiB, a core with 32 KiB: no change, no write; after a change the `.bak` holds all 128. **Red today** | S3, S6 |
| B9 | `.bak` cannot be made: a normal save is written; a blank one is not | S6 |
| B10 | `.srm` empty, `.bak` good: loaded from the copy. Both missing: new game, no message | S7 |
| B11 | A state written before the change loads with the same bytes; what is written is exactly what the core gave | S8 |
| B12 | `.stateauto` rejected: after closing, `.stateauto.bak` holds the old bytes. **Red today** | S9 |
| B13 | Ten failed battery saves: one notice; one that works, then a failure: a second notice | S10 |
| B14 | Backup and restore carry `.srm` and its copies, and not a temporary file of the safe write that lies beside them | S3 |
| B15 | Core with save memory: carry on, then a changed battery and a kill: no `.stateauto`, `.stateauto.old` holds it; the next start loads no state and shows the notice. **Red today** | S11 |
| B16 | The same core, no battery change, a kill: the state is still there and is loaded. A normal close: the new state is written after the battery save and is loaded next time | S11 |
| B17 | `.srm` 1 minute newer than `.stateauto`: not loaded, renamed. 5 s newer, or older: loaded | S11 |
| B18 | `ProcessLauncher::spawn` with an unreadable `.srm` and a runner that would sleep: the error comes at once, names the file, no process was started; readable again: it starts. **Red today** | S5 |
| B19 | Good save, one session writes a new one, then it is erased (blank) in the same session: `.bak` holds the one that was erased, `.bak2` the one before | S6 |
| B20 | `.bak` of another save is there and no new copy can be made; blank memory: not written, told | S6 |
| B21 | `.srm` full of 0x00 or 0xFF beside a good copy: loaded as it is. `.srm` missing beside a copy: new game, copies unchanged | S7 |
| B22 | Three sessions with three different saves: `.bak` and `.bak2` hold the last two starts; a session with no write, or with the same save, moves nothing | S3 |
| B23 | `.stateauto` that cannot be read: battery save used, kept as `.stateauto.bak`; if the rename fails, no new state is written and the old one is unchanged | S9 |
| B24 | A failed save, no further change, the cause is gone: written at the next try. The title keeps the text until then, also after full screen | S10 |
| B25 | **07g:** carry on switched off, a `.stateauto` is there, the game saves: it is set aside; carry on back on: not loaded. **Red today** | S11 |
| B26 | Save memory of 64 KiB that shrinks after the first frame to its last byte that is not 0xFF, or to 0 when blank, with nothing played: no write, no copy, no message. One real change: written | S13 |
| B27 | Core without save memory: the state is loaded and then set aside; a kill: next start loads none; a close: a new one is there. `flycast`, `dolphin`: never loaded, never written | S11 |
| B28 | A core without save memory and a good `.srm` that it writes at unload: `.bak` holds the one from the start | S14 |

| B29 | Save memory at the start, then 0 bytes with a pointer: 0xFF in the full length of the start, the good save in `.bak`, and the next start gives the erased save. 0 bytes with no pointer: nothing written, the save stays | S13 |
| B30 | In one session an ordinary save ends in 0xFF, then not, then again, also with a core that leaves the 0xFF out: `.bak` is the start and `.bak2` the one before it, unchanged. Two starts whose saves have the same length and differ only in the 0xFF at the end: the copies move on | S4, S6 |
| B31 | No memory at the start and a good `.srm`; it appears blank: nothing written. Then the game saves: written, the old save in `.bak`. No copy possible: not written, told. With a blank `.srm`, or none: written, no copy asked for. Four such sessions after a good save A, with no copies before: `.bak2` still holds A, `.bak` the save of the last start. **Red today** (nothing is written) | S15 |

**Run R1 (Stop):**

| # | Test |
|---|---|
| A1 | A made-up core that writes a file at unload, run without a window: after Stop the file is there. **Red today** (D7) |
| A2 | Stop: the battery save and, with carry on, `.stateauto` of that moment are there. **Red today** |
| A3 | A process that ignores the line: alive at 2.9 s, killed at 3 s (made-up clock or short limits) (D7) |
| A4 | A process that reports `exit` and then hangs: killed at 10 s, not at 3 s; its play time counts |
| A5 | A second and third Stop, before and after the `exit` event: no kill, no second line, and both limits still count from the first Stop |
| A6 | The close request while paused and while the quit question is open: closes, asks nothing |
| A7 | The close request before the first frame: nothing in `saves/` changes |
| A8 | The pipe ends without a line: the game goes on. Other lines are skipped. A Windows game: `stop` as today (the existing tests stay) |
| A9 | (10i) Stop when the process has gone already, and when the pipe is closed at the other end but the process lives: no panic, no error shown; the second is killed at once |
| A10 | (10k) `App::watch` with a fake game that ends only some looks after Stop: until then the game counts as open and a second launch is refused; afterwards it is allowed |
| A11 | (10b) An ordinary Stop: the play time added is the one of the `exit` event, not the time since the last half-minute report. **Red today** |

`make smoke` (the fake core, two runs, the battery counts on) stays green unchanged.

**Real machine, by the user or the Tester with a free test ROM:** save in the game, press Stop, start again: the save is there. Also once with a Neo Geo Pocket or Lynx game, whose core saves only at unload, and once while the game is paused.

## 6. Level, ADR, dependencies

- **Level 2** (the backlog says 1; the PM records it): the criteria need more than three sentences, and S5 changes what the person sees. Kept lean: the BA turns S1 to S10 into a short spec.
- **ADR-016 for S12 only:** a line from the app to the runner is a new contract between two modules. Accepted on the main session's recommendation under the user's advance approval of the evening of 2026-12-28 (CD-046), listed in the final review. The rest needs none: formats unchanged, no dependency. `.srm.bak`, `.srm.bak2`, `.stateauto.bak` and `.stateauto.old` go into the DATA-DICTIONARY after the merge.
- **R1 waits for no other item**: it needs no `safe_file`, and no open branch has changes in its files. E1 to E3 wait for SEC-AUDIT-1.3 step 1 (one merge).
- **Order in `launcher.rs`: R1, then PC-HANDOFF-1 (its runs 2b and 3 change `Runner` too), REN-04, then E3** (only `spawn`). One writer at a time. If PC-HANDOFF-1 were to start first, R1 waits for its merge.

## 7. The split

| Run | Role | Work | Minutes |
|---|---|---|---|
| S0c | BA | Spec: a requirement for S12 first (10 min, before R1), then 02d, 07b to 07g, the limits and Q-06, Q-08 | 20 |
| **R1** | Engineer | **Stop (S12): A1 to A11. Own branch, own merge. Can start tonight** (requirement: REQ-SAVE-10; ADR-016 accepted, see there) | 45 |
| V0 | Tester | R1: fmt; clippy and tests of `core`, `library`, `runner`, `play`; build of `src-tauri`; `make smoke` | 30 |
| E1 | Engineer | Short plan; B1, B2, B5 to B11, B19 to B22, B26 red; `safe_file` made public, states, `battery.rs` | 45 |
| E2 | Engineer | B3, B4, B13, B14, B24; `session.rs`: the checks, the notice, the tries | 40 |
| **E2b** | Engineer | Section 12: B29, B30, B31 red, then `battery.rs` and `core.rs`; `keep_copy` back to `pub(crate)`. Right after E2, before E3 | 20 |
| E3 | Engineer | B12, B15 to B18, B23, B25, B27, B28; carrying on, S14, S5 in the launcher, timing, handoff | 45 |
| V1 | Tester | as V0, plus S1, S6 and S11 broken on purpose | 45 |
| C1 | TA | Conformance, DATA-DICTIONARY, SAD, TROUBLESHOOTING lines (a copy or a state put back) | 15 |

Four Engineer runs and the short E2b. E1 to E3 are one branch and one merge. **After option A:** E4, 30 min, Q-08 in the code. **If E1 or E3 does not fit,** these go to E4 first, in this order: the second copy `.srm.bak2` (S3), then S14.

## 8. Choices, taken on recommendation

| # | Choice | Taken | The other way |
|---|---|---|---|
| 1 | Earlier copies | Two, of battery saves only | One: the old progress is gone at the first save of the second session after a new game. Or also for each state slot (disk space) |
| 2 | A save that cannot be read | The game does not start, with a message | Start blank and save nothing: hours of play lost |
| 3 | When to save | Soon after the game saved (2 to 4 s) | Every 30 s as today: saving in the game and pressing Stop loses the save |
| 4 | Carrying on after a crash or a kill | From the game's own last save, if it may have saved since. **Dreamcast and GameCube never carry on** | From the older place, as today: the newer save can be lost, on Dreamcast for all games |
| 5 | A failed save in full screen | The text waits in the title bar until the person leaves full screen | A picture drawn over the game: a new part of the screen, its own item |
| 6 | Stop | The game closes properly; killed after 3 s without an answer, 10 s in all; pressing Stop again changes nothing | Killed at once, as today: five systems lose the whole session |
| 7 | Quitting vuretro during a console game | The game stays open, as today | It closes too: one more hook in `main.rs`, and a surprise for the person |

## 9. Limits, and one finding for the PM

- **Cores that write their own files** (list: the Domain expert's report, section 2): no safe write, no earlier copy, no message. S12 lets them finish and S11 keeps an old card from coming back. After a crash, five of them still lose the session. Loading a save slot by hand brings back its older card; for Dreamcast that touches all games.
- A core with save memory **and** files of its own (card 2, disk images) is treated by row 1 of S11. By the report the PlayStation cards are not in a state; for the others this was not read.
- FBNeo's shared memory card (off by default) has the fault of row 3 when a person switches it on.
- A save that fails at Stop is only in the log: the title bar is gone.
- **Findings for the PM:** the backup leaves out `system/`, where the shared cards of Dreamcast and PS2 lie by the documentation; the Dock's Quit and logging out (2b).
- A game that erases and rewrites its save several times in one session can push both copies out.
- Loading an old save state also brings back the battery memory of that time, and it is then saved, as today. The earlier copy is the way back.
- A restore of a backup still writes plainly (`archive.rs:153`); a safety copy is made first.
- **Finding, not in this item:** saves are named by the game's file name only (`main.rs:237`, `paths.rs:138`). Two games with the same name on two systems share one `.srm` and the same state slots, and overwrite each other. Proposed as a new row: it needs a move of existing files, so a design of its own.
- **Finding, not in this item (F10):** any start error that comes after 1.5 s, such as a missing BIOS with a slow core, is lost; the game just does not open. Proposed as a new row, in `service.rs` and the page, after STEAM-STARTING-1.

## 10. Not verified

Nothing of vuretro was built or run. The limits of 3 s and 10 s are estimates; no core was timed while it closes. What the cores do is taken from the Domain expert's reading. No real core was killed, no real full disk or power cut tried. The timing is not the Rust code and was taken on a busy Mac. Windows and Linux not tried. The user's data folder was not opened.

## 11. Answers to the BA's questions

| Q | Answer |
|---|---|
| Q-01 | Covered by S11: order decides, file times are only a second look; the game starts from its own last save and says so (2a) |
| Q-02 | The app looks before it starts the runner, so no time limit applies. The words name the file and both ways out (S5). **05d is not taken:** before the start nobody knows whether the core has battery memory, and waiting for the core is what loses the message. An unreadable `.srm` therefore stops every core; that case is rare, and the message says how to go on |
| Q-03 | Yes: only a copy of the very save being replaced counts, made at that moment if needed (S6). So 03a gets one exception: a blank or shorter save later in the session |
| Q-04 | As the BA wrote in 04e and 04f (S7) |
| Second copy | Yes, `.srm.bak2`: one rename and a few KiB. Old progress lasts one session longer (S3) |
| Q-05 | 07b as written (S9); 05d see Q-02 |
| Q-06 | Answered by the Domain expert; taken in as S11 (rows 2 and 3), S12, S13, S14. No core option is changed for the person |
| Q-07 | Kept in the title bar, but it stays until a save works (S10) |
| Q-08 | Right. The words and the guide name `<game>.stateauto` now; the code follows in E4 (2a) |
| Q-09 | A second Stop never kills, also before the answer: a slow frame is not a hung game, and the wait is 3 s at most (2b, point 5). This replaces 10e of the spec |
| 10b, 10i, 10k | A11, A9, A10 |
| 07g | B25 |
| Set-aside state | Text for the guide in 2a |

## 12. Rulings after E1 (code ac7771b, by reading)

Taken on recommendation, for the final review where the person can notice them.

| Point | Ruling | Run |
|---|---|---|
| An erased save given as 0 bytes | **Confirmed**, narrowed to a core that still gives a pointer (S13). Without that, a core that only stops offering its memory would have a good save replaced by a blank one; before this item nothing was written then. That `genesis_plus_gx` keeps its pointer is from memory, not looked up; if it does not, the old save stays, as before this item | E2b |
| "Shorter" when the last bytes become 0xFF | **Corrected.** In a session, "shorter" was meant for a core with less room, so that is what S6 asks now. S4 had the same fault: a `.bak` with a few more 0xFF at its end was dropped instead of moved on. The part of B19 that writes 10 bytes in a memory of 64 goes: that is an ordinary save now | E2b |
| Leftover temporary files | **A day is right**: a younger one can belong to a game that is saving now. The old save is whole beside it, so nothing is lost by leaving it out of a backup: `archive.rs` skips the exact names of `safe_file` (one public function there). One of a state slot that is never saved again stays | E2, with B14 |
| Memory that appears after the start | **Written again** (S15). No source in reach says that no core of the catalogue does so. The old save is not put into the memory late: a running game may have read it already. So, as before this item, each session of such a core starts without its save. `.bak2` then keeps the oldest good save and `.bak` the last one. If both copies were good already when such a core first ran, the save from before it is in `.bak` for one session only | E2b |

**Conformance of E1:** conforms to S1, S3, S5 (the runner's part), S7, S8 and S14 (not writing), and to S4, S6 and S13 as they stood; the two faults above are of this design. Read: `battery.rs`, `saves.rs`, `files.rs` and the changes in `core.rs`, `main.rs` and `safe_file.rs`. Not run, not a PASS. The three deviations are accepted:
- **B7 in the runner already:** right; the read error needed an answer. The look in the launcher stays in E3 (B18).
- **`crates/library/src/saves.rs`:** right; launcher and runner must say the same words. It belongs in the table of section 3.
- **The counter of the made-up core in two bytes:** right; with one byte, 256 frames looked like no change. The smoke test reads 200, which is the same in both.

## 13. Rulings after E2, E2b and E3 (code 3080eb3, by reading)

The numbers are those of the handoff `2026-12-29-handoff-DATA-SAFE-SAVES-1.md`, section 4. **No code change is required.**

| # | Ruling |
|---|---|
| 1 | Accepted, better than the design: only the write knows that it comes. If the write then fails, the state is set aside all the same; it is kept, and nothing newer is lost |
| 2 | Accepted: 10g goes before "at the start". Section 2a is corrected |
| 3 | Accepted, S14 is corrected. Such a core writes at unload, which comes after the copy, also after a Stop. If the runner ends the session with an error of its own (the window fails), the core still writes and there is no copy: a limit |
| 4 | **A named limit, no code.** A core with late memory whose session ends before that memory comes is taken for one that writes its own file, and the oldest copy can go. The save itself and the copy before it stay. No core is known to do this. The one-line cure (keep a good `.bak2` for every core without memory) would hit Saturn, a real default core: its second copy would stay at the oldest save for ever, and the save before an accidental new game would be gone one session earlier |
| 5 | Accepted as built: with a core that leaves out the 0xFF at the end, `.bak2` can be older than "the last two starts". It is still a good save |
| 6 | Accepted: after a second crash it is true again. Section 2a is corrected |
| 7 | Accepted: a few frames over 4 s are not a loss, and when the memory is again what the file holds, nothing is unsaved |
| 8 | Accepted: only the test command runs without a window and with the person's saves |

**Conformance of E2, E2b and E3:** conforms to S2, S4, S6, S9 to S11 and S13 to S15 with the corrections above, and to S5 in the launcher. Read: `battery.rs`, the changes in `session.rs`, `core.rs`, `ports.rs`, `launcher.rs`, `archive.rs`, `safe_file.rs`. The tests were not judged, nothing was run, not a PASS.

**After the Tester's r1: very long file names (C1, code 4737c09).** Accepted: the temporary name takes at most 218 bytes of the file's name. The names of the copies are **not** cut, because two games whose names begin alike would share one copy. The named limit, in letters of one byte without the ending:

| Letters | What the player loses |
|---|---|
| 242 to 245 | a state cannot be set aside. With a core that gives vuretro its save memory, only the second look (10 s) keeps an older one from being used. With a core that keeps its own save file nothing does: after a crash the older place is loaded, and the core then writes the older save over the newer one, without a copy (test r2, L1; backlog SAVE-LONGNAME-CARRY-1) |
| from 246 | no carrying on, as before this item |
| from 247 | no earlier copies. Ordinary saves are written. What needs a copy first (S6, S15) is refused and told: the player cannot erase a save in the game, which was possible before, without a copy. The old save stays. Way out: a shorter file name |
| from 252 | no save at all, as before this item |
