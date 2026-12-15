---
id: SDP-BASE-RETRY
status: draft
date: 2026-12-15
author-role: engineer
sources: docs/01-business-analysis/spec/base-runtimes-retry.md; docs/06-governance/decisions/CD-024.md; docs/03-design/BASE-RETRY/screen-spec.md (Designer, draft); docs/03-design/BASE-RETRY/tech-design.md (TA, draft, with the update of 2026-12-15); ADR-005 and ADR-006 (Proposed)
links: BASE-RETRY, BASE-CABEXTRACT (backlog); crates/library/src/adapters/wine_installer.rs
---
Role: engineer

# Implementation plan — BASE-RETRY a failed base verb is recorded, logged and retryable   Branch: defect/BASE-RETRY-failed-base-verb

## 1. Scope: requirements, rules, ADRs, screens
- In (BASE-RETRY): REQ-BASE-01 record, 02 per-game log, 03 retry by hand and one automatic try per engine change, 04 the lines the page needs, 05 old `ready` files and recipe verbs unchanged, 06 who gets the base set unchanged.
- In (BASE-CABEXTRACT, logic only): `adapters/cabextract.rs` with a fake fetch; the real URL and SHA-256 are not known, so the pin constant is `None` and the step answers "unsupported" (verbs run as before).
- ADRs: ADR-005 and ADR-006 are Proposed by the TA; code may be written, merge waits for the stakeholder.
- Screens: the Designer's screen-spec (draft). UI (menu item, notice, footnotes, `stepText`) is not in this round; the Tauri commands and the event payload are.

## 2. Approach (the TA's design)
- Mark `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>`; engine key = first 12 hex of SHA-256 over the Wine path and its mtime (the engine id is part of the path; not hashed separately); the app version is stored, never compared. Tolerant reader: damaged line = failure with an empty key = never retried.
- `pending_base_verbs(recipe, marks, key)`: success mark skips; a failure mark with the same or an empty key skips; another key makes it pending once.
- `apply_winetricks` returns `BaseOutcome { failed, changed }`; `apply_profile` compares the marks, not their count; the other call sites (first set-up, `refresh`) already write `ready` after it.
- `runtimes_failed` (install_from_job) = `base_not_done` (no success mark), not `pending`.
- New bounded logged runner `run_winetricks` (file not pipe, 900 s per verb, `wineserver -k` of that prefix only on timeout, no pkill); the shared `run()` and `winetricks_command` are not changed (an existing test pins Wine's bin first on that command; the app's PATH with the tools folder first is built over it).
- Log `native/pc/<game>/winetricks.out`: 256 KiB cap, run cap 16+112 KiB, `~` and `<data>` redaction, 0600.
- `W_CACHE` = `native/wine/winetricks-cache`. Retry = `retry_base` (stop the prefix's server, clear that verb's cache folder, drop its marks, run it now); `base_status`.
- Lines: `LINE_BASE_STEP`, `LINE_BASE_AGAIN` (once, only when a verb to run has an older failure mark; also at the start of a retry), `LINE_BASE_SKIPPED`. `pc-prepared` carries `{baseStep}`.
- Port: `retry_pc_base`, `pc_base_status` (default bodies); service `retry_pc_base` answers `PC_BUSY` with no log line while a game plays or the game is being set up.

## 3. Order of work
Marks and rule; runner, log, cache, PATH; cabextract; retry and status; port, service, Tauri commands, payload; tests with each. UI after the Designer's and the TA's confirmation.

## 4. Tests
Red tests of commit 0af1648 (mark helpers moved to the TA's format; `failed_in` helper; the fake tool prints its verb as `$2`), plus the TA's list (section 10): record, old files, damaged marks, engine key, engine change once, version never compared, log shape, cap and whole-run dropping, redaction, PATH order and `W_CACHE`, timeout, tool refused / download / unsupported, retry (one verb, server of that prefix, other cache kept, failure again recorded, a name outside the base set), `runtimes_failed` rule, lines (no "again" on a first run, nothing said when nothing pending), service busy answer, `launch.rs` helpers.

## 5. Risks and open points
See the report. In short: a game with no profile never reaches the base step after its first set-up (so the automatic try only reaches games with a profile or an older recipe revision); real pins; the 900 s limit and the cache place on a real Mac.

## 5b. UI part and the TA's ruling (section 14)
- `LINE_BASE_SKIPPED` = `Skipping the Windows components` (fixed, once per pass; verb and reason only in `winetricks.out`). The card maps it to row 7 "Getting things ready" (tested).
- A recipe verb whose cabextract step failed is still run; the reason is written to the log file.
- UI: `lib/baseRetry.js` (reason mapping and priority, when the status is read, texts), `stepText` rows, the menu item (`gameMenu.js` `retryItem` / `insertRetryItem`, hidden without a recorded failure, disabled while a setup or a game runs), the notice as a variant of `.banner.prep` in `DownloadBanner.svelte`, store flags (`cardShown`, `retrying`, `baseNotice`, `baseFailed`, `preparingPath`), api entries. Tests: `ui/src/lib/baseRetry.test.js`; `launchcard.test.js` footnote line updated for the removed sentence.

## 6. Handoff conditions
Clean worktree, scoped tests (`vuretro-library`, `vuretro-core`, src-tauri check) on a `git archive` extract of the head, fmt and clippy `-D warnings` clean; the report states head hash and results.
