---
id: DEF-STEAM3-05
status: draft
date: 2026-12-22
author-role: tester
sources: TA conformance docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice3.md seam 4 ("bounded 5 s, killed when it hangs"); tech design 6.5; crates/library/src/adapters/steam_play/real.rs (`reg_query`) at e8f0199
links: STEAM-1 slice 3; TEST-STEAM-1-S3-r2
---
Role: tester

# DEF-STEAM3-05 — The sign-in query can run past its 5 s bound when a process it started keeps its output open
- Severity: minor. The query is not wired in `main.rs` yet, and it is only asked while Steam runs, so Wine's helpers are already up. Priority (PM): P2 (proposed: fix before the code is wired at merge)
- Commit: e8f0199 (code 64c26a2)   Environment: macOS Darwin 27.2, stub shell script in place of `wine` (no Wine run)   Frequency: always with such a child
- Found in: r2, extra case `tx2_reg_query_bound_holds_when_a_child_keeps_the_pipe_open`   Owner: Engineer   Status: new

## 1. Steps to reproduce
1. Make a stub `wine` that prints `    ActiveUser    REG_DWORD    0x1`, runs `sleep 8 &` and exits 0.
2. Call `RealPlaySys::new(paths).with_reg_query(stub).with_reg_timeout(1 s).active_user()`.

## 2. Expected result
Seam 4: the query is bounded (5 s in the app, 1 s here) and is killed when it hangs. The caller gets an answer or `None` within the bound.

## 3. Actual result
The call returned after 8.58 s, with the answer. When the stub exits, the loop breaks on success. Then `reader.join()` waits for end-of-file on the pipe with no deadline, and the background child (`sleep`) still holds the pipe's write end. The bound only applies while the direct child runs. The Engineer's "hang" test passes only because there the child never exits, so the timeout branch, which never joins, is taken.

In the app this blocks the Ready wait or the sign-in tick, and Stop waiting is not read during the block. A real `wine reg query` leaves a process holding its output open if it has to start the prefix (wineserver, services) itself. That can happen if Steam exits between the probe and the query. Not tested against Wine.

## 4. Failing test / test to add
`tx2_reg_query_bound_holds_when_a_child_keeps_the_pipe_open` (scratchpad extract `steam-tests/out/x-e8f0199-extra`, `crates/library/src/adapters/steam_play/tests.rs`).

## 5. Notes on cause
Read the output under the same deadline: for example, the reader thread sends its text through a channel and the caller uses `recv_timeout` for the time left. Or start the query in its own process group and end the group at the bound.
