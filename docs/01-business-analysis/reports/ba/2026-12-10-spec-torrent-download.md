---
id: BA-2026-12-10-spec-torrent-download
status: draft
date: 2026-12-10
author-role: ba
sources: docs/06-governance/decisions/CD-012.md; docs/06-governance/decisions/CD-013.md (open, not edited); docs/06-governance/reports/pm/2026-12-10-plan-torrent-import.md; docs/01-business-analysis/reports/domain-expert/2026-12-10-torrent-handover.md; docs/02-architecture/adr/ADR-003-torrent-engine.md (Proposed, with "Amendment 2026-12-10"); docs/02-architecture/reports/ta/2026-12-10-torrent-design.md (sections 0, 2, 2a, 4); docs/09-user-guide/PC-INSTALL.md; docs/01-business-analysis/spec/pc-game-removal.md; docs/01-business-analysis/spec/settings-layout.md; docs/06-governance/process.md
links: docs/01-business-analysis/spec/torrent-download.md, docs/04-wbs/backlog.md
---
Role: ba

# Report: spec for TOR-39 (torrent download), revision 2

## Result
Revision 1 (earlier today) wrote the spec. Revision 2 applies the TA's design report (answers Q-T1..Q-T11, section 2a "very large games", especially 2a.7), ADR-003 and its amendment. Spec: `docs/01-business-analysis/spec/torrent-download.md`, front matter status draft to review (not approved; only the user approves). Reason for the change: the user raised that PC games of 30 to 50 GiB and more must work, so the fixed 50 GiB unpack cap and the 30-minute limit are gone.

Counts: requirements REQ-TOR-01..54, 60..76 (new: 75 cancellable unpack and orphan sweep, placed next to 39; 76 limits also apply to existing Door A and Door C; 55..59 still unused), slices S1a, S1b, S2, S3, S4, S5a, S5b, S6, user questions Q-01..Q-12, TA/PM-owned items TA-N1..N5, hypotheses H-01..H-10.

## What changed (against the TA's 2a.7 table)
| Where | Change made |
|---|---|
| H-10 | Replaced by the TA's numbers in a table (old values shown): 32 MiB for `.torrent` and metadata, 250,000 files and entries, piece length 16 KiB to 32 MiB, 2^53 size bound, free space minus 1 GiB reserve as the archive limit, ratio 200 (whole archive, after 64 MiB), depth 32, no total time limit and a 60 s watchdog, magnet wait 5 minutes without new metadata, estimate factors. Marked as proposals, not measurements. |
| REQ-TOR-08 | 32 MiB, piece length bounds, new fixtures (200,000 files accepted, 300,000 refused, 8 KiB and 64 MiB pieces refused, 100 GiB with 4 MiB pieces accepted), message "too many pieces or files". |
| REQ-TOR-11 | 250,000 files, 2^53, piece length, FAT32 file over 4 GiB; "declared larger than free space" moved to REQ-TOR-21. |
| REQ-TOR-12 | 32 MiB metadata; the 5 minutes count time without new metadata. |
| REQ-TOR-13 | Added states Copying, Cleaning up, Needs space; percent for Checking files, Unpacking, Copying; Cancel on Unpacking and Copying. |
| REQ-TOR-17 | One item checked at a time, only the one being resumed, percent and pause. |
| REQ-TOR-21 | Rewritten to the whole footprint: formula per kind of content, per volume, committed space of other items, three numbers in the message, six fixtures, blocking rule left to Q-11 (until answered, only the certain part blocks). |
| REQ-TOR-22 | Estimate by factor before the download, exact after, "needed later" for Windows images. |
| REQ-TOR-24 (and 49) | Re-check before unpacking, before the hand-over copy, before an install; "Needs space", never deletes. |
| REQ-TOR-26 | Check per volume; FAT32 message; "estimate" for non-data disks. |
| REQ-TOR-35 | Unpack target depends on Q-12; item folder is the default until answered. |
| REQ-TOR-39 | Rewritten: no 50 GiB, no time limit; limit is free space minus reserve read live; declared-sum rule; per-entry declared-size rule; ratio definition; 250,000 entries; watchdog; the TA's fixture list including 60 GiB on 200 GiB free, a 61 s silent reader and a 2-hour steady run. |
| New REQ-TOR-75 | Cancellable unpack; marker-file sweep at start. Numbered 75 (placed after 39) to avoid renumbering. |
| New REQ-TOR-76 | The regression requirement: the limits inside `unpack::extract` also apply to Door A and Door C; criteria include an accepted behaviour change (near-empty disk image zips may now be refused) and the rar residual risk. |
| REQ-TOR-41, 42 | Stall message; "needs X more" figure for disk full during unpacking (live check and write error). |
| REQ-TOR-48..52 | Copy progress, cancel and partial-copy cleanup (in 51, referenced in 48); result stored as code plus numbers (52). |
| REQ-TOR-54, 66..68 | Free-space messages carry the three numbers; deleting after import does not lower the peak and never happens while seeding; the archive is kept after unpack; "needed later" figure in 68; copy across two volumes in 67. |
| Q-T1 (REQ-TOR-03, 31, 32, 34, 60 and the notice) | 31 now says "file data", states that metadata is still served and that the address is visible to peers, trackers in the link and DHT nodes; says the claim is a reading, proven by the S1b swarm test, with a fallback to a new CD if the count is not 0. 32 explains the sharing switch is a session restart. 03 and 34 carry the TA's idle and configuration answers. 60 carries the address wording and the firewall caveat. |
| Section 7 | Slices split as proposed (S1a, S1b, S2, S3, S4, S5a, S5b, S6) with dependencies, order (ADR accepted, then S1a, S4, S5a, S3 in parallel, then S1b, S2, S5b, S6), Ready checks and tests per slice; S4 carries the regression tests of REQ-TOR-76. Noted that merging S4 changes what the user sees (existing imports are now limited). |
| Section 9 | Q-11 and Q-12 added (text below). |
| Section 9a (new) | TA/PM-owned items, not user questions: the missing UnRAR licence notice (TA-N1) and the check that existing `unrar` use stays decompression-only (TA-N2); also ADR acceptance (N3), the later "pause downloads while a game runs" decision (N4), the rar residual risk (N5). |
| Section 10 | Now the TA's answers to Q-T1..Q-T11, with the amended Q-T2 table and Q-T3 text copied in full, including the correction that the unpacked size cannot be listed before the download. |
| Sections 3, 8, 11 | Architecture "does change" now cites ADR-003; not-verified list updated; Designer notes for the three numbers, shortfall, confirm path and new states. |

