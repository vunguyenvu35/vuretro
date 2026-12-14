Role: tester

# Test report: WIZ-ARCHIVE flag ON (round r1)

Date 2026-12-14. Branch `wiz-archive-flag`, head 457b348 (tests 64f50ba), worktree `.claude/worktrees/eng-wizarchive-flag`, base main aadf36b. Level 0, stakeholder request.

## Verdict: PASS (0 blocker, 0 major, 0 minor defects)
PASS covers the automated and source-level checks below only. Real-window behaviour and a real archive install are NOT verified (see "Not verified"). No defect report was needed.

## Scope (CD-006)
`git diff aadf36b..457b348`: only `crates/library/src/adapters/native_installer.rs` (+ the Engineer handoff doc). Read in the diff: the code change is exactly `ARCHIVE_FORMATS_VISIBLE` false -> true plus two doc comments; the rest is the one test replaced. No UI, backend, data or other file changed. Scope: library (and dependents core, runner, src-tauri), UI tests and build (contract flipped).

## Checks
| Check | Result |
|---|---|
| diff: only the flag, comments and its test changed | run: confirmed |
| `cargo fmt --all --check` | run: ok |
| `cd src-tauri && cargo fmt --check` | run: ok |
| clippy `--all-targets -D warnings` core, library, runner | run: clean |
| clippy `--all-targets -D warnings` src-tauri | run: clean |
| `cargo test` vuretro-library | run: 398 passed, 12 ignored (the ignored are pre-existing) |
| `cargo test` vuretro-core | run: 63 + 4 + 98 passed |
| `cargo test` vuretro-runner | run: 72 passed, 1 ignored |
| `cargo check` src-tauri | run: ok |
| `npm test` | run: 566 pass, 0 fail |
| `npm run build` | run: ok |
| src-tauri `cargo test` | skipped: not in the requested list; src-tauri has no change (the Engineer reports 4 passed, not re-run by me) |

## Own checks
1. Options the UI receives: run `cargo test -p vuretro-library --lib the_wizard_is_offered`: ok. The test (read) asserts `RoadRashInstaller::pc_archive_formats()` equals `unpack::SUPPORTED` and contains zip, 7z and rar, and that `archive_formats(false)` is empty. rar is in the list because the default `rar` feature is on in this build (feature off = zip/7z only, see doc gaps).
2. UI picker and route (read): `PcWizard.svelte` line 34 `archives = options.archive_formats.length > 0`; line 142 `api.pickInstaller(options.archive_formats)`; line 145 `routeFor(file, options.archive_formats)`; `pcwizard.js` line 30 normalises `o?.archive_formats` from the backend; `pcarchive.js` `pickerOptions` adds the formats to the extensions, `routeFor` returns `archive` for those. Requirements text (line 459, names zip, 7z, rar, free-space note) shows when `archives`; the old text (line 461) otherwise. Run: pcarchive, pcwizard, pcwizard.render tests, 62/62 pass (run from the repo root; run from `ui/` the render test fails with `$state is not defined`, which is a cwd mistake of mine, not a defect: `npm test` runs from root). The T03/T04 notices are in the wizard component; I only read that they exist, not that they render in a real window.
3. Old path with an empty list: run (UI tests): `pickerOptions([])` gives exe/msi/iso with the old title; `routeFor(x, [])` gives `installer`; the test "the picker keeps exe, msi and iso without archive_formats, and the Requirements step has the archive words behind it" passes. Note this now holds only for builds/mocks that send an empty list, since the real backend sends the three formats.
4. Mutation: set `ARCHIVE_FORMATS_VISIBLE = false` on the branch file (restored afterwards from a copy; `git status` clean). Result: the library test target fails to compile, `error[E0080]: evaluation panicked: assertion failed: ARCHIVE_FORMATS_VISIBLE`. The new test therefore catches the flag going back (a red build, not a red test run; same as the Engineer's red commit).

## Environment (PRO-32)
Shared target dirs did not exist before: first cargo run (root clippy, core/library/runner) took 58 s, then root tests 71 s (compile + run), src-tauri clippy + check 105 s (first build in the tauri dir). Later runs (mutation, targeted test) reused the root dir and compiled only the changed crate in seconds. CXXFLAGS set as required.

## Not verified
- No real app window, no native file dialog and its extension filter, no screenshots (`ui-shots.mjs` not run; no UI file changed).
- No real zip, 7z or rar picked or installed; BlazBlue not tried; unpack/install path end to end not exercised by me.
- Only macOS; rar on Windows/Linux builds not tested; the feature-off (no rar) build not built.
- src-tauri tests not re-run (see table).

## Doc gaps (BA/TA matters, not defects of this change)
- `docs/09-user-guide/PC-INSTALL.md` line 142 is now stale: it says the wizard chooser offers only `.exe/.msi/.iso` and archives go through Add games. Needs a BA wording.
- The Requirements sentence (PcWizard.svelte line 459) always names `.rar`; a build with the `rar` feature off offers zip/7z only, so the text would promise rar. Design/TA decision (derive the text from `archive_formats`).
