---
id: HANDOFF-SEC-AUDIT-1.3-r3
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/SEC-AUDIT-1.3/tech-design.md (14), docs/03-design/SEC-AUDIT-1.3/screen-spec.md
links: docs/04-wbs/context/SEC-AUDIT-1.3.md, docs/02-architecture/adr (ADR-014, Proposed)
---
Role: engineer

# Handoff — SEC-AUDIT-1.3 step 2 (E4 to E7), with SEC-AUDIT-1.2 and TEST-REAL-HOME-1, r3
- Branch: `design/SEC-AUDIT-1.3-S2`. Code head: `361fcde550113d3fd59bade4a50c35a5efe14ee9`; after it only this report and a picture. Run on: this Mac (macOS)
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Rust set on a `git archive` extract of `3577af6a`: green; after it only `QuickExitCard.svelte` (style), `scripts/ui-shots.datanotices.mjs` and this report changed, no Rust, so it was not run again. Page tests: in the worktree at the code head, because `node_modules` is not in an extract
- Page build (PRO-41): key `5fb2003dd4d5bb11`, sha256 `53fc3695...36e0`. `main` merged in at 307a46e3, not moved since
- Child agents: none. Context note updated: yes. Time of E7: not measured (limit 45 min)

## 1. Done
| Part | Commits (tests first, then code) |
|---|---|
| E4: a linked folder that could not be saved keeps its Windows games out of cleaning (N30 to N37) | 6bf496bb, e6e1fa1b, then 10e86644 |
| E5: what is damaged, what is not saved, `pending`, the last try (N4 to N9, N19, N21, N38 to N40, N43) | c5a628fc, then 6ae89742 |
| E6: command `data_notices`, event `data-notice`, the last try at every way out (N41), the mock | 17d73deb, then 4c2d4efa |
| TEST-REAL-HOME-1: the test that read real games runs only by name | b7251706 |
| E7: the notices on the page (N42, N4 to N9, VDN-1 to VDN-20) | 4153a2cd, then 1c43e8b6, 361fcde5 |
| Picture scripts start Chrome with `--use-mock-keychain`, with a test | bf3f68f8 |

## 2. How to build, run and check
**The temporary HOME is for `cargo test` only, never for a browser:** Chrome then asks for the keychain at each start. Take one picture first, with `pgrep -lx SecurityAgent` before and after; if a prompt is there, stop your own browser and report; never answer it.

Rust, from a clean worktree of the branch:
```sh
export BUILD_ROLE=tester; T=$(mktemp -d); mkdir -p "$T/src/ui/dist" "$T/home"; git archive HEAD | tar -x -C "$T/src"
C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
cat > "$T/run.sh" <<END
export CARGO_HOME=$HOME/.cargo RUSTUP_HOME=$HOME/.rustup HOME=$T/home; cd $T/src || exit 1
find crates src-tauri/src -name '*.rs' -exec touch {} +
M="--manifest-path src-tauri/Cargo.toml"; P="-p vuretro-library -p vuretro-runner"
cargo fmt --all --check && cargo fmt --all --check \$M &&
CARGO_TARGET_DIR=$C/tauri cargo clippy \$M --all-targets -- -D warnings && CARGO_TARGET_DIR=$C/tauri cargo test \$M &&
CARGO_TARGET_DIR=$C/root cargo clippy \$P --all-targets -- -D warnings && CARGO_TARGET_DIR=$C/root cargo test \$P
END
tools/build-once.sh run taskpolicy -c utility env CARGO_BUILD_JOBS=3 CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" bash "$T/run.sh"
```
Page (in the worktree, normal HOME):
```sh
tools/build-once.sh get
node --test ui/src/lib/dataNotices.test.js ui/src/lib/mock*.test.js ui/src/lib/*contract.test.js ui/src/lib/quickExit.test.js ui/src/lib/steamOpening*.test.js ui/src/lib/steamPlay.test.js ui/src/lib/shellNav.test.js ui/src/lib/playLock*.test.js ui/src/lib/appImports.test.js ui/src/components/*Card.render.test.js ui/src/components/DataNotice.render.test.js ui/src/components/SteamDialog.render.test.js ui/src/components/uiDefects.style.test.js scripts/ui-shots*.test.mjs
node scripts/ui-shots.mjs --out "$(mktemp -d)" library:data:full   # one first
```
All names: `DATA_SCENARIOS` in `scripts/ui-shots.datanotices.mjs`. Sizes: `library:data*` 1280x800 and 720x640; `home:data*` 1280x800, 1000x640, 1920x1080. A long set goes through `tools/build-once.sh run`. By hand: open the page with `#library,data=part`, then `dataMock.fail('library', 'diskFull')` and `dataMock.save('library')` in the console.

## 3. Self-check results — not a PASS confirmation
| Check | Result |
|---|---|
| fmt (both workspaces); clippy `-D warnings` src-tauri, library, runner | clean |
| Tests src-tauri / library / runner | 98 passed / 1,085 passed, 32 ignored / 136 passed, 4 ignored |
| Touched page tests (command above) | 403 passed |
| Data scenarios | all ok: Library at 1280x800 (4 of them also at 720x640), Home at three sizes; `*:data-playing` at 1280x800 only |
| Older scenarios of the shared card: 6 `quick-exit`, `home:empty`, `library:steam-opening:failed` | ok |
| `library:steam-opening:order`, `library:steam-opening:lift` | **FAIL, and the same on plain main 307a46e3** ("playing is 0"): for the backlog, not fixed |
| Red before the code | E5: 19 of 23 new tests; E6: 5 of 5 in src-tauri; E7: 20 of 22 (VDN-1 and VDN-19 held already) |
| Deliberate breaks | E5: 6 caught, E6: 4 caught; E7: none made |

At 1920x1080 three scenarios first failed because the browser did not answer (temporary HOME, keychain prompt); each passed once with the fixed script. Three pictures are in `docs/03-design/SEC-AUDIT-1.3/real/`; Those and one at 720x640 I compared with the mockup by eye, the others by the measured checks. Found that way and corrected (361fcde5, check red first): the file names of cards 9 to 11 were too bright, and card 11 broke them over two lines.

## 4. Points for the TA and the Designer (expected values not changed)
- TA (C2), deviations from design 14: (1) `JsonStore` keeps its own `paths`; (2) own new tries are logged only for a new cause; (3) one listener; (4) `id` is a number; (5) an invalid byte counts its library entry as damaged; (6) the last try has a third place, `RunEvent::Exit`, and is made once for each run. ADR-014 is still Proposed. N32 is red only for a game folder made after the change
- Designer: the app is dark only, so there are no light pictures; two damage cards at once show settings before library (my reading of sections 3 and 6); the toast "saved now" for one file can show while the card for the other is still there

## 5. Not verified, risks
- The real app was not started: the event reaching the page, Show in folder in Finder, and closing by menu, window, Dock, logout or the restart of an update
- A really full disk, a hanging or removed drive, a screen reader; Windows and Linux
- `node_modules` is taken from the main checkout, so `build-once.sh` prints that `node_modules/.package-lock.json` is missing in the worktree
- Ignored tests in `pe_icon.rs`, `steam/engine_copy.rs`, `steam/tests.rs` still build paths from HOME: never run `--ignored` as a whole

## 6. Rules broken on the way
- E5: one `cargo test` ran with the real HOME, and a test read two real games; that led to TEST-REAL-HOME-1
- E7: the whole page suite (979 tests: 978 passed, 1 failed, fixed after) and the first picture sets ran outside the build lock; the picture runs with a temporary HOME caused the keychain prompts
