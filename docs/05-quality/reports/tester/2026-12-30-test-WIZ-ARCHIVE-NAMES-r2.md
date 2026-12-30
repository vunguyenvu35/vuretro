---
id: TEST-WIZ-ARCHIVE-NAMES-R2
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE)
---
Role: tester

# Test report: WIZ-ARCHIVE names and own-data folder, round 2

Model: claude-sonnet-5-6. No child agents, no `test-runner`. Date: 2026-12-30.

## Verdict: PASS (0 blocker, 0 major, 2 minor)

The verdict covers step 2, the names, DEF-A and DEF-B together, for code commit **fa986088, tree `811e800ffab05a2e6d01545a8868226f09118310`**, main 3c44373c merged in. I tested a clean `git archive` extract of head cfa70ed7, which differs from fa986088 only in the handoff and the context note. It does not cover a later main.

One judgement the PM should see: your bar was "a silent wrong choice is a major". I count both findings below as minor, for the reason given under each. Neither is a case where this branch picks a wrong program over the one main picked. If you apply the bar to DEF-5 regardless, this would be the second FAIL.

## Round 1 defects

| Defect | Result | Evidence |
|---|---|---|
| DEF-1: a patcher taken over a launcher | **fixed** | Whole install with the stand-in: the installer leaves `Launcher.exe` and a bigger `autopatch.exe`, and the launcher is the game. Same with `FooLauncher` and `gamepatch`, `Launcher` and `gameconfig`, `Launcher` and `enginepatch`. All my round 1 launcher rows equal main again. |
| DEF-2: a tool or patch archive added as a game | **fixed for every name I listed in round 1** | All those archive rows equal main ("only setup helpers"). Unknown one-word names remain, see DEF-5. |
| DEF-3: the data folder through `/System/Volumes/Data` | **fixed** | Refused, nothing made. The comparing function also holds for: that spelling and its parent, with another letter case, with `..`, `/.vol/<device>/<number>`, a link to it, `/Volumes/Macintosh HD/...`, data configured by that spelling, and data not yet there. A sibling folder is not refused. A tiny made-up tree copied from that spelling gave 1 file (round 1: 101 levels). `keep_out` holds `/`, `/System`, `/System/Volumes`, `/System/Volumes/Data` and `/private` by both paths. |

## Criteria

| Criterion | Result | Evidence |
|---|---|---|
| Only the four real names differ from main | PASS | My round 1 matrix, line by line against `main.log` (main run again, identical): every changed line is `Dispatch`, `Patchwork`, `LunarCommander` or `Configurator`. Ordinary archives and the preselections of other names equal main. |
| The four real names | PASS | Alone beside two data files or a DLL: the game. With an installer: a question. With another game: `Dispatch`, `Patchwork`, `LunarCommander` a question, `Configurator` the other game. Archive named after them: the game. With `Launcher.exe` and a neutral archive name: the launcher, as main. |
| Ten new names | PASS, with DEF-5 | See below. |
| Refusal of a folder with the app's data (DEF-B) | PASS | All round 1 cases refused with the own-files message, no engine asked for. A game's own folder inside `native`: the project's test passes. |
| The check is cheap | PASS | With the chosen home folder (2,000 files) made enterable but not listable, the own-files refusal came in 0.09 ms, so nothing in it was listed. By reading, only the folders above are looked up. |
| Links and `keep_out` | PASS | Links beside the game and the made-up bottle: same results as round 1. `Documents` in a bottle is still copied (known limit). |
| DEF-A, REQ-WIZA-70 to 72, step 2 | PASS | The four names are refused. My step 2 probes (links, unreadable folders including a link into a locked one, refusals, disc folders, archive placing) give the round 1 outcomes. A dangling link beside a program fails after Wine setup, as before. |

### The ten new names
Each alone, with a launcher, a game and an installer, under a neutral archive name and under its own.
- **Real games** (`Dispatches`, `Patchouli`, `Reconfigured`, `Sunarchy`): alone, the game (main: refused). Neutral name: launcher kept, and a question beside a game or an installer. `Reconfigured` beside a game: the game, as main. Own name: it is the game.
- **`PatchQuest`** (helper word on its own): as main in every row, also "only setup helpers" when the archive is called PatchQuest.
- **Camel-case tools** (`NoCDPatch`, `SoundConfig`): as main in every row.
- **One-word tools** (`nocdpatch`, `widescreenpatch`, `detectconfig`): neutral name, launcher kept and a question beside a game or installer (`detectconfig` beside a game: the game). Alone, DEF-5.

