---
id: TEST-WIZ-ARCHIVE-NAMES-R1
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE)
---
Role: tester

# Test report: WIZ-ARCHIVE names and own-data folder, round 1

Model: claude-sonnet-5-6. No child agents, no `test-runner`. Date: 2026-12-30.

## Verdict: FAIL (first FAIL of this branch): 0 blocker, 1 major, 2 minor

The verdict is for code commit **e768a747, tree `1f859471919222b71ac45f8b62668668f240dd01`**, main 3c44373c merged in. I tested a clean `git archive` extract of head 31a75452 (tree `4e901efdb2efa524d5477deaf7d88c29cd473472`), which differs from e768a747 only in the handoff and the context note. It does not cover a later main.

The one major defect is DEF-1: beside a launcher, a one-word patch program is now taken as the game, without a question. Main took the launcher. It affects the ordinary installer flow too. DEF-B, DEF-A, the step 2 behaviour and the ordinary archives all held.

"Main" below means the same extract with `wine_installer.rs`, `archive/decide.rs` and `archive/rank.rs` from 3c44373c.

## Criteria

| Criterion | Result | Evidence |
|---|---|---|
| DEF-B: a folder that holds the app's data is refused | PASS, one edge (DEF-3) | Refused with the own-files message, nothing made, no engine asked for: both cases of the report; the data folder, `native`, `native/pc`; `home/Library`; links to home, to the data and to `native`; other letter case (three spellings, and the data folder configured in another case); decomposed accents; `..` and `.` paths. The `/System/Volumes/Data` spelling is not refused. |
| A game's own folder inside `native` stays allowed | PASS | The project's test passes; my own install from such a folder succeeded. |
| Links beside the game | PASS | Links to the folder that holds the data (also other case), to the data, to the parent and to a made-up root: 5 left out, only `Game.exe` and `a.dll` copied. |
| Another program's bottle | PASS, with a known limit | Choosing a game folder inside it copies that folder only. Copying a whole made-up bottle left out `z:` and a link to the home folder, and followed `Documents` and copied it (the handoff's stated limit). |
| The message is true and says what to do | PASS | "This folder also holds vuretro’s own files, so it cannot be added as a game. Put the game in a folder of its own, then choose its program there." |
| DEF-A: four more surely-helper names | PASS | `UE4PrereqSetup_x64`, `PhysX_9.21_SystemSoftware`, `ndp48-x86-x64-allos-enu`, `xnafx40_redist`, each alone with data: refused, nothing made. `7z2301-x64` and `GameSetup` are still added, as design 11g intends ("in doubt it is copied"). |
| The four real names in archives | PASS | Alone beside two data files or a DLL (with or without redistributables): the game. Beside a real installer: a question, installer first. Beside another game with an archive name that tells nothing: `Dispatch`, `Patchwork` and `LunarCommander` give a question, the other game first. With the archive named after them: the game, no question. `Configurator` beside another game: the other game. Alone with no item or one `.txt` and one data file: "no program", as for any game. Main refused or missed all of these. |
| Ordinary archives, same outcome as main | PASS | Identical: game alone, installer alone, setup with game, two games, disc image, multi-part installer, launcher with game, Unity layout, Unreal layout, `.msi`, crack folder, only uninstaller and redistributable. |
| Helpers beside a game do not change the choice (REQ-WIZA-14) | **FAIL** | DEF-1. `GameConfig` and `AutoUpdate` in camel case are as on main; lower-case one-word patchers are not. |
| "Only setup helpers" (REQ-WIZA-16, 13 b) | Follows the handoff's rule, differs from the spec | DEF-2. |
| REQ-WIZA-70, 71, 72 (step 2) | PASS | The project's tests pass. My step 2 probes again: links (parent, self, circles, outside, 5,000 files), unreadable folders, refusal then `nothing` and `.msi` cases, disc folders with links, archive placing. Same outcomes as recorded, except that a link to the parent is now left out, as ruled. A dangling link beside a program still fails after Wine setup, as before. |

