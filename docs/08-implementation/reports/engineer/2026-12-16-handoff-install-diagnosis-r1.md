Role: engineer

---
id: HANDOFF-INSTALL-DIAG-r1
status: draft
date: 2026-12-16
author-role: engineer
---

# Handoff: PC install failure of "DRAGON BALL Sparking ZERO by Igruha" (level 1)

Branch `eng-install-diag` (worktree `.claude/worktrees/eng-install-diag`). Not declared done; the Tester decides.

## What changed
1. A failed PC install now keeps its log: `<data>/logs/install-<id>-<unix-time>.log` = error, every progress line the person saw, tail of `wine-command.log`, tail of new `wine-installer.log`. The progress shows "The log of this failure is in <path>". The returned error text is unchanged (other code matches on it, see the failing test I hit on the first try).
2. Wine now runs installers with `WINEDEBUG=err+all` (was `-all`, so the log was empty). The interactive window (explorer /desktop) had no log at all; its stdout/stderr now go to `<root>/wine-installer.log`.
3. Fixed limit replaced by a progress limit for the silent installer run: ended only after 600 s with no change in the game's `drive_c` (files/bytes), or after 6 h in all (`run_bounded_watching`). `wait_for_wine` total limit 1200 s raised to 6 h (its quiet rules are unchanged).
4. `Paths::logs_dir()` added (core; the `logs` folder already existed).

## Hypothesis (not proven; evidence from code)
The language dialog only exists in the interactive path. In `install_into` the silent attempt (`/VERYSILENT ...`) runs first; the window opens only when it "left nothing" (`!has_game`). So the silent attempt already failed or was cut before the dialog showed. Candidates, in order:
- A. Silent run was ended at 600 s (fixed `WINE_COMMAND_LIMIT`) or the wait at 1200 s while FreeArc (26 GB) was unpacking: a repack of this size cannot finish in 10-20 min under Wine. This is fixed by item 3 and is a defect by itself, but I cannot say it is the cause here.
- B. ISDone/unarc.dll (32-bit) fails under Wine (error shown by the installer after "English"), e.g. needs a Windows version/DLL, or not enough RAM/disk (the install root needs ~26 GB+ free). Only the new log can show this (`err:` lines of Wine, the installer's own message is in the window).
- C. Interactive window closes, then `wait_for_wine` quiet rule (15 s quiet with a game there) ends a slow unpack early. Unproven.
Wine behaviour not checked here (no setup.exe run, per instruction).

## Steps for the stakeholder (needs the new build)
1. Build/run this branch (`cargo tauri dev` in the worktree) and install the game again from the same folder.
2. When the window opens, choose English, and read the exact message the installer shows (note or screenshot it).
3. After the failure, send the newest file in the data folder `logs/` named `install-*.log` (macOS: `~/Library/Application Support/<app>/logs/`, same place as `runner.log`). Also free disk space at the time.

## Checks (scoped, CD-006)
- `cargo fmt --all --check`: run, ok.
- `cargo clippy -p vuretro-library -p vuretro-core -p vuretro-runner -p vuretro-play --all-targets -- -D warnings`: run, ok.
- `cargo test -p vuretro-library -p vuretro-core`: run, all pass (library 496 passed, 13 ignored as before).
- Tests added first (commit "Tests first"): 3 for the progress limit, 1 for the log file, 1 end-to-end (failed install keeps log, error unchanged).
- Skipped: `src-tauri` build/tests (only a new method in core; no API used there); UI (not touched); real Wine / real installer (not run).
- PRO-34: head hash and clean `git archive` result are in the message that delivered this report.

## Not verified / gaps
- Root cause is unknown; no real install was run.
- `err+all` output may be large on a long install (tail capped at 200 KB per file in the saved log; the file in `root` is deleted with the root).
- The 6 h hard cap is my choice; stakeholder/TA may want another value.
- Error text shown in the UI does not yet contain the log path (kept unchanged on purpose); a UI line would need a design decision.

## For the PM (backlog; not my file)
- New, defect: failed installs left no log (fixed here, needs Tester).
- New, defect: fixed 600 s / 1200 s limits could end long installers (FreeArc repacks) (fixed here).
- New, open: the silent attempt for Inno repacks with FreeArc data may be pointless/destructive when it is cut mid-way; consider deciding silent vs interactive per installer once the log shows the cause.
