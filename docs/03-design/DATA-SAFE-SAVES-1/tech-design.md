---
id: TD-DATA-SAFE-SAVES-1
status: review
date: 2026-12-28
author-role: ta
sources: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1); docs/06-governance/decisions/CD-046.md; code of main at 5a1bedc, read only (crates/runner/src/core.rs, files.rs, real.rs, main.rs, headless.rs; crates/play/src/session.rs, ports.rs; crates/library/src/adapters/launcher.rs; crates/core/src/service.rs, paths.rs; scripts/smoke.sh)
links: docs/04-wbs/context/DATA-SAFE-SAVES-1.md; the design of SEC-AUDIT-1.3 (branch design/SEC-AUDIT-1.3, not on main yet)
---
Role: ta

# Tech design: DATA-SAFE-SAVES-1, a game's save is whole or the old one stays

**Battery save**: `saves/<game>.srm`, what the game itself saves. **Save state**: `saves/<game>.state1` to `.state10`, and `.stateauto` to carry on from. The choices are taken on recommendation, for the user's final review.

## 1. Is the fault real? Yes, and there are three more ways to lose a save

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

## 2. The rules

| # | Rule |
|---|---|
| S1 | **Whole or not at all.** Battery saves and save states use the safe write of SEC-AUDIT-1.3 (temporary file, sync, rename). After a kill, a crash, a full disk or an error, the old file is there, whole. |
| S2 | **Written only when the game changed it.** Every 2 s the memory is compared with what was last written. It is written once it has changed and then stayed the same for one check; if it never rests, every 30 s, as today. It is also checked while paused and at the end. |
| S3 | **One earlier copy**: `saves/<game>.srm.bak`, the save as it was when the game was started. Made before the first write of a session. |
| S4 | **The earlier copy is not spoiled.** A blank save (empty, all 0x00 or all 0xFF) or one shorter than the copy never replaces a copy that is not blank. |
| S5 | **A save that is there but cannot be read stops the start of the game**, with a message. Nothing is written. A missing file is a new game, as today. |
| S6 | **A blank or shorter memory over a good save** (a game that clears its save, or another core) is written only when the earlier copy exists. In other cases a failed copy is logged and the new save is still written: new progress is worth more than the copy. |
| S7 | **An empty `.srm` with a good `.bak`** loads the copy and logs it. |
| S8 | **A save state keeps its exact bytes.** No header, no version, no conversion: states made earlier or by another core version are handed to the core as today, and the core decides. |
| S9 | **A rejected `.stateauto`** is renamed to `.stateauto.bak` before a new one is written. One is kept. |
| S10 | **A failed battery save is told** in the title bar, once until a save works again. Each failure is logged. |

**What each event does, after the change**

| Event | Battery save | Save state |
|---|---|---|
| The core crashes, or Stop | whole; at most about 4 s of changes missing (30 s if the memory never rests) | whole: old or new |
| Kill during a write | the old one; the leftover temporary file goes at the next start | the old one |
| Full disk | the old one; title bar | the old one; "save failed", as today |
| Power cut | old or new; if the disk lied, the earlier copy | old or new |
| Half-written file from an older version | loaded as far as it goes, as today; the first write keeps it as `.bak` | the core rejects it |

**No earlier copy for save states:** there are ten slots, and saving over one is the person's own act. The files can be tens of MB.

**Words** (the Designer or the PM may change them)
- S5, through the runner's existing error message: "vuretro cannot open the saved game "{file}". Nothing was changed. Make sure your account can open the file, then start the game again."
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
| `crates/play/src/ports.rs`, `session.rs` | `Emulator::autosave_sram(path, now)`, by default `save_sram`; the 2 s check, S9, S10 |
| `crates/runner/src/main.rs`, `headless.rs` | S5 as an error at start; headless saves by the same path |

