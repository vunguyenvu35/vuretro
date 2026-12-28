---
id: HANDOFF-RAISE-WRONG-WINE-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/RAISE-WRONG-WINE-1/tech-design.md; docs/01-business-analysis/spec/game-front.md
links: RAISE-WRONG-WINE-1 (docs/04-wbs/backlog.md); docs/04-wbs/context/RAISE-WRONG-WINE-1.md; docs/04-wbs/context/WIN-41.md
---
Role: engineer

# Handoff — RAISE-WRONG-WINE-1 r1
- Branch `design/RAISE-WIN41`, code head `58cd833`; this report is the only commit after it. `origin/main` at 329ebd4 is merged in. macOS, one Mac.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The scoped set ran once, in the clean worktree at that head, by the build rules of 2026-12-29 (PRO-40) as the coordinator gave them: no separate `git archive` extract was made.
- Estimate 85 minutes in two runs (design); done in one run of about 30 minutes, much of it waiting for builds. No child agents. Context note updated: yes, and one made for WIN-41.
- **WIN-41 is not built.** Its guide text is out of the branch (9f98e48) and kept in 52e1dc1.

## 1. Done
| Requirement | What holds now | Tests |
|---|---|---|
| REQ-FRONT-01, -02 | Only an app tied to the started game's prefix is raised, centred or zoomed. Steam's or another game's is passed over, whatever its age | R1, R2, R3, R6, R7 |
| REQ-FRONT-03 | A console, native or demo game starts no search | R4, R6 |
| REQ-FRONT-04 | Not proven yet: asked again every half second, 60 s for the raise, 90 s for the zoom; at most 100 ms of walk a time, and a cut walk goes on | R2, R7 |
| REQ-FRONT-05 | No proof in 60 s: nothing is raised, and one line is in `logs/native.log` | R2, R8 |
| REQ-FRONT-06 | The person in another program: nothing is raised, also when they left while the proof was made | R5 |

## 2. How to check
```
C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
export TAURI_CONFIG='{"build":{"frontendDist":"<folder with an index.html>"}}'   # only without ui/dist
P="-p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner"
B="lockf -k $C/.one-build taskpolicy -c utility env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=$C/raise-win41 cargo"
cargo fmt --all --check && cargo fmt --manifest-path src-tauri/Cargo.toml --all --check
eval "$B clippy $P --all-targets -- -D warnings"
eval "$B clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings"
eval "$B test $P --no-fail-fast"
eval "$B test --manifest-path src-tauri/Cargo.toml --no-fail-fast"
```
The new tests only: `test -p vuretro-core --test service prefix`, `test -p vuretro-library --lib wine_procs::apps`, `test --manifest-path src-tauri/Cargo.toml -- front:: launch::`.

## 3. Self-check results (not a PASS confirmation)
- **Red first**, at 02fb2a6 (the seam with the old choice): 9 tests failed for their own reason (R1, R2, R3, R4, R6, R7 twice, R8, and the second look of R5). The two guards passed, as planned: R5 itself, and R7's prefix that is not there. No expected value was changed afterwards.
- At 58cd833: fmt clean (both workspaces); clippy `-D warnings` clean for core, library, play, runner and the app crate; tests: core, library, play and runner all passed, 0 failed (35 marked ignored); the app crate 63 passed, 0 failed.
- Skipped: npm (no UI file changed); breaking the code on purpose (the red run shows each rule failing with the old choice).

## 4. For the TA and the BA
Corrections to the design, both small:
1. The zoom has its own `choose_for_zoom` instead of `choose`: it never looked at who is in front.
2. `still_free` looks at the front once more after the proof, which can take 100 ms. A game that took the front itself meanwhile still gets its frame.

Gap in the spec, left as designed: a game that **ended** within the 60 s, with vuretro in front, also gets the log line. Neither the design nor REQ-FRONT-05 names this case.

Documents of other roles that are now behind: `game-front.md` says "not built"; `ARCHITECTURE.md` section 4.4 describes the old raise.

## 5. Not verified, limits
- **No real game, Steam or Wine was started.** Not seen: the game coming to the front with Steam's window open, a console game keeping the front, the zoom with Steam open (design, section 6: the user's tries).
- The macOS calls that read the app in front and the list of apps were moved into one shared place, and the app is now activated by its PID. They compile; no test runs them.
- That a real game's app is proven quickly rests on PC-HANDOFF-1's findings; how long the proof takes was not measured here.
- That `launch_game` hands the right prefix to both threads is read, not tested (the command needs a running app).
- The log line can land in the log of the next game when that game was started in the last 0.6 s or so of the search.
- Windows and Linux: only the stand-ins changed; not compiled there.

## 6. Addendum: the TA's corrections (design, section 9)
| # | Change | Check |
|---|---|---|
| C1 | `still_free` is true when macOS names no app in front. The expected value of one line of `the_front_is_looked_at_again_after_the_proof` was changed, by the TA's ruling | red first, in a commit of its own |
| C2 | The PID is read as a 32-bit `i32` (`appkit::pid`) | compiled and read; no test can see it |
| C3 | `STARTS` also counts the end of a game, and `launch_game` works out its number before `watch`. A game that has ended gets no line, and the next game's log gets none. This replaces the gap in section 4 and the limit of 0.6 s in section 5 | the rule by R8, the two places by reading |

Only the app crate changed, so only it was checked (fmt, clippy `-D warnings`, tests); the other crates stand as at 58cd833. `main` is not merged in again and the whole set not repeated: both wait for PLAY-LOCK-01.
