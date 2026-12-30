---
id: HANDOFF-WIZ-ARCHIVE-4b-r1
status: draft
date: 2026-12-30
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (11g "Step 4b"; 3.2, 4.2, 6)
links: docs/04-wbs/context/WIZ-ARCHIVE.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE 4b r1
- Branch: `design/WIZ-ARCHIVE-4B`, from main 1da2d71b, main cf272dbf merged in (documents only). Code under test: ce433e1c, tree f7473890; after it only documents. Run on: macOS, one Mac.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The scoped tests ran on a clean `git archive` extract of that tree: passed. The extract was made from 2e9fe6d1; its commit message was then corrected (ce433e1c), the tree is the same.
- Page build: none, no file of `ui/` changed.
- Estimate 45 + 30 min; actual about 25 + 10 min, waiting for the lock included. No child agents. Context note updated: yes.

## 1. Done
| Part | Where | Commits |
|---|---|---|
| The question carries sizes, the game's folder and the names to remove | `archive/decide.rs` | 7837d2ae (tests), 4b4d7927, 32537926 (stronger A1) |
| An unpack that ends with a question keeps its files; the answer makes the job | `archive/job.rs` (`Waiting`, `Question`, `resolve`, `settle`) | same |
| Open questions in their own map; install, discard and the next unpack | `native_installer.rs` | same |
| `App::resolve_pc_archive`, the command, its entry | `service.rs`, `commands/pc.rs`, `main.rs` | 1e25d53a (tests), ce433e1c |

The claim `pc-install` is taken before the adapter is called, so a `busy` answer leaves the question open. The claims and lock order of BACKUP-SYSTEM-1 are not touched.

## 2. How to run and check
From the root of a clean worktree or extract. `src-tauri` needs a `ui/dist` with an `index.html`.
```sh
export BUILD_ROLE=tester
cat > /tmp/wiz4b.sh <<'SH'
find crates src-tauri/src -name '*.rs' -exec touch {} +
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export HOME="$(mktemp -d)" CARGO_BUILD_JOBS=3 CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
P="-p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner"
cargo fmt --all --check
cargo fmt --manifest-path src-tauri/Cargo.toml --check
CARGO_TARGET_DIR=$C/root cargo clippy $P --all-targets -- -D warnings
CARGO_TARGET_DIR=$C/root cargo test --no-fail-fast $P
CARGO_TARGET_DIR=$C/tauri cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
CARGO_TARGET_DIR=$C/tauri cargo test --no-fail-fast --manifest-path src-tauri/Cargo.toml
SH
tools/build-once.sh run taskpolicy -c utility bash -x /tmp/wiz4b.sh
```
| ID | Tests |
|---|---|
| A1 | `decide.rs`: `the_rows_of_the_question_carry_…`, `the_question_keeps_the_folder_…` |
| A2 | `job.rs`: `two_games_are_a_question_…`; `wine_installer.rs`: `the_program_picked_in_the_question_…` (with the install, fake Wine) |
| A3 | `job.rs`: `an_installer_and_a_game_give_…`; `native_installer.rs`: `a_picked_installer_is_read_…` |
| A4 | `job.rs`: `an_answer_that_is_not_a_row_…`, `a_picked_installer_that_cannot_be_read_…`; `native_installer.rs`: `a_wrong_answer_…` |
| A5 | `native_installer.rs`: `an_open_question_cannot_be_installed_…`, `an_open_question_goes_with_…` |
| A6 | `core/tests/service.rs`: `an_answer_during_an_install_is_busy_…` |
| A7 | `pcprofile.rs`: `the_question_and_its_answers_have_the_wire_shape_…` |

## 3. Self-check results — not a PASS confirmation
| Check | Result |
|---|---|
| Red first, 7837d2ae (A1 to A5, with the types and a stub) | 12 failed, 247 passed |
| Red first, 1e25d53a (A6, A7, with a stub) | A6 failed. **A7 was green at once:** `size` came with 4b-1; break 2 shows that it can fail |
| fmt, both workspaces; clippy `-D warnings`: core, library, play, runner; src-tauri | ok |
| tests: core, library, play, runner | 1808 passed, 0 failed, 37 ignored |
| tests: src-tauri (placeholder `ui/dist`) | 98 passed, 0 failed |
| 4b-1 breaks: wrong folder; staging kept after a wrong answer; old question kept at a new unpack; wrong row | all caught; the first only after the A1 test was made stronger |
| 4b-2 breaks: adapter called although busy; `size` under another name; discard of a question that leaves its files | all caught |
| npm, pages; settings, controls, procon | skipped: not changed, not dependents |

## 4. Points for the TA
1. `ArchiveChoice.size` and the port's `resolve_pc_archive` came already with 4b-1: the adapter's tests need them.
2. `wine_installer.rs` has one new test, no production change: the fake Wine and winetricks are private there. 11g wanted the file untouched because of WIN-41, which is merged.
3. The older test that expected "not available in this build yet" for two games is replaced by A2, because the design changes that behaviour. Other older tests were only fitted to the new types.
4. **Discard waits for a resolve that is reading.** The question map stays locked during the read, so that a discard then finds the job. `discard_pc_archive` is a synchronous command, so the window stands still meanwhile. Measured for a made-up 20 MB `.exe` (at most 16 MB are read), file already in memory: about 60 ms optimised, 1.5 s unoptimised. A disc image and a slow disk were not measured. **Proposal, not built:** make the command `async` with `blocking`, like its neighbours. It would also take the deletion of the unpacked files, which for a big game may be longer than the read, off the main thread; that is so today, for every discard.
5. `decide` never offers a disc in the question; an answer for one is handled and tested all the same.
6. For 5b: a `busy` answer keeps the question, every other error ends the job. `api.js` and `mock.js` have no `resolve_pc_archive` yet. INTERFACE-SPEC 2.3 is the TA's after the merge. CHANGELOG and guides: 5b-2, as 11g has it.

No text was invented: the two error details are sentences the code had.

## 5. Not verified
- A real archive with an installer and a game; real Wine; the running app; Linux and Windows.
- That today's page turns `ask` into its failure notice and discards the job: by reading `pcarchive.js` only.
- The command and its entry in `main.rs` are compiled, not called by a test.