## What the wizard preselects

The only difference from main: `Dispatch`, `Patchwork`, `gamepatch` and `autopatch` are now "A game that is installed already" when two things lie beside them and one is a DLL or an ordinary folder. `LunarCommander` and `Configurator` get it with any two files, on main too. `setup`, `GameSetup`, `MyGamePatch`, `patch_1.02`, `gameupdate`, `unins000` and `vcredist_x86` are "An installer" on both.

- For a real game named `Dispatch` or `Patchwork` this is better. With only data files beside it, it is still "An installer".
- Following a wrong "installed already" (a real patcher named `gamepatch.exe` with a DLL): by reading, it is copied and added as a game whose Play runs the patcher. The original folder stays; the entry can be removed.
- Following a wrong "An installer" (a real game): by reading, the game is run as an installer and the install then ends with "the installer did not leave any program: was it finished?". Not run.

## Defects (for the PM to number and file)

### DEF-1: beside a launcher, a patch or config program is taken or preselected as the game
- Severity: **major** (my judgement: a regression against main, the wrong program without a question, also after an installer; the trigger is narrow). Frequency: always for the names below. Commit e768a747, this Mac. Status: new. Owner: TA / Engineer.
- Names tried: `autopatch`, `gamepatch`, `hotpatch`, `vpatch`, `xpatch`, `patchw32` (lower case, one word).
- Steps (archive): pack `GameLauncher.exe`, `autopatch.exe`, `a.dll`, `b.pak` in a folder; choose the archive.
- Steps (installer flow): an installer that leaves `Launcher.exe` and `autopatch.exe`. Checked at `rank_programs`, which `rank_installed` uses; a whole install was not run.
- Expected (REQ-WIZA-14: helpers are not the game; launchers are only demoted): the launcher, as on main.
- Actual: archive gives `Game autopatch.exe` without a question. Ranking gives `autopatch.exe Doubtful` above `Launcher.exe Demoted`, also with the launcher 90 times bigger. Main picks the launcher.
- Related, milder: `gameconfig`, `winconfig`, `d3dconfig`, `autoconfig` beside a launcher now give a question (main: the launcher, silently). With equal sizes the config tool is preselected.
- Beside an ordinary game program a one-word patcher gives a question with the game first. The handoff says this, and I do not count it.
- Test to add: a launcher with each of these names, in `decide` and in `rank_programs`, expecting the launcher.
- Note on cause: the `Doubtful` group sorts above `Demoted`, and `decide` counts it as a plain candidate (`r.group <= Doubtful`).

### DEF-2: an archive holding only a tool, a patcher or an updater is added as a game
- Severity: minor (my judgement; the PM or TA may raise it). Frequency: always. Commit e768a747. Status: new. Owner: TA / BA.
- Steps: an archive with one of these, one DLL and one data file: `unarc`, `7z`, `BsSndRpt`, `notification_helper`, `AutoUpdate`, `GameUpdater`, `vpatch`, `GameSetup` (no known installer signature), `MyGame-Patch`, `MyGame_v1.2_update`. Also a repack of `unarc.exe`, two `.bin` files and `unarc.dll`.
- Expected (REQ-WIZA-16; REQ-WIZA-13 b needs a program that is not a helper): "The archive unpacked, but it holds no game program: only setup helpers". Main says that.
- Actual: the outcome is an installed game with that program. No question.
- Note: this follows the handoff's rule ("only setup helpers is for sure helpers and redistributables", and a likely helper is the game when there is nothing else). The spec was amended only for the folder branch (REQ-WIZA-70), not for archives. Either the spec says so, or known tools and patch or update names go back to "only helpers".

