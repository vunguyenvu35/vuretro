---
id: SDP-PC-QUICKEXIT-1
status: draft
date: 2026-12-21
author-role: engineer
sources: docs/01-business-analysis/spec/pc-quickexit.md (rev. 2); docs/03-design/PC-QUICKEXIT-1/tech-design.md (approved-for-build); docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md (Accepted); docs/03-design/PC-QUICKEXIT-1/screen-spec.md (approved-for-build); docs/02-architecture/INTERFACE-SPEC.md 2.4, 8
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); CD-025; CD-026
---
Role: engineer

# Implementation plan — PC-QUICKEXIT-1 a Windows game that closes right after it starts is explained   Branch: `defect/PC-QUICKEXIT-1-quick-exit-message`

## 1. Scope: requirements, rules, ADRs, screens
REQ-QEXIT-01..17 (spec rev. 2); tech design sections 1-7, 10, 12; ADR-007 option A (payload exactly as tech design section 4); screen spec sections 2-9 (strings QX1..QX8, D-5 = A). REQ-QEXIT-16: `docs/09-user-guide/TROUBLESHOOTING.md` entry. Out of scope: PC-HANDOFF-1, QEXIT-GRACE-1, HOME-SLOT-NOTICE-1, any `WINEDEBUG` change.

## 2. Approach: modules touched; API, stored format or IPC changes
- `crates/core/src/quickexit.rs` (new): `QUICK_EXIT` (15 s), `ONLINEFIX_NAMES`, `is_quick`, `list_names` (one `read_dir`, dirs skipped, non-UTF-8 skipped, at most 4 096 entries), `tail_has_marker` (last 2 MiB of `native.log`), `cause` (OnlineFix > Steam marker > unknown; files sorted, at most 4), `log_line`, `QuickExit`.
- `ports::Exit` gets `code: Option<i32>`; `Runner::poll` fills it from `ExitStatus::code()`; every constructor updated.
- `service.rs`: `Running.program_dir` (from `NativeSpec::cwd`, or the program's folder when `cwd` is `None`, the same folder `spawn_native` starts it in); `App::with_quick_exit_after`; `watch` returns `Ended { quick_exit }`, keeps a local `stopped`, takes `ended_at` at the poll that returned `Some`, runs the check and appends the line to `native.log` before `finish`. A poll error (`Err`) is not checked (not known to have ended by itself; the design is silent on it).
- `src-tauri/src/commands/launch.rs`: `Exited` payload (camelCase, `quickExit` always present), `logShown` with `~` for the home folder (not on Windows); `emit("game-exited", Exited)`.
- UI: `lib/quickExit.js` (pure: strings QX1..QX8, state helpers, Esc rule), `components/QuickExitCard.svelte` (screen spec 3-5), `App.svelte` listener reads `payload?.quickExit`, `store.svelte.js` (`app.quickExit`, cleared at the start of `play`, `playNative`, `runDemo`; closes `baseNotice`; Esc/B in `escapeBack`), `api.js` doc comment and, outside Tauri only, a mock listener (as `onPcArchiveProgress` does) so `mock.js` can send the payload (INTERFACE-SPEC 8); ui-shots scenarios `library:quick-exit`, `library:quick-exit-generic`, `library:quick-exit-steam`, `home:quick-exit`.
- IPC change: only the `game-exited` payload, accepted in ADR-007. No stored format, no dependency, no new command.

## 3. Order of work and estimate
1. Tests first (red), one commit: core unit + service tests, launcher test, launch.rs payload tests, UI lib/render/wiring tests, ui-shots lib test. About 0.5 day.
2. Core + library + shell code; then UI; then mock and ui-shots; docs (TROUBLESHOOTING). About 1 day.
3. Scoped checks, timing measurement, real screenshots, clean-extract check, handoff.

## 4. Tests: existing ones to run, new ones to write first (red)
Tech design section 10 rows 1-12 and spec tests 1-9: `quickexit.rs` unit (threshold 14 999 / 15 000 ms, status not a condition, fixture folders of empty files including case variants, sub-folder, `OnlineFix.url`, `OnlineFix64.dll`, `winmm.dll` + `dlllist.txt`, a directory named `OnlineFix.dll`, a missing folder; marker within / beyond the last 2 MiB; log-line text); `crates/core/tests/service.rs` (quick exit with OnlineFix and the line in `native.log`; `with_quick_exit_after(ZERO)`; Stop; code 9 by itself vs a stop; libretro and native: none; grace path unchanged); `launcher.rs` (`exit 9` -> `Some(9)`, killed -> `None`, Unix); `launch.rs` (payload JSON both shapes, `logShown`, no raw lines); UI (strings per cause, `runSecs` 0/1/n, X/Esc/B, removed on any launch, one card, no focus steal, `role=status`, Play not disabled). Existing: the tests of the changed crates and their direct dependents, src-tauri, the touched UI tests.

## 5. Risks, points needing a spike
- The real `Runner::stop` SIGKILL vs a game's code 9: covered by test 11 and the `stopped` flag.
- Window-listener order of Esc between `App.svelte` and `Home.svelte`: the card is closed inside `escapeBack` (one handler), Home's own Escape handler only acts while its search is open, which counts as an overlay.
- Timing budget (< 20 ms) measured once by an ignored test, not asserted.

## 6. Handoff conditions
Tests green; scoped checks of CD-006 green; `git status --porcelain` empty; scoped tests green on a clean `git archive` extract of the head; real screenshots under `docs/03-design/PC-QUICKEXIT-1/real/`; handoff report with head hash, checks, timing, not verified.
