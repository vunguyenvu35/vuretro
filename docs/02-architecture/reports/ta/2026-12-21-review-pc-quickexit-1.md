---
id: TA-REVIEW-PC-QUICKEXIT-1-r1
status: final
date: 2026-12-21
author-role: ta
sources: git diff main...70639ca (branch defect/PC-QUICKEXIT-1-quick-exit-message, worktree .claude/worktrees/eng-quickexit); docs/08-implementation/reports/engineer/2026-12-21-plan-PC-QUICKEXIT-1.md and 2026-12-21-handoff-pc-quickexit-1.md (in the worktree); docs/03-design/PC-QUICKEXIT-1/tech-design.md; docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); CD-025; CD-026; ADR-007
---
Role: ta

# TA review: PC-QUICKEXIT-1 implementation vs tech design and ADR-007 (head 70639ca)

Conformance review only. This is not a PASS and not a merge decision (the Tester and the PM own those). Method: read of the diff and the files it touches; nothing built or run by me (the Engineer's check results are theirs, not re-run here).

## Verdict

**Conforms.** No required change for the Engineer. Two TA follow-ups after the merge (documents I own), and one optional note.

## Design points checked

| Point | Design / ADR | As built | Result |
|---|---|---|---|
| Check before `finish()` | TD 2: check and append before the slot is freed | `watch`: `let quick_exit = self.quick_exit(...)` then `self.finish(running)` | conforms |
| Strict threshold, 15 s | TD 8.3, D-1 = A: `run < 15 000 ms` | `QUICK_EXIT = Duration::from_secs(15)`; `is_quick = !stopped && run < threshold`; tests at 14 999 / 15 000 ms | conforms |
| Exit code from `code()` only | TD 6: never the `Display` text | `Runner::poll` fills `code: status.code()`; Unix test: `exit 9` -> `Some(9)`, killed -> `None`; `stopped` flag decides a stop, status is only written in the log line | conforms |
| Stop flag, incl. Stop at the moment of exit | TD 3 | set when the loop consumes `stop_requested`, OR-ed again after `wait()` | conforms |
| Run time | TD 3: from `Running.started` (after spawn) to the poll that saw the end | `started` taken after `spawn()` in `begin`; `ended` = `Instant::now()` at `Ok(Some)`; cleanup excluded | conforms |
| Only Windows games | TD 3: `program_dir` set only by `launch_pc` | `begin` sets `None`; only `launch_pc` sets it; service tests for console and native programs give `None` | conforms |
| Cause rules | TD 5: fixed list, ASCII case-insensitive, no recursion, dirs skipped, <= 4 096 entries, <= 4 names sorted; marker in last 2 MiB; onlineFix wins | as specified; no game file opened | conforms |
| Log line text | TD 5 | identical text for the three causes; "exit status" on Windows; starts on its own line | conforms (the leading newline when Wine's output did not end one is an improvement within the design) |
| Payload | ADR-007 / TD 4 | `Exited { quick_exit: Option<_> }` camelCase, no `skip_serializing_if`; fields `game, runSecs, cause, files, log, logShown`; cause `onlineFix/steamClient/unknown`; files empty unless onlineFix; no code, no log text; test pins the BBTAG JSON and `{"quickExit":null}` | conforms |
| `logShown` | `~` on macOS/Linux, unchanged on Windows or outside home | `shown_path` with `strip_prefix` (component-wise, so `/Users/m` does not match `/Users/me`) | conforms |
| Emitted once per game, after play time stored | INTERFACE-SPEC 2.5 rule 2 | single emit after `core.watch` returns (`finish` inside it) | conforms |
| No new dependency | TD 0, 12 | no `Cargo.toml` / `Cargo.lock` change; `vuretro-core` deps unchanged (serde, serde_json, controls, settings) | conforms |
| Layers | TD 1 | rules and I/O helpers in `core::quickexit`; `Exit.code` in the port; status read in the library adapter; IPC shape in `src-tauri`; wording only in the UI; `wine_installer.rs`, `windows_pc.rs`, runner, stored files untouched | conforms |
| Performance budget | TD 7: < 20 ms on Apple silicon, 0 during the run | measured 5.0 ms debug / 1.3 ms release (2 000 entries, 2 MiB log, one Mac); watch loop gains only locals | conforms (measured on one machine only) |
| Tests | TD 10 rows 1-12 | rows 1-12 present (quickexit unit, service tests, launch.rs payload and raw-line tests, launcher `#[cfg(unix)]`, UI tests) | conforms |

## Rulings on the Engineer's listed deviations

1. **Append error ignored silently (design said `log::warn!`).** Accepted. The design was wrong to name `log::warn!`: `vuretro-core` has no logging facility at all (no `log`, `tracing` or `eprintln!` in `crates/core/src`), and the append is a best-effort diagnostic whose failure must not change what the person sees (the card is still shown). There is no existing diagnostic path in core that fits a once-only, no-consumer error; routing it through `Event` or `Ended` would widen an internal contract for a value nobody reads. Adding a dependency is not justified for this. No change. I will correct the sentence in tech-design section 5 after the merge.
2. **`api.js` `onGameExited` uses a mock listener outside Tauri.** Accepted. Inside Tauri the call is unchanged (`on('game-exited', fn)`); outside Tauri `on` was a no-op, so the change only affects the mock, follows the existing `onPcArchiveProgress` pattern, and is what TD 12 and ADR-007 follow-up asked for ("`mock.js` can send it"). The design's "code unchanged" was too narrow; no contract changes.
3. **Unspecified choices.**
   - Poll error (`Err`) not checked as a quick exit: accepted. The end is not known to be "by itself" and there is no end time or code; a false negative here is the safe side, and the case is not reachable in normal runs.
   - `program_dir` falls back to the program's own folder when `cwd` is `None`: accepted. It mirrors `spawn_native`'s working folder. In practice every Windows spec sets `cwd` (`wine_installer::spec`, `windows_pc.rs`), so the fallback is defensive. Note (no change required): for a Wine spec `exe` is the Wine loader, so the fallback would list Wine's own folder and find nothing (cause `unknown`, harmless); and unlike `spawn_native` it does not filter an empty parent, which only makes `read_dir("")` fail into "no names" (also harmless).
   - A non-quick `game-exited` leaves a shown card in place: accepted. It follows the Designer's screen spec 2.2 (the card goes on X, Esc/B, a launch or a new quick exit), and a launch already clears it before any next `game-exited` can arrive, so a card cannot outlive the log it points to.
   - A non-numeric `runSecs` drops the run sentence: accepted. The backend always sends an integer (`u64`); this is a defensive UI choice that invents no text.
4. **INTERFACE-SPEC 2.4 "as built: `()`".** Agreed: I update the "as built" note of the `game-exited` row (and confirm 2.5 and ARCHITECTURE.md 5.2) after the PM merges; not edited now.

## Required changes for the Engineer

None.

## TA follow-ups after the merge (my documents)

- INTERFACE-SPEC 2.4: `game-exited` "as built" = `{ quickExit: null | {...} }` (ADR-007), the mock `#quickexit=` route in section 8.
- Tech design section 5: replace "logged with `log::warn!`" with "ignored (core has no logging); the message is still shown"; section 1: `api.js` gets a mock listener outside Tauri.
- ADR-007 "Validation": record the as-built results (JSON pinned by tests; raw-line test; 1.3 ms release on one Mac) once the Tester's PASS exists.

## Not verified

- I built and ran nothing; the check results are the Engineer's (one Mac, Apple M5 Pro).
- No Wine, no game: BBTAG by Play, modes B/C, and the real `native.log` content remain for the Tester or the stakeholder on a real machine.
- Linux and Windows branches (`logShown`, "exit status") are covered by `cfg` and unit tests only, not run on those OSes.
