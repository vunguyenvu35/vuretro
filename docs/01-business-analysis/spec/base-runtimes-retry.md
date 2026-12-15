---
id: SPEC-BASE-RETRY
status: draft
date: 2026-12-15
author-role: ba
sources: backlog row BASE-RETRY (stakeholder chose option A, 2026-12-15); Engineer's read-only diagnosis (crates/library/src/adapters/wine_installer.rs `pending_base_verbs` ~2231-2248, `apply_winetricks` ~2251-2306, mark at ~2300); ui/src/components/DownloadBanner.svelte; docs/03-design/UI-LAUNCHCARD/screen-spec.md; docs/09-user-guide/TROUBLESHOOTING.md line 47
links: BASE-RETRY, BASE-CAUSE, BASE-PREINST (docs/04-wbs/backlog.md)
---
# A failed base-runtimes step is recorded, logged and retryable

Status draft. Sourcing: "observation" = the user's report and the Engineer's read of the code at head 91d8a35; "decision" = the stakeholder's choice of option A. I did not run the game or the code.

## Problem (observation)
A game added from a folder (BlazBlue Centralfiction) gets the base Windows runtimes (winetricks `corefonts` and `vcrun2015`). When one of them fails, nothing is recorded, so the step runs again at every launch and takes minutes each time. The tool's output is not kept, so nobody can see why. The launch card says "The first time takes a few minutes; after that it starts at once", which is false for this game.

## Words
- Base step: installing `corefonts` and `vcrun2015` into a game's Windows (prefix) before the first run.
- Marks: the lines in the game's file `native/pc/<game>/ready` that say what is done.
- Recorded failure: a mark saying a base verb was tried and failed.

## Requirements
- REQ-BASE-01 (decision; source: backlog (1)): A base verb that failed is recorded for that game. The next start does not run it again.
  - Given a folder game whose `vcrun2015` fails at first launch, When the game is launched again, Then no winetricks run for `vcrun2015` starts and the game starts without the base-step wait.
  - A verb that succeeded and one that failed are recorded separately (one failing does not hide the other).
- REQ-BASE-02 (decision; backlog (2)): The winetricks output of each run is kept in a log of that game, readable after the app closes.
  - Given any base-step run, When it ends (success or failure), Then a per-game log file exists with the output of every verb run, each run marked with the verb and the date, and the file is found under the game's own folder (name and place: TA).
  - The log is deleted with the game (it lives in the folder that REQ-RM-01 of SPEC-PC-REMOVE removes).
  - A new run adds to the log or replaces it; the size is bounded (rule: TA).
- REQ-BASE-03 (decision; backlog (3)): A recorded failure can be retried explicitly. How the person asks (a control, a command, or automatically on a change) is open: Q-01, Q-02.
  - Given a recorded failure, When the person asks to retry, Then the record of that verb is cleared and the base step runs again at the next launch (or at once, Q-02), and the result is recorded as in REQ-BASE-01.
  - A retry that fails again is recorded again and its output is added to the log (REQ-BASE-02).
  - Retry never touches the game's files or saves, and never runs a verb that already succeeded.
- REQ-BASE-04 (decision; backlog (4)): The setup text is true in every case.
  - Success: the text may say that later starts are quick.
  - A step failed: the text never promises "after that it starts at once". It says in plain words that a Windows component could not be added, that the game starts without it, and (when REQ-BASE-03 gives a way) how to retry. Exact words and place: Designer.
  - Retry: the text says the step is being run again.
  - Check: with a recorded failure, the launch card and the guide (TROUBLESHOOTING.md line 47) contain no sentence promising an instant start; with no failure, the promise is only shown for a game whose base step is done or not needed.
- REQ-BASE-05 (decision; backlog (5)): Nothing breaks for what exists.
  - A `ready` file written before this change (no failure mark) loads without error and is read as "nothing failed". A game whose two verbs are marked as done starts exactly as today (no winetricks run, same text). A game with no base step (`nobase`) is unchanged.
  - A game that failed before this change has no record, so it gets one more run, which is then recorded (acceptable: stated in Q-05).
  - Recipe verbs (those listed by the recipe itself) still stop the setup with an error when they fail, as today. Only the base set is "go on without it".
