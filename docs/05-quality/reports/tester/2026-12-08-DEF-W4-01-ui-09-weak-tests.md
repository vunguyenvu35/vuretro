Role: tester

# DEF-W4-01 - Tests of homeHero.js / slowFrames.js do not fail when vertical blur, stale slow frames, re-open start-up or default blur passes are broken
- Severity: minor   Priority (PM): P3
- Commit: uncommitted worktree ui-09-w4 (base main b86c996)   Environment: macOS arm64, Node v23.0.0   Frequency: always (deterministic)
- Found in: test UI-09 W4 r1, mutation run   Owner: engineer   Status: new
## 1. Steps to reproduce
Copy `ui/src/lib/{homeHero,slowFrames}{,.test}.js` and `systems.js` to a scratch folder, apply one change, run `node --test homeHero.test.js slowFrames.test.js`. These changes leave all tests green (survivors):
1. `boxBlur`: remove the vertical pass (`for (let x = 0; x < w; x++) blurLine(...)` made empty). Only vertical-direction blur is lost; every test uses horizontal gradients or the mean colour.
2. `boxBlur`: skip the alpha channel (`c < 3`) - harmless in practice (alpha is 255), noted only.
3. `BLUR_PASSES = 1` (default passes). The tests pass `3` explicitly; nothing asserts the default.
4. `SlowFrames.push`: do not clear `#slow` when the level is raised. Real effect: after level 1, ONE slow frame after the 1 s hold gives level 2 (probe: 6 slow, 64 smooth frames, 1 slow -> level 2, expected 1).
5. `SlowFrames.open`: do not restart `#startAt`. Real effect: after a second `open()` the first 800 ms are judged (probe: 6 slow frames at 50 ms after the re-open -> level 1, expected 0).
6. `SlowFrames.push`: remove the "clock went backwards" return; `SlowFrames.open` not dropping `#prev`; `ts - #slow[0] >= SLOW_WINDOW_MS` boundary; `systemGradient` mixing factor of the colour (0.45 -> 0.5; the test colour `#000000` hides it); `MIN_LUMA_SPREAD` -> 0; `MIN_MEAN_LUMA` -> 40; the 4-bit quantisation. All survive.
## 2. Expected result
A test fails for each (R27/R28/R55; tech-design section 3: "level 2 needs a second run of 6 slow frames at least 1 s after level 1", "first 800 ms after Home opens").
## 3. Actual result
Survived. 56 mutations run: 43 killed, 13 survived (details in the test report section 4).
## 4. Tests to add (no expected value changes)
- boxBlur on horizontal stripes (rows alternate) must smooth vertically; a single bright pixel spreads in both axes; default passes equals 3.
- SlowFrames: after level 1 and the hold, ONE slow frame keeps level 1; re-`open()` re-arms the 800 ms start-up window; a backwards timestamp does not make the next normal frame look slow.
- plausible: a dark but valid night scene (mean about 20-40) is accepted; a test that isolates `MIN_LUMA_SPREAD`.
- systemGradient with a non-zero colour.
## 5. Notes on cause
Implementation behaves correctly in the probes except as listed under mutation; the gap is only in the tests.
