---
id: scoped-checks-and-honest-reports
role: tester
status: active
date: 2026-12-11
sources: docs/06-governance/process.md "Which checks to run" (PRO-25, PRO-26); CD-006; Tester hand-backs recorded in docs/04-wbs/backlog.md lines WIN-41, WIN-42, WIN-44 (2026-12-10/11); AGENT.md "Hard rules"
links: docs/06-governance/process.md, docs/05-quality/templates/test-report.md, .agent/skills/README.md
when-to-use: Verifying a delivered branch or diff in vuretro, to run only the checks that cover it and report honestly what was and was not checked.
---
# Scoped checks and honest reports

## When to use
Any Tester run on a branch or a diff (CD-006). Not for "test all": the user must ask for the full suite.

## Steps
1. Scope: `git diff --name-only main...<branch>`. Map each path to a row of the table "Which checks to run" (process.md). Docs, `.md`, `.agent/**`: no cargo, re-read the diff.
2. Dependency edges: read the `Cargo.toml` files (path dependencies), not memory. Direct dependents only. `src-tauri` is not a workspace member: use `cargo check --manifest-path src-tauri/Cargo.toml` when core, library, controls, settings, play or procon changed.
3. Environment: build only with the command of process.md, PRO-40 and PRO-41 (`tools/build-once.sh run`; the page with `get` in a clean worktree), on the branch with the current `main` merged in; run the set as one script under one lock, whose first line touches the sources (inside the lock, not before it). The command sets `CXXFLAGS`: a src-tauri run without it failed in cc-rs while building unrar (Tester run, session of WIN-42).
4. Once: `cargo fmt --all --check`, `cargo clippy -p X --all-targets -- -D warnings`, `cargo test -p X` for each changed crate and its direct dependents. Recorded runs: WIN-41 (library+runner, library tests 197), WIN-42 (library tests 200, runner tests 72, cargo check src-tauri).
5. Read the diff for what must NOT change: other games' launch commands/arguments, path safety, data parsing with missing, blank or malformed entries. Then check that a test really asserts each point (WIN-41/WIN-42: "other games keep their launch command (tested)"). Note gaps as minor notes (WIN-42: blank `args` entries not validated; no test for KC set up non-framed).
6. A lint or link failure: compare with a clean checkout of HEAD (a separate worktree or copy) to see whether the branch caused it. Do not `git stash` the user's uncommitted changes.
7. Never edit source or tests, never commit, never run or drive the game yourself unless told. Do not change expected values.
8. Report every check as `run: result` or `skipped: reason`. A skip without a reason is a gap.

## Evidence required
Command, crate/filter, result and test counts per check; the diff file list and the table row used; defects as separate reports. PASS only with 0 blocker/major and no case left unrun.

## Pitfalls
- An occluded window screenshot is white and proves nothing (WIN-42); do not cite it as a look check.
- A branch's PASS covers only what was run. It does not replace the user's on-screen check, and it does not replace the user's approval of a process change.
- Handoff reports can be stale (WIN-41, WIN-42 note stale headers); trust the diff and your own runs.

## Not verified (list in every report, as applicable)
The app's own Play button; on-screen behaviour of the game; other OSes (Windows/Ubuntu); CI (off since 2026-12-07, so local checks only); parts of the suite outside the scope (name them).
Not tried here: a worked recipe for the clean-HEAD comparison (step 6 follows the Tester practice described in the delegation, no command recorded).
