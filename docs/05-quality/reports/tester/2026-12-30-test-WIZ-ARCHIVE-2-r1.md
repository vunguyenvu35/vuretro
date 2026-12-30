---
id: TEST-WIZ-ARCHIVE-2-R1
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE)
---
Role: tester

# Test report: WIZ-ARCHIVE step 2, round 1

Model: claude-sonnet-5-6. No child agents, no `test-runner`. Date: 2026-12-30.

## Verdict: PASS (0 blocker, 0 major, 2 minor)

The verdict is for tree **`ad9d757f9fca0fb293365784731533853ad5bd7f`**. That is head 7638da87, and it equals `git merge-tree` of main c63eb9e7 with it. The code commit 7fff8e8b (tree `f36965dc105c56f022bbebec1bf9e80dca9af920`) differs from the head only in the handoff and context note. It does not cover a later main.

Everything below ran on a clean `git archive` extract of 7638da87 unless a line says "main". "Main" means the same extract with `wine_installer.rs` from c63eb9e7, the only code file that differs. All installs used a stand-in for Wine and made-up files.

## Criteria

| Criterion | Result | Evidence |
|---|---|---|
| REQ-WIZA-70: a folder with no game program is refused before anything is made or fetched | PASS | Text files and DLLs only: the spec's message, no log line (so no engine was asked for), no new file. A circle of links with no program, a dangling `.exe` link and a link named `x.exe` to a folder are refused the same way. Main ran Wine setup and then gave the installer's message or a file error. The exact rule for "helper" is in DEF-A. |
| REQ-WIZA-71: the message of the copy branch | PASS | The Engineer's tests pass, and breaking the text is caught (2 tests fail). |
| REQ-WIZA-72: `.msi` marked "installed already" | PASS | With a `Game.exe` beside it: refused, nothing made. Main copied it. |
| A real game still installs | PASS | These install, as on main: program in a subfolder, in `Windows`, `GAME.EXE`, non-Latin names, a tree of 30,002 files (4.2 s, main 3.6 s), `Dispatch.exe` (alone and in the Unreal layout), `Patchwork`, `LunarCommander`, `Configurator`, `Updraft`, `Patrol`, `Uninvited`, `Launcher`, `PatchQuest`, `Patch Quest`, `Crashlands`, `Installation01`, `ConfigDungeon`. |
| Helpers alone are refused | PASS | `unins000`, `Setup`, `vcredist_x86`, `patch_1.02`, `PATCH_V1.02.EXE`, `DXSETUP`, `UnityCrashHandler64`, `dotNetFx40_Full_x86_x64`, `oalinst`, `CrashReportClient`. |
| A game behind a folder link | PASS | Added again, as on main (chosen file a helper, or a data file). The interim finding is fixed. A chosen `.exe` that is a link, or lies behind a link, installs. |
| Refusal then retry | PASS | The data folder is unchanged, an earlier game is untouched, and the same name then installs from the right folder. |
| Links: parent, self with other letter case, circles, outside folders, a 5,000-file folder | PASS | The copy ends and the source folders are unchanged. Main failed on the parent, self and circle cases. A dangling link beside a program fails as on main. |
| Unreadable folder | PASS | Top folder, the only program in an unreadable subfolder, a helper beside a locked folder, and a link into a locked folder: the system's error with the path, nothing made. With a program beside an unreadable subfolder the copy fails with "Permission denied (os error 13)" without a path; a failure log and an empty `native/pc` stay, as on main. |
| Disc folders (`copy_root`) | PASS | With links inside, whole disc and subfolder: listings identical to main. |
| Archive install | PASS | `install_from_job`: plain, `Windows` and `Dispatch.exe` as on main. A staged game whose only program is `vcredist_x64.exe` is now refused with "only setup helpers" (main added it). This follows design 11g. By reading, the unpack step does not offer such a program. |
| Chosen folder above the app's data | PASS for the design's rule, see DEF-B | The copy does not go into itself. Main failed with "File name too long". |

## Checks run

