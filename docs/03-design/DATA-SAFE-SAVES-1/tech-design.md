---
id: TD-DATA-SAFE-SAVES-1
status: review
date: 2026-12-28
author-role: ta
sources: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1); docs/06-governance/decisions/CD-046.md; code of main at 5a1bedc, read only (crates/runner/src/core.rs, files.rs, real.rs, main.rs, headless.rs; crates/play/src/session.rs, ports.rs; crates/library/src/adapters/launcher.rs; crates/core/src/service.rs, paths.rs; scripts/smoke.sh); docs/01-business-analysis/spec/game-saves.md
links: docs/01-business-analysis/spec/game-saves.md; docs/04-wbs/context/DATA-SAFE-SAVES-1.md; the design of SEC-AUDIT-1.3 (branch design/SEC-AUDIT-1.3, not on main yet)
---
Role: ta

# Tech design: DATA-SAFE-SAVES-1, a game's save is whole or the old one stays

**Battery save**: `saves/<game>.srm`, what the game itself saves. **Save state**: `saves/<game>.state1` to `.state10`, and `.stateauto` to carry on from. The choices are taken on recommendation, for the user's final review. Revision 2 (2026-12-28) answers Q-01 to Q-05 and Q-07 of the BA's spec `game-saves.md` (section 11). The coordinating session gave its recommendations and reports that the user approved tonight's recommendations in advance.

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

## 2. The rules

| # | Rule |
|---|---|
| S1 | **Whole or not at all.** Battery saves and save states use the safe write of SEC-AUDIT-1.3 (temporary file, sync, rename). After a kill, a crash, a full disk or an error, the old file is there, whole. |
| S2 | **Written only when the game changed it.** Every 2 s the memory is compared with what was last written. It is written once it has changed and then stayed the same for one check; if it never rests, every 30 s, as today. It is also checked while paused and at the end. |
| S3 | **Two earlier copies.** `saves/<game>.srm.bak` is the save as it was when the game was started, made before the first write of a session. The `.bak` before it moves to `.srm.bak2`. A start save equal to `.bak` moves nothing. |
| S4 | **A bad save does not push out a good copy.** A blank start save (no bytes, all 0x00 or all 0xFF) makes no copy. A `.bak2` that is longer than the `.bak` that would replace it stays. |
| S5 | **A save that is there but cannot be read stops the start of the game**, with a message. The app looks **before it starts the runner**, so the message always comes, however slow the core is. The runner looks once more before it loads the core. Nothing is written. A missing file is a new game, as today. |
| S6 | **A blank or shorter memory over a good save** is written only when `.bak` is byte for byte the save being replaced. If it is not, that save is copied first (S3), also in the middle of a session. No copy: not written, and told (S10). In all other cases a failed copy is logged and the new save is still written: new progress is worth more than the copy. |
| S7 | **Only a file of 0 bytes loads the copy** (`.bak`, else `.bak2`), and it is logged. A file full of 0x00 or 0xFF is loaded as it is: a save erased on purpose stays erased. No file: a new game; the copies are not touched or loaded. |
| S8 | **A save state keeps its exact bytes.** No header, no version, no conversion: states made earlier or by another core version are handed to the core as today, and the core decides. |
| S9 | **A carry-on state that the core rejects or that cannot be read** is renamed to `.stateauto.bak` before a new one is written. If it cannot be renamed, no new one is written. |
| S10 | **A failed battery save is told** in the title bar and stays there until a save works again, so it is seen at the latest when the person leaves full screen. It is tried again every 30 s and at the end, without a new change in the game. Each failure is logged. |
| S11 | **Carrying on never puts an older state over a newer battery save.** Section 2a. |

## 2a. Carrying on (S11, Q-01)

**No clock decides, order does.** A `.stateauto` may exist only if no battery save was written after it:
1. Before the first battery write of a session, an existing `.stateauto` is renamed to `.stateauto.old`, also when carry on is switched off (it may be switched on again later).
2. A normal close writes the battery save first, then the new `.stateauto`, as today.

So after Stop or a crash: if the game had saved, there is no `.stateauto`, and the next start uses the battery save. If it had not, the old state is still there and still right.

