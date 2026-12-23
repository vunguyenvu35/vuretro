---
id: TEST-STEAM-TRAY-1-r2
status: draft
date: 2026-12-23
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-23-handoff-steam-tray-1.md section 8 (at 3569cf4); TEST-STEAM-TRAY-1-r1; DEF-STEAMTRAY-01; DEF-STEAMTRAY-02; docs/06-governance/process.md "Which checks to run"
links: STEAM-TRAY-1; ADR-012; CD-038; DEF-STEAMTRAY-01; DEF-STEAMTRAY-02
---
Role: tester

# Test report: STEAM-TRAY-1 r2

- Build tested: head `3569cf4` (code `e839c47`, red test `b0a0521`), branch `feature/STEAM-TRAY-1`, on a clean `git archive 3569cf4` extract in the scratch folder.
- Date: 2026-12-23.
- Environment: macOS 27.2.1 arm64, locked toolchain. `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"`. Own target folders `.claude/cargo-target/test-steamtray{,-tauri,-red,-explore}`; `target/` not used.
- Intake (PRO-34): in worktree `eng-steamtray`, `git status --porcelain` was empty and `HEAD` = `3569cf4e201e…`, both at the start and at the end.

## 1. Verdict: code-level PASS (0 blocker, 0 major, 0 minor open)

- Both r1 defects are closed: DEF-STEAMTRAY-01 by test and exploratory re-run, DEF-STEAMTRAY-02 by simulation.
- Every scoped check is green, and the new test was red first.
- **Not a release acceptance.** CD-038's gate stays open: the stakeholder's own Steam, signed in, on the packaged build, plus the design's A-1..A-7. The r1 section 5 "not run" list still applies. The PM decides on the merge.

## 2. Scope and checks

`git diff --name-only 17f2b3c...3569cf4` changed three files:
- `crates/library/src/adapters/engines.rs`;
- `crates/library/src/adapters/steam/engine_copy.rs`;
- the Engineer handoff.

The changed crate is `vuretro-library`. Its direct dependents are `vuretro-runner` and `src-tauri`.

| Check | Result |
|---|---|
| `cargo fmt --all --check` (root) and `cargo fmt --check` (src-tauri) | run: clean, clean |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| src-tauri `cargo clippy --all-targets -- -D warnings` | run: clean |
| `cargo test -p vuretro-library -p vuretro-runner` | run: library 670 passed, 0 failed, 21 ignored (r1: 669, plus the new test); runner 72 passed, 1 ignored |
| src-tauri `cargo test` | run: 29 passed |
| Red first at `b0a0521`: `cargo test -p vuretro-library --lib -- adapters::steam adapters::engines` | run: 1 failed (`making_the_copy_refuses_a_link_in_place_of_the_folder`, at line 804 `assert!(!c.patched)`), 167 passed |
| Expected values unchanged: `git diff b0a0521 e839c47` | run (read): the fix commit has no test edits and no assertion lines; `17f2b3c..b0a0521` only adds the test |
| E1 re-run, plus E2..E8 (r1) and new E9..E13, on a scratch copy of 3569cf4 | run: 14 passed (section 3) |
| Non-macOS simulation: `target_os = "macos"` replaced by `nosuchos` in `crates/library/src`; `cargo clippy -p vuretro-library --lib` and `--all-targets` | run: no `WinemacPairing` or `STEAM_WINEMAC` warning. Left: the pre-existing `make_prefix_at is never used` and the simulation's own 67 `unexpected cfg` notes |
| Real Linux or Windows clippy | skipped: no such target is installed (only the PM installs tools), and CI is off |
| R-01..R-03, M-01 (real engine, rebuild) | skipped: the diff touches neither the clone and write path nor the vendored files. The new check only returns early before them; r1 results stand |
| npm / UI | skipped: no UI file changed |
| Full suite | skipped: "test all" was not asked |
| App, Wine, Steam | skipped: not allowed in this task. The G-1 trial and the stakeholder's data folder were not touched |

## 3. Defects

