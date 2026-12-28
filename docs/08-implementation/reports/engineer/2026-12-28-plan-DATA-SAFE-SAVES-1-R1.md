---
id: SDP-DATA-SAFE-SAVES-1-R1
status: draft
date: 2026-12-28
author-role: engineer
sources: docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (S12, 2b, A1 to A11); docs/02-architecture/adr/ADR-016-close-request-to-the-runner.md; docs/01-business-analysis/spec/game-saves.md (REQ-SAVE-10)
links: docs/04-wbs/context/DATA-SAFE-SAVES-1.md
---
Role: engineer

# Implementation plan: DATA-SAFE-SAVES-1 R1, Stop closes the game properly   Branch: design/DATA-SAFE-SAVES-1

## 1. Scope
REQ-SAVE-10, rule S12, ADR-016. Nothing of E1 to E4. No screen changes.

## 2. Approach
- `core/src/protocol.rs`: `Request::Close`, its writer and its reader.
- `library/src/adapters/launcher.rs`: a console game gets a pipe; the first Stop writes the line; `poll` and `wait` keep the two limits. A program with no pipe is killed as before.
- `runner/src/close.rs` (new): a thread reads the lines and sets a flag; both windows and the headless loop look at it.
- `play/src/session.rs`: a session with no frame run says that it ended and writes nothing.
- `test-core`: switches for the tests (own save at unload, slow load, slow unload, a mark once it plays).
- No stored format, no dependency. The only contract change is the line of ADR-016.

## 3. Order and estimate
Tests with empty stubs, seen failing (15 min); code (10); checks, notes, handoff (15). 40 min without waiting for the loaded Mac. One run, no child agents.

## 4. Tests
New: A1 to A11, in `runner/tests/stop.rs` (real runner, made-up core, no window), `runner/src/close.rs` (real session, no window), `launcher.rs`, `session.rs`, `protocol.rs`, `core/tests/service.rs`. Existing: all tests of core, play, library, runner.

## 5. Risks
- The runner's data folder must not be the real one: the tests give it its own `HOME`, so they are for Mac and Ubuntu only.
- Windows: loading a library can wait while another thread reads a pipe on the standard input. The thread starts after the core is loaded; not tried on Windows.

## 6. Handoff conditions
fmt, clippy and tests of the changed crates and their dependents; the same tests on a clean extract of the head.
