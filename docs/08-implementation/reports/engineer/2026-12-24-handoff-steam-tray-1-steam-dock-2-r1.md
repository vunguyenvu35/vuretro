---
id: HANDOFF-STEAM-TRAY-1-STEAM-DOCK-2-r1
status: draft
date: 2026-12-24
author-role: engineer
sources: docs/01-business-analysis/spec/steam-engine-patch.md; docs/03-design/STEAM-TRAY-1/tech-design.md section 16; CD-038; CD-041
links: STEAM-TRAY-1; STEAM-DOCK-2; ADR-012
---
Role: engineer

# Handoff: STEAM-TRAY-1 + STEAM-DOCK-2, one change, r1

- Branch: `feature/STEAM-TRAY-1`, worktree `.claude/worktrees/eng-steamtray`. Head tested: `2888eff`. This report is the only commit on top of it.
- `main` at `15eac09` is merged in; the only conflict was in the changelog, and both sides were kept. Environment: one Mac, Apple silicon, macOS 27.2.
- Clean handoff (PRO-34): fmt and the library, runner and src-tauri tests ran on a clean `git archive` extract of `2888eff`. Clippy and R-01 to R-03 ran on an extract of `132b930`, before that merge; `crates/`, `src-tauri/`, `vendor/` and the root Cargo files are identical in both. `git status --porcelain` is empty after this commit.
- Earlier handoffs, for detail: [STEAM-TRAY-1](2026-12-23-handoff-steam-tray-1.md), [STEAM-DOCK-2 app side](2026-12-23-handoff-steam-dock-2-app.md) (its section 6 is now done), [the Mac driver r3.1](2026-12-23-spike-winemac-r3.md).

## 1. Done

| Commit | What |
|---|---|
| `132b930` | **The driver swap, one revertable commit.** `winemac.so` r2 to r3.1, the second patch, `build.sh`, `SOURCE.md`, `SHA256SUMS.txt`, `STEAM_WINEMAC`; the user guide, changelog, notices and SECURITY-PRIVACY row |
| `f27e389` | Steam's helper gets `DockWhileWindow` = `y` before a cold start; Open Steam offers Steam the front until its window comes |
| `624da80`, `0221b0f` | docs only: the r3.1 report; the BA's approved spec, unchanged |
| before `f5ba3ea` | STEAM-TRAY-1, tested by the Tester in r1 and r2 |

In the swap, U-27 and U-28 lost their `#[ignore]`. U-01's expected SHA and size are now r3.1's, as tech design 16.3 asks. No other expected value changed.

**Way back:** `git revert 132b930` applies cleanly on `2888eff` and brings back the r2 driver (SHA checked, not built or tested): Steam's icon then stays after a close.

## 2. How to check

```sh
W=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-steamtray
X=$(mktemp -d) && git -C "$W" archive feature/STEAM-TRAY-1 | tar -x -C "$X" && cd "$X"
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/extract-steamdock2
cargo fmt --all --check
cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test -p vuretro-library -p vuretro-runner
# R-01 to R-03: read the installed engine, start no Wine
T=adapters::steam::engine_copy::tests
cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture $T::real_steam_engine_copy_on_the_installed_engine
cargo test -p vuretro-library --lib -- --ignored --exact --nocapture $T::real_a5_exports_of_the_patched_and_stock_winemac
cargo test -p vuretro-library --lib -- --ignored --exact --nocapture $T::real_a1_imports_resolve_against_the_installed_engine
export CARGO_TARGET_DIR=$CARGO_TARGET_DIR-tauri
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
# M-01, about 80 s per build; each must end in 84012d6271213eb48478732e34de73732e67bc92141b77c18741ea1749263983
TAR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/wine-spike-r31-20261223-backup/dl/wine-10.0.tar.xz
for r in a b; do sh vendor/wine-winemac/build.sh "$TAR" "$X/m01-$r"; done
```

## 3. Self-check results (not a PASS confirmation)

| Check | Result |
|---|---|
| fmt, root and src-tauri | clean |
| clippy `-D warnings`: library, runner, src-tauri | clean |
| library tests (U-01 to U-30 among them) | 677 passed, 0 failed, 21 ignored |
| runner tests | 72 passed, 0 failed, 1 ignored |
| src-tauri tests | 34 passed, 0 failed |
| R-01, the copy on the installed engine | passed: 110 ms the first time, 10 ms after that, about 2.3 MB; only `winemac.so` differs from the installed engine |
| R-02, exports | passed: only `_macdrv_functions` is missing against stock, as ruled |
| R-03, imports | passed: 37 from ntdll, 65 from win32u, none missing |
| M-01, the vendored `build.sh` twice | both `84012d62…`, equal to the vendored file. Run in a scratch clone whose `vendor/wine-winemac/` is the committed one |
| UI tests, `cargo check --workspace` | not run: `ui/`, `scripts/` and `package.json` are identical to `main`, and no crate depends on `vendor/wine-winemac/` except the library |

Run on 2026-12-23 with this same `winemac.so`, Steam signed in, in the test prefix: 32 of 32 scripted closes took the icon away, about 1.5 s after the window went.

