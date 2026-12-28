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

The user chose it on 2026-12-28: "A: bản hoàn chỉnh Mac". The list of 34 is fixed (CD-046 section 5). The backlog holds the states; this file holds only the order. The PM updates it after each merge.

**Rules for every wave**
- One run is 45 minutes or less, one role (PRO-37). At most **two Rust builds at a time** on this Mac: a Tester or PM build counts too. Docs-only runs (BA, TA, Designer) do not count.
- One writer per set of files (section 2). One merge at a time; `CHANGELOG.md` is joined at the merge.
- Each code item: Engineer, Tester PASS, PM merge and clean-up.

## 1. Waves
E Engineer, T Tester, D Designer. Run counts are the PM's estimate (opinion), without repeats.

| Wave | Item | Runs | Depends on | Approval by the user before code |
|---|---|---|---|---|
| **1, now** | DEF-034 slice A, round 2 | E1 T1 | in work | none (approved) |
| | DEF-033 | E1 T1 | nothing | none |
| | SEC-AUDIT-1.3 with 1.2, repair rule | TA1 | nothing | only if the TA proposes a new message or loses anything |
| | PC-HANDOFF-1, ruling | TA1 | nothing | only if the TA raises it to level 2 |
| **2** | STEAM-STARTING-1 with DEF-034 slice B | E6 D1 T2 | slice A merged. **After run 0 the user opens Steam once on that build (5 min); run 4 waits for it** | none for the screens (approved); Q-25 (P-32) for slice B |
| | SEC-AUDIT-1.3 with 1.2, code | E2 T1 | the TA's rule | as above |
| | RAISE-WRONG-WINE-1 | E2 T1 | DEF-033 merged (same file) | none, unless it needs a new native call |
| | REN-04 and WIZ-ARCHIVE-CRASH, designs | TA2 | nothing | CRASH: yes, if anything is removed without asking |
| | WIZ-ARCHIVE 3b, repeat of the flaky test | T1 | a quiet Mac: **no other build for 30 min**; P-11 | P-11 |
| **Build 1** | a local build for the user | PM1 | STEAM-STARTING-1 and slice B merged | none (no tag, no release) |
| **3** | PLAY-LOCK-01 | E5 D1 T2 | STEAM-STARTING-1 merged | spec and screens approved; question 5 of section 5 |
| | PC-HANDOFF-1, code | E1 T1 | the TA's ruling | as wave 1 |
| | DEF-035 | E1 T1 | STEAM-STARTING-1 merged | none |
| | SEC-AUDIT-1.1, design | TA1 | SEC-AUDIT-1.3 merged | **yes: an ADR** (where the password is kept) |
| **4** | WIZ-ARCHIVE 3b (rebase, new test round), then 4b | E4 T3 | wave 2 repeat; PLAY-LOCK-01 merged | none (spec and screens approved) |
| | REN-04, code | E2 T1 | PC-HANDOFF-1 merged (same file) | only if the design changes what the user sees |
| | WIN-41, the open part (centring, guide note) | TA1 E2 T1 | the user's GGST try and P-25 | P-25 |
| **5** | WIZ-ARCHIVE step 2, then 5b | E3 D1 T2 | 4b and REN-04 merged | none |
| | WIZ-ARCHIVE-CRASH, code | E1 T1 | 3b and step 2 merged | as wave 2 |
| | SEC-AUDIT-1.1, code | E2 T1 | ADR accepted; 4b merged | the ADR |
| | STEAM-1 slice 4 (guide, contracts, clean-up) | TA1 E1 T1 | all Steam items merged | none |
| **Build 2** | final build, the user's last tries, full suite | PM1 T1 | all above | **"test all"** and the user's final yes |

The rows add up to about 70 runs. With merges and about one repeat in five it is close to the 90 of CD-046. Faults found in the user's tries are not in it.

## 2. Files that several items touch: never in parallel

