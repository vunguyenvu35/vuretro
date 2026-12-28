---
id: CONTEXT-DATA-SAFE-SAVES-1
status: draft
date: 2026-12-28
author-role: ta
sources: code of main at 5a1bedc; docs/03-design/DATA-SAFE-SAVES-1/tech-design.md
links: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1)
---
Role: ta

Context note of DATA-SAFE-SAVES-1 (process.md, PRO-37). Branch `design/DATA-SAFE-SAVES-1`.

## Read, and what it says
- `crates/runner/src/core.rs:228-247`: battery load drops read errors; the write is plain (ta)
- `crates/runner/src/files.rs:13`: states are written plainly, through the port `Files` of `play`
- `crates/play/src/session.rs:31,720`: automatic battery save every 30 s, changed or not; `:932-962` the last save; `:239` carry on
- `crates/library/src/adapters/launcher.rs:77`: Stop is a kill, so the last save does not run
- `crates/runner/Cargo.toml`: the runner already depends on `vuretro-library`
- `scripts/smoke.sh:24-29`: two headless runs, the battery must count on to 200
## Findings and decisions
- Fault confirmed by reading, with F2 to F8 beside it (ta, tech-design 1)
- `safe_file` of SEC-AUDIT-1.3 E1 becomes a public module of `library`; no new crate (ta, 3)
- Level 2, no ADR; five choices on recommendation (ta, 6 and 8)
- Same file name on two systems shares one save: new row proposed (ta, 9)
- S0 written: `docs/01-business-analysis/spec/game-saves.md`, REQ-SAVE-01 to 09, each criterion with its B test or "none" (ba)
- Q-01 to Q-05, Q-07 answered (ta, tech-design 11): S11 carry on decided by order, not by clock; S5 looked at in `launcher.rs` before the runner starts, so 05d is not taken; second copy `.srm.bak2`. Q-06 goes to the Domain expert
- F10: a runner error after 1.5 s is lost for every start error: new row proposed (ta, 9)
- Q-01: Stop does not write `.stateauto` (`session.rs` `finish`), so with carry on switched on an older state can replace a newer save at the next start (ba, reading)
- Q-02: `service.rs` `begin` shows a start error for 1.5 s only; the page ignores a later one (`onGameEvent` is used by `SaveSlots.svelte` alone) (ba, reading)
- Previews run with a scratch save folder (`launcher.rs:232`): they do not touch saves (ba)
- Revision 3 (ta): S12 Stop asks first (2b, ADR-016), S11 by kind of core, S13 (0xFF tail), S14 (`yabause`); Q-08: words now, code in E4 after option A
- Quitting vuretro leaves a console game open: no hook exists, and the runner ignores a closed output (ta, reading)
- `gl_menu.rs:82`: Cmd+Q in the game is a proper close; the Dock's Quit was not checked (ta)
## Commands and results
- Python stand-in, busy Mac: 128 KiB 8 ms, 16 MiB 25 ms median with sync (tech-design 4)
- `node scripts/docs-linkcheck.mjs`: no new problem. cargo, the app: not run
## Do not read again
- `service.rs`, `core/src/ports.rs`: not changed by this item (`watch` polls every 100 ms after Stop, so the limits fit in `Runner::poll`)
## R1 (Stop): built, waits for the Tester
- Plan and handoff: `docs/08-implementation/reports/engineer/2026-12-28-plan-DATA-SAFE-SAVES-1-R1.md`, `2026-12-28-handoff-data-safe-saves-1-stop.md`
- The runner listens in `crates/runner/src/close.rs`; both windows ask `close::wanted()`, the headless loop `close::requested()`. The limits are `LIMITS` in `launcher.rs`
- `Session::frames_run` counted only with rewind on; it now counts always. E3 can rely on it
- `launcher.rs` `reported_error` threw away every other report, so the play time of a core that crashes at unload was lost; they are kept now
- A core's print that is not text ended the reading of events; such a line is skipped now
- The made-up core has switches for tests: `VURETRO_TEST_UNLOAD_SAVE`, `_UNLOAD_MS`, `_LOAD_MS`, `_MARK` (E1 to E3 can use them). `crates/runner/tests/support` builds it
- The runner has no switch for its data folder: a test that starts it must set `HOME`, or it makes `config/` in the real one. `scripts/smoke.sh` does not set it
- Not tried on Windows: a thread that reads the input pipe can hold up the loading of a library there
- Build folder: `CARGO_TARGET_DIR=.claude/cargo-target/safe-saves` (absolute), never the shared `root`
## E1 (whole saves, two copies): built, not merged alone, waits for E2 and E3
- Plan: `docs/08-implementation/reports/engineer/2026-12-29-plan-DATA-SAFE-SAVES-1-E1.md`. Tests b50d8c5 (26 red), code ac7771b; 24 breaks of the code, all caught
- `runner/src/battery.rs`: `Battery::open` (before the core is loaded), `to_load`, `loaded(memory)`, `save(memory)`. `save` writes only a change; after an error the next call tries again. No clock in it: E2 adds the 2 s checks and the 30 s limit
- `Battery.start` holds the bytes of the start until their copy is made; `room == Some(0)` is a core without save memory at the start (`is_late`). E3 needs both for S14 and `has_save_memory`
- `library/src/saves.rs`: `read` and `unreadable` (the words of S5), for the launcher in E3. A link that leads nowhere counts as unreadable
- The runner already refuses to start with an unreadable save (E1 needed an answer to the error); the look in the launcher is E3
- A leftover temporary file goes once it is a day old: at a start, for a state at the next save of its slot
- Full disk in tests: `ulimit -f` in a process of its own, no disk is filled. Test core: `VURETRO_TEST_TRIMMED_SAVE`, `_SAVE_AT`; it counts frames in two bytes now
## E2 (when to save, a failed save, the backup): built, not merged alone
- Tests d1ff11a (13 red), code 589633b; 14 breaks, all caught
- `Session::autosave_sram` asks every 2 s (`SAVE_LOOK`), also while paused, never before the first frame; two looks are never closer together, also after sleep, so a write comes about 4 s after the change. `Battery::look(memory, now)` holds the rules: same at two looks, 30 s at the latest, 30 s after an error
- `ports::Autosave`: `Saved` (the file needs nothing) clears the title text, `Waiting` leaves it. A change taken back after a failure counts as `Saved`
- The text is put after the game's name in the title, before "paused" and the notices
- `safe_file::is_tmp`: the backup leaves out exactly our temporary files (ruling 3)
- Cost, release, load 12 on the Mac, 128 KiB: a look 5 us, a look at a change 35 us, a write 4 ms median, 14 ms p95 (09a: 16). `what_a_look_costs` in `battery.rs` measures it again
- `VURETRO_TEST_TRIMMED_SAVE` with `_SAVE_AT` gives a memory that rests: use it for E3's kills
## E2b (rulings of design 12): built, not merged alone
- Tests 18dad50 (10 red), code in the commit after it; 13 breaks, all caught
- `Core::sram`: 0 bytes with a pointer is an erased save, no pointer says nothing. `Battery.seen` is `None` until late memory (S15) is first written
- Test core: `VURETRO_TEST_SAVE_RAM_FROM`, `_UNTIL` (when it offers its memory), `_ERASE_AT`. For E3: `_FROM` with a frame never reached is a core without save memory
## E3 (carrying on, S5 in the launcher, S14): built; E1 to E3 wait for the Tester
- Tests 25d0f40 (17 red); 19 breaks, all caught. Handoff of E1 to E3: `docs/08-implementation/reports/engineer/2026-12-29-handoff-DATA-SAFE-SAVES-1.md`
- `Battery::save` sets the state aside right before it writes the save; `Session::begin`, `carry_on` and `set_state_aside` do the rest, after the first frame (10g). S14 copies at the end, before the core is unloaded
- `core::carries_on` holds the two cores that never carry on
## r1 of the Tester (FAIL by guide step G1): fixed, waits for r2
- Long names: `safe_file::part_for_tmp` cuts the temporary name at 218 bytes; writing and cleaning both use it. Copies are never cut: from 247 letters a save has none (handoff, section 6)
## Left to do
- S0b, S0c done (ba): spec revision 3, REQ-SAVE-10 (Stop) for R1; Q-06, Q-08 closed. Q-09: a second Stop does nothing (10e corrected, ba)
- V0 30 (test of R1; merge before PC-HANDOFF-1 run 2b starts on `launcher.rs`), then one sentence in the SAD (ta)
- E1 to E3 and C1 done (guide, TROUBLESHOOTING, DATA-DICTIONARY). V1 45. After option A: E4 30
- After the merge (ba): NFR-REL-02 in SRS, "Save RAM" in GLOSSARY and UC-05 still say "every 30 seconds and on exit"
