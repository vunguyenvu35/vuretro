Role: tester

# DEF-W12-01 — Two SlowFrames implementations (motion.js here, slowFrames.js on ui-09-w4) with different API and edge behaviour
- Severity: minor (integration, blocks nothing in W1+W2 itself; must be closed before W3 uses either)   Priority (PM): P2
- Commit: ui-09-w1 working tree on b86c996 vs ui-09-w4 at 5126455   Environment: macOS, Node v23.0.0   Frequency: always
- Found in: W1+W2 test round r1, case "compare with W4"   Owner: engineer   Status: new
## 1. Steps to reproduce
Read `ui/src/lib/motion.js` (this branch) and `git show ui-09-w4:ui/src/lib/slowFrames.js`. Differential fuzz (scratch `diff/run.mjs`, 3000 seeds x 200 frames, mixed 16 ms / slow / hidden / unfocused frames, with `pause()`<->`resume()`).
## 2. Expected result
TA decision: `motion.js` re-exports `SlowFrames` from `slowFrames.js`; one implementation (tech-design 9d).
## 3. Actual result
Two classes. Thresholds agree (40 ms strict, 6 in 1.5 s, 800 ms start-up, 400 ms hidden, 1 s hold before level 2, level only rises). With a monotonic clock and `open()` called first, 600000 fuzzed frames gave 0 differences. Differences:
| | motion.js (W1) | slowFrames.js (W4) |
|---|---|---|
| Methods | `frame(t, focused)`, `pause()` | `push(ts, focused)`, `resume()` |
| Fields | public `level`, config in constructor (`{slowMs...}`) | public `level`, private fields, exported constants `SLOW_FRAME_MS` etc, `MAX_SLOW_LEVEL`; no constructor options |
| No `open()` call | start-up window never applies (openedAt = -Infinity), so the first slow frames count | the first `push` starts the 800 ms window (auto-open) |
| Clock goes backwards | frame is compared as a negative delta (ignored as not slow) and `prev` is moved back to it | frame ignored, `prev` kept |
| Hold after a raise | only checked at level 1 (`t - levelAt < gapMs`) | `ts < holdUntil` after any raise (same effect, level 2 is the cap) |
In the fuzz with no `open()` 348 of ~540000 runs diverged (W1 raised a level 1 slow frame set earlier); with a backwards clock 1306 of 3000 seeds diverged.
## 4. Failing test / test to add
Once `motion.js` re-exports W4's class, `motion.test.js` must use `push`/`resume` (or W4 must add `frame`/`pause` aliases; TA to say). Add a test for the no-`open()` start-up window and the backwards clock on the kept class.
## 5. Notes on cause
Built in parallel. Not a behaviour bug in either alone.