| Files | Items, in this order |
|---|---|
| `crates/library/src/adapters/steam/` | DEF-034 A, STEAM-STARTING-1 with B, DEF-035, STEAM-1 slice 4 |
| `crates/core/src/service.rs`, `ports.rs`, `model.rs` | STEAM-STARTING-1 (`ports.rs`, `service/steam.rs`), PLAY-LOCK-01, WIZ-ARCHIVE 3b, 4b, SEC-AUDIT-1.1 |
| `crates/library/src/adapters/store.rs` | SEC-AUDIT-1.3 with 1.2 (one change), then SEC-AUDIT-1.1 |
| `crates/library/src/adapters/wine_installer.rs`, `launcher.rs` | PC-HANDOFF-1, REN-04, WIN-41, WIZ-ARCHIVE step 2, WIZ-ARCHIVE-CRASH |
| `src-tauri/src/commands/launch.rs`, `front.rs` | DEF-033, RAISE-WRONG-WINE-1, WIN-41 |
| `src-tauri/src/main.rs` | STEAM-STARTING-1, WIZ-ARCHIVE 3b (its branch already conflicts here), SEC-AUDIT-1.1 |
| `ui/src/App.svelte`, `lib/mock.js`, `lib/store.svelte.js` | STEAM-STARTING-1, PLAY-LOCK-01, WIZ-ARCHIVE 5b |

SEC-AUDIT-1.2 has to report a failed write. If that needs `ports.rs` or `service.rs`, that part waits for STEAM-STARTING-1; the safe write itself does not.

## 3. Start now, beside DEF-034 and STEAM-STARTING-1
Both Steam items stay in `adapters/steam/`, `core/src/steam*.rs`, `ports.rs`, `commands/steam.rs` and the page. None of the three below touches those. DEF-033 is the second Rust build; the two TA runs build nothing. Each delegation adds the opening sentence, the estimate and the cargo prefix of `delegation-prompts.md`.

1. **DEF-033, Engineer** (level 1, about 35 min, branch `defect/DEF-033`, own worktree). When "Run the installer" of a disc fails by a panic, the card "Setting the game up" stays for ever, because `run_pc_installer` in `src-tauri/src/commands/launch.rs` (about line 220) sends `pc-prepared` only after a normal return. First a failing test with a forced panic, then the fix: after every end, a panic included, `pc-prepared` is sent once and the person gets a plain message, never "task ... panicked". The busy answer (`PC_BUSY`) still sends nothing. Look whether `prepare_pc` and `retry_pc_base` in the same file have the same gap and report it; do not fix it silently. Only `launch.rs`. Checks: the Tauri row (fmt, clippy, tests of `launch`), on a clean extract. Hand over to a Tester.
2. **SEC-AUDIT-1.3 with 1.2, TA** (docs only, about 35 min). One bad entry in `library.json` makes the whole library read as empty, and the next save can overwrite it (`read_json`, `write_json` in `crates/library/src/adapters/store.rs`). Write a short rule the Engineer can test: a bad entry is kept aside and the rest loads; the damaged file is copied before any overwrite (name, how many copies); a whole file that cannot be read; the same for `settings.json`; write to a temporary file, then rename; how a failed write is reported without changing `ports.rs` or `service.rs` in the first step. Say whether the person must be told, whether an ADR or level 2 is needed, and split the code into runs of 45 minutes. Use made-up files only; never open the user's data folder.
3. **PC-HANDOFF-1, TA** (docs only, about 30 min). A launcher that starts the game and then ends makes the app stop the whole Windows of that game (`wineserver -k`; `spec()` in `wine_installer.rs`, `Runner::cleanup` in `launcher.rs`). Read the row, the Domain expert's answer Q-05 (`2026-12-21-quickexit-answers.md`) and ADR-007. Decide how the app sees that other programs of the same prefix still run, what it waits for and how long, that Stop still ends everything, and what happens to the quick-exit card and the play time. Rule on level 1 or 2 and on REQ-QEXIT-06, which describes today's behaviour. Name the failing test with a stand-in `wine`. Nothing is run with real Wine.