**A second look, for what step 1 cannot know** (states left by today's version, a save put back by hand, a rename that failed): if `.srm` was changed more than 10 s after `.stateauto`, it is not carried on, and the state is renamed to `.stateauto.old`. File times can be wrong, so this is only the second look. When it is wrong, the person starts from their battery save and the state is still in the folder.

**What the person gets instead:** the game starts from its own last save. The title bar says: "started from the game's last save: it is newer than the place you left off".

Rejected: loading the state and then putting the battery memory back (the game may hold the old save in its own memory and write it again); a header or a stamp in the state (S8).

**Cost:** after Stop, a person with carry on switched on starts from their last save in the game. Before, they started from an even older place.

**What each event does, after the change**

| Event | Battery save | Save state |
|---|---|---|
| The core crashes, or Stop | whole; at most about 4 s of changes missing (30 s if the memory never rests) | whole: old or new |
| Kill during a write | the old one; the leftover temporary file goes at the next start | the old one |
| Full disk | the old one; title bar | the old one; "save failed", as today |
| Power cut | old or new; if the file came out empty, the earlier copy (S7) | old or new |
| Half-written file from an older version | loaded as far as it goes, as today; the first write keeps it as `.bak` | the core rejects it |

**No earlier copy for save states:** there are ten slots, and saving over one is the person's own act. The files can be tens of MB.

**Words** (the Designer or the PM may change them)
- S5, as the start error the page shows today: "vuretro cannot open the saved game of {title}, so the game was not started. Nothing was changed. The file is {path, with ~ for the home folder}. Let your account read it, then press Play again. To start the game new, move the file to another folder."
- S10, in the title bar, where "running slowly" shows today: "the game's save could not be written: {the disk is full / no permission}".

## 3. Where the safe write lives

`vuretro-runner` already depends on `vuretro-library` (`crates/runner/Cargo.toml`), and nothing depends on the runner. So the module stays in `vuretro-library`; it only becomes public: `adapters/safe_file.rs` (being written in E1, visible to `adapters` only) moves to `crates/library/src/safe_file.rs`, `pub mod`. **No new dependency, no new crate.** `play` and `core` do not learn of it: they reach the disk through their ports.

If the `config/` files are done later, `controls` and `settings` need it too; they are below `library`, and then it moves into a small crate of its own. Not now.

| Part | Change |
|---|---|
| `crates/library/src/safe_file.rs` | moved, public. Its interface is E1's; adapted here if needed |
| `crates/runner/src/battery.rs` (new) | `Battery`: what was read, what was last written, the two checks, the copy. Takes bytes and a clock, knows no core: testable without one |
| `crates/runner/src/core.rs` | `load_sram` and `save_sram` go through `Battery`; a read error is an error |
| `crates/runner/src/files.rs` | `DiskFiles::write` calls `safe_file::replace` |
| `crates/play/src/ports.rs`, `session.rs` | `Emulator::autosave_sram(path, now)`, by default `save_sram`; the 2 s check, S9, S10, S11; `Files` gains `rename` |
| `crates/library/src/adapters/launcher.rs` | S5 at the top of `spawn`, for console games only: the file is read once; an error is returned as the start error, which the page already shows |
| `crates/runner/src/main.rs`, `headless.rs` | S5 again before the core is loaded; headless saves by the same path |

Not touched: `service.rs`, `core/src/ports.rs`, `src-tauri`, the page.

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
| B14 | Backup and restore carry `.srm` and its copies | S3 |
| B15 | Carry on, then a changed battery and no close (as Stop): no `.stateauto`, `.stateauto.old` holds it; the next start loads no state and shows the notice. **Red today** | S11 |
| B16 | Carry on, no battery change, no close: the state is still there and is loaded. A normal close: the new state is written after the battery save and is loaded next time | S11 |
| B17 | `.srm` 1 minute newer than `.stateauto`: not loaded, renamed. 5 s newer, or older: loaded | S11 |
| B18 | `ProcessLauncher::spawn` with an unreadable `.srm` and a runner that would sleep: the error comes at once, names the file, no process was started; readable again: it starts. **Red today** | S5 |
| B19 | Good save, one session writes a new one, then it is erased in the same session: `.bak` holds the one that was erased, `.bak2` the one before | S6 |
| B20 | `.bak` of another save is there and no new copy can be made; blank memory: not written, told | S6 |
| B21 | `.srm` full of 0x00 or 0xFF beside a good copy: loaded as it is. `.srm` missing beside a copy: new game, copies unchanged | S7 |
| B22 | Three sessions with three different saves: `.bak` and `.bak2` hold the last two starts; a session with no write, or with the same save, moves nothing | S3 |
| B23 | `.stateauto` that cannot be read: battery save used, kept as `.stateauto.bak`; if the rename fails, no new state is written and the old one is unchanged | S9 |
| B24 | A failed save, no further change, the cause is gone: written at the next try. The title keeps the text until then, also after full screen | S10 |

`make smoke` (the fake core, two runs, the battery counts on) stays green unchanged.

**Real machine, by the user or the Tester with a free test ROM:** save in the game, wait 5 s, press Stop, start again: the save is there.

## 6. Level, ADR, dependencies

- **Level 2** (the backlog says 1; the PM records it): the criteria need more than three sentences, and S5 changes what the person sees. Kept lean: the BA turns S1 to S10 into a short spec.
- **No ADR:** formats unchanged, no dependency, no change between app and runner. `.srm.bak`, `.srm.bak2`, `.stateauto.bak` and `.stateauto.old` go into the DATA-DICTIONARY after the merge.
- **Waits for SEC-AUDIT-1.3 step 1** (E1 to E3, one merge). Does **not** wait for STEAM-STARTING-1. Run E3 writes in `launcher.rs`: one writer at a time with PC-HANDOFF-1 and REN-04 (PM plan, section 2).

## 7. The split

| Run | Role | Work | Minutes |
|---|---|---|---|
| S0 | BA | Spec: done. S0b: take in section 11 (03a, 03b, 04c, 04e, 05d, 07b, 07c, 08a, 08c) | 15 |
| E1 | Engineer | Short plan; B1, B2, B5 to B11, B19 to B22 red; `safe_file` made public, states, `battery.rs` | 45 |
| E2 | Engineer | B3, B4, B13, B14, B24; `session.rs`: the checks, the notice, the tries | 40 |
| E3 | Engineer | B12, B15 to B18, B23; carrying on, S5 in launcher and runner, timing, handoff | 40 |
| V1 | Tester | fmt; clippy and tests of `library`, `runner`, `play`; build of `src-tauri`; `make smoke`; S1, S6 and S11 broken on purpose | 45 |
| C1 | TA | Conformance, DATA-DICTIONARY, TROUBLESHOOTING lines (how to put a copy back) | 15 |

One branch, one merge. If E1 does not fit, `battery.rs` is its own run.

## 8. Choices, taken on recommendation

| # | Choice | Taken | The other way |
|---|---|---|---|
| 1 | Earlier copies | Two, of battery saves only | One: the old progress is gone at the first save of the second session after a new game. Or also for each state slot (disk space) |
| 2 | A save that cannot be read | The game does not start, with a message | Start blank and save nothing: hours of play lost |
| 3 | When to save | Soon after the game saved (2 to 4 s) | Every 30 s as today: saving in the game and pressing Stop loses the save |
| 4 | Carrying on after Stop or a crash | From the game's own last save, if the game had saved since | From the older place, as today: the newer save can be lost |
| 5 | A failed save in full screen | The text waits in the title bar until the person leaves full screen | A picture drawn over the game: a new part of the screen, its own item |

## 9. Limits, and one finding for the PM

- **Some cores write their own files** into `saves/` (memory cards, whole folders). vuretro does not see those writes; nothing here protects them. Which cores do so was not checked.
- **Carrying on with a core that writes its own files:** S11 sees only `.srm`. An older state can still bring back an older memory card. Part of the Domain expert's question (Q-06).
- A game that erases and rewrites its save several times in one session can push both copies out.
- Loading an old save state also brings back the battery memory of that time, and it is then saved, as today. The earlier copy is the way back.
- A restore of a backup still writes plainly (`archive.rs:153`); a safety copy is made first.
- **Finding, not in this item:** saves are named by the game's file name only (`main.rs:237`, `paths.rs:138`). Two games with the same name on two systems share one `.srm` and the same state slots, and overwrite each other. Proposed as a new row: it needs a move of existing files, so a design of its own.
- **Finding, not in this item (F10):** any start error that comes after 1.5 s, such as a missing BIOS with a slow core, is lost; the game just does not open. Proposed as a new row, in `service.rs` and the page, after STEAM-STARTING-1.

## 10. Not verified

Nothing of vuretro was built or run. No real core was killed, no real full disk or power cut tried. The timing is not the Rust code and was taken on a busy Mac. Windows and Linux not tried. The user's data folder was not opened.

## 11. Answers to the BA's questions

| Q | Answer |
|---|---|
| Q-01 | Covered by S11: order decides, file times are only a second look; the game starts from its own last save and says so (2a) |
| Q-02 | The app looks before it starts the runner, so no time limit applies. The words name the file and both ways out (S5). **05d is not taken:** before the start nobody knows whether the core has battery memory, and waiting for the core is what loses the message. An unreadable `.srm` therefore stops every core; that case is rare, and the message says how to go on |
| Q-03 | Yes: only a copy of the very save being replaced counts, made at that moment if needed (S6). So 03a gets one exception: a blank or shorter save later in the session |
| Q-04 | As the BA wrote in 04e and 04f (S7) |
| Second copy | Yes, `.srm.bak2`: one rename and a few KiB. Old progress lasts one session longer (S3) |
| Q-05 | 07b as written (S9); 05d see Q-02 |
| Q-06 | Domain expert |
| Q-07 | Kept in the title bar, but it stays until a save works (S10) |
