---
id: PLAN-OPTION-A
status: in force
date: 2026-12-28
author-role: pm
sources: docs/06-governance/decisions/CD-046.md (option A); docs/04-wbs/backlog.md (the 34 rows, read in full); docs/06-governance/PENDING-DECISIONS.md; tech designs of STEAM-STARTING-1 (branch, 25642ac), PLAY-LOCK-01 and WIZ-ARCHIVE; file lists of defect/DEF-034 (60d4495) and wiz-archive-step3b (48137f1); code of main at 63aa192, read only
links: docs/00-overview/PLAN.md, docs/06-governance/process.md, docs/06-governance/reports/pm/2026-12-28-trial-option-a.md
---
Role: pm

# Working plan for option A: a finished version for the Mac

The user chose it on 2026-12-28: "A: bản hoàn chỉnh Mac". The list is fixed: 34 items, and 3 the user added the same day, "Thêm cả ba" (CD-046 sections 5 and 7), so 37. The backlog holds the states; this file holds only the order. The PM updates it after each merge.

**No stops until the final review** (the user, 2026-12-28: "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt"; reading and limits: CD-046 section 6). A choice with an expert recommendation follows it and goes into the [final review](final-review-option-a.md). In the table below, "approval by the user before code" now stops work only for what CD-046 section 6 keeps with the user: here anything that deletes the user's files (WIZ-ARCHIVE-CRASH), and "test all".

**Rules for every wave**
- One run is 45 minutes or less, one role (PRO-37). One Rust build at a time (process.md, PRO-40).
- One writer per set of files (section 2). One merge at a time; `CHANGELOG.md` is joined at the merge.
- Each code item: Engineer, Tester PASS, PM merge and clean-up.

## 0. Resumed 2026-12-29: the open items
The hold of 2026-12-29 is lifted: told that 7 of the 37 items are open and that going on starts with WIN-41, the user answered **"Làm tiếp cho xong đi"** ([CD-046](../../decisions/CD-046.md) section 11). It covers these seven items only. **WIN-41 is merged** (7fc79845); the others follow in the order below, after the pause.

The same day the user answered P-34, P-35 and P-36 (**"Đồng ý cả ba câu, làm luôn"**, CD-046 section 12). Four rows join the list, to be done now: GENESIS-CRASH-1 (level 1, merged the same day), BACKUP-SYSTEM-1 with BACKUP-WORDS-1 (one item, level 2) and DOC-ONLINEFIX-1 (done).

**The 43 items, counted again on 2026-12-30: 5 done, 37 waiting for the user's try, 1 open.** (BACKUP-OVERWRITE-1 and BACKUP-SAVES-SKIPPED-1 joined on 2026-12-29, CD-046 sections 13 and 14.)
- Done (5): WIZ-PICKER-TEXT, DEF-033, DEF-035, PANIC-CARD-1, DOC-ONLINEFIX-1.
- Merged, waiting for the user's try (37): the 18 tries (CD-046 section 3, part 2), WIN-41 among them; DEF-034, STEAM-STARTING-1, STEAM-1, PLAY-LOCK-01, PC-HANDOFF-1, RAISE-WRONG-WINE-1, REN-04, DATA-SAFE-SAVES-1, SCAN-UNREADABLE-1, GENESIS-CRASH-1, BACKUP-OVERWRITE-1, SEC-AUDIT-1.3, SEC-AUDIT-1.2, BACKUP-SAVES-SKIPPED-1, BACKUP-SYSTEM-1, BACKUP-WORDS-1, WIZ-ARCHIVE, WIZ-ARCHIVE-5B3B, WIZ-ARCHIVE-CRASH.
- Open (1): SEC-AUDIT-1.1, Deferred until 2027-01-03 19:00.

**New in the newest build, `vuretro-builds/2026-12-30-1da2d71/`, against `2026-12-29-6f9ce7a/`:** PLAY-LOCK-01 (5669f95), RAISE-WRONG-WINE-1 (14be1c6), QUICKEXIT-EMULATOR-1 (0bea974b), GENESIS-CRASH-1 (8f4466a5), WIN-41 (7fc79845), WIZ-ARCHIVE 3b (01096f74, with QUIT-CMDQ-STEAM-1), BACKUP-OVERWRITE-1 (6d397490), SEC-AUDIT-1.3 step 2 with 1.2 (f2540865), BACKUP-SAVES-SKIPPED-1 (a47bdff6), BACKUP-SYSTEM-1 with BACKUP-WORDS-1 (233f4b30) and PAD-CONFIRM-BEHIND-1 (5b5e6833, outside the 43). Their tries need this build.

