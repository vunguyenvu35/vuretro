---
id: ADR-007
status: accepted
date: 2026-12-21
author-role: ta
sources: docs/01-business-analysis/spec/pc-quickexit.md (approved 2026-12-21); docs/03-design/PC-QUICKEXIT-1/tech-design.md; docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md; src-tauri/src/commands/launch.rs; ui/src/App.svelte; crates/core/src/ports.rs, service.rs; docs/02-architecture/INTERFACE-SPEC.md 2.4; ADR-005 (additive pc-prepared payload)
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); CD-025; docs/02-architecture/INTERFACE-SPEC.md 2.4 (updated on acceptance); docs/02-architecture/ARCHITECTURE.md 5.2 (updated on acceptance)
---
Role: ta

# ADR-007: `game-exited` carries the quick-exit result of a Windows game
- Status: Accepted (2026-12-21)
- Date: 2026-12-21   Proposed by (role): ta   Decided by: the stakeholder (vuvn), 2026-12-21, in his own words "theo khuyến nghị, duyệt hết" (relayed by the PM), accepting option A as recommended, together with the tech design's D-1 = A (T = 15 s, strict) and D-2 = A (keep `WINEDEBUG=-all`; the debug-channel spike becomes a separate New backlog item)   Links: tech-design PC-QUICKEXIT-1 section 4

## Context (problem, forces, constraints)
A Windows game that ends by itself within seconds (BlazBlue Cross Tag Battle, OnlineFix release, about 4 s) must be explained on the page (SPEC-PC-QUICKEXIT). Today `App::watch` drops the exit value and the run time, and `game-exited` carries `()` (INTERFACE-SPEC 2.4), so the page cannot know. Constraints: `game-exited` is sent exactly once per started game and lifts the play lock (REQ-LOCK-06); listeners that ignore the payload must keep working (REQ-QEXIT-15); the page must never receive raw tool output (REQ-QEXIT-10); nothing is stored. Internally, `ports::Exit` has no exit code (only `success` and a text), and the only safe way to tell a game's code 9 from the app's SIGKILL is `ExitStatus::code()`.

## Options (each: pros, cons, cost)
- **A. Extend the `game-exited` payload** to `{ quickExit: null | { game, runSecs, cause, files, log, logShown } }`, sent by every watcher. Pros: one event, the existing ordering and once-only rule unchanged; the current listener (`() => ...`) ignores it; same pattern as ADR-005 (`pc-prepared` -> `{ baseStep }`). Cons: every exit sends a (tiny) object; the event's meaning grows. Cost: one payload struct in `launch.rs`, one listener change in `App.svelte`.
- **B. New event `game-quick-exit`** sent just before `game-exited`. Pros: `game-exited` untouched. Cons: two events to order and correlate (the page must not lift the lock and clear `playing` before reading the second); one more event name in the contract. Cost: similar code, more contract.
- **C. Query command `last_exit()`** that the page calls on `game-exited`. Pros: no event change. Cons: state kept in `App` for a value used once; a round trip; a race if another game starts first. Cost: a command, state, a reset rule.

Internal changes common to all options (not IPC): `ports::Exit` gets `code: Option<i32>` (from `ExitStatus::code()`, `None` for a signal); `App::watch` returns `Ended { quick_exit: Option<QuickExit> }`; `Running` keeps the program folder of a Windows game.

## Decision (one sentence)
Option A, with the payload exactly as in tech-design PC-QUICKEXIT-1 section 4 (key always present, `null` when not a quick exit; no exit code or log text in the payload).

## Consequences (good, bad, follow-up work, remaining risks)
- Good: the page gets what it needs in the event it already handles; no stored data; libretro, native and demo games send `{ quickExit: null }` and behave as today.
- Bad: `Exit` struct change breaks every constructor at compile time (2 in `crates/library`, 5 in `crates/core/tests`), fixed in the same change.
- Follow-up: done by the TA on acceptance (2026-12-21): INTERFACE-SPEC 2.4 (`game-exited` row: payload) and 2.5, ARCHITECTURE.md 5.2 (Windows launch paragraph) and section 9. Done in the build (8cb013c): `api.js` documents the shape, `ui/src/lib/mock.js` and the ui-shots scenarios send it (`#quickexit=...`); INTERFACE-SPEC 2.4 marked as built and section 8 lists the mock route (TA, after the merge).
- Risks: a future listener that assumed `null` and tested it would now get an object (none exists today, read).

## Validation (spike, test, measurement) and results if run
As built (PC-QUICKEXIT-1, branch head 90dee83, merged to `main` in 8cb013c on 2026-12-21; Tester PASS r2, `docs/05-quality/reports/tester/2026-12-21-test-pc-quickexit-1.md`; TA conformance review: conforms, `docs/02-architecture/reports/ta/2026-12-21-review-pc-quickexit-1.md`).

Environment: macOS (Apple silicon), one machine; headless Chrome for the page; no Tauri window, no Wine, no game.

| Item | Result |
|---|---|
| JSON of both shapes pinned (`{"quickExit":null}` and the BBTAG case), each `cause` name, `files` empty for non-OnlineFix causes (`src-tauri` `commands::launch::tests`, 5 tests) | pass (src-tauri `cargo test`: 12 passed, 0 failed; r1 on 70639ca) |
| No raw log line and no exit code in the payload (`no_raw_line_of_the_log_reaches_the_page`) | pass |
| Rules and watcher: threshold 15 s strict, a stop is never quick, `code()` vs SIGKILL, cause detection (16 `quickexit::tests`, 7 service tests, the launcher exit-code test) | pass (`cargo test` of core, library, play, runner: 883 passed, 0 failed, 15 ignored; clippy `-D warnings` clean on both workspaces; r1) |
| UI renders the card from each shape and nothing from `null`, a missing payload or `{quickExit:null}` (`quickExit.test.js`, `QuickExitCard.render.test.js`) and the mock routes `#quickexit=...` in ui-shots | pass (`node --test` on the covering files: 238 passed in r1; r2: 129 + 64 passed, 0 failed; ui-shots of the 11 quick-exit scenarios at 3 sizes 33/33 ok, plus 6/6 at narrow widths; `npm run build` clean) |
| Rust, `src-tauri` and `ui/src/lib` untouched between r1 and r2 (`git diff --stat 70639ca..90dee83`) | confirmed by the Tester; Rust checks not re-run in r2 for that reason |

Conclusion: the payload contract of option A is built as decided and pinned by tests on both sides of the IPC; the only deviation, no `log::warn!` on a failed log append because `vuretro-core` has no logging dependency, has no effect on the contract.

Remaining work: the manual check below; SHOTS-UPDTOAST-1 (a failing `home:update-toast` screenshot check, logged in the backlog) is unrelated to this contract.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
At proposal nothing was built or run; the page listener count (one, `App.svelte`) was from reading `ui/src` at 077a178. After the build (8cb013c): the event was never observed in a running Tauri window, no Wine process and no Windows game was launched, and everything ran on one Mac (Apple silicon) only; the payload was checked by serialisation tests and the page by the mock route, not by a real `game-exited`. Windows and Linux behaviour of `logShown` (no `~` on Windows) is from the code and its unit test, not from a run on those systems. Manual check still needed: a Windows game that quits by itself within 15 s (BBTAG or another one) launched by Play on the stakeholder's Mac shows the card; PC-QUICKEXIT-1 is not done until then.

## Conditions for revisiting
A second consumer of exit details (for example native or libretro quick exits, or exit reasons stored in the library); a need to persist exit results; Tauri adding typed event bindings that make a payload change breaking.
