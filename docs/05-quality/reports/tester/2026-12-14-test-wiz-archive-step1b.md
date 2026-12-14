---
id: TEST-WIZ-ARCHIVE-1B-r1
status: final
date: 2026-12-14
author-role: tester
sources: branch wiz-archive-step1b head 188344e (worktree .claude/worktrees/eng-wizarchive-1b, from main b8ba902); docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-step1b.md; docs/01-business-analysis/spec/wiz-archive.md; docs/03-design/WIZ-ARCHIVE/tech-design.md (4.2, step 1b)
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step1.md
---
Role: tester

# Test report: WIZ-ARCHIVE step 1b (game root, REQ-WIZA-18 / RULE-WIZA-07, G-1), round r1

## Verdict: PASS (headless, synthetic archives only)
0 blocker, 0 major, 0 minor defects; 4 observations (section 6), none blocks. Not verified: the real archive, rar, the wizard flow, Windows/Ubuntu (section 7).

## 1. Scope (CD-006)
`git diff --name-only main`: `crates/library/src/adapters/wine_installer.rs`, `crates/library/src/archive/decide.rs` (new), `crates/library/src/archive/mod.rs`, the Engineer's handoff. Rust only, in vuretro-library (direct dependent: vuretro-runner; src-tauri also builds the library). No UI, no docs checks. Full suite not run (not asked).

## 2. Checks (CXXFLAGS set as in AGENT.md; worktree, read-only use)
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean (only an existing minifb build-script warning) |
| `cargo test -p vuretro-library -p vuretro-runner` | run: library 240 passed, 0 failed, 11 ignored; runner 72 passed, 0 failed, 1 ignored |
| `cargo check --manifest-path src-tauri/Cargo.toml` | run: finished clean |
| Read the diff (3 Rust files) | run |
| CI | skipped: CI is off (user, 2026-12-07); local checks only |
| Full suite, other crates | skipped: not asked ("test all"); scope above |

