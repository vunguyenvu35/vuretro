---
id: ADR-014
status: proposed
date: 2026-12-29
author-role: ta
sources: docs/03-design/SEC-AUDIT-1.3/tech-design.md (sections 4 and 14); docs/01-business-analysis/spec/data-files.md (REQ-DATA-16 to 18, 20); code of main at 8640b5d, read only (store.rs, main.rs, state.rs, service.rs, api.js)
links: SEC-AUDIT-1.3; SEC-AUDIT-1.2; ADR-013
---
Role: ta

# ADR-014: One status tells the page about damaged files and changes that are not saved
- Status: Proposed
- Date: 2026-12-29   Proposed by (role): ta   Decided by: open; the user, in the final review   Links: [design](../../03-design/SEC-AUDIT-1.3/tech-design.md), section 14

## Context (problem, forces, constraints)
Since step 1, vuretro knows when `library.json` or `settings.json` is damaged, cannot be opened, or was not saved. Only `logs/data.log` says so. The person must see it. The damage is found while the app is built, before there is a page; a save fails later, at any time. The two saves of the port `Store` return nothing. The app and the page get a new contract, so it needs an ADR.

## Options (each: pros, cons, cost)

| Option | Pros | Cons | Cost |
|---|---|---|---|
| **A. One status: command `data_notices` and event `data-notice`, both with the whole state** (recommended) | nothing found before the page is lost; the same shape twice; additive; `ports.rs` and `service.rs` stay | one more command and event | about 2 runs, page apart |
| B. Fields in the answer of `get_overview` | no new command | the page learns of a failed save only when it asks again; mixes two things | about 1.5 runs, but the notice can come late |
| C. `Store::save_*` returns an error, passed on by each command | usual Rust style | about 25 call sites and several commands change; says nothing about the start; the same failure is told many times | about 4 runs |
| D. Only the log | nothing to do | does not meet REQ-DATA-16 to 18; changes are lost without a word | none |

## Decision (one sentence)
Proposed: option A, with a growing `seq` so that the page can drop an answer that comes after a newer event, as ADR-013 does.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: rules and causes are decided in one place and tested without a page. Nothing new is stored for it, no dependency, no change of permissions.
- Good: a page that ignores it works as before; taking it back removes the command, the event and the card.
- Bad: after a failed save, the values wait in memory a second time until a save works.
- The status holds the full path of the damaged copy, for "Show folder". It goes to vuretro's own page only, never to the log.
- Follow-up with the merge: INTERFACE-SPEC, the SAD, DATA-DICTIONARY.
- Not part of this decision: the empty file `.link-unsaved` (design 14.2). It is a mark like `kept`, not a versioned format.

## Validation (spike, test, measurement) and results if run
Tests are named in the design, section 14.6. Nothing was run for this ADR.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
Written from reading the code. That closing by the menu, by the window and by an update all reach the last try is to be checked in the real app (V2).

The built contract was read against this ADR on 2026-12-29 (C2, 3d42bfeb): it agrees; `id` is a number and there is one listener (design 14.4). An update on Windows does not reach the last try yet (design 14.10).

## Conditions for revisiting
A third data file needs notices; other parts of the app need notices that wait for the page (then one general channel); the saves of the port must return an error for another reason.
