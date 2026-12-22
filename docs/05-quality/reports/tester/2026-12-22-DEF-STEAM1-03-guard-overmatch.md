---
id: DEF-STEAM1-03
status: draft
date: 2026-12-22
author-role: tester
sources: tech design docs/03-design/STEAM-1/tech-design.md 4.2 "The guard" (revision 2026-12-22, D5, rule 4 and its examples); crates/library/src/adapters/steam/guard.rs at a42c53a
links: STEAM-1 slice 1; TEST-STEAM-1-S1-r1; test plan D5 / C2
---
Role: tester

# DEF-STEAM1-03 — The credential guard refuses the app's own `state.json` when the data folder sits under a folder pair `Steam/config`, `Steam/logs` or `Steam/userdata`
- Severity: minor (functional, unusual data-folder location)   Priority (PM): P3 (proposed)
- Commit: a42c53a   Environment: as DEF-STEAM1-01   Frequency: always for such a path
- Found in: r1, extra case `x_guard_overmatch_report`   Owner: Engineer   Status: new

## 1. Steps to reproduce
`guard::is_credential` on: `/x/Steam/config/data/native/steam/state.json`; `/x/Steam/logs/data/native/steam/prefix/system.reg`; `<root>/steamapps/common/Steam/config/a.ini` (a game installed in a folder named `Steam`).

## 2. Expected result
Tech design 4.2 rule 4 (revision D5): folders are refused only relative to the Steam install root; the examples name `/Users/x/Steam/logs/vuretro-data/native/steam/state.json` as allowed. Test plan C2: the guard must not over-match the data folder.

## 3. Actual result
All three are refused (`true`). With such a data folder `state.json` and `system.reg` are never read: the status stays `notSetUp`, every setup starts again, the Windows 10 check always fails (`installFailed`), and Open Steam is never offered. The default data folder (`~/Library/Application Support/dev.vuvn.vuretro`) is not affected; `<root>/steamapps/common/Game/config/a.ini` is correctly allowed.

## 4. Failing test / test to add
The "allowed" list of tech design section 10 (revision D5), including `<data>` = `/x/Steam/config/data` and `/x/Steam/logs/data`.

## 5. Notes on cause
The pair rule matches "`steam` then `config|userdata|logs`" anywhere in the path instead of relative to the Steam root.
