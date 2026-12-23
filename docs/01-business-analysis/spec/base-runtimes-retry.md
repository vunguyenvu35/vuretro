---
id: SPEC-BASE-RETRY
status: review (built: merged fb41290 on 2026-12-15 after Tester PASS r2 at 9ea4864, per the backlog row BASE-RETRY; item not Done, real-game checks open; the stakeholder's approval of this spec text is not recorded, so it is not marked approved)
date: 2026-12-23
author-role: ba
sources: DOCREF-SPECFIX-1 of 2026-12-23 (status note; REQ-BASE-06 reworded per correction C-07 of docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md; proposed priorities; no requirement meaning changed); backlog row BASE-RETRY (stakeholder chose option A, 2026-12-15); stakeholder decisions Q-01..Q-05 ("theo khuyến nghị", 2026-12-15); Engineer's read-only diagnosis (crates/library/src/adapters/wine_installer.rs `pending_base_verbs` ~2231-2248, `apply_winetricks` ~2251-2306, mark at ~2300); Engineer's reproduction on a prefix copy (cause: missing cabextract); domain-expert answer Q-06; stakeholder choice on how cabextract is provided (2026-12-15); ui/src/components/DownloadBanner.svelte; docs/03-design/UI-LAUNCHCARD/screen-spec.md; docs/09-user-guide/TROUBLESHOOTING.md line 47; docs/02-architecture/ARCHITECTURE.md lines 43 and 182
links: BASE-RETRY, BASE-CAUSE, BASE-PREINST (docs/04-wbs/backlog.md), THIRD-PARTY-NOTICES.md
---
# A failed base-runtimes step is recorded, logged, retryable, and its cause is removed

Status review (not approved; the user approves). Sourcing: "observation" = the user's report, the Engineer's read of the code at head 91d8a35 and the Engineer's reproduction on a prefix copy; "decision" = a choice of the stakeholder; "domain" = the domain expert's rule. I did not run the game or the code.

## Problem (observation)
A game added from a folder (BlazBlue Centralfiction) gets the base Windows runtimes (winetricks `corefonts` and `vcrun2015`). When one of them fails, nothing is recorded, so the step runs again at every launch and takes minutes each time. The tool's output is not kept, so nobody can see why. The launch card says "The first time takes a few minutes; after that it starts at once", which is false for this game.

Cause (observation, Engineer, reproduced on a copy of the prefix): the Mac has no `cabextract`. Winetricks prints "warning: Cannot find cabextract" and exits with 1 for `corefonts` and `vcrun2015`. The app log keeps only the last 6 lines of the output and says "going on without it", and the person is never told.

## Words
- Base step: installing `corefonts` and `vcrun2015` into a game's Windows (prefix) before the first run.
- Marks: the lines in the game's file `native/pc/<game>/ready` that say what is done.
- Recorded failure: a mark saying a base verb was tried and failed.
- cabextract: a small free program that unpacks Microsoft `.cab` archives; winetricks needs it for these verbs.
- App tools folder: the app's own folder where it keeps the engine and winetricks.

## Requirements
- REQ-BASE-01 (decision; source: backlog (1)): A base verb that failed is recorded for that game. The next start does not run it again.
  - Given a folder game whose `vcrun2015` fails at first launch, When the game is launched again, Then no winetricks run for `vcrun2015` starts and the game starts without the base-step wait.
  - A verb that succeeded and one that failed are recorded separately (one failing does not hide the other).
- REQ-BASE-02 (decision; backlog (2)): The winetricks output of each run is kept in a log of that game, readable after the app closes.
  - Given any base-step run, When it ends (success or failure), Then a per-game log file exists with the full output of every verb run (not only the last lines), each run marked with the verb and the date, and the file is found under the game's own folder (name and place: TA).
  - The log is deleted with the game (it lives in the folder that REQ-RM-01 of SPEC-PC-REMOVE removes).
  - A new run adds to the log or replaces it; the size is bounded (rule: TA).
  - A file on disk is enough for now; an "open log" action in the app is later and out of scope (Q-03, decided 2026-12-15).
- REQ-BASE-03 (decision; backlog (3), Q-01 and Q-02 decided 2026-12-15): A recorded failure can be retried, by hand and once automatically per engine change.
  - Manual: the game's menu has an item "Retry Windows components" (exact words and place: Designer). Given a game with a recorded failure, When the person chooses it, Then the record of that verb is cleared and the base step runs again at the next launch (or at once; TA and Designer choose), and the result is recorded as in REQ-BASE-01.
  - Automatic: Given a game with a recorded failure made under an earlier engine, When the engine of that game changes, Then the failed verbs are tried once more at the next launch, and the result is recorded. This happens once per engine change. It does not happen when only the app is updated.
  - The manual retry works for every game. The automatic try on an engine change (if Q-01 allows it) applies only to "a game that has a profile" (a `profile.json`; these are the games that run the base step at launch today, via `apply_profile`). Source: TA ruling, tech-design section 14 point 2.
  - A retry that fails again is recorded again and its output is added to the log (REQ-BASE-02).
  - Retry never touches the game's files or saves, and never runs a verb that already succeeded.
  - What a retry does first (domain rule, Q-06 answered by the domain expert): (a) it stops that game's own wineserver, (b) it clears only the download cache of the verb being retried. It never clears the cache of other verbs and never uses `pkill` or any command that stops processes by name; only the wineserver of that game's prefix is stopped.
  - Check: with a retry of `vcrun2015` while `corefonts` has a cache, the `corefonts` cache is still there afterwards; no other game's Wine process is stopped.
- REQ-BASE-04 (decision; backlog (4)): The setup text is true in every case.
  - Success: the text may say that later starts are quick.
  - A step failed: the text never promises "after that it starts at once". It says in plain words that a Windows component could not be added, that the game starts without it, and how to retry (the menu item of REQ-BASE-03). Exact words and place: Designer.
  - Notice (Q-04, decided 2026-12-15): when a base verb fails, a short notice that does not block is shown on the launch card; the game still starts. The notice gives the real reason in plain words when it is known (REQ-BASE-08), not a raw log.
  - Retry: the text says the step is being run again.
  - Check: with a recorded failure, the launch card and the guide contain no sentence promising an instant start; with no failure, the promise is only shown for a game whose base step is done or not needed.
  - Guide (TROUBLESHOOTING.md, line 47): the note is rewritten to say (1) the app now fetches the tool it needs (cabextract) by itself, so nothing is to be installed by hand; (2) if the base step still fails, the card says why, the game starts without the component, and "Retry Windows components" in the game's menu runs it again; (3) where the log of the game is on disk; (4) the usual cause of a failure now is no connection on the first launch, and the fix is to connect and retry. The note no longer tells the person to install anything by hand. Check: grep of the guide for "after that it starts at once" and for a manual `brew install cabextract` instruction finds none; the three points above are present.
- REQ-BASE-05 (decision; backlog (5), Q-05 decided 2026-12-15): Nothing breaks for what exists.
  - A `ready` file written before this change (no failure mark) loads without error and is read as "nothing failed". A game whose two verbs are marked as done starts exactly as today (no winetricks run, same text). A game with no base step (`nobase`) is unchanged.
  - A game that failed before this change has no record, so it gets one more run, which is then recorded (decided). This applies to "a game that has a profile" (the games that run the base step at launch today). A game with no `profile.json` gets no extra run at launch; its base step runs only at first set-up, at install, or when the person retries by hand.
  - A failure at first set-up is recorded and shown for every game, with or without a profile.
  - Recipe verbs (those listed by the recipe itself) still stop the setup with an error when they fail, as today. Only the base set is "go on without it".
- REQ-BASE-06 (decision; out of scope): This item does not change which games get the base set: today an installer game is `nobase`, and a game added from a folder or an archive's installed game gets the base set (REQ-WIZA-58). BASE-PREINST, which would make `preinstalled` games `nobase`, is a pending stakeholder choice (P-12) and is not done here; today's rule and its tests stay as they are. This item does not change winetricks itself. (Reworded 2026-12-23 from correction C-07 of the TA report docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md, read from the code on `main`; the earlier wording "BASE-PREINST: `preinstalled` as `nobase`" read as if that rule were in force. Meaning of the requirement unchanged: the item still changes nothing about who gets the base set.)
  - Nor does it change which games run the base step at launch: today that is only a game with a profile (`profile.json`, via `apply_profile`), plus first set-up, install and a recipe revision change. The automatic parts of REQ-BASE-03 and REQ-BASE-05 apply only to such a game.
  - Out of scope: running the check for every folder game at every launch. Logged as backlog item BASE-ALLGAMES, linked to BASE-PREINST; the stakeholder decides.
  - Check: the diff does not change which games receive the base set or run it at launch, and no fix of winetricks itself is included.
  - The cause of the failure is now known and is handled by REQ-BASE-07 to 10 (this replaces the earlier "BASE-CAUSE is out of scope"; the PM updates the backlog rows).
- REQ-BASE-07 (decision; stakeholder 2026-12-15, cause: observation): The app makes `cabextract` available by itself before a base verb runs. No manual setup.
  - Given a Mac without `cabextract`, When a base verb is about to run, Then the app has first put a working `cabextract` in its own tools folder and winetricks finds it, with nothing installed or configured by the person.
  - The tool is a pinned version (fixed version and address, as for the engine and winetricks), kept in the app tools folder, and reused afterwards.
  - Given the tool is already in the app tools folder and passes the check of REQ-BASE-09, When a base verb runs, Then nothing is downloaded.
  - Which build and where it comes from (a downloadable binary, a build for both Apple silicon and Intel, or a system one already present): TA; see Q-07.
- REQ-BASE-08 (decision; stakeholder 2026-12-15): If the tool cannot be made available, the person is told the real reason in plain words.
  - Given no connection, When the first launch needs `cabextract`, Then the card shows a short notice that says the Windows components could not be added because the helper tool could not be downloaded and there is no connection (words: Designer), the failure is recorded (REQ-BASE-01), the game still starts, and the retry of REQ-BASE-03 works later.
  - Given the download is refused because its checksum does not match, Then the notice says the downloaded helper tool failed its safety check and was not used (plain words, no hash dump), the failure is recorded, and the file is deleted.
  - The notice never shows a raw log or the text "going on without it" alone. The full detail goes to the log (REQ-BASE-02).
  - A failure caused by the missing tool is told apart from a failure of the verb itself; both are recorded.
- REQ-BASE-09 (decision; stakeholder 2026-12-15): The check of the downloaded tool is mandatory.
  - The downloaded file is compared with a SHA-256 fixed in the app before it is used. A file that does not match is never run and never kept in the tools folder. There is no setting or fallback that skips the check.
  - The same check is made on a file already in the tools folder before it is trusted (so a damaged or replaced file is fetched again or refused).
  - Check: a test with a file of a wrong checksum shows it is refused, deleted, not run, and gives the message of REQ-BASE-08.
- REQ-BASE-10 (decision; stakeholder 2026-12-15): Nothing is installed system-wide.
  - The app does not use Homebrew, `sudo`, `/usr/local` or `/opt/homebrew`, and does not change the person's PATH or shell files. The tool lives in the app tools folder and is given to winetricks only for the run (for that process).
  - Check: after a first launch on a clean Mac, nothing outside the app's folders changed; removing the app's folder removes the tool.
- REQ-BASE-11 (licence; flag, not a decision): `cabextract` is GPL-2.0-or-later. Before it is shipped or fetched by the app, a source and licence record is needed in THIRD-PARTY-NOTICES.md (name, version, licence, where the source is, how it is obtained). The PM decides how (see Q-08). No code of cabextract is copied into the repository by this item; the app only fetches a binary.
  - Check: THIRD-PARTY-NOTICES.md has the entry before the change is merged.

## Scenarios (user-visible)
1. First launch, ok, Mac without cabextract: the app fetches the pinned cabextract (checksum checked), both verbs succeed, marks written, the log holds the output, later starts are quick, the text is as today. The person did nothing.
2. First launch, offline: the tool cannot be fetched; the card says in plain words that the helper tool could not be downloaded (no connection); the failure is recorded, the log has the detail, the game starts without the components. Later, with a connection, "Retry Windows components" fetches the tool and runs the verbs.
3. Tool already present (fetched earlier or kept in the app tools folder, checksum ok): no download; the verbs run at once.
4. Downloaded tool with a wrong checksum: refused and deleted, the card says it failed its safety check, failure recorded, game starts.
5. A verb fails for another reason (the tool is there): recorded, the log has the output, the card says a Windows component could not be added and how to retry.
6. Second launch after a failure: no base step, no minutes of waiting, the game starts; the card does not promise anything false and the failure stays recorded.
7. Explicit retry: the person chooses "Retry Windows components"; that game's wineserver is stopped, only that verb's cache is cleared, the step runs; success is marked, failure is recorded again and the log grows.
8. Engine change: one automatic new try per engine change, recorded. An app update alone does not re-run anything.
9. Old game that succeeded before: the same as today, nothing visible changes. Old game that failed before this change: one more run, recorded (REQ-BASE-05).
10. Folder game with no `profile.json`: a failure at first set-up is recorded and shown, and the log is kept. Later launches do not run the base step again and do not retry on their own, not even after an engine change; the person can retry by hand. The check at every launch for such games is not part of this item (BASE-ALLGAMES).

## Acceptance (checked by tests and by the user on the real game)
| ID | Check |
|---|---|
| REQ-BASE-01 | test: failing verb gives a mark; second preparation runs 0 winetricks for it; the other verb is judged alone |
| REQ-BASE-02 | test: log file present after success and after failure, has the verb names and the full output; deleted with the game folder |
| REQ-BASE-03 | test: retry clears the mark, stops only that game's wineserver, clears only that verb's cache; next preparation runs only that verb; second failure is recorded again; an engine change gives one automatic try and an app-version change gives none |
| REQ-BASE-04 | test or screenshot of the text in the cases (success, failure, offline, retry); grep of the guide for the false promise and for a manual install instruction |
| REQ-BASE-05 | test: a `ready` fixture from before this change loads; existing tests of the base rule (~6046-6060, 6115) pass unchanged |
| REQ-BASE-06 | review of the diff |
| REQ-BASE-07 | test with the tool absent: it is placed in the app tools folder before the verb runs (download faked); with the tool present: no download |
| REQ-BASE-08 | test: offline and wrong-checksum cases give the two plain messages and a recorded failure |
| REQ-BASE-09 | test: wrong checksum refused, deleted, not run; a damaged file already present is refused |
| REQ-BASE-10 | review of the diff (no Homebrew, sudo, PATH or shell-file change); manual check on a clean Mac |
| REQ-BASE-11 | THIRD-PARTY-NOTICES.md entry exists |
| all | user: BlazBlue Centralfiction on a Mac without cabextract launched twice; the base step succeeds the first time and the second start does not wait. Offline first launch shows the clear message. Not yet verified on any machine |

## Architecture
Does the architecture change? Probably not in structure: same crate, same `ready` marks, one more log file, and one more pinned download that follows the pattern already in ARCHITECTURE.md (line 43: downloads pinned by SHA-256 from third-party releases; line 182: the risk of pinned third-party files that run as the user). The new pinned binary adds to that same risk and to its list of pinned items; the TA should add it to that list. Two points go to the TA: a new kind of mark in `ready` is a stored format (does it need an ADR; the backlog row says "ADR only if the stored format is a contract"), and the source of the cabextract binary (Q-07). I read only the lines named above of ARCHITECTURE.md, not the whole file.

## Decided (stakeholder, 2026-12-15, "theo khuyến nghị")
| ID | Decision | Where used |
|---|---|---|
| Q-01 | Retry is manual plus one automatic try per engine change; not on app update | REQ-BASE-03 |
| Q-02 | A "Retry Windows components" item in the game's menu | REQ-BASE-03 |
| Q-03 | A log file on disk is enough; "open log" later | REQ-BASE-02 |
| Q-04 | A short, non-blocking notice on the card when a base verb fails | REQ-BASE-04, 08 |
| Q-05 | Games with no record get one more run, which is then recorded | REQ-BASE-05 |
| Q-06 | (domain expert, answered) before a retry: stop that game's own wineserver and clear only that verb's cache; never other verbs' caches, never pkill | REQ-BASE-03 |
| (no ID) | The app fetches a pinned, checksummed cabextract into its own tools folder, no manual setup | REQ-BASE-07 to 10 |

## Open questions (hypotheses; for the PM)
| ID | Question | Source | Recommended answer |
|---|---|---|---|
| Q-07 | Where does the pinned cabextract binary come from? An upstream release has source only; a Mac binary must be built by someone (the project, or a third party), for Apple silicon and Intel. This is a technical and licence choice | hypothesis (documentation not read; my recollection only) | TA proposes the source and the build; PM raises a decision request if it costs a hosting or build duty |
| Q-08 | cabextract is GPL-2.0-or-later. For fetching a separate program (not linked into the app) the PM should confirm with the user how the source and licence are recorded in THIRD-PARTY-NOTICES.md (version, licence, link to the exact source) and whether a copy of the source must be offered | hypothesis (my reading; not legal advice; source: general knowledge of the licence) | Record it before merge; the domain expert or TA confirms the obligations. I do not decide |
| Q-09 | Does the automatic try on an engine change also apply to a failure that was caused by the missing tool (offline)? Proposed: yes, it is the same rule (the failed verbs are tried once per engine change) | hypothesis (my reading of Q-01) | Yes; and the manual retry always works |

## Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The column below is the BA's proposal only; it is not decided and changes nothing until the stakeholder sets it (through the PM). M = must, S = should, C = could.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-BASE-01..05 | M | The backlog criteria (1) to (6) and the stakeholder's Q-01..Q-05 name them as the fix itself |
| REQ-BASE-06 | M | Scope guard: keeps the item from changing who gets the base set |
| REQ-BASE-07..10 | M | Remove the cause (stakeholder choice of 2026-12-15) with the mandatory checksum and no system-wide install |
| REQ-BASE-11 | M | Licence record before shipping (AGENT.md licences rule) |

## Not verified
Nothing was run. The line numbers are the Engineer's; I read ~2231-2307 earlier and agree with the diagnosis. The cause (missing cabextract, exit 1, the warning text) is the Engineer's reproduction and I did not repeat it. I did not check where `ready` is read and written, whether other code paths (an installer disc) share the base step, the exact current text in `DownloadBanner.svelte` beyond the grep, or the current contents of TROUBLESHOOTING.md line 47 and THIRD-PARTY-NOTICES.md. The domain expert's Q-06 answer is taken from the PM's message, not read from a file. Whether a verb can pass with cabextract present on this game, whether the pinned binary works on both Mac CPUs, and whether the engine-change trigger can be detected from existing data (how an "engine change" is recorded) are not known; the last goes to the TA.
