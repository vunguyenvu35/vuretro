---
id: HANDOFF-STEAM-1-S3-r1
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/01-business-analysis/spec/steam.md (REQ-STEAM-15..20, -26); docs/03-design/STEAM-1/tech-design.md (6, 6.5, 7, revision 2026-12-22: D4, 4.4 sign-in watch, 4.2 guard); docs/03-design/STEAM-1/screen-spec.md (2.7-2.9, 4.3, 4.4, 7, 9.1); docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md (seams 4, 5, install_dir); ADR-010, ADR-007
links: plan docs/08-implementation/reports/engineer/2026-12-22-plan-STEAM-1-slice3.md; STEAM-1
---
Role: engineer

# Handoff — STEAM-1 slice 3 (Play through Steam) r1
- Branch: `feature/STEAM-1-slice3-play` (from `c0e7190`; worktree `.claude/worktrees/eng-steam3`). Code commit checked: `6f8e497`; the head is that commit plus this report only (`git diff 6f8e497..HEAD --stat`: this file). Red tests: `e6034eb`. Environment: macOS (M-series), one machine.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive 6f8e497` extract: all green, see section 3.

Not to be merged before gate G-1 and before slices 1 and 2 (CD-030).

## 1. Done
- Core (`crates/core/src/steam_play.rs`, pure): L1-L3 constants (screen spec text), `PlayLimits` (6.5 values), key `steam:<appid>`, `wait_and_launch` (start `-silent` if needed, Ready wait with sign-in, `-applaunch`, wait for the game; Stop waiting = `cancelled` within 0.1 s), `Follow` (probe ≤ every 2 s, end after 5 s unseen, `ran_for` = first unseen − first seen per revision D4), `SignInWatch` (4.4), port `SteamPlayHost`.
- `GameProcess::ran_for()` default `None`; `App::quick_exit` and `finish` use it when given (others unchanged).
- `App::play_steam_game` (`crates/core/src/service/steam_play.rs`): slot taken through the wait (REQ-STEAM-17), track = key, `program_dir` = install folder; refuses non-playable (updating) and slot-taken with `busy`; `steam_game_open(key)`; `open_sign_in_watch` / `steam_sign_in_tick`.
- Adapter (`crates/library/src/adapters/steam_play/`): `ProcessMatch` strategy (`EnvPrefix` primary, `ServerCommandLine` fallback for G-1 B2), classification in Windows and Unix forms, `parse_active_user` (bool only), `SteamGameProcess` (Stop = SIGTERM, SIGKILL after 3 s, game PIDs only, re-checked; no `wineserver -k`), install folder canonicalised and required strictly inside `prefix/drive_c` (no `..`, links resolved), `SteamPlayAdapter`. No file is opened by this slice (only the process list and the `reg query` output; `steam.log` is appended).
- Shell: command `play_steam_game(key)` (`src-tauri/src/commands/steam_play.rs`): L1-L3 as `pc-preparing`, `pc-prepared`, then the existing `watch` (no window raise). macOS plugs `SteamPlayAdapter` with `PendingSource`.
- UI: `api.launchGame` routes `steam:` keys; `SteamWaitCard` (W1-W3, 1 s delay, Library corner and Home slot); PF1-PF5 in the quick-exit card's place with the Open Steam row; T12-T14 toasts; QXS1/1b/1c + Open Steam for `steam:` quick exits; `DownloadBanner` leaves Steam lines to the wait card; mock route `#steamplay=w1|w2|w3|fast|issue-<kind>`, `#quickexit=steamgame`.
- ui-shots scenarios: `library:steam-wait:w1|w2|w3`, `home:steam-wait`, `library:steam-failed`, `library:quick-exit:steam-game` (measured checks VST-34/35/41/42/43/45/46/50/52); PNGs at 1280x800 in `docs/03-design/STEAM-1/real/`.