Closed:
- [DEF-STEAMTRAY-01](2026-12-23-DEF-STEAMTRAY-01-steam-engine-link.md): E1 now gives the stock engine with `steam-engine-not-a-folder`. `victim/data.txt` survives, and the target tree is unchanged. `remove()` still refuses the link.
- [DEF-STEAMTRAY-02](2026-12-23-DEF-STEAMTRAY-02-nonmac-dead-code.md): closed, per the simulation.

New: none.

Exploratory cases beyond the Engineer's test (scratch copy only):
- E9: a dangling link in place of the folder is refused and kept; nothing is created at its target. `look` gives the same reason.
- E10: a link to `native/engines`, with a mark planted in the engine folder. After `ensure`, `prune` and `ensure(None)`, the engines tree is unchanged.
- E11: once the link is removed, the next `ensure` makes the copy in a real folder. The old target stays empty.
- E12: a link to a file is refused, and the file is unchanged.
- E13: the copy is still made, then reused, then found by `look`. The new check does not break the normal path.

## 4. Gaps the Engineer named, judged

1. **New reason word `steam-engine-not-a-folder`.** Acceptable.
   - It is a fixed constant and appears only in the `Steam's engine:` log line. It never reaches the UI and carries no path or user data.
   - Follow-up for the TA: add it to the reason words listed in tech design section 8. This is a documentation follow-up, not a defect.
2. **Check-then-act window.** Accepted as a residual risk, not a defect.
   - A link swapped in after `dir_is_own` and before `create_dir_all`, `read_dir` or `rename` is not caught. `remove()` has the same window.
   - Exploiting it needs a process of the same user, writing into the person's data folder during the milliseconds of a Steam cold start. Such a process can already delete or write those files directly, so no privilege boundary is crossed.
   - Even then, `prune` deletes only real subfolders that hold a `.winemac-*` mark file.
   - Closing it fully would need folder-handle based calls (`openat` with no-follow) throughout. That is out of proportion for this item.
   - Recommendation: if the PM wants it tracked, log it as P4 "Steam engine copy: folder-handle based create and prune" alongside the same note for `remove()`.
3. **`make_prefix_at` dead code on non-macOS.** Pre-existing and out of scope.
   - It is on `main` at `wine_installer.rs:1531`, introduced by STEAM-1 (`9d6ffa5`). Its only caller is `steam/real.rs`, which is macOS-only.
   - It shows in both the branch and the `main` simulations. With `-D warnings`, CI's ubuntu and windows clippy would fail on `main` today once CI is on. Not verified on a real runner.
   - Proposed backlog entry for the PM:

     | ID | Description | Type | Level | Acceptance criteria | State |
     |---|---|---|---|---|---|
     | NONMAC-DEADCODE-1 | From TEST-STEAM-TRAY-1 r1/r2: `wine_installer::make_prefix_at` (`crates/library/src/adapters/wine_installer.rs:1531`) is used only by the macOS-only Steam adapter. Linux and Windows builds therefore warn `never used`, and ci.yml's `cargo clippy --all-targets -- -D warnings` would fail there. Found by simulation only | defect | 0 | `cargo clippy --all-targets -- -D warnings` is clean for `vuretro-library` on a Linux target (or in the `nosuchos` simulation), using `cfg` or `cfg_attr(allow(dead_code))`; macOS behaviour unchanged | New |

## 5. Not run, and why
- CD-038 acceptance and A-1..A-7 on the packaged build: the stakeholder's runs. The gate is open.
- Real Linux and Windows compile and clippy: no target installed. Only simulated.
- R-01..R-03 and M-01: not repeated, because the diff does not reach them (section 2).
- Anything under Wine, Steam or the app: not allowed in this task.

## 6. Residual risks and recommendations
- PM: add NONMAC-DEADCODE-1 to the backlog (section 4.3). Optionally add the folder-handle item (section 4.2).
- TA: list `steam-engine-not-a-folder` in tech design section 8. Also fix the 12-hex typo still open from r1 (`09d30282fe65` should be `09d3028268fe`).
- The r1 note on SECURITY-PRIVACY's integrity table still stands: on reuse only the copy's file is re-hashed. This is a documentation point.