- REQ-BASE-06 (decision; out of scope): This item does not find or fix why the verbs fail (BASE-CAUSE; it uses the log of REQ-BASE-02), and does not change which games get the base set (BASE-PREINST: `preinstalled` as `nobase`; today's rule and its tests stay as they are).
  - Check: the diff does not change which games receive the base set, and no fix of winetricks itself is included.

## Scenarios (user-visible)
1. First launch, ok: the base step runs, both verbs succeed, marks written, the log holds the output, later starts are quick, the text is as today.
2. First launch, fails: a verb fails, the game still starts without it (as today), the failure is recorded, the log holds the output, the card tells the truth (REQ-BASE-04).
3. Second launch after a failure: no base step, no minutes of waiting, the game starts; the card does not promise anything false and the failure stays recorded.
4. Explicit retry: the person asks; the record is cleared; the step runs; if it succeeds the marks say so and later starts are quick; if it fails it is recorded again and the log grows.
5. Engine or app version change: depends on Q-01. With "manual only", the record stays and nothing re-runs. With "also automatic", one new try runs once per version change and is recorded.
6. Old game that succeeded before: the same as today, nothing visible changes.

## Acceptance (checked by tests and by the user on the real game)
| ID | Check |
|---|---|
| REQ-BASE-01 | test: failing verb gives a mark; second preparation runs 0 winetricks for it; the other verb is judged alone |
| REQ-BASE-02 | test: log file present after success and after failure, has the verb names and the output; deleted with the game folder |
| REQ-BASE-03 | test: retry clears the mark; next preparation runs only that verb; second failure is recorded again |
| REQ-BASE-04 | test or screenshot of the text in the three cases; grep of the guide for the false promise |
| REQ-BASE-05 | test: a `ready` fixture from before this change loads; existing tests of the base rule (~6046-6060, 6115) pass unchanged |
| REQ-BASE-06 | review of the diff |
| all | user: BlazBlue Centralfiction launched twice; the second start does not wait for the base step. Not yet verified on any machine |

## Architecture
Probably no change to the architecture (same crate, same `ready` marks, one more log file). A new kind of mark in `ready` is a stored format: the TA decides whether it needs an ADR (the backlog row says "ADR only if the stored format is a contract"). I did not read the ARCHITECTURE.md section to settle this.

## Open questions (hypotheses; for the PM to turn into a decision request)
| ID | Question | Recommended answer |
|---|---|---|
| Q-01 | Is retry manual only, or also automatic once when the engine or app version changes? (hypothesis: a new version may fix the cause) | Manual plus one automatic try per engine change (an engine change is the likeliest fix); not on every app update |
| Q-02 | Is a UI control wanted at all, and if so, where (the game's menu or the launch card)? | Yes: a "Retry Windows components" item in the game's menu; the Designer places it |
| Q-03 | Should the person be able to open or read the log from the app, or is a file on disk enough for now? | A file on disk for now (BASE-CAUSE needs it); an "open log" action later |
| Q-04 | When a base verb fails, should the person be told on the first launch (a visible warning), or only in the log and the card text? | A short, non-blocking notice on the card; the game still starts |
| Q-05 | Games that already failed before this change have no record: accept one more run (then recorded), or never re-run them? | Accept one more run; it also produces the first log |

## Not verified
Nothing was run. The line numbers are the Engineer's; I read ~2231-2307 and agree with the diagnosis. I did not check where `ready` is read and written, whether other code paths (an installer disc) share the base step, or the exact current text in `DownloadBanner.svelte` beyond the grep. The rules about Wine and winetricks (why the verbs fail, whether a failed verb leaves the prefix half-changed) are not known to me; the domain expert should answer that (BASE-CAUSE): Q-06 (hypothesis, source: none yet) is whether a failed verb can leave the prefix in a state where a later retry is unsafe.