**Only on this Mac, no other copy:** `design/SEC-AUDIT-1.1`. `design/SEC-AUDIT-1.1` and `wiz-archive-step3b` were on GitHub, which is public, for about two minutes on 2026-12-29 and were removed at the user's word ("Gỡ khỏi GitHub"). **Do not push it as a branch again without asking the user.** Corrected the same day: since the merge of WIZ-ARCHIVE 3b (01096f74) all commits of `wiz-archive-step3b` are in `main` and so public; the branch itself was deleted on 2026-12-29 at the user's word.

**Paused 2026-12-29:** the user chose "Chỉ làm nốt" (CD-046 section 14). **The pause is complete: all four items below are merged.**

**To be finished before the pause:**

| Item | Branch, last commit | Next step |
|---|---|---|
| Build process (PRO-41) | merged (5e04ece0) | done |
| WIN-41 | merged (7fc79845) | the user's try, with the next build |
| WIZ-ARCHIVE 3b | merged (01096f74) | the user's try, step 11e; 4b, 2 and 5b are merged too (place 4) |
| BACKUP-OVERWRITE-1 (run B1) | merged (6d397490) | the user's try, with the next build |

**The order, approved by the user on 2026-12-29 ("Duyệt thứ tự"), and reopened the same day ("Tiếp tục") within the weekly ceiling (PRO-44; CD-046 section 15).** What the ceiling stops goes on by itself: the scheduled task `vuretro-lam-tiep` runs every 6 hours (from 2026-12-30; before: from 2027-01-03 19:10).

