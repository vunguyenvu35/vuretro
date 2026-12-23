---
id: ADR-001
status: accepted
date: 2026-12-23
author-role: ta
sources: docs/01-business-analysis/spec/ui-09-home.md (R79); docs/03-design/UI-09/tech-design.md (section 3, point 1); decision of the user 2026-12-08 (option B); built in 5a2ac84 (2026-12-08: `GameMeta.added_at`, `GameView.added_at` in crates/core/src/model.rs, written at import in service.rs, tests in crates/core/tests/service.rs), checked on main at 82836a3 on 2026-12-23; front matter added 2026-12-23 (DOCREF-SAD-1, D-15), the decision text is unchanged
links: docs/02-architecture/adr/README.md; docs/02-architecture/ARCHITECTURE.md section 9; UI-09
---
Role: ta

# ADR-001: Store the date a game was added, so Home can mark "New" and list "Recently added"
- Status: Accepted (2026-12-08); built, 5a2ac84 (2026-12-08)
- Date: 2026-12-08   Proposed by (role): ta   Decided by: the user 2026-12-08: option B   Links: docs/01-business-analysis/spec/ui-09-home.md (R79), docs/03-design/UI-09/tech-design.md (section 3, point 1), crates/core/src/model.rs:80-98, crates/library/src/adapters/store.rs:45-50

## Context (problem, forces, constraints)
The user accepted proposal P5 (CD-001 follow-up, 2026-12-08): games added in the last 7 days carry a "New" marker and an optional "Recently added" tab. The code does not store when a game was added: `GameMeta` holds `last_played, play_secs, favorite, name, tags, core, custom_name`; `GameView` and `GameEntry` have no date; importing copies a file and writes nothing to the meta (`service.rs:1278-1331`). `library.json` is a flat map of path to `GameMeta` with no version number, read and written by `read_json` and `write_json` (`store.rs:45-50`); `GameMeta` has no `deny_unknown_fields`, so an additive field with `#[serde(default)]` loads from old files and is ignored by an older app. The spec (R79) allows dropping the marker and tab if the date is too costly, and the "Continue" label does not depend on it. Home can feature-detect the field, so Home does not have to wait for this decision.

## Options (each: pros, cons, cost)
| Option | What | Pros | Cons | Cost |
|---|---|---|---|---|
| A | Do not store it; drop the "New" marker and the "Recently added" tab | no data change; Home v1 is smaller | the user's accepted P5 is only half delivered ("Continue" only) | 0 |
| B | New `added_at: u64` (unix seconds, 0 = unknown) in `GameMeta`, written when a game is imported (ROM or folder import, patched copy, Windows game installed), exposed as `GameView.added_at` | exact, cheap, additive, backward and forward compatible; Home feature-detects it | games imported before the change have no date and are never "New"; games read in place from a linked folder have no import event and are never "New" (stated limitation, not a bug) | about 1 day: core field, writes at the import paths in `service.rs`, `game_views`, tests with the in-memory `Store` fake in `crates/core/tests/service.rs` (field written; an old `library.json` without it still loads), `mock.js` |
| C | Read the file's modified time during the scan and expose it | no stored data | `GameEntry` and `GameView` still change; a copied file may keep its original, years-old time (per OS, not verified); it is not a date added | about 0.5 day, unreliable result |
| B2 | B plus "first seen" dating for linked-folder games | linked games also get a date | the first launch after upgrading would mark the whole linked library as "New" unless a one-time baseline marker is also stored (a second new stored value); more states to test | about 2 days |

## Decision (one sentence)
Decided by the user 2026-12-08 (option B): `added_at` in `GameMeta`, written at import, exposed on `GameView`, additive; delivered as its own small item (level 1) so that Home v1 does not wait for it; until the field exists Home hides the marker and the tab.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: "New" and "Recently added" become true statements; no migration; a backup made by the new app restores in an older app (unknown field ignored).
- Bad: a small, permanent field in `library.json`; the limitation for linked-folder games has to be explained in the help text.
- Follow-up: the Engineer's item, tests with fakes, `docs/09-user-guide/USAGE.md` sentence on what "New" means, `mock.js` data with `added_at`.
- Risk: pre-existing libraries show no "New" at first; acceptable and honest.

## Validation (spike, test, measurement) and results if run
Core unit tests with the `Store` fake: import writes `added_at` once (a repeat import of the same file does not change it); loading a `library.json` without the field gives 0; `game_views` copies it. UI: `homeShelf` test with and without `added_at`. Not run yet.

## Conditions for revisiting
If linked folders become the main way to add games (then B2 or a rescan-based date is needed); if the user drops P5 (then this ADR is Deprecated and option A stands).