## 2. Commands
```
cd .claude/worktrees/eng-steam3
P=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check && (cd src-tauri && cargo fmt --check)
CARGO_TARGET_DIR=$P/root cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
CARGO_TARGET_DIR=$P/root cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
(cd src-tauri && CARGO_TARGET_DIR=$P/tauri cargo clippy --all-targets -- -D warnings && CARGO_TARGET_DIR=$P/tauri cargo test)
node --test ui/src/lib/steamPlay.test.js ui/src/components/SteamWaitCard.render.test.js scripts/ui-shots.steamplay.test.mjs ui/src/lib/quickExit.test.js ui/src/components/QuickExitCard.render.test.js ui/src/lib/launchcard.test.js scripts/ui-shots.test.mjs
npm run build
node scripts/ui-shots.mjs --item STEAM-1 library:steam-wait:w1 library:steam-wait:w2 library:steam-wait:w3 home:steam-wait library:steam-failed library:quick-exit:steam-game
```

## 3. Self-check results (not a PASS confirmation)
On the clean extract of `6f8e497` (node_modules linked from the main checkout, nothing installed): fmt (root + src-tauri) ok; clippy -D warnings core/library/play/runner ok; tests: core 100 (1 ignored) + architecture 4 + service 125, library 520 (13 ignored), play 107, runner 72 (1 ignored); src-tauri clippy -D warnings ok, tests 14 ok; `npm test` 685/685 ok; `npm run build` ok. ui-shots 6 scenarios ok at 1280x800 in the worktree (UI unchanged since), and (scratchpad, not committed) at 720x800, 1000x640, Home 1920x1080.

## 4. Spec gaps (expected values not changed except where the design changed)
- `busy` on Play now has three causes (setup running, game updating, another game open), but the only string is T14 ("Steam is being set up…"). The page still shows T14 for every `busy`: **the Designer needs strings for "updating in Steam" and "another game is open"** (the same holds for slice 2's uninstall toast, TA row 2).
- My own tests changed by design rulings, not to make code pass: `ran_for` values (D4: 1200→1202, 4→6, 30→31; adapter band), and `other`→`busy` for updating / slot taken (TA conformance). The revision's tests (D4 example, sign-in watch, `busy`, install folder) were written in the same step as their code, not in a separate red commit.
- W2b is not built (reserved, no line sends it). PF log label is `Log` (SD20); the screen spec does not name one for PF.
- L2 may show while a saved login is still being restored (`ActiveUser` 0 during a tray start or self-update): G-1 B3 decides whether a grace is needed.

## 5. Not done, limits, not verified
- Seams for the merge: `IssueKind`/`SteamIssue`/limits → `core::steam` (slice 1); `SteamPlayHost` → `SteamHost`; `PendingSource` → slice 1/2 adapter (`can_play` from state, `game` from manifests); `RealPlaySys` commands (`-silent`, `-applaunch`, `reg query ActiveUser`) → slice 1's builder via `with_commands` (until then they answer "not wired"); `ProcInfo` → slice 1's; claim `"steam"` → slice 1's `CLAIM`; `setup_steam` must call `open_sign_in_watch()` on `signedOut`, `steam_tick` must call `steam_sign_in_tick()` and emit `steam-state` ready on `Ready`; slice 2's `steam_uninstall_game` must answer `busy` when `steam_game_open(key)`; `steam.log` notes are uncapped here (slice 1's capped log).
- Fixed in the path of this feature, for the PM to log: `ui/src/App.svelte` used `onPreparing`/`onPrepared` without importing them (since BASE-RETRY 8c236e1), so on `main` the page's `onMount` stops at that line (no setup card, covers, icons, menu listeners). The import is added on this branch; `main` still has the defect.
- Out of scope, for the PM to log: `vuretro-runner` test `frontend::env_tests::other_threads_do_not_count_as_nested` failed once on an earlier clean extract (98cc1ec) and passed 3 times in a row in the worktree (timing-dependent).
- Not verified: nothing was run against Wine or Steam. G-1 must confirm: B2 (whether `WINEPREFIX` shows in a process's environment through `sysinfo` on macOS; Windows vs Unix program path in command lines → `EnvPrefix` or `ServerCommandLine`), B0/B3 (`ActiveUser` non-zero after sign-in, time to Ready, behaviour during a tray start), B4 (`-applaunch` to a running and to a starting Steam; whether the game shows up under its install folder). `sysinfo` environment reading was compiled, not run against a Wine process. Pad, screen reader and reduced-motion not run.