## 4. The user's part
All 18 tries, in sessions of 15 minutes or less: [trial list](2026-12-28-trial-option-a.md). The installed build 49f0d16 holds the code of `main` (only documents changed since), so 15 of the 18, and half of STEAM-KEYFOCUS-1, can be tried on it today. STEAM-TRAY-1, STEAM-DOCK-2 and the Steam half of STEAM-KEYFOCUS-1 wait for build 1.

## 5. Questions that A needs
| # | Question | Recommendation (PM; opinion unless said) | Needed before |
|---|---|---|---|
| 1 | P-32: after a crash of vuretro, the notice about the missing Dock fix shows only at the next start of Steam. Fine? | Yes: rare, no harm, more code otherwise | DEF-034 slice B |
| 2 | P-11: repeat the flaky archive test on a quiet Mac (30 min, the team pauses), rather than install another toolchain | A, repeat first: it changes nothing on the Mac | WIZ-ARCHIVE 3b |
| 3 | P-25: the look of the GGST window | A: centred, normal title bar, the green button does not change the size. Answer after the GGST try. The game cannot be set to Windowed automatically, so it stays one choice in the game's own options | WIN-41 |
| 4 | T-02, T-03 and a full disk: may they stay "not tried" for A? (`cabextract` downloaded outside the app, an Intel Mac, an archive on a full disk) | Yes: A is for this Mac; the app fetched its own copy and it ran here on 2026-12-15 | closing BASE-CABEXTRACT, BASE-RETRY, ZIP-SPACE |
| 5 | PLAY-LOCK-01 adds one field to the data the page reads. Is a line in the interface document enough, without an ADR? | Yes (also the TA's proposal: additive, already decided in CD-036) | PLAY-LOCK-01 |

Later, when the design is there: the ADR of SEC-AUDIT-1.1, WIZ-ARCHIVE-CRASH if it removes anything, and "test all" at the end. **Not needed for A:** P-10, P-12 to P-24, P-26 to P-30. P-22 (how leftovers of an unpack show in Disk space) belongs to WIZ-ARCHIVE-STORAGE, which is not one of the 34.

## 6. Doubts about states (nothing changed; for the PM's next pass)
- **Merged, but the row says Selected or In progress; Awaiting test fits:** UI-39, UI-40, UI-PCART, BASE-CABEXTRACT, PC-QUICKEXIT-1, WIN-42, STEAM-TRAY-1, STEAM-DOCK-2. **No state word from the list, only "Merged" or "PASS":** SET-13, WIZ-PICKER-TEXT, ZIP-ZSTD, BASE-RETRY.
- **No state column at all** (the state sits in the criteria): ZIP-SPACE, ZIP-PROGRESS, UI-LAUNCHCARD-TEXT.
- **In work, but the row says Selected:** DEF-034, STEAM-STARTING-1.
- **WIZ-ARCHIVE-5B3B** says "Pending" and "not Selected by this line"; the parent row says 3b is Selected and in progress. Its 3b branch has no worktree and nobody works on it. The choice of A covers it. Its name leaves out 4b and step 2, which the parent still owes; this plan counts them.
- **WIZ-PICKER-TEXT:** its text said that archives go through Add games. WIZ-ARCHIVE has since changed the wizard to take archives, so the old criterion cannot be met. The try checks today's text.
- **ZIP-ZSTD:** the WIZ-ARCHIVE row records the real 17.4 GB archive installed and running on 2026-12-14, while the ZIP rows say it was never tried. Its criterion also asks for a compile check on Ubuntu and Windows, never done; for A (Mac only) the user can waive it.
- **BASE-RETRY:** no approval of its spec text is recorded. GFX-09 and POS-10 have no Tester report that this pass found.
- **SEC-AUDIT-1.3** is level 1; it may touch how data is stored, so the TA rules on the level.
- **STEAM-1:** slice 4 says "cleanup" without a list; the TA names it before the run.
- **PLAY-LOCK-01:** its row mentions "ADR-013", a number since used for STEAM-STARTING-1 (question 5).

## 7. Not verified
Nothing was built or run. File overlaps come from designs, branch file lists and reading; an item without a design may touch more. That DEF-034 round 2 stays in its files is from its branch today.