## Defects (both minor)

### DEF-4: a game named like a helper loses to a settings or options tool, without a question
- Severity: minor. Why not major: main does exactly the same, and the trigger is narrow. Frequency: always. Commit fa986088. Owner: TA.
- Steps: an archive with `Dispatch.exe` (or `Patchwork`, `LunarCommander`, `Configurator`), `Settings.exe` or `Options.exe`, a DLL and a data file, under a name that does not tell. For the installer flow: an installer that leaves `Patchwork.exe` and `Settings.exe` (run whole).
- Expected (REQ-WIZA-14: settings and options programs are only just above the helpers): the game, or a question.
- Actual: the settings tool, no question.
- Note: round 1 code took the game here. The DEF-1 fix ranks doubtful names below every demoted one. Ranking them below launchers only, not below settings tools, is worth a ruling.

### DEF-5: a one-word patch or config tool the rules do not know is added as a game
- Severity: minor. Why not major: nothing is chosen over another program, no name rule tells it from `Patchouli`, main already adds other unknown tools the same way, and the handoff puts it to the TA. A one-row question for a lone doubtful name would close it. Frequency: always. Owner: TA.
- Steps: an archive with `nocdpatch.exe`, `widescreenpatch.exe`, `detectconfig.exe`, or `mygamepatch.exe` in an archive called "My Game Update 1.2", with a DLL and a data file.
- Expected (REQ-WIZA-16): "only setup helpers", as main, or a question.
- Actual: added as the game, no question.
- Also: an archive named exactly after such a tool takes it over a launcher or `Game.exe` (the name rule; an unlikely pack).

## Checks run

| Check | Result |
|---|---|
| `cargo fmt --all --check`, and for `src-tauri` | pass |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | pass |
| `cargo test -p vuretro-library -p vuretro-runner --no-fail-fast` | exit 0, 0 failed; library unit tests 1088 passed (29 ignored), `backup_safety` 8, runner unit tests 122 (4 ignored) |
| `src-tauri` clippy `-D warnings` and tests, placeholder page | pass; 99 passed, 0 failed |
| My probes on the head | round 1 matrix and preselections, ten new names, refusals, links, bottle, step 2 probes, installer flow, spellings, cheap check |
| Matrix on main | run again, compared |
| Clean code after the breaks | 455 passed, 0 failed, 8 ignored, rebuilt in the same hold |
| npm, browser, screenshots | skipped: the page is as on main |
| `core`, `controls`, `settings`, `play`; full suite | skipped: not changed and not dependents; CD-006 |

The scoped set, most probes and the breaks ran in one hold of `tools/build-once.sh`. Short extra holds followed because my installer stand-in first lacked the Inno marker and one old probe stops on removing its own locked folder; both cases then ran. Each hold ended on rebuilt clean code.

## Breaks (4, extract only, all caught)

| Break | Tests failing |
|---|---|
| "Only helpers" counts `real` instead of `maybe` (not caught in round 1) | 1 |
| The data volume's other path is not added around a folder | 2 |
| A helper word with a common word is not a helper | 4 |
| A doubtful name is a candidate beside a launcher | 1 |

No test or probe copied from the real `/` or home folder.

## Not verified
- No real Wine, real game, real archive or click through the wizard; the app was not started. Only this Mac (x86_64 toolchain); nothing on Linux or Windows.
- A real second mount of one volume (network share or disk image twice): not tried; by reading, its device number differs, so it would not be known as the same folder.
- A link in a game folder to `/System/Volumes/Data`: covered by the `keep_out` comparison only; no copy run.

## State left
- I changed and committed nothing. The worktree is clean at cfa70ed7.
- The build lock is released by me. My extract and temporary folders are removed. The shared `cargo-target` holds build output from my extract; my last build there was of the clean code.
- Probes and logs: `/private/tmp/claude-501/s/837890841234/scratchpad/tester-names-r2/`.