**2026-12-30: places 1 to 5 are done; places 6 and 7 are Deferred until the weekly limit resets, 2027-01-03 19:00.** The ceiling is 90 % (CD-046 section 18), but from 85 % only work in progress is finished (PRO-44), the week is at about 85 % (the coordinator's figure), and nothing is in progress. New since the build of 2026-12-30: WIZ-ARCHIVE 5b, 2 and the names, WIZ-ARCHIVE-CRASH; their tries (11g to 11j) need the next build.

**What the next session does first, after the reset** (the scheduled task runs every 6 hours; before the reset it starts nothing new):
1. SEC-AUDIT-1.1: merge `main` into `design/SEC-AUDIT-1.1` in its worktree `sec-audit-11`, then the Engineer. **The user is asked before it is merged or pushed.**
2. Every instruction that probes the installer carries the rule of R-03 ([risks](../../risks.md)); PROBE-RULE-1 puts it into the skills.
3. Then place 7. WIZ-KEYS-BEHIND-1 waits for the user's answer; after a yes it waits for the reset too, unless the user says otherwise.

**The local build that the user asked for is made** ("Làm xong hết rồi build app", CD-046 section 17): `vuretro-builds/2026-12-30-1da2d71/`, from 1da2d71b, with all merges up to BACKUP-SYSTEM-1 and a new `THU-NGHIEM.md`. Unsigned, not started by the team, no release.

| # | Item | Branch, last commit | Next step | Minutes left (planning) |
|---|---|---|---|---|
| 1 | SEC-AUDIT-1.3 step 2, with 1.2 | merged (f2540865) | the user's try, with the next build | 0 |
| 2 | BACKUP-SAVES-SKIPPED-1 | merged (a47bdff6) | the user's try, with the next build | 0 |
| 3 | BACKUP-SYSTEM-1 with BACKUP-WORDS-1 | merged (233f4b30); ADR-018 still Proposed | the user's try, with the next build | 0 |
| 4 | WIZ-ARCHIVE 4b, 2, 5b | **done:** 4b (6e5df447), 5b (6a560a4a) with its fixes (f89195b3), 2 with the names (5df27d4b) | the user's try, with the next build | 0 |
| 5 | WIZ-ARCHIVE-CRASH | **done:** merged (684449d3) | the user's try, step 11j, with the next build | 0 |
| 6 | SEC-AUDIT-1.1 | `design/SEC-AUDIT-1.1`, f87f9977, only on this Mac | **Deferred until 2027-01-03 19:00.** `main` merged in, then the Engineer; 4b and the backup item (same files) are merged. What it must keep: tech-design of BACKUP-SYSTEM-1, section 12 | 45 + 45 + 45, Tester 45, TA 20 |
| 7 | Tester round on the tries (section 4), then a new app build | none | **Deferred until 2027-01-03 19:00**, after place 6. Tester, then PM | not estimated |

Not in the list: the code map (CODEMAP-1) and the other New rows. Tokens are not known. "test all" still needs the user's word.

**Waits for the user:**
- the tries with the build (`THU-NGHIEM.md` beside it); the build of 2026-12-30 adds steps 0b, 5, 11, 11e and 11f and steps 6e, 6k to 6u and 10a to 10d of the [final review](final-review-option-a.md);
- Guilty Gear -Strive- (WIN-41): the user will play it and give feedback; do not ask again;
- the final review, rows 1 to 75;
- TOOLCHAIN-ARM64-1: may the Apple Silicon Rust toolchain be installed for a try?

## 0b. The evening of 2026-12-28: the order then (history)
The user approved tonight's recommendations in advance and expects a report on 2026-12-29 (CD-046 section 8). The order is the coordinator's.
1. **STEAM-STARTING-1 with DEF-034 slice B: merged 2026-12-29 (1174783)**; it is in the local builds for the user, `vuretro-builds/2026-12-29-ef01b77/` and, with all merges up to PC-HANDOFF-1, `vuretro-builds/2026-12-29-6f9ce7a/` (not started by the team). The folder `crates/library/src/adapters/steam/` is free again.
2. **DEF-033 with PANIC-CARD-1: merged 2026-12-28 (8862822).** **RAISE-WRONG-WINE-1 (same file): merged 2026-12-29 (14be1c6).**
3. **SEC-AUDIT-1.3 step 1: merged 2026-12-29 (ef01b77)**, in the same build. DATA-SAFE-SAVES-1 E1 to E3 and SCAN-UNREADABLE-1 may start.
4. **DATA-SAFE-SAVES-1 R1: merged 2026-12-28 (62ea62f).** **E1 to E3: merged 2026-12-29 (868a941).** **SCAN-UNREADABLE-1: merged 2026-12-29 (9147dce).**
5. Then the rest, by the table below. **DEF-035: merged 2026-12-29 (5d47cbf).** **STEAM-1 slice 4: merged 2026-12-29 (367cc1a).** **REN-04: merged 2026-12-29 (2707cff).** **PC-HANDOFF-1: merged 2026-12-29 (6283a17).** **PLAY-LOCK-01: merged 2026-12-29 (5669f95).** The rest: section 0.

## 0a. Where the Steam feature stops
The user, 2026-12-29: "còn gì nữa không, đảm bảo công việc hoặc tính năng steam feature phải co điểm dừng". **Decided by the user** the same day, after the coordinator told them the stopping point: "Đồng ý, cứ làm tiếp tới khi xong" ([CD-046](../../decisions/CD-046.md) section 9). The fixed list of 37 does not change, and option A goes on in the order of this plan.

**1. Finished when these three are done:**
- (a) DEF-035 has the Tester's PASS and is merged. **Done 2026-12-29 (5d47cbf).**
- (b) STEAM-1 slice 4: the guide brought up to date, the contracts, and a clean-up list that the TA fixes **before** the run. One Engineer run, one Tester run, no new behaviour. **Done 2026-12-29 (367cc1a).** With (a) and (b) the team's part is finished; only (c) is left.
- (c) The user's Steam tries (part 1 of `THU-NGHIEM.md` beside the build of 2026-12-29) are answered, and what fails there and is of a kind named in point 2 is cured. This closes STEAM-STARTING-1, DEF-034, STEAM-TRAY-1 and STEAM-DOCK-2, and STEAM-KEYFOCUS-1 with the key step of try 4.

**2. After that only these reopen it:** Steam does not open, or a Steam game does not start; a game, a save or a setting is lost; a process stays behind after quitting; keys do not reach a game; vuretro says something false about Steam. Everything else is logged as New and not worked on without the user's word.

**3. Not part of it, all stay New:** STEAM-OPEN-ODDWIN-1, STEAM-OPEN-BADLOOK-1, TEST-STEAM-TELL-HANG-1, STEAM-WATCH-PANIC-1, STEAM-PREP-PANIC-1, STEAM-SIGNIN-TEXT-1, STEAM-FRONT-1, STEAM-TOOLTIP-1, STEAM-HOME-1, STEAM-DNS-1, STEAM-ANTICHEAT-1, STEAM-ENGINE-MARK-1, STEAMTRAY-NOFOLLOW-1. STEAM-LGPL-REL-1 is needed only before a build is given to other people.

PC-HANDOFF-1 and RAISE-WRONG-WINE-1 touch the Steam folder or its games, but are items of their own in option A: they do not hold the Steam feature open.

## 1. Waves
E Engineer, T Tester, D Designer. Run counts are the PM's estimate (opinion), without repeats.

| Wave | Item | Runs | Depends on | Approval by the user before code |
|---|---|---|---|---|
| **1, now** | DEF-034 slice A | done | **merged 2026-12-28 (9ed4553)** | none (approved) |
| | DEF-033 with PANIC-CARD-1 | done | **merged 2026-12-28 (8862822)** | none |
| | DATA-SAFE-SAVES-1 and SCAN-UNREADABLE-1, design and specs | TA1 BA1 | **done**, on `main` (62ea62f), with ADR-016 | none (on recommendation) |
| | SEC-AUDIT-1.3 with 1.2, design | TA1 | **ready** (11e99ea): level 2, two steps | none |
| | PC-HANDOFF-1, design | TA1 | **ready** (9f4ebb3): level 2 by its size | none |
| | PC-HANDOFF-1, spec and Wine Staging check | done | on `design/PC-HANDOFF-1` | none |
| **2** | STEAM-STARTING-1 with DEF-034 slice B | done | **merged 2026-12-29 (1174783)**, TEST-STEAM-UNSTEADY-1 with it | none |
| | SEC-AUDIT-1.3 with 1.2, step 1 (safe reading and saving) | done | **merged 2026-12-29 (ef01b77)** | none |
| | DATA-SAFE-SAVES-1 R1 (Stop closes a console game properly) | done | **merged 2026-12-28 (62ea62f)** | none |
| | DATA-SAFE-SAVES-1, E1 to E3 | done | **merged 2026-12-29 (868a941)**; E4 after option A | none |
| | SCAN-UNREADABLE-1, code | done | **merged 2026-12-29 (9147dce)** | none |
| | RAISE-WRONG-WINE-1 | done | **merged 2026-12-29 (14be1c6)** | none (level 1 stands, no new native call) |
| | REN-04 and WIZ-ARCHIVE-CRASH, designs | TA2 | nothing | CRASH: yes, if anything is removed without asking |
| | WIZ-ARCHIVE 3b, repeat of the flaky test | T1 | a quiet Mac: **no other build for 30 min**; P-11 | P-11 |
| **Tester round** | what the team can cover of the 18 tries (section 4) | T4 | STEAM-STARTING-1 and slice B merged for the Steam part; the rest can start when a build slot is free | none |
| **3** | PLAY-LOCK-01 | done | **merged 2026-12-29 (5669f95)** | none; four additions in the final review |
| | SEC-AUDIT-1.3 with 1.2, step 2 (the notices, ADR-014) | TA1 D1 E2 T1 | STEAM-STARTING-1 and PLAY-LOCK-01 merged; next after WIN-41 | none (on recommendation) |
| | PC-HANDOFF-1, code | done | **merged 2026-12-29 (6283a17)** | none |
| | DEF-035 | done | **merged 2026-12-29 (5d47cbf)** | none |
| | SEC-AUDIT-1.1, design, spec and words | TA1 BA1 D1 | design revision 3 and spec **ready** (bfa1c77) | ADR-015 accepted by the user (CD-048) |
| **4** | WIZ-ARCHIVE 3b (rebase, new test round), then 4b | E4 T3 | wave 2 repeat; PLAY-LOCK-01 merged | none (spec and screens approved) |
| | REN-04, code | done | **merged 2026-12-29 (2707cff)** | none; ADR-017 applied on recommendation, Proposed, final review |
| | WIN-41, the open part (centring, guide note) | TA1 E2 T1 | **in work**; RAISE-WRONG-WINE-1 merged (P-25 = A on recommendation) | none |
| **5** | WIZ-ARCHIVE step 2, then 5b | E3 D1 T2 | 4b merged (REN-04 is, 2707cff) | none |
| | WIZ-ARCHIVE-CRASH, code | E1 T1 | 3b and step 2 merged (`wine_procs/` is on `main`) | as wave 2 |
| | SEC-AUDIT-1.1, code | E3 T1 | SEC-AUDIT-1.3 step 1 and 4b merged | none (CD-048) |
| | STEAM-1 slice 4 (guide, contracts, clean-up by the TA's list) | done | **merged 2026-12-29 (367cc1a)** | none |
| **Build 2** | final build, the user's last tries, full suite | PM1 T1 | all above. The condition for any next build (DATA-SAFE-SAVES-1 with the guide's exception for the memory cards) is met: 868a941 | **"test all"** and the user's final yes |

The rows add up to about 93 runs. The designs of 2026-12-28 added 15: 8 for SEC-AUDIT-1.3, 4 for PC-HANDOFF-1 and 3 for SEC-AUDIT-1.1. The three added items are 7 more. With merges and about one repeat in five it is about 120, against the 90 of CD-046. Faults found in the user's tries are not in it. PC-HANDOFF-1 is six Engineer runs and a TA check since 2026-12-29, four runs more.

## 2. Files that several items touch: never in parallel

| Files | Items, in this order |
|---|---|
| `crates/library/src/adapters/steam/` | DEF-034 A, STEAM-STARTING-1 with B, DEF-035, STEAM-1 slice 4, PC-HANDOFF-1 (all merged; the look at the processes is in `adapters/wine_procs/` now) |
| `crates/core/src/service.rs`, `ports.rs`, `model.rs` | STEAM-STARTING-1 (`ports.rs`, `service/steam.rs`), PLAY-LOCK-01, WIZ-ARCHIVE 3b, 4b, SEC-AUDIT-1.1 |
| `crates/library/src/adapters/store.rs` | SEC-AUDIT-1.3 with 1.2 (one change), then SEC-AUDIT-1.1 |
| `crates/library/src/adapters/launcher.rs` | DATA-SAFE-SAVES-1 E3, PC-HANDOFF-1 (both merged) |
| `crates/library/src/adapters/wine_installer.rs` | REN-04 (merged), WIN-41, WIZ-ARCHIVE step 2, WIZ-ARCHIVE-CRASH: one at a time |
| `src-tauri/src/commands/launch.rs`, `front.rs` | DEF-033 with PANIC-CARD-1, RAISE-WRONG-WINE-1, WIN-41 |
| `src-tauri/src/main.rs` | STEAM-STARTING-1, SEC-AUDIT-1.3 step 2, WIZ-ARCHIVE 3b (its branch already conflicts here), SEC-AUDIT-1.1 |
| `ui/src/App.svelte`, `lib/mock.js`, `lib/store.svelte.js` | STEAM-STARTING-1, then PLAY-LOCK-01 and SEC-AUDIT-1.3 step 2 one after the other, WIZ-ARCHIVE 5b |

SEC-AUDIT-1.3 step 1 stays inside the storage adapter (`store.rs`, `storage.rs`, two new files and two `mod` lines), so it can run beside STEAM-STARTING-1. Step 2 also needs one check in `service.rs`.

## 3. Start now, beside DEF-034 and STEAM-STARTING-1
Both Steam items stay in `adapters/steam/`, `core/src/steam*.rs`, `ports.rs`, `commands/steam.rs` and the page. None of the three below touches those. DEF-033 is the second Rust build; the two TA runs build nothing. Each delegation adds the opening sentence, the estimate and the cargo prefix of `delegation-prompts.md`.

1. **DEF-033, Engineer** (level 1, about 35 min, branch `defect/DEF-033`, own worktree). When "Run the installer" of a disc fails by a panic, the card "Setting the game up" stays for ever, because `run_pc_installer` in `src-tauri/src/commands/launch.rs` (about line 220) sends `pc-prepared` only after a normal return. First a failing test with a forced panic, then the fix: after every end, a panic included, `pc-prepared` is sent once and the person gets a plain message, never "task ... panicked". The busy answer (`PC_BUSY`) still sends nothing. Look whether `prepare_pc` and `retry_pc_base` in the same file have the same gap and report it; do not fix it silently. Only `launch.rs`. Checks: the Tauri row (fmt, clippy, tests of `launch`), on a clean extract. Hand over to a Tester.
2. **SEC-AUDIT-1.3 with 1.2, TA: done, 11e99ea.** The brief was (docs only, about 35 min): One bad entry in `library.json` makes the whole library read as empty, and the next save can overwrite it (`read_json`, `write_json` in `crates/library/src/adapters/store.rs`). Write a short rule the Engineer can test: a bad entry is kept aside and the rest loads; the damaged file is copied before any overwrite (name, how many copies); a whole file that cannot be read; the same for `settings.json`; write to a temporary file, then rename; how a failed write is reported without changing `ports.rs` or `service.rs` in the first step. Say whether the person must be told, whether an ADR or level 2 is needed, and split the code into runs of 45 minutes. Use made-up files only; never open the user's data folder.
3. **PC-HANDOFF-1, TA: done, 28cc905.** The brief was (docs only, about 30 min): A launcher that starts the game and then ends makes the app stop the whole Windows of that game (`wineserver -k`; `spec()` in `wine_installer.rs`, `Runner::cleanup` in `launcher.rs`). Read the row, the Domain expert's answer Q-05 (`2026-12-21-quickexit-answers.md`) and ADR-007. Decide how the app sees that other programs of the same prefix still run, what it waits for and how long, that Stop still ends everything, and what happens to the quick-exit card and the play time. Rule on level 1 or 2 and on REQ-QEXIT-06, which describes today's behaviour. Name the failing test with a stand-in `wine`. Nothing is run with real Wine.

## 4. The 18 tries: what the Tester can cover
Session 1 was done on 2026-12-28 ("Đều được"; [record](2026-12-28-trial-option-a.md)). The team covers what it can with made-up data and its own folders; the rest is one session in the [final review](final-review-option-a.md). The app itself always opens the user's data folder, and clicking in it for the user is not allowed. So the Tester uses headless Chrome with sample data, tests in temporary folders, and the backend with a data folder of its own (`VURETRO_DATA`, existing ignored tests).

| Item | The Tester can cover | Cannot, and why |
|---|---|---|
| WIZ-PICKER-TEXT | Done | nothing |
| SET-13, UI-39, UI-40 | the "Look" cases left, in headless Chrome: sizes, narrow window, light theme, forced colours, keyboard, mouse drag, simulated gamepad; backup and restore in a temporary folder | real gamepad and trackpad, native menu: hardware and the real app |
| UI-PCART | list, details, Continue card; the icon taken from a sample program | a real new game in the real app |
| UI-LAUNCHCARD-TEXT | the card with real winetricks lines and a long string | a real first launch seen on the screen |
| ZIP-PROGRESS | the texts for 17 GB | what the user saw on 14 December |
| ZIP-SPACE | a real unpack onto a small disk image that is too small (to be tried) | nothing more, if that works |
| ZIP-ZSTD | nothing left on the Mac | Windows and Linux compile check: no machine, CI is off |
| BASE-RETRY, BASE-CABEXTRACT | the real tools in a new prefix with a stand-in game; the second start installs nothing | playing BlazBlue (the user's game); an Intel Mac |
| PC-QUICKEXIT-1 | a small Windows program that ends within 15 s, through the backend; the card in headless Chrome | both together in the real app |
| STEAM-TRAY-1, STEAM-DOCK-2 | in the test prefix: engine line, one Dock icon by `lsappinfo`, close by command, reopen, nothing left after a stop | the X while Steam is in front, minimize, Cmd+H, Spaces, full screen, the menu bar, a game's keys: need a person's hand and eye |
| STEAM-KEYFOCUS-1 | nothing beyond the tests that exist | needs a real key press in a real game |
| WIN-42, GFX-09, POS-10 | nothing | the user's own games; POS-10 also needs the Accessibility permission |

So 7 items can be covered but for hardware or the real screen (SET-13, UI-39, UI-40, UI-PCART, UI-LAUNCHCARD-TEXT, ZIP-PROGRESS, ZIP-SPACE), 5 in part, 4 not at all; ZIP-ZSTD has nothing left on the Mac and WIZ-PICKER-TEXT is Done. A Tester PASS on a part does not close the row; the final review does.

**The Steam start of STEAM-STARTING-1 run 0: by the Engineer, in the team's test prefix.** The records show it is possible: the [handoff of 2026-12-24](../../../08-implementation/reports/engineer/2026-12-24-handoff-steam-tray-1-steam-dock-2-r1.md), addendum "Team checks on r3.1", has five cold starts there without the user, "Steam signed in by itself", with scripts `60-starts.sh` and those of the r3 spike. The prefix is `dev.vuvn.vuretro-steamtest/e1-sikarugir`, a folder of its own beside the app's ([trial](../../../01-business-analysis/reports/domain-expert/2026-12-23-winemac-trial.md)). Limits:
- That Steam is signed in with **the user's account**. Start, read the window list, stop; no store, install, purchase or setting, and no account name in a log.
- Only when the user's own vuretro and Steam are not running. Never stop a process the Engineer did not start.
- It shows the main window, and maybe the small 700 x 440 one seen on 2026-12-24. The sign-in window, Steam's update window and the uninstall question will probably not come; they stay unverified, and the design's fallback covers them.
- Whether the prefix is still there was not checked by the PM. If it is gone or signed out, stop and report; do not sign in.

## 5. Questions that A needs
**Rows 1 to 6: decided on recommendation 2026-12-28, for the final review.** The user has not approved them.

| # | Question | Recommendation (PM; opinion unless said) | Needed before |
|---|---|---|---|
| 1 | P-32: after a crash of vuretro, the notice about the missing Dock fix shows only at the next start of Steam. Fine? | Yes: rare, no harm, more code otherwise | DEF-034 slice B |
| 2 | P-11: repeat the flaky archive test on a quiet Mac (30 min, the team pauses), rather than install another toolchain | A, repeat first: it changes nothing on the Mac | WIZ-ARCHIVE 3b |
| 3 | P-25: the look of the GGST window | A: centred, normal title bar, the green button does not change the size. The game cannot be set to Windowed automatically, so it stays one choice in the game's own options | WIN-41 |
| 4 | T-02, T-03 and a full disk: may they stay "not tried" for A? (`cabextract` downloaded outside the app, an Intel Mac, an archive on a full disk) | Yes: A is for this Mac; the app fetched its own copy and it ran here on 2026-12-15 | closing BASE-CABEXTRACT, BASE-RETRY, ZIP-SPACE |
| 5 | PLAY-LOCK-01 adds one field to the data the page reads. Is a line in the interface document enough, without an ADR? | Yes (also the TA's proposal: additive, already decided in CD-036) | PLAY-LOCK-01 |
| 6 | ZIP-ZSTD: may the compile check on Windows and Linux be left out? | Yes: A is for the Mac only; the check comes back with option C or a release for those systems | closing ZIP-ZSTD |

Later, when the design is there: WIZ-ARCHIVE-CRASH if it removes anything, and "test all" at the end. **Not needed for A:** P-10, P-12 to P-24, P-26 to P-30. P-22 (how leftovers of an unpack show in Disk space) belongs to WIZ-ARCHIVE-STORAGE, which is not on the list.

## 6. States
Corrected on 2026-12-28 where the records settle them: 14 merged items now say Awaiting test (three of them had no state column), the items in work say In progress, and WIZ-ARCHIVE-5B3B says Selected. WIZ-PICKER-TEXT is Done.

Still in doubt, nothing changed:
- **WIZ-ARCHIVE-5B3B:** its name leaves out 4b and step 2, which the parent row still owes; this plan counts them.
- **BASE-RETRY:** no approval of its spec text is recorded. GFX-09 and POS-10 have no Tester report that this pass found.

## 7. Not verified
Nothing was built or run. File overlaps come from designs, branch file lists and reading; an item without a design may touch more. That DEF-034 round 2 stays in its files is from its branch today.
