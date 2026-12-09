Role: tester

# DEF-W4-02 - plausible() rejects a soft, low-contrast but valid picture as 'fade' (uncalibrated thresholds)
- Severity: minor   Priority (PM): P3
- Commit: uncommitted worktree ui-09-w4   Environment: macOS arm64, Node v23.0.0   Frequency: always
- Found in: test UI-09 W4 r1, extra cases   Owner: engineer + domain-expert (calibration)   Status: new
## 1. Steps to reproduce
`plausible(img, 160, 90)` on synthetic pictures made by the Tester (scratch script `/private/tmp/claude-501/s/757436132651/scratchpad/mut/bs.mjs`):
- soft cover A: `a = 128 + 25 sin(x/17) + 20 cos(y/11)`, rgb = (a, 0.9a, 0.8a+10)
- soft cover B: `a = 128 + 45 sin(x/9) cos(y/7)`, rgb = (a, 0.95a, 0.7a+20)
- sky over ground (two smooth areas, 2 bands) and a two-band red/blue picture
## 2. Expected result
R22/DR-11 reject black, fade, near-uniform. A smooth painting-like cover with real structure should arguably be accepted, or at least the limit must be a recorded, calibrated choice.
## 3. Actual result
Soft cover A and B: `{ok:false, reason:'fade'}` (under 3 % of neighbour pairs differ by 8 luma). Sky/ground and two-band: `flat`. Cost: the hero falls to the next source (thumbnail, then the system logo), never an error. Accepted correctly: normal block scene, dark night scene (rgb x0.2..0.3), black/near-black/flat/white/noise/horizontal and vertical fade/colour fade rejected with the expected reason.
## 4. Failing test / test to add
Calibration set of real covers and thumbnails (none exists in the repo). Until then add the soft-cover case to the tests as "documented rejection" or relax `MIN_DETAIL_SHARE`.
## 5. Notes on cause
`DETAIL_STEP` 8 per pixel pair on a 160x90 downscale: smooth art has per-pixel steps under 8. The Engineer listed this risk in the handoff.