## 3. Own cases (scratch copy of the worktree in the scratchpad, never in the branch; synthetic data only; no archive from the user's Downloads; no file of any archive read or run). Each case on zip AND 7z (built with `sevenz_rust2::compress_to_path`, the project's writer) through `unpack_into_game`; the same probe run on a copy with main's code for the old-vs-new comparison.
| Case | Result (new code; same on zip and 7z unless noted) |
|---|---|
| BlazBlue root (.url, Read Me.txt, Run Me!.bat, `BlazBlue Centralfiction/` with BBCF.exe, data/, Digital Extras/ pdf + mp3, steam_api.dll, steam_api.rne, steam_emu.ini) | run: game = BBCF.exe, data/, Digital Extras/{m.pdf,s.mp3}, 3 steam files; the 3 loose files gone; one level less. Main: game/BlazBlue Centralfiction/... with all 3 loose files (the bug). `is_preinstalled(BBCF.exe)` true: run (the Engineer's zip test, which passed; I did not re-assert it on the 7z; the 7z tree is identical so the result is the same) |
| Only loose files (a.exe, b.dat, c.txt) | run: top is game, c.txt removed |
| Upper-case ignored (.TXT, .Bat, .JPG, .NFO) beside G.exe, d.dat | run: all four removed |
| Scene/redist folders beside a real folder (Crack, Redist, CommonRedist, _CommonRedist, vcredist + n.txt + Game/) | run: game = Game's content, scene folders and n.txt gone |
| DirectX, PhysX, EasyAntiCheat beside Game/ | run: NOT treated as scene folders: top is the game, `Game/` kept nested (see O-1); nothing removed, nothing lost |
| Scene-named folder alone holding the game (`Fix/a.exe`, `Redist/a.exe` + x.txt) | run: its content is the game; x.txt removed |
| Two scene folders only (Crack, Update) | run: top kept whole, nothing removed |
| `Update Game`, `Support`, `Fix Me` names | run: kept (beside Game.exe; alone; `Fix Me/` holding the game becomes the game). A real `Crack/` beside them is removed |
| Nested single folders: 3 levels (`a/b/c/g.exe`) | run: game = c's content; the loose a/n.txt not carried |
| 4 levels (`a/b/c/d/g.exe`) | run: stops at 3, game holds `d/g.exe` (as designed: at most 3) |
| `Game.exe` + `data/` at top; `w/Game.exe` + `w/data/` | run: no descent into data/ (top; and `w` level) |
| Case-insensitive collisions (`Game/` and `game/`, `CRACK/` and `crack/`) on macOS | run: no panic; contents merged by the file system, same as main; CRACK/crack pruned |
| Empty zip, empty 7z | run: Ok, empty game folder, same as main |
| Only ignored files (a.txt, b.url) | run: Ok, empty game folder (main kept the two files); see O-3 |
| Pre-existing single directory (`megaman/M.exe` + ogg/, `g/readme.txt` + data.bin) | run: identical to main |
| Installer-shaped top (setup.exe, data1.cab, Redist/, Installer/) | run: Redist/ and Installer/ now removed (main kept them); see O-2 |
| Unit cases of `game_root` (14, Engineer's) | run: pass (inside the 240) |

## 4. Mutation checks (scratch copy; each restored)
| Mutation | Caught by |
|---|---|
| Remove the prune loop | run: 2 archive tests fail (`loose_notes_and_scene_folders...`, `a_game_inside_a_scene_named_folder...`) |
| Change the ignored list (`bat` replaced) | run: 1 pure test fails (`ignored_files_are_known_by_their_extension_in_any_case`); the BlazBlue archive test does not notice (the `.bat` is simply not moved when the folder is descended into), see O-4 |
| Scene folder by substring (`contains` of the scene names) | run: 1 pure test fails (`scene_and_redistributable_folders_are_known_in_any_case`, which also pins `Update Game`, `Support`) |
| G-1: delete the `remove_dir_all(&game)` on failure | run: `a_failure_after_the_unpack_removes_the_game_and_leaves_no_marker` FAILS. The G-1 test does bite |
| G-1: also drop the marker cleanup on failure | run: NOT caught (O-4: the "no marker" assert is vacuous because the marker path is a directory in that test) |

## 5. Never read or run an ignored file
Read: `decide.rs` uses names and sizes only (no `fs` call). `list_files` uses `read_dir`, `metadata` (size, no open); the prune uses `symlink_metadata`, `remove_file`, `remove_dir_all`. Links are not followed. No call opens, reads or runs a kept or removed file. The extractor writes the ignored files to staging (unavoidable) and they are then removed. Run: the scratch probes never ran or read anything from the synthetic archives either.

## 6. Spec, behaviour change, observations
- Behaviour change for existing archives with files at the top (ignored loose files and scene/redist/installer-named folders are now removed from the game folder): the spec approves the loose files (REQ-WIZA-18, RULE-WIZA-07, RULE-WIZA-15, confirmed by the stakeholder 2026-12-14); the tech design (4.2) states explicitly that at the root "ignored loose files and ignored scene folders are removed from staging" (`prune_ignored`). The spec text of REQ-WIZA-18 names only loose files and the shorter list (.url .txt .nfo .diz .bat .sfv .md5 .jpg); the extra extensions (.cmd .jpeg .png .lnk .vbs .ps1) come from REQ-WIZA-55 and the design. The removal of scene folders rests on the design, not on a REQ line: acceptable, but the BA may want REQ-WIZA-18 to say it.
- Does anything rely on keeping those files: grep of `crates/library/data/pc_games.json` (41 lines; no `.bat/.txt/.png/...`, no Redist/Installer/Update/Patch/Fix name), of the tests (the other unpack tests use plain .exe/.dat/.ogg files; existing tests unchanged and green) and of docs (`unpack_into_game` appears only in the design/handoff docs and the backlog; no doc promises keeping those files). The callers of `unpack_into_game` in `wine_installer.rs` (lines ~1794, 2441) and `windows_pc.rs` (108) use it for disc archives and then `pc_recipes::for_disc`; no recipe names a removed file. Not verified on a real disc archive.
- O-1 (observation): `DirectX`, `PhysX`, `EasyAntiCheat` (and `vcredist` only by the `redist` substring) are in RULE-WIZA-05 but not in the design's list that `is_scene_folder` follows, so one of them beside a real folder stops the descent (the game ends in `game/Game/...`). Safe direction (nothing lost); the later `decide` step must handle a nested game. Matches the design and REQ-WIZA-55's list; recorded for the TA/BA.
- O-2 (observation): `Installer/` and `Redist/` at the top of an installer-shaped archive are removed; an installer that needs its own `Installer/` data folder would break. Per the design; the step that wires the wizard flow (installer case) should not use this prune on installer archives, or the TA should confirm. Also applies to disc archives via `unpack_into_game`.
- O-3 (observation): an archive of only ignored files gives an empty game folder with a success result (main kept the files). Later steps must treat an empty game as "no program". Not a defect today (the wizard does not call this yet).
- O-4 (observation, test strength): the G-1 test proves the game is removed but its "no marker" assertion cannot fail (the marker path is a directory); and the BlazBlue archive test does not pin `.bat`. Both are covered by the pure test or by logic, so no action required; the Engineer may tighten if convenient.

## 7. NOT verified / not run
- The real BlazBlue archive (not touched, as instructed); only synthetic archives of its layout (the exe was tiny, not 8 MB; the size plays no part in `game_root`).
- rar (not built; no writer), the wizard flow (does not call `game_root` yet), a real disc archive, a real full disk.
- Windows and Ubuntu (macOS only; case-insensitive-collision behaviour seen only on the macOS file system; a case-sensitive file system would keep `Game/` and `game/` as two folders, which `game_root` treats as two real folders, covered by a unit test).
- The full suite and other crates (CD-006).

## 8. Defects
None. No defect reports written.
