Role: tester

# Test report: UI-PCART steps 4 and 4a (round r1)
- Date: 2026-12-15. Branch `ui-pcart-core`, head bceb43d (red tests 883bbd1), base e2fc326. macOS arm64, local only (CI off).
- Source: a clean `git archive bceb43d` extract in the scratchpad (not the worktree). Handoff, spec and TA design read.
- Defects: DEF-PCART4-01 (major), DEF-PCART4-02 (minor): `2026-12-15-DEF-PCART4-01-icon-tmp-removal-untested.md`, `2026-12-15-DEF-PCART4-02-tauri-fmt.md`

## Verdict: FAIL (1 major, 1 minor)
Behaviour and code are right as far as tested; the failure is a test gap on a requirement (the task's mutation criterion) and a failed src-tauri fmt. Both fixes are small. A second FAIL would escalate to level 2 via the PM.

## Scope (CD-006)
`git diff --name-only e2fc326 bceb43d`: crates/core (ports, service, tests), crates/library (archive, mod, pc_art, store, windows_pc, wine_installer, lib, pe_icon, tile_icon), src-tauri (covers.rs, main.rs), 2 Engineer docs. No `ui/` file: no npm. Rust checks on core, library, runner (dependent), src-tauri.

## Checks
| Check | Result |
|---|---|
| `git status --porcelain` in the worktree | run: empty (clean, nothing left uncommitted) |
| clean archive extract of bceb43d | run: ok |
| `cargo fmt --all --check` (root) | run: ok |
| clippy -D warnings core, library, runner, all targets | run: ok |
| tests core | run: 64 + 4 + 104 passed |
| tests library | run: 453 passed, 13 ignored (as before) |
| tests runner | run: 72 passed, 1 ignored |
| src-tauri `cargo fmt --check` | run: FAIL, DEF-PCART4-02 (main.rs import wrap) |
| src-tauri clippy -D warnings, all targets | run: ok |
| src-tauri tests | run: 5 passed |
| src-tauri `cargo check` | run: ok |
| npm build / UI tests | skipped: no `ui/` file in the diff |
| full suite | skipped: not asked ("test all") |

Note: the shared cargo target gave a stale build ("cannot find trait PcArt") twice after another tree built; `touch` of core/library lib.rs fixed it each time (as warned). Results above are from the rebuilt runs.

## Spec checks
- REQ-PCART-13 thresholds: existing tests cover 31/32 px, 98 % and 5.005 % transparent, alpha 31, flat, disc, 2/3/4 colours. Extra probes of mine (integration test in the extract only, not committed; deleted): 31 vs 32 px, exactly 205 opaque of 4096 usable and 204 not, alpha 32 counts and 31 does not, 2 and 3 colours unusable and 4 usable, same 4-bit nibble = one colour, one channel with spread above 8 and the others flat is usable (the spec says each of R, G, B below 8 for flat), non-square icon does not panic: all 5 probes pass. Note: the standard-deviation boundary itself (7.x vs 8.x) is not tested exactly; only well-below and well-above (run: partial).
- Real icons BBCF and NFS13: `the_real_icons_of_bbcf_and_nfs13_stay_usable_and_square` ran for real (no "skipped" line; the exes exist under Application Support, read only, none run or modified): both usable, square, 32 <= size <= original. Exact sizes not recorded.
- REQ-PCART-15 trim: square, never below 32 px: tests plus my probes (32 px picture in 128 trimmed to 32; 31 px picture not trimmed, stays 128): pass.
- REQ-PCART-26 mutation (on the extract, restored after): remove `.icon` removal in `remove_cover`: killed (store test). Remove `.icon` exclusion and `.icon.tmp` exclusion from the backup: killed (`a_backup_with_covers_leaves_out_the_program_icons`). Remove the pre-patch hook in `windows_pc::patch_game_program`: killed (`the_icon_of_a_game_is_kept_before_its_program_gets_the_app_icon`). Remove the `.icon.tmp` removal in `remove_cover`: SURVIVED, DEF-PCART4-01.
- Pre-patch hook: `cache_icon` is called before `patch_program` in `patch_game_program`, the sole caller path in `prepare`; read and mutation-checked.
- API contract (read; the Tauri commands are not run in a window): `get_pc_icons` returns map path to `Option<data URL>`, null = no icon (`Some(None)` of `kept`), absent = unknown (`None`); never reads a program; `pc_icons` and `request_pc_icons` filter by `is_pc_entry` (runtime "wine") so other games are ignored; events `icons-updated` (game path) per game and `icons-done` at the end; a new request replaces the waiting one; one worker at a time. Core tests with a fake port pass. The data URL format has a unit test. Observed risk (not a defect): if `art.make` panicked, `running` would stay true and later requests would never start a worker; no test for it.
- Fixture changes: `git diff e2fc326 bceb43d` read: removed lines are only fixture inputs (`halves` icon from 2 to 4 colours; `pe_icon::tests::program()` replaced by new `fixtures::usable_program()` in three tests). No `assert` line or expected value was removed or changed in the existing tests; the new tests are additions. Confirmed.
- Stale cache and zero-byte semantics from steps 1-3: the existing tests (hit without re-reading, stale mtime re-read, unreadable program keeps old icon, zero byte = no icon, app-patched exe not read) all pass unchanged; new tests add the judged "no icon" as a zero-byte file.

## Known gaps, judged (not decided)
- Native games' `.icon` not removed by `remove_native_game`: acceptable for this step. By reading, nothing makes an icon for a native game key yet (`icon_for` is reached only from the port with an `Entry` path, and `cache_icon` from the Windows prepare with the game's disc path). Revisit when native games get icons (backlog).
- Windows without Wine: acceptable for this step; the hook is OS-neutral and tested on macOS only. Not run on Windows or Linux.

## Not verified
No UI and no real app run (no page, no real Tauri window, events not observed live); the design gate does not apply (no screen in this step). Not run on Windows or Linux. Exact std-dev boundary (8.0) not probed. BBCF/NFS13 only asserted by the Engineer's loose bounds. No npm (no ui change).
