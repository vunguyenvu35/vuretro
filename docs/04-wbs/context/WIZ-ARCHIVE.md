---
id: CONTEXT-WIZ-ARCHIVE
status: draft
date: 2026-12-29
author-role: ta
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (sections 11a to 11f); branch wiz-archive-step3b (48137f1e)
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE, WIZ-ARCHIVE-5B3B)
---
Context note of WIZ-ARCHIVE (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## State (2026-12-29, main at 8640b5d2)
- Merged: steps 0, 1, 1b, 3a, 4a, 4a-fix, 5a; the archive formats are on. Left: 3b, 4b, 2, 5b.
- **3b is built, not merged:** branch `wiz-archive-step3b`, only on this Mac. Never move, push or delete it. Three FAILs; the open one is DEF-WIZA3B-04 (the `sh` of a test dies with SIGILL, 6 of about 260 runs).

## Facts for 3b
- Conflicts with main: `src-tauri/src/main.rs`, `crates/library/src/adapters/native_installer.rs`; the rest merges by itself (`git merge-tree`).
- Cmd+Q sends `terminate:` (muda), and tao answers with `RunEvent::Exit` only: `ExitRequested` never comes. The red button and `app.exit` do reach it. By reading.
- `restart()` marks "restart on exit" before `ExitRequested` and never returns (tauri `app.rs`).
- The toolchain is x86_64 on an arm64 Mac; the target `aarch64-apple-darwin` is installed too.
- Quitting leaves a console game open (DATA-SAFE-SAVES-1, choice 7).

## Decisions
- Order at quitting, conflicts, the repeat of the flaky test, slices 3b-A to 3b-C: design, section 11f.
