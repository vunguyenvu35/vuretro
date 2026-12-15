---
id: DEF-DOC16R3-02
status: draft
date: 2026-12-15
author-role: tester
sources: docs/09-user-guide/TROUBLESHOOTING.md, Makefile, docs/08-implementation/DEVELOPMENT.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r3.md
---
Role: tester

# DEF-DOC16R3-02: TROUBLESHOOTING.md points users with a game problem to RUST_LOG=debug make demo, which runs the fake test core
- Severity: trivial   Priority (PM): to set
- Commit: HEAD c478bd9 plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r3 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read TROUBLESHOOTING.md lines 40 and 104 (and 57). Read Makefile lines 85-87 (`demo` runs the runner alone with the fake test core and a dummy ROM made by `echo test`) and DEVELOPMENT.md "Debugging" (`RUST_LOG=debug make demo`).
## 2. Expected result
A bug-report checklist and a log hint tell the reader how to collect information about the problem game. The command named does what the guide for developers says, and the text says what it cannot do.
## 3. Actual result
The command now equals DEVELOPMENT.md (round-2 point fixed) and the button label "Swap player 1 and 2" is right (Controls.svelte:285). But `make demo` plays the fake core with a dummy ROM, so its output says nothing about the reader game; line 104 asks for it in an issue ("for developers: the output of RUST_LOG=debug make demo") and line 40 gives it as the example for "more detail". Nothing in the text says that. The runner reads RUST_LOG (crates/runner/src/main.rs:121) and the launcher does not clear the environment, so starting the app from a terminal with RUST_LOG set would probably reach the runner, but that was not run. Suggest: say that `make demo` only checks the runner with a fake core, and for a real game start the app from a terminal with RUST_LOG set (after trying it).
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