## Q-11 and Q-12 exact text, for the PM to carry into CD-013
The user-facing wording is in section 9 of the spec; copy from there. Summary of the exact options:

**Q-11. When only the estimated part of the disk need does not fit, does the start get blocked?** Context: the user asked that games of 30 to 50 GiB and more work and that the disk check count the whole footprint; only what is still to download plus the 1 GiB reserve is certain, the rest is an estimate that can be 2x off either way (a 40 GiB GOG installer is estimated at 80 GiB installed). Option A: block the start on the whole footprint (simple, never fails late; refuses downloads that would have fitted). Option B: block only when the certain part does not fit; when only the estimated part does not, show the numbers and start with one explicit confirm (no wrong refusal; a confirmed download can still end at "Needs space" after the download, non-destructively). Recommendation: B (the TA's; opinion, no evidence). Until answered: the certain part blocks, the estimated part is shown but not enforced. Blocks: the estimated-part rule in S2, the confirm path in S3.

**Q-12. May the pipeline avoid a copy of a large payload?** O1: move instead of copy into the library (saves one copy for ROM, disc and `.iso` payloads; the torrent loses its files, so only with sharing off; a failed copy across volumes must not lose the only copy). O2: extract in place on the destination's volume via a temp folder, classify, rename (saves the second unpacked copy for Windows content in archives; the folders must not mix). O3: copy-on-write clone where the file system has it, APFS on macOS (saves the library copy when on one volume; safe; one platform only). Not offered: hard links. Recommendation (the TA's view; opinion, no evidence): O3 automatic on macOS; O1 and O2 offered as user choices. If nothing is chosen, nothing changes. Blocks: any change of the unpack target (S4) or of the hand-over copy (S5b).

## Notes for the PM
1. The "no open CD" Ready rule: CD-013 holds Q-01..Q-10; Q-11 and Q-12 must be added (I did not edit CD-013). CD-013's own slice names (S1..S6) are out of date: the S1/S5 split and the new dependencies are in spec section 7. Per-slice blockers: S2 Q-08, Q-10 (Q-11 for the estimated-part rule); S3 Q-08, Q-09 (Q-11 for the confirm path); S4 Q-02, Q-06 (Q-12 for any change of the unpack target); S5b Q-01, Q-03, Q-07 (Q-12 for a copy change); S6 Q-04, Q-05; S1a, S1b, S5a none.
2. Backlog items to file (TA-owned): the UnRAR licence notice and the decompression-only check (TA-N1, TA-N2).
3. S4 changes the behaviour of existing imports for current users (REQ-TOR-76); the user has not been asked about that specifically. It follows from the TA's design (limits inside `unpack::extract`). If the user wants downloads limited and old imports left alone, that is a business choice, not mine; I recommend only that the user is told.
4. The earlier report's "ten user questions" is now twelve.

## Verified and not verified
- Verified: I read the TA report (sections 0 to 7), the ADR amendment, CD-013 and the spec in full; I applied every row of the TA's 2a.7 table and checked that each changed requirement still has a source and a criterion, that new items are labelled, and that each open item has a question ID or an owner. REQ-TOR numbering is unique (75 and 76 added). I did not re-read CD-012 in full (its five answers were taken from the spec, which already reflected them) and did not read the whole ADR (only the amendment, validation and honesty sections).
- Not verified: nothing was run or compiled. The numbers are the TA's proposals, not measurements; the TA read the engine and reader sources but ran nothing, so "the engine can avoid uploading file data" stays a reading until the S1b swarm test; the unpack factors, ratio 200, P0 and hash-time figures are opinion; the existing copy functions (progress, cancel) are unread by me and the TA; Windows, Ubuntu and real-network behaviour are unknown. No domain-expert follow-up was requested in this revision, so no new Wine, macOS or game rules were added (RULE-WINE-T01..T11 are unchanged); the "needed later" figure for Windows images and the P0 of 1 GiB come from the TA's reading of the domain expert's report, not from a new check.
- Not done by instruction: no code, no commit, backlog and CD-013 not edited. No reference-source licence issue: no code of a restricted source was read or copied (CLEANROOM-LOG not needed).