### DEF-3: the data folder is not recognised through `/System/Volumes/Data`
- Severity: minor (very unlikely trigger: the file dialog gives `/Users/...`). Frequency: always. Commit e768a747; main has no refusal at all. Status: new. Owner: Engineer / TA.
- Steps: choose `/System/Volumes/Data/<real home>/Game.exe`, "installed already".
- Expected: the own-files refusal.
- Actual: not refused (it went on to ask for an engine). On a tiny made-up tree, `copy_tree` from that spelling copied the folder into itself 101 levels deep and ended with "File name too long". With a real home folder each level would copy the whole home, so the disk could fill.
- Cause: `canonicalize` keeps the `/System/Volumes/Data` spelling. Comparing device and inode numbers would cover it.
- Also, by reading, not run: a link in a game folder to `/System/Volumes/Data` would not be seen as a folder around the game.

## Checks run

| Check | Result |
|---|---|
| `cargo fmt --all --check`, and for `src-tauri` | pass |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | pass |
| `cargo test -p vuretro-library -p vuretro-runner --no-fail-fast` | exit 0, 0 failed; library unit tests 1080 passed (29 ignored), `backup_safety` 8, runner unit tests 122 (4 ignored) |
| `src-tauri` clippy `-D warnings` and tests, placeholder page | pass; 99 passed, 0 failed |
| My probes on the head | name matrix and preselect (160 lines), own-data refusals (18 cases), links and bottle, step 2 probes, installer ranking, firmlink copy |
| Name matrix and preselect on main | run, compared line by line |
| Clean code after the breaks | 447 passed, 0 failed, 8 ignored (`wine_installer`, `archive::`), rebuilt in the same hold |
| npm, browser, screenshots | skipped: the page is as on main |
| `core`, `controls`, `settings`, `play`; full suite | skipped: not changed and not dependents; CD-006 |

The scoped set, most probes and the breaks ran in one hold of `tools/build-once.sh`, with sources touched first and a temporary HOME. The last probes (installer ranking, a link into a locked folder, the firmlink copy) took a second short hold, which rebuilt and re-ran the clean code. A first hold ran no test because I left out the documented `CXXFLAGS` for `unrar`; this was my error, not a defect.

One of my step 2 probes stopped on removing its own locked folder, so its last case (a link into a locked folder) was run separately and passed. In the main probe run the firmlink case stopped on its guard; that is DEF-3.

## Breaks (5, extract only)

| Break | Result |
|---|---|
| Redistributables may be the last-resort game | caught (1 test) |
| The own-data check compares the unresolved path | caught (1 test) |
| Doubtful names are not plain candidates | caught (1 test) |
| "Installed already" needs no DLL or folder | caught (1 test) |
| "Only helpers" counts `real` instead of `maybe` | **not caught**: 447 passed. Test gap, trivial: no test fixes which message a doubtful name that fails the "two items beside" test gets. |

No break touched `keep_out`, and no test or probe copied from the real `/` or home folder. The stand-in for Wine in my probes had its links to `/` and `/tmp` turned to made-up folders, and refusal probes stop at the first log line.

## Not verified
- No real Wine, real game, real archive or click through the wizard; the app was not started. Only this Mac (x86_64 toolchain); nothing on Linux or Windows.
- Unpacking a real archive and reading a real disc image: only the existing tests.
- A real installer signature probe: my matrix said which files had one.
- By reading only: what happens after following a wrong preselection; a link to a folder not around the game or data (another disk, `Documents`) is still copied whole.

## State left
- I changed and committed nothing. The worktree is clean at 31a75452; main is 3c44373c.
- The build lock is released by me (an Engineer in `wiz-archive-crash` held it between my two runs).
- My extract, temporary HOME and temporary test folders are removed. The shared `cargo-target` holds build output from my extract; my last build there was of the clean code.
- Probe sources, scripts and logs: `/private/tmp/claude-501/s/837890841234/scratchpad/tester-names-r1/` (`probe/`, `run.sh`, `run2.sh`, `head.log`, `main.log`, `x.log`, `brk-*.log`).
