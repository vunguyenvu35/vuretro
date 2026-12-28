---
id: SDP-DATA-SAFE-SAVES-1-E1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (S1, S3 to S8, S13; run E1); docs/01-business-analysis/spec/game-saves.md (REQ-SAVE-01 to 06)
links: docs/04-wbs/context/DATA-SAFE-SAVES-1.md
---
Role: engineer

# Implementation plan: DATA-SAFE-SAVES-1 E1, a save is whole, with two earlier copies   Branch: design/DATA-SAFE-SAVES-1

## 1. Scope
S1, S3, S4, S6, S7, S8, S13, and of S5 only the runner's own look. No ADR, no screen. When to save is E2; carrying on, S14 and the look in the launcher are E3. Not merged alone.

## 2. Approach
- `library/src/safe_file.rs`: moved out of `adapters`, public, otherwise unchanged.
- `library/src/saves.rs` (new, not in the design's table): reading a save and the words of S5, because the launcher (E3) and the runner need the same ones.
- `runner/src/battery.rs` (new): `Battery`, bytes in and out, no core and no clock yet.
- `runner/src/core.rs`, `main.rs`: the save is read before the core is loaded; memory goes through `Battery`. `files.rs`: states through `safe_file`.
- `test-core`: save memory that shrinks (D6), and a counter of two bytes, so a session of 256 frames is a change too.
- No new dependency; formats unchanged.

## 3. Order and estimate
Red tests on a skeleton that does what today's code does (15 min); code (10); breaking it on purpose, clean extract, notes (15). 40 min, one run, no child agents.

## 4. Tests
B1, B2, B5 to B11, B19 to B22, B26 in `battery.rs`, `files.rs` and `runner/tests/saves.rs` (real runner, made-up core). A disk that fills up is a real write stopped by `ulimit -f`, so no disk is filled. A process kills itself between any two things it does to the disk. Existing: the tests of R1.

## 5. Risks
- The runner tests must never see the real data folder: each has a `HOME` of its own.
- A core that reports 0 bytes for an erased save against S7, where a file of 0 bytes loads the copy.

## 6. Handoff conditions
fmt, clippy and tests of the changed crates and their dependents on a clean extract.
