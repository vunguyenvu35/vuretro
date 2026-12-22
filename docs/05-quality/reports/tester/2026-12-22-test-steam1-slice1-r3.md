---
id: TEST-STEAM-1-S1-r3
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff r3 section in docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice1-r2.md (head a4bc9db; merge commit 0963893 = 30d738e + main c038ab6);
  round 2 docs/05-quality/reports/tester/2026-12-22-test-steam1-slice1-r2.md; docs/06-governance/process.md (PRO-34, "Which checks to run"); CD-034 (known gap accepted)
links: STEAM-1; CD-029; CD-034; APP-IMPORTS-1
---
Role: tester

# Test report — STEAM-1 slice 1 r3 (main merged into the branch)
- Build tested: a4bc9db. Its code is the merge commit 0963893, whose parents are 30d738e (r2 PASS) and c038ab6 (main, which includes the APP-IMPORTS-1 hotfix). a4bc9db itself only adds the r3 section of the handoff.
- How it was tested: a clean `git archive` extract (`steam-tests/out/x-a4bc9db`) with my own cargo target folders (CD-031). The worktree was not touched.
- Intake (PRO-34): `start.sh` confirmed the worktree was clean and at a4bc9db before the extract was made.
- Environment: macOS Darwin 27.2, headless Chrome.

## 1. Verdict: PASS
- The merge resolution is correct: nothing was dropped or duplicated from either side, and there are no conflict markers.
- Every scoped check for the merged diff is green, and the Steam scenarios now run with no page error.
- The known gap "a running Steam shows stopped on Sikarugir" is accepted by the user (CD-034) and is fixed at the slice 3 merge. It was not tested as a defect.
- G-1 items 1-2 have passed (as reported by the coordinator; not seen by me). So CD-029's merge condition is met from the Tester's side.

## 2. Merge resolution (read and compared with git, both parents)
- **Files changed on only one side** (merge base c0e7190):
  - Every file that only main changed is byte-identical to c038ab6 in 0963893.
  - Every file that only the branch changed is byte-identical to 30d738e.
  - The files the merge changed relative to each parent are exactly the other side's files.
- **The five files changed on both sides:**
  - `scripts/ui-shots.lib.mjs`, `scripts/ui-shots.test.mjs`, `scripts/ui-shots.mjs` and `ui/src/App.svelte`: the changed lines of base→30d738e equal those of c038ab6→merge, and the changed lines of base→c038ab6 equal those of 30d738e→merge. Each side's change is present once, and nothing else changed.
  - `App.svelte` now imports `onPreparing` and `onPrepared` (main's fix) and keeps the Steam dialog wiring.
  - `package.json`: the test list of the merge is exactly the union of both sides (44 + 43 → 45 files, no duplicate, every listed file exists), and the rest of the file equals main's.
- **Conflict markers:** none in any non-`.md` file of 0963893.

## 3. Checks (scoped to the merged diff; run on the clean extract)
| Check | Result |
|---|---|
| `cargo fmt --all --check` and the same in src-tauri | run: clean |
| `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| `cargo test -p vuretro-core -p vuretro-library` | run: all pass. 95 (+1 ignored), 4, 124, 545 (+13 ignored), doc-tests ok. Same as r2 |
| `cargo test -p vuretro-play -p vuretro-runner` | run: 107 pass, 72 pass (+1 ignored) |
| src-tauri clippy and `cargo test --manifest-path src-tauri/Cargo.toml` | run: clean; 16 pass |
| `npm test` (`package.json` changed: the whole merged list) | run: 687 pass, 0 fail |
| `npm run build` | run: ok, no warning |
| ui-shots: the 10 STEAM-1 scenarios, plus `home:open` and `home:pad` (1280x800), with main's page-error check on every scenario | run: 12/12 ok, no page error |
| My page probes (`probe-s1b`, `probe-s1c`, `probe-s1d`) | run: 69/69, 3/3, 5/5 pass. The probe console shows no exception, so the `onPreparing` ReferenceError seen in r1/r2 is gone |
| Not run (CD-006): `cargo test --workspace`, other ui-shots scenarios, the 720x800 and 1000x640 sizes (the Steam screen code is unchanged since r2, where all three sizes passed) | skipped: out of scope for a merge that touched only the five files above on the Steam side |

## 4. Defects
None new. DEF-STEAM1-01..04 stay closed; the merge left their files untouched.

## 5. Not verified
- I did not see G-1 myself; the coordinator reports that items 1-2 passed.
- CD-034's known gap is accepted, not tested.
- Everything listed in r2 section 5 is still not verified:
  - real Stop timings, R-4 (quit) and R-5 (space freed);
  - the probe on Sikarugir processes;
  - Steam's stdout in `steam.log`;
  - Windows and Linux builds;
  - other Macs.
- The real Tauri app was not run.

Evidence (scratch, not in the repo), in `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/`:
- Rust check log: `out/rust-a4bc9db.log`
- screenshots: `out/r3/shots/`