## 4. Departures and spec gaps

- `front.rs` and `commands/steam.rs` changed for Open Steam; tech design 16.1 says nothing in `src-tauri` changes.
- The spec (section 14, not verified) still says r3.1 has not run with Steam. The soak came after that text. For the BA.
- `SECURITY-PRIVACY.md` now names the r3.1 SHA and STEAM-DOCK-2. For the TA to read.

## 5. Not verified before the merge

**The team could have done these, and did not finish them:**
- AC-T11: five starts are asked, two were made with r3.1 (one with the new value, one without).
- AC-T20: Steam on the stock engine was not run with r3.1's values in place.

**Only the user can check these**, on a build of `main` with their own Steam:

1. **First: close Steam's window with its X while Steam is the active app.** The icon should go within about 2 s, Steam should leave Cmd-Tab, and another app should come to the front with its own menu bar. All 32 scripted closes had Steam in the background, so this path never ran on r3.1; an earlier build failed at a real close (AC-A6, AC-T19).
2. **Open Steam** in vuretro after that close: one icon, the window in front, typing works without a click. Three times (AC-A5, AC-A6).
3. **Minimize**, then click the icon: the window comes back (AC-A7).
4. **Hide**, by Cmd+H and by Hide in the menu: the icon stays for 5 s or more, and a click shows Steam. By reading, the Cmd+H keys may do nothing in Steam (AC-A7, AC-T22).
5. **Click the icon and switch apps** three times: the icon stays (AC-T23).
6. **Full screen**: the icon stays; closing from full screen leaves no empty Space (AC-T17).
7. **A game with Steam's window closed**: only the game's icon, keys work without a click, no Steam icon after Stop (AC-A8). If a Steam notification appears during it, does the game keep the keyboard? The TA names this as the one case that does not fail safe (AC-T16).
8. **Sign-in to main window, and Big Picture**: the icon does not flicker (AC-T15).
9. **Quit vuretro with Steam's window closed**: no Steam or Wine process is left (AC-A3, AC-A9).
10. **The five checks of CD-038**: library, store and an install; 5 starts; Open Steam; 5 minutes of a game in full screen; one D3D11 game from Steam. Also AC-A1, AC-A2 and AC-A4.

If the icon stays after a close, note the time. The app runs Steam with Wine's messages off, so `steam.log` will not say why. By reading (not tried), starting vuretro with `VURETRO_WINEDEBUG=err+all,trace+dockpresence` puts the driver's reasons there.

Limits: one Mac and one Steam build; the packaged app was not built; nothing ran on Linux or Windows.

---

# Addendum for the handoff report

## Team checks on r3.1, 2026-12-24, 08:01 to 08:12
G-1 test prefix, all three values set and read back, Steam signed in by itself. The `winemac.so` used is `84012d62…`, byte-identical to the vendored file on the branch.

**AC-T11: five new cold starts, 5 of 5.** These are counted apart from the soak's 32 closes and yesterday's two starts.

| Point | Result, the same in all five |
|---|---|
| Steam processes in the Dock | exactly one, the helper; never more than one at any look during startup (about one look per second) |
| One close by command | icon gone 1.50 to 1.58 s after the window |
| One reopen by command | icon and window back |
| Retries, lost timers, mac driver errors, crash reports | none |

- One misread happened, in start 2 while the window was shown. The driver repaired it within 2 ms and the icon stayed.
- Steam was again in the background at every close. **Closing with the X while Steam is active is still untested**, and stays the user's first check.

**AC-T20: one start on the stock engine, as expected.** Two Steam processes were in the Dock (`steam.exe` and the helper). Both were still there 4 s and 14 s after the close, and after the reopen.

**Menu-bar item: not verified by these runs.** `lsappinfo` does not show menu-bar items. My window listing found none on r3.1, but also none on stock, where one is expected, so it proves nothing. The remaining evidence is older: the r2 trial, and the user seeing no Steam item on r3. The user should look again.

**Wine's messages for a stuck icon.** Start 5 used a shorter setting than the one in the handoff. It logged every step of the driver's decision, in about a third of the log size (172 KB against 514 KB). To use it, quit vuretro (which also stops Steam), then run this with the real path of the app:

```sh
open --env VURETRO_WINEDEBUG=-all,err+all,trace+dockpresence /path/to/Vuretro.app
```

Then use Open Steam. The lines to look for in `steam.log` contain `dockpresence`. I tried the setting with the trial scripts only. That the app passes it on to Steam is from reading the code, and the `open` command itself is untried. It only helps if set before Steam starts, so an icon that is already stuck has to be reproduced.

**Updater and toasts.** No updater window or toast was identified. In every start a second 700x440 window appeared briefly after the main one and closed by itself, without affecting the icon. I don't know what it is; the logs are kept.

**Correction to the handoff, section 5:** AC-T11 and AC-T20 move from "did not finish" to done, except for what only the eye can check.

# State afterwards
- Steam is stopped and the three values are deleted.
- Nothing of mine is running. `winedevice.exe` 5821 is still there, untouched.
- The new script (`60-starts.sh`) and all logs are in `/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/wine-spike-r31-20261223-backup/trial-r3/`.
