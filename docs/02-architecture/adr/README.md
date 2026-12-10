---
id: ADR-INDEX
status: approved
date: 2026-12-09
author-role: ta
sources: ADR-001, ADR-002; handbook v1.0 section 6.3
links: docs/06-governance/process.md
---
# Architecture decisions

| ADR | Decision | Proposal | Main reason | Conditions for changing our mind | Status |
|---|---|---|---|---|---|
| [001](ADR-001-date-added-field.md) | Store the date a game was added | option B (the user chose it) | Home can mark "New" and list "Recently added" | see the ADR, "Conditions for revisiting" | Accepted |
| [002](ADR-002-native-games-on-home.md) | Show native games on Home and give the UI their play time | option C (the user chose it) | Home goal: see what you played last and start it | see the ADR, "Conditions for revisiting" | Accepted |
| [003](ADR-003-torrent-engine.md) | Torrent engine for TOR-39: librqbit with `disable-upload` behind a port; zip and 7z readers kept with our own limit-counting loop; rar stays handed over as is | librqbit option A | Pure Rust, Apache-2.0, can refuse to send piece data by itself, lazy session means nothing runs while the feature is off | Upload counter not 0 in the local swarm test; engine unmaintained; build fails on a platform; user wants rar unpacked | Proposed |

The PM (acting for the TA only for this index) filled it from the two ADR headers; the TA keeps it current from now on.
