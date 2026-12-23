---
id: DEF-UITEST-01
status: new
date: 2026-12-23
author-role: tester
sources: STEAM-1 slice 3 r7 (head 8da2a28, clean extract); r6 (402da04); the Engineer's slice 3 handoff r6 (one hang seen)
links: docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r7.md; package.json "test"
---
Role: tester

# DEF-UITEST-01: `npm test` now and then never ends; `ui/src/lib/launchcard.test.js` sleeps forever inside the parallel run

- Severity: minor (test tooling: no product behaviour is wrong; a check run can block until killed).   Priority (PM): to set
- Commit: seen at 8da2a28. It started before this change: the file was last changed in BASE-RETRY (8c236e1), and the Engineer saw a hang in r6.   Environment: macOS, Node v23.0.0, the full `npm test` (node --test, files in parallel).   Frequency: sometimes. My runs: 1 in 9 full runs at 8da2a28, 0 in 9 at 402da04; 0 in 20 for the file run alone at each head. Another session's `npm test` (PID 73969, cwd `scratchpad/r6`, not mine) was also stuck for more than 40 min at the same time.
- Found in: STEAM-1 slice 3 r7, `npm test` run 2 of 3.   Owner: Engineer (through the PM; out of scope for STEAM-1, for the backlog)   Status: new

## 1. Steps to reproduce
Run `npm test` in a clean extract several times (each run takes about 5 s when it passes). Eventually one run does not end. `ps` then shows the child `node ui/src/lib/launchcard.test.js` at 0 % CPU, state S, for minutes. The run's log stops at the `imageKind` / `isPixelated` tests, which finish just before.

## 2. Expected result
Every `npm test` run ends: pass or fail, in seconds.

## 3. Actual result
Run 2 at 8da2a28 hung for 300 s and my `timeout` ended it with exit 124. Its child processes exited with it. Runs 1 and 3 passed 739/739 in 5 s and 4 s. Log: `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/out/npm-s3r7-2.log`.

## 4. Failing test / test to add
No deterministic failing test yet. What would help: the file's Vite SSR server (`createServer({ server: { middlewareMode: true } })`, then `ssrLoadModule` of `store.svelte.js`) closed in a `finally`, or a per-test timeout, so that a hang becomes a failure with a stack instead of a stuck run.

## 5. Notes on cause (read only)
Only the parallel run hangs: 0 in 20 runs of the file alone. Several render tests start their own Vite SSR server at the same time. A race in Vite's module or dependency loading between those servers is a likely cause, but it is not proven. Even when this file never ends, the `node --test` total would show it as cancelled if the runner had a timeout; adding `--test-timeout` to the `test` script would bound it.