Not touched: `service.rs`, `core/src/ports.rs`, `launcher.rs`, `src-tauri`, the page.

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
| B5 | First write of a session makes `.bak` equal to the old file; the second does not touch it; a new session moves it on | S3 |
| B6 | Two sessions with blank memory after a good save: `.bak` still holds the good one. The same with a shorter one | S4 |
| B7 | `.srm` that cannot be read (a folder; mode 000 on unix): error with the words of S5, no write, file unchanged. **Red today** | S5 |
| B8 | A file of 128 KiB, a core with 32 KiB: no change, no write; after a change the `.bak` holds all 128. **Red today** | S3, S6 |
| B9 | `.bak` cannot be made: a normal save is written; a blank one is not | S6 |
| B10 | `.srm` empty, `.bak` good: loaded from the copy. Both missing: new game, no message | S7 |
| B11 | A state written before the change loads with the same bytes; what is written is exactly what the core gave | S8 |
| B12 | `.stateauto` rejected: after closing, `.stateauto.bak` holds the old bytes. **Red today** | S9 |
| B13 | Ten failed battery saves: one notice; one that works, then a failure: a second notice | S10 |
| B14 | Backup and restore carry `.srm` and `.srm.bak` | S3 |

`make smoke` (the fake core, two runs, the battery counts on) stays green unchanged.

**Real machine, by the user or the Tester with a free test ROM:** save in the game, wait 5 s, press Stop, start again: the save is there.

## 6. Level, ADR, dependencies

- **Level 2** (the backlog says 1; the PM records it): the criteria need more than three sentences, and S5 changes what the person sees. Kept lean: the BA turns S1 to S10 into a short spec.
- **No ADR:** formats unchanged, no dependency, no change between app and runner. `.srm.bak` and `.stateauto.bak` go into the DATA-DICTIONARY after the merge.
- **Waits for SEC-AUDIT-1.3 step 1** (E1 to E3, one merge). Does **not** wait for STEAM-STARTING-1.

## 7. The split

| Run | Role | Work | Minutes |
|---|---|---|---|
| S0 | BA | Spec from section 2 | 20 |
| E1 | Engineer | Short plan; B1, B2, B11 red; `safe_file` made public; states; then `battery.rs` with B5 to B10 | 45 |
| E2 | Engineer | B3, B4, B12, B13, B14; `session.rs`, S5 at start, notice, timing, handoff | 45 |
| V1 | Tester | fmt; clippy and tests of `library`, `runner`, `play`; build of `src-tauri`; `make smoke`; two rules broken on purpose | 45 |
| C1 | TA | Conformance, DATA-DICTIONARY, TROUBLESHOOTING lines (how to put a `.bak` back) | 15 |

If E1 does not fit, `battery.rs` is its own run.

## 8. Choices, taken on recommendation

| # | Choice | Taken | The other way |
|---|---|---|---|
| 1 | Earlier copy | One, of battery saves only | None; or also for each state slot (disk space) |
| 2 | A save that cannot be read | The game does not start, with a message | Start blank and save nothing: hours of play lost |
| 3 | When to save | Soon after the game saved (2 to 4 s) | Every 30 s as today: saving in the game and pressing Stop loses the save |

## 9. Limits, and one finding for the PM

- **Some cores write their own files** into `saves/` (memory cards, whole folders). vuretro does not see those writes; nothing here protects them. Which cores do so was not checked.
- Loading an old save state also brings back the battery memory of that time, and it is then saved, as today. The earlier copy is the way back.
- A restore of a backup still writes plainly (`archive.rs:153`); a safety copy is made first.
- **Finding, not in this item:** saves are named by the game's file name only (`main.rs:237`, `paths.rs:138`). Two games with the same name on two systems share one `.srm` and the same state slots, and overwrite each other. Proposed as a new row: it needs a move of existing files, so a design of its own.

## 10. Not verified

Nothing of vuretro was built or run. No real core was killed, no real full disk or power cut tried. The timing is not the Rust code and was taken on a busy Mac. Windows and Linux not tried. The user's data folder was not opened.
