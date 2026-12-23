Role: ba

---
id: REPORT-BA-DOCREF-SPECFIX-1
status: review
date: 2026-12-23
author-role: ba
sources: docs/04-wbs/backlog.md (rows DOCREF-SPECFIX-1, UI-09, UI-31, UI-32, UI-40, TOR-39, BASE-RETRY, DEF-012, STO-18, WIN-41, PC-QUICKEXIT-1, PLAY-LOCK-01, STEAM-1, STEAM-KEYFOCUS-1); docs/01-business-analysis/reports/ba/2026-12-23-reference-ch2-requirements.md ("Điểm lệch và khoảng trống" #8, #9, #12-#17, #22); docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md (X-08); docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md section 5 (C-05..C-08; read in the TA's worktree, not yet on main); docs/05-quality/reports/tester/2026-12-07-test-DEF-012-r1.md and 2026-12-07-test-STO-18-r1.md (verdict lines only); docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md (Q-24)
links: DOCREF-SPECFIX-1, DOC-REF-1, DOCREF-ENGINE-FACTS-1, DOCREF-SRS-1, DOCREF-DOMRULES-1, RULE-WINE-RENUM-1
---
# DOCREF-SPECFIX-1: hygiene of the spec files

Docs only. No requirement meaning was changed, no REQ id was renumbered, no criterion or number was invented, no spec was marked approved. Files touched: 13 specs under `docs/01-business-analysis/spec/` and this report. Not touched: SRS.md, USE-CASES.md, GLOSSARY.md (DOCREF-SRS-1), settings-layout.md, steam-engine-patch.md.

## 1. Change per finding

| Finding | Result | What changed |
|---|---|---|
| #8 cross-references | fixed | wiz-archive.md section 2: "REQ-WIZA-42" corrected to REQ-WIZA-62 (with a note). torrent-download.md REQ-TOR-53: pointer to `SPEC-WIZA` added, as REQ-WIZA-62 asks. wiz-archive.md REQ-WIZA-62: "Done 2026-12-23" note. |
| #9 (DR- part) | fixed | ui-09-home.md: DR-1..DR-13 renamed DR-UI09-01..DR-UI09-13 everywhere in the file, with an old-to-new table at the top of section 5. play-lock.md keeps `DR-LOCK-01..03` (already unique), with a note. pc-game-window.md Q-06 reserves `DR-WIN-` (no rule recorded yet). ui-09-home-shelf-drag.md prefix note updated. RULE-WINE numbering not touched. |
| #12 REQ-WIN-12 / REQ-WIN-07 | marked open | pc-game-window.md: new Q-07 (no criterion for REQ-WIN-12; what record closes it now that the build uses `game_windows.json`), owners BA with PM, TA; REQ-WIN-07 still waits for CD-014 Q2. REQ-WIN-12 text corrected per C-05. |
| #13 open numbers | listed | pc-tile-art.md new section 8a (REQ-PCART-13, 22, 23, 28, 32, 50 with Q-02, Q-03, Q-06, Q-07 and owners). wiz-archive.md new section 9c (Q-17 REQ-WIZA-21 page-level part, Q-18 REQ-WIZA-32 factor 3). steam.md REQ-STEAM-05: open-number note; the Domain expert's Q-24 proposal (4 GB, +1 GB without the engine) is quoted as a proposal, not written into the criterion; the TA confirms the figure the build uses. |
| #14 REQ-RM-01..04, adoption | marked open | pc-game-removal.md: criterion row flagged weak; new "Open points" Q-01 (criteria to be written from named tests, BA + PM), Q-02 (BA adoption after Q-01 with the PM; `author-role` left `engineer`), Q-03 (approval not recorded). Not adopted in this item: the backlog criterion (3) asks for adoption, but the delegation asked to mark it for BA/PM confirmation. |
| #15 M/S/C | proposed, not set | A "Proposed priority (awaiting stakeholder)" table in each of the nine specs (pc-game-removal for RM and LO, pc-game-window, ui-40, base-runtimes-retry, keyfocus, play-lock, pc-quickexit, steam). Table in section 3 below. |
| #16 statuses | aligned with evidence, none set to approved | See section 2. |
| #17 numbering order | fixed (no REQ renumbered) | ui-09-home.md: section 13 moved after section 12 (text unchanged, a move note added). steam.md REQ-STEAM-10a: placement note (kept in 5.3 by topic, not renumbered). UI-09-R and DRG not moved to REQ- (SRS OQ-02 stays open; noted in shelf-drag). |
| #22 REQ-WIN-11 Linux | marked open | pc-game-window.md Q-08 (PC-INSTALL "macOS and Linux" vs SRS section 5 / C-02); owners stakeholder via PM (scope), TA (what the Linux build does). Not decided. |
| X-08 | partly | Status lines now carry the build evidence (section 2). The `author-role: engineer` of pc-game-removal is recorded as open (Q-02); SECURITY-PRIVACY and tech-design statuses are the TA's (DOCREF-SAD-1, DOCREF-IFDD-1). |

TA corrections from DOCREF-ENGINE-FACTS-1 (facts read from the code by the TA, report section 5; applied on the coordinator's request, citing the report):
- C-05: pc-game-window.md REQ-WIN-12: `game_fixes.json` is for Rosetta fixes of Windows games run through Wine (library and wizard games), not native macOS games; not used for this item because it holds ini settings.
- C-06: steam.md REQ-STEAM-21: marked not built (S2); today Steam games get no renderer choice and no `game_fixes.json` fix.
- C-07: base-runtimes-retry.md REQ-BASE-06 reworded: installer games are `nobase`; folder games and an archive's installed game get the base set (REQ-WIZA-58); BASE-PREINST is a pending stakeholder choice (P-12), not done.
- C-08: wiz-archive.md RULE-WIZA-17: the "`install_game` marks every game `installed` and `nobase`" sentence marked as the state before REQ-WIZA-58, with `base_marks` in `wine_installer.rs` as the current reference; the Domain expert confirms the rule text in DOCREF-DOMRULES-1.
Note: the TA report is cited by its repository path; it was read in the TA's worktree and is not on `main` yet, so the link resolves only after the PM merges DOCREF-ENGINE-FACTS-1.

## 2. Statuses (evidence: backlog rows; no git log was read, see section 6)

| Spec | Before | After | Evidence |
|---|---|---|---|
| ui-09-home | draft | draft (built in part; approval of the full text not recorded) | rows UI-09, UI-31, UI-32 |
| ui-09-home-shelf-drag | draft | draft (built: UI-32 Done 2026-12-09; approval not recorded) | row UI-32 |
| torrent-download | review | review (unchanged) | row TOR-39: not approved, not built, CD-013 open. The backlog row calls it "draft"; the spec says review: left for the PM |
| base-runtimes-retry | review | review (built: merged fb41290; approval not recorded) | row BASE-RETRY |
| pc-game-window | draft | draft (built in part 2026-12-10; centring not built; CD-014 Q2 open) | row WIN-41 |
| pc-game-removal | draft | draft (built: Tester PASS r1 for DEF-012 and STO-18; the STO-18 text is in `ui/src/components/Storage.svelte`; not adopted, not approved) | tester reports; code grep. The backlog rows DEF-012 and STO-18 still say "awaiting the Tester": stale, for the PM |
| steam | approved | approved (built in part: slices 1-3 merged) | row STEAM-1 |
| keyfocus | approved | approved (built: merged 4c46fcb; acceptance open) | row STEAM-KEYFOCUS-1 |
| pc-quickexit | approved | approved (built: merged 8cb013c; not Done) | row PC-QUICKEXIT-1 |
| ui-40 | approved | approved (built: merged 55d0f22) | row UI-40 |
| play-lock | approved | unchanged (approved, not built) | row PLAY-LOCK-01 |
| wiz-archive, pc-tile-art | approved | unchanged | approved; build status not restated |

Where I could not tell: whether ui-09-home steps 6-7 and W5 were built after the UI-09 row was last updated; the merge commits of DEF-012 and STO-18; whether the stakeholder approved ui-09-home, ui-09-home-shelf-drag, base-runtimes-retry or pc-game-window in a message not recorded in the backlog. Those stay as they were, with the uncertainty written in the status line.

SRS index changes these imply (for the PM to reconcile with DOCREF-SRS-1; I did not edit SRS): SRS section 6 holds no per-spec status, so no row changes are needed for the status lines. Points the SRS owner may want: (a) the ui-09-home domain rules are now DR-UI09-01..13 (SRS does not cite them today, checked by search); (b) REQ-WIN-11 vs SRS C-02 is now Q-08 in pc-game-window; (c) once the stakeholder sets the M/S/C priorities, the SRS can show them; until then it should not.

## 3. Proposed priorities (awaiting stakeholder; for the PM to put to the stakeholder)

M = must, S = should, C = could. The BA's proposal only; nothing is decided.

| Spec | Requirement | Proposed | Reason |
|---|---|---|---|
| RM (pc-game-removal) | REQ-RM-01..04, 08 | M | Defect fix DEF-012 and path safety |
| RM | REQ-RM-05..07 | M | User decision Q1 = b |
| LO (pc-game-removal) | REQ-LO-01..08 | M | User decision Q2 = a; guards against deleting a game in use |
| LO | REQ-LO-09 | M | No regression of other Disk space rows |
| WIN | REQ-WIN-01, 02, 03, 05, 08, 09, 11 | M | The user's request, no regression, platform guard (11 subject to Q-08) |
| WIN | REQ-WIN-04, 06, 10, 12 | S | Support the main request (12 subject to Q-07) |
| WIN | REQ-WIN-07 | C | Waits for CD-014 Q2; may be moot |
| UI40 | REQ-UI40-01..29 | M | User request and CD-017; no regression; no backend call; tests |
| BASE | REQ-BASE-01..11 | M | The fix, the scope guard, the cause removal with mandatory checksum, the licence record |
| KEYFOCUS | REQ-KEYFOCUS-01..09 | M | The fix and its guards; automatic; tests |
| LOCK | REQ-LOCK-01..12, 14 | M | Reported defect and CD-036 |
| LOCK | REQ-LOCK-13 | S | Banner wording only |
| QEXIT | REQ-QEXIT-01..04, 06..17 | M | Approved behaviour and the guide |
| QEXIT | REQ-QEXIT-05 | S | Optional by D-2 = A |
| STEAM | REQ-STEAM-01..20 (incl. 10a), 24..27 | M | The approved MVP (D-Q02) and non-negotiables; 09 and 12 are hypotheses with TA methods |
| STEAM | REQ-STEAM-21, 22, 23 | S | 21 is slice S2 and not built; 22 needs nothing built; 23 is a space line |

Recommendation: accept as proposed, or tell the BA which rows differ; no option is chosen by the BA.

## 4. Renamed ids and references outside the spec folder

Renamed (ui-09-home.md only): DR-1..DR-13 to DR-UI09-01..DR-UI09-13 (table in ui-09-home.md section 5). No REQ id, UI-09-R id, DRG id, DR-LOCK id or RULE-WINE id was renamed.

References to the old bare ids outside `spec/` (not edited; they resolve through the table; listed for their owners):
- Designer: docs/03-design/UI-09/screen-spec.md lines 140, 142, 299, 301.
- TA: docs/03-design/UI-09/tech-design.md lines 20, 115, 147, 205; docs/02-architecture/adr/ADR-002-native-games-on-home.md line 15.
- Tester (historical reports, normally left as written): docs/05-quality/reports/tester/2026-12-08-DEF-W4-02-ui-09-soft-cover-rejected.md line 13; 2026-12-08-test-UI-09-W4.md lines 30, 31, 71.
- Engineer (historical handoffs): docs/08-implementation/reports/engineer/2026-12-08-handoff-UI-09-W1-W2.md lines 25, 76; 2026-12-08-handoff-UI-09-W3a.md line 29; 2026-12-08-handoff-UI-09-W4.md line 22; 2026-12-08-handoff-UI-12-13.md line 58.
- Engineer (code comments and a test name; changing them is a code change, not done here): ui/src/lib/homeHero.js:14, homeInfo.js:3, homeInfo.test.js:32, imageKind.js:1, systems.js:47.
- BA (reference chapter): docs/01-business-analysis/reports/ba/2026-12-23-reference-ch2-requirements.md lines 349, 647 (and 671, 681 describe the finding); the DOC-REF-1 document rebuild will pick up new text only if the chapter is edited.

## 5. Open questions raised (with who answers)

| Spec | ID | Question | Who answers |
|---|---|---|---|
| pc-game-window | Q-07 | Criterion for REQ-WIN-12, given the `game_windows.json` build | BA with PM; TA |
| pc-game-window | Q-08 | Wine on Linux: PC-INSTALL vs SRS C-02 for REQ-WIN-11 | stakeholder via PM; TA |
| pc-game-removal | Q-01 | Named-test criteria for REQ-RM-01..04 | BA + PM; Tester |
| pc-game-removal | Q-02 | BA adoption of the Engineer-written spec | BA + PM |
| pc-game-removal | Q-03 | Approval of the spec text | stakeholder via PM |
| wiz-archive | Q-17 | Which step carries the page-level part of REQ-WIZA-21 | TA; Tester |
| wiz-archive | Q-18 | Measure or confirm the factor 3 of REQ-WIZA-32 | TA (stakeholder only if it changes) |
| steam | Q-24 (existing) | Fold the threshold into REQ-STEAM-05 after the TA confirms the built figure | TA with Domain expert, then BA |
| pc-tile-art | Q-02, Q-03, Q-06 (number), Q-07 (existing) | The numbers behind REQ-PCART-13, 22, 23, 28, 32, 50 | TA, Designer |
| all nine | (section 3) | M/S/C priorities | stakeholder via PM |

Also for the PM: the backlog rows DEF-012 and STO-18 still read "awaiting the Tester" although both had PASS r1 and the STO-18 code is present; the TOR-39 row says the spec is draft while the spec says review.

## 6. What was not verified

- No git command was available to me in this session: I could not read `git log` or the merge commits, and **I could not commit**. The changes are in the worktree, uncommitted; the PM (or a session with a shell) must commit them on this branch. Proposed message: "The spec files now point to each other correctly, keep one domain-rule prefix per spec with an old-to-new table, mark missing criteria and unset numbers as open questions with owners, carry proposed priorities for the stakeholder and status lines that match the build (DOCREF-SPECFIX-1)".
- Build states come from backlog rows and, for STO-18, one code search; no code was read for behaviour and nothing was run (docs only: no cargo, no npm).
- The TA report of DOCREF-ENGINE-FACTS-1 was read only in section 5 (C-05..C-08), in the TA's worktree.
- The references in section 4 were found by a text search for `DR-<digit>`; a reference written another way (for example "rule 7 of the domain rules") would not be found.
- `scripts/docs-linkcheck.mjs` was not run.
