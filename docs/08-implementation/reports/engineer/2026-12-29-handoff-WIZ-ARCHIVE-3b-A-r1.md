---
id: HANDOFF-WIZ-ARCHIVE-3b-A-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (11e, 11f); docs/03-design/WIZ-ARCHIVE/screen-spec.md (S14)
links: docs/04-wbs/context/WIZ-ARCHIVE.md; docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-step3b.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE 3b-A r1
Slice 3b-D changed this (section 6): the branch to test is now `design/WIZ-ARCHIVE-3B-D`.
- Branch: `design/WIZ-ARCHIVE-3B`, from main 8640b5d2, with `design/WIZ-ARCHIVE-RESUME` (2e1a23d7) and `wiz-archive-step3b` (48137f1e) merged in, both `--no-ff`. The old branch was not moved. Code under test: 0e2ac875 (tree 8622a1f4); after it only documents. Run on: macOS, one Mac.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The checks ran in the worktree, not on an extract (PRO-40).
- Estimate 40 min; actual about 14 min, waiting for the build lock included. No child agents. Context note updated: yes.

## 1. Done
| Part | Where |
|---|---|
| Both conflicts resolved as 11f says; both sides kept | `native_installer.rs`, `main.rs` |
| The order at quitting: Steam closing, the question, stop the unpack, close Steam, quit | `closeguard.rs` (`on_exit`), `main.rs` (`on_run_event`, `ask_to_quit`) |
| Our own item "Quit Vuretro", Cmd+Q (covers QUIT-CMDQ-STEAM-1 of the backlog, as code) | `menu.rs` |
| An update is refused while an unpack runs, before anything is asked for or downloaded | `commands/update.rs` |
| `quit_step` and its test went; the cases are in Q5 | `commands/steam.rs` |
| `install_update` row, changelog | INTERFACE-SPEC, CHANGELOG |

## 2. How to run and check
```sh
C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
lockf -k $C/.one-build taskpolicy -c utility env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=$C/tauri \
  CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" \
  cargo test --manifest-path src-tauri/Cargo.toml -- closeguard q6_ q7_
```
`src-tauri` needs `ui/dist`: run `npm run build` once in a new checkout.

## 3. Self-check results — not a PASS confirmation
| Check | Result |
|---|---|
| Q1 to Q7 at 204fd88a, before the code | 7 failed, as they should; the 32 others of the filter passed |
| `cargo fmt --check`, both workspaces | ok |
| clippy `-D warnings`, all targets: core, library, runner, play; then src-tauri | ok |
| tests: core, library, runner, play; then src-tauri | ok: 1755 passed, 0 failed, 35 ignored |
| `npm test`, pictures | skipped: no file of `ui/` changed |
| The repeat for DEF-WIZA3B-04 | skipped: slice 3b-B, the Tester's |

main went on to b42c0552 meanwhile (QUICKEXIT-EMULATOR-1: three files of `ui/`, and documents). `git merge-tree` finds no conflict; it is not merged in here.

## 4. Deviations and gaps
- **For the TA (answered, section 6): a restart cannot be held.** 11f says that the Steam step stays for an update and that the app restarts after it. tauri 2.12.6 ignores `prevent_exit` when the code is `RESTART_EXIT_CODE` (`src/app.rs`, `ExitRequestApi::prevent_exit`), so the app restarts at once and Steam stays open until the next start takes it over. It is the same on main today. `on_exit` answers as Q4 asks, but the answer has no effect there. A way out would be to close Steam in `install_update` before `app.restart()`; not built, because it is not in the design. By reading only.
- **For the Designer (answered, section 6):** confirm "An archive is still being unpacked. Install the update when it is done." The About window writes "Could not check: " before every update error, so this one too.
- **For the final review:** the question at quitting is the system's dialog (option A, on the TA's recommendation).
- **For the TA:** ARCHITECTURE.md (Quit) and the diagram `seq-steam` still name `quit_step`.

## 5. Not verified
- The real app: Cmd+Q, the menu, the red button, each with and without an unpack and Steam; that the dialog comes to the front; that Steam really ends after Cmd+Q. That the ready-made Quit item misses `ExitRequested` is the TA's reading.
- What `main.rs` does with each answer has no automated test; only the decision has.
- A real update; two real app processes and the lock; a kill during an unpack, then a start (3b-C).
- Windows and Linux.

## 6. Slice 3b-D (same day): the rulings on section 4
Branch `design/WIZ-ARCHIVE-3B-D`, from 695dc825 with main 921d2000 merged in (one conflict, in the changelog; both sides kept). Code under test: 0b7551da, tree baac3a1c; after it only documents.

| Done | Where |
|---|---|
| A restart by an update answers `Allow` before anything is looked at: no window hidden, Steam left running | `closeguard.rs`, comment in `main.rs` |
| About says "Could not check" or "Could not install" by the action, for any error | `update.svelte.js` (`failed`), `AboutDialog.svelte` |

**Expected values changed, because the TA's ruling did:** Q4 (a restart with Steam running gave `CloseSteam`, now `Allow`) and the restart half of Q3 (`Hold` while Steam is closing, now `Allow`, checked in Q4). The old last case of Q4, an ordinary quit after Steam was closed, stays covered by Q2 and Q5.

| Check | Result, not a PASS confirmation |
|---|---|
| Q4 and the new `AboutDialog.render.test.js` before the code (36648d0b) | both failed, as they should |
| `cargo fmt --check`, both workspaces; clippy `-D warnings` and all tests of src-tauri | ok; 75 passed, 0 failed |
| `AboutDialog.render`, `updateNotice`, `appImports` tests | 18 passed, 0 failed |
| `npm run build` | ok |
| core, library, runner, play | skipped: this slice does not touch them. With the newer main they were not run together; 3b-A ran them on 0e2ac875 |
| the whole `npm test`, pictures | skipped: scoped; About has no ui-shots scenario |

Not verified: a real update with Steam open, and that the new version takes Steam over; the About window in a page or the real app (drawn on the server side only; the button is there and not disabled, and the check runs again, but no press was made).
