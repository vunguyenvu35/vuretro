Role: tester

# DEF-U15-01 - behavioural tests do not hold the calibrated margins (only the pin test does)
- Severity: minor   Priority (PM): P3
- Commit: uncommitted worktree ui-15   Environment: macOS arm64, Node v23.0.0   Frequency: always
- Found in: test UI-15 r1, mutation test   Owner: engineer   Status: new

## 1. Steps to reproduce
Scratch copy of `ui/src/lib` (outside the repo), constants mutated one at a time, with the two pin assertions (`assert.equal(PLAUSIBLE.X, n)`) removed, then `node --test homeHero.test.js`.

## 2. Expected result
The new fixtures (text page: 20 colours, mean 216; boot warning: mean 8.9; dark scene: mean 14.3, 1191 colours) should fail for a threshold that breaks the calibration, not only the pin.

## 3. Actual result
With the pins in place all 31 mutations of the 8 constants are killed (by the pins). Without the pins, these survive: `MIN_COLOURS` 24, 31, 33, 40; `MIN_MEAN_LUMA` 10, 12, 14; `MAX_TOP2_SHARE` 0.86, 0.9, 0.97; `MAX_NOISE` 0.5/0.8/0.99; `MIN_LUMA_SPREAD` 2/4/12/30; `MIN_DETAIL_SHARE` 0.005/0.02/0.05; `DETAIL_STEP` 2/4/16/32; `MIN_PIXELS` 64/1000. Killed without pins: `MIN_COLOURS` 16, `MIN_MEAN_LUMA` 8, `MAX_TOP2_SHARE` 0.8, `MIN_DETAIL_SHARE` 0.2, `MIN_PIXELS` 20000. So the two changed numbers are protected against going back to the old values (good) but a value that would accept the real text pages (21 colours: any `MIN_COLOURS` <= 21 is caught; 22-31 is not tested) or reject the darkest real scene (13.0; `MIN_MEAN_LUMA` 14 survives) is held only by the pin.

## 4. Failing test / test to add
Boundary fixtures on the real margins: a 21-colour light page (rejected), a 89-colour dark scene (accepted), a mean-luma-13 dark scene (accepted) and a mean-luma-9.4 warning (rejected). Same weakness class as DEF-W4-01 (pre-existing for the four unchanged constants).

## 5. Notes on cause
Fixtures sit far from the thresholds (20 vs 32, 126 vs 32, 14.3 vs 11), so many values pass. Not a product defect; the pin test makes a silent change impossible.