| Check | Result |
|---|---|
| `cargo fmt --all --check`, and for `src-tauri` | pass |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | pass |
| `cargo test -p vuretro-library -p vuretro-runner --no-fail-fast` | 1289 passed, 0 failed, 36 ignored over all targets (library unit tests: 1062 passed, 29 ignored) |
| `src-tauri` clippy `-D warnings` and tests, placeholder page | pass; 98 passed, 0 failed |
| My own cases, head and main | 9 tests on each. One stopped on each tree because my probe could not delete its own locked folder. That also skipped one head case (link into a locked folder); I ran it alone afterwards and it passed. |
| Clean code after the breaks | `wine_installer` 194 passed, 0 failed, 7 ignored, under the same hold (and again after the extra case) |
| npm, browser, screenshots | skipped: no page change |
| `core`, `controls`, `settings`, `play`; full suite | skipped: not changed by this step and not dependents; CD-006 |

The scoped set, my cases and the breaks ran in one hold of `tools/build-once.sh`, with sources touched first. The one extra case took a second short hold.

## Breaks (5, extract only, all caught)

| Break | Tests failing |
|---|---|
| The check does not follow folder links | 2 |
| Version words no longer count beside `patch` or `update` | 1 |
| An unreadable folder errors even when a program was found | 1 |
| The name is not lower-cased | 2 |
| The after-copy message replaced by the before-copy one | 2 |

## Defects (for the PM to number and file)

### DEF-A: a folder holding only some redistributables or installers is added as a game
- Severity: minor. Frequency: always. Commit 7638da87, this Mac. Status: new. Owner: BA/TA.
- Steps: put one of these alone with data files in a folder, choose it, say "installed already": `UE4PrereqSetup_x64.exe`, `PhysX_9.21_SystemSoftware.exe`, `ndp48-x86-x64-allos-enu.exe`, `xnafx40_redist.exe`, `7z2301-x64.exe`, `GameSetup.exe`.
- Expected (REQ-WIZA-70 as written): refused, because none is "a program that is not a helper".
- Actual: the game is added and Play starts the helper. Main does the same, so it is not a regression.
- Note: design 11g deliberately uses the stricter `surely_no_game` ("in doubt the folder is copied"). The spec does not say so yet. Either record the rule in the spec or add the unambiguous names (`physx`, `ndp`, `xnafx`, `prereqsetup`).

### DEF-B: choosing a program in a folder above the app's data copies the app data, other games included
- Severity: minor (my judgement, on how unlikely the trigger is). Frequency: always with the fake. Commit 7638da87, this Mac. Status: new. Owner: TA.
- Trigger: the chosen file lies directly in a folder that contains the data folder (the home folder, `~/Library`, `~/Library/Application Support`).
- Steps: data folder at `home/Library/data`; install one game; put `Game.exe` in `home`; choose it with "installed already". Then delete `home/Game.exe` and choose `home/readme.txt`.
- Expected: a clear refusal, and nothing copied from the app's own data.
- Actual:
  1. The game is added. Its folder holds the other game and the Windows templates, and the templates' `Z:` link was followed.
  2. With no program of its own, the folder passes the check on the other game's `.exe`, and that program becomes the new game.
  3. Main fails with "File name too long" in both cases, after copying part of the folder.
- Risk, by reading, not run: a real template keeps `Z:` pointing to `/` (`wineboot --init`; only the game's own prefix is sandboxed). The copy would then follow it and copy the whole computer until the disk is full, and I know of no way to cancel the copy. My stand-in's `Z:` led to a made-up folder, never to the real disk.
- Suggested fix: refuse a chosen folder that contains the app's data folder. I suggest doing it soon; if the PM rates the disk-filling risk as major, the verdict would change to FAIL.
- Test to add: the two cases above, expecting a refusal.

## Not verified
- No real Wine, real game or click through the wizard. Only this Mac (x86_64 toolchain); nothing on Linux or Windows.
- A real disc image and unpacking a real archive: only the existing tests ran.
- Known and not counted here: the wizard preselects "An installer" for `Dispatch.exe`, and an archive with only such a name is refused, as on main.
- By reading, from the handoff: a game named "Installer" or "Common Files" fails after the copy with the REQ-WIZA-71 words, which are untrue there. It failed before too; log it.

## State left
- I changed and committed nothing in any worktree. `wiz-archive-2` is clean at 7638da87; main is c63eb9e7.
- The build lock is released. My extract, temporary HOME folders and probe temp folders are removed. The breaks' failing tests may have left their own `vuretro-wine-*` folders in the system temp folder.
- The shared `cargo-target` holds build output from my extract; the last build there was of the clean code.
- Probe and logs: `/private/tmp/claude-501/s/837890841234/scratchpad/tester-wiza2/` (`probe.rs`, `run.sh`, `run.log`, `merged.log` for the head, `base.log` for main, `brk-*.log`).
