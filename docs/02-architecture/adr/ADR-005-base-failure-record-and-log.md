---
id: ADR-005
status: accepted
date: 2026-12-15
author-role: ta
sources: docs/03-design/BASE-RETRY/tech-design.md (sections 3 to 5); docs/01-business-analysis/spec/base-runtimes-retry.md; CD-024
links: docs/03-design/BASE-RETRY/tech-design.md, ADR-006, docs/04-wbs/backlog.md (BASE-RETRY)
---
Role: ta

# ADR-005: A failed base-runtimes verb is recorded per verb in `ready`, logged per game, and retried by a command
- Status: Accepted (2026-12-15)
- Date: 2026-12-15   Proposed by (role): ta   Decided by: the stakeholder (vuvn), 2026-12-15, "duyệt"   Links: tech-design BASE-RETRY

## Context (problem, forces, constraints)
A base verb (`corefonts`, `vcrun2015`) that fails leaves no mark, so it runs at every launch and its output is lost. The user chose to record failures, keep the output per game, and allow one retry by hand and one automatic try per engine change (CD-024). That adds a mark kind to the stored `ready` file, a log file, a command and a status query on the UI/backend boundary, and a cache folder choice.

## Options (each: pros, cons, cost)
| Option | Pros | Cons | Cost |
|---|---|---|---|
| A. One mark per failed verb `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>`, success mark unchanged; tolerant reader; no version field (recommended) | A verb is judged alone; the cause and the engine are in the line; old files and old apps keep working; success tests unchanged | Colon-separated fields in a line format | Low |
| B. One mark `base-tried` for both verbs | One line | Cannot keep one verb's success apart from the other's failure, nor retry one verb, nor tell the cause | Low, but fails REQ-BASE-01 and 03 |
| C. A separate JSON file `base.json` with a version field | Versioned, room to grow | A second file to keep in step with `ready`; a migration for a very small gain | Medium |
Cache place: (1) `W_CACHE` set to an app folder (recommended: known, inside the app's folders, so the retry can clear exactly one verb); (2) leave winetricks's default (the place differs between runs: seen as `~/.cache/winetricks` on the dev Mac while the script's Mac default is `~/Library/Caches/winetricks`).

## Decision (one sentence)
Option A with the app-folder cache: per-verb failure marks in `ready`, `native/pc/<game>/winetricks.out` capped at 256 KiB, `retry_pc_base` and `pc_base_status` on the PC port and the Tauri commands, the `pc-prepared` payload `{ baseStep }` and a fixed `pc-preparing` line for a retry, `W_CACHE` set to `native/wine/winetricks-cache`.

Ruling 2026-12-15 (Engineer's report): the engine key hashes the wine path and its modification time only (no engine id); the automatic try runs where the base step already runs at launch (games with a profile), not for every folder game; the manual retry works for any game; the skip line on `pc-preparing` is fixed text with no verb or reason. See tech-design section 14.

Added 2026-12-15 (Designer's request): `pc-prepared` carries `{ baseStep: bool }` and the line `Trying the Windows components again` marks a retry; both are additive (a listener that ignores the payload works).

## Consequences (good, bad, follow-up work, remaining risks)
Good: nothing re-runs for minutes at every launch; the cause is readable; no change to files that exist. Bad: a game already set up downloads the two verbs again if they run again. Follow-up: Designer's words and menu item; guide text. Risk: a length-based "changed" test in `apply_profile` would lose a repeated failure (the design says to compare content).

## Validation (spike, test, measurement) and results if run
None run. Tests are listed in the tech design, section 10.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
Read from code and from the pinned winetricks script; nothing was compiled or run. The real cache place on a user's Mac and the 900 s limit are to be checked on the real game.

## Conditions for revisiting
More than one more mark kind with fields (then a versioned file, option C); a need for the log in the UI (then a size and access review); an app update that must re-run verbs.
