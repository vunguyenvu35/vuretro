---
id: HANDOFF-STEAM-1-SLICE4-r1
status: ready for the Tester
date: 2026-12-29
author-role: engineer
sources: docs/03-design/STEAM-1/slice4-list.md, docs/01-business-analysis/spec/steam.md (REQ-STEAM-27)
links: docs/02-architecture/adr/ADR-013-steam-opening-and-engine-notice-in-status.md
---
Role: engineer

# Handoff: STEAM-1 slice 4, r1

- Branch: `feature/STEAM-1-slice4`. Head with all code and guide changes: `082e88c`; this report is the only commit after it. Environment: one Mac.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive` extract of `082e88c`: all passed (section 3).
- Estimate 45 minutes, actual about 15. Child agents: none. Context note: STEAM-1 has none, and none was made.

## 1. Done, by list number

- **G1 to G8:** all. The guide parts are in PC-INSTALL.md ("Steam"), TROUBLESHOOTING.md ("Steam (Mac)") and USAGE.md. That saves which are only on this Mac are lost stands at both places that explain **Remove Steam…** (PC-INSTALL, USAGE "Backup").
- **Dock lines after DEF-035:** read again and left as they are; they describe the usual case, which DEF-035 makes more reliable. See finding 1.
- **K1:** Rust test `the_names_the_page_knows_are_the_ones_the_app_sends`, shared file `ui/src/lib/steam.contract.json`, page test `ui/src/lib/steam.contract.test.js`. The two sides agree today: no defect. The Rust list and its `match` without `_` come from one macro, so they cannot differ.
- **C1 to C6:** all. Nothing was dropped.
- One file the list does not name: `package.json`, where the new page test is added to `npm test` (it lists its files one by one).

CHANGELOG: no line, nothing in the app changes.

## 2. How to check

```bash
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/steam-slice4 CARGO_BUILD_JOBS=4
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
export TAURI_CONFIG='{"build":{"frontendDist":"<folder with an index.html>"}}'
cargo fmt --all --check && (cd src-tauri && cargo fmt --check)
cargo clippy -p vuretro-core -p vuretro-library --all-targets -- -D warnings
cargo test -p vuretro-core -p vuretro-library
(cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test)
node --test ui/src/lib/steam*.test.js
npm run build
node scripts/docs-linkcheck.mjs | grep 09-user-guide   # nothing
# K1 bites: in a throwaway copy change a name in crates/core/src/steam.rs or steam_play.rs, then
(cd src-tauri && VURETRO_WRITE_CONTRACT=1 cargo test the_names_the_page); node --test ui/src/lib/steam.contract.test.js
```

## 3. Self-check results (not a PASS confirmation)

| Check | Result |
|---|---|
| fmt, both workspaces | clean |
| clippy `-D warnings`: core, library, app | clean |
| tests of core and library | no failure; 26 ignored, as marked in the code |
| tests of the app crate | 52 passed |
| page tests of Steam (modules and components) | 172 passed |
| `npm test` (wider than needed) | 903 passed |
| `npm run build` | built |
| docs-linkcheck | exits 1 with 156 problems, none in the three guide files; not compared with a run on the base |
| K1 with a wait line, a kind, a step and a state renamed in a throwaway copy | the Rust test failed; with the file made again, all 5 page tests failed |
| K1 with a new `IssueKind` | does not compile |

Skipped: clippy and tests of the other crates that use core (play, runner and others), because only comments change in core and library.

## 4. Spec gaps

None that stopped the work. No expected value of an existing test was changed.

## 5. Found beside the list (not changed), and not verified

1. When a Dock setting still cannot be written at the second try (DEF-035), only `steam.log` says so. The guide does not describe that run.
2. A backup (**Back up…**) holds `saves/` only, so not the saves of Steam or Windows games. Neither the USAGE text on backups nor the new Steam part says it. It matters to someone about to remove Steam.
3. TROUBLESHOOTING, "OnlineFix files were found": the advice to use "a release with a built-in Steam emulator" sits badly with REQ-STEAM-03 (no crack, no source). The list says the advice stays.
4. "Steam did not open" has a third text, when Steam has closed since ("Steam's window did not appear, and Steam is closed now."). The list names two, so the guide has two.
5. TROUBLESHOOTING section 5 (how to report a bug) does not name the Steam logs.

Not verified: the guide was checked against the code, not in the running app, and nobody new to Steam here has read it. No Steam, Wine or app was started. Windows and Linux were not run.

## 6. Fix round (r2, after the Tester's r1, `b36d4ab`; documents only)

- **D1:** USAGE ("Backup, restore and export", and the line under the table of section 9), PC-INSTALL ("See the space Steam takes, or remove it") and TROUBLESHOOTING (section 4, step 2) say that a backup leaves out the saves of Windows and Steam games, and what to do instead. True by `crates/core/src/backup.rs` (`includes`: `settings.json`, `library.json`, `config`, `dats`, `saves`, `covers`; nothing of `native/`), so native games are named too. Places named: **Open folder ▸ Game data** (`tool_folder`, "the folder that holds everything of it") and Steam's `native/steam/prefix/drive_c/`. The code knows no save folder of a single Steam game, and the guide says so.
- **D2:** the third text of "Steam did not open" has its row. **D3:** the Steam logs are in section 5.
- This closes points 2, 4 and 5 of section 5 above.
- Re-check: read those lines; `node scripts/docs-linkcheck.mjs | grep 09-user-guide` prints nothing. Trial merge with `design/DATA-SAFE-SAVES-1`: result in the hand-back.
- Not run: cargo and npm (documents only). Not tried: copying such a folder and putting it back.
