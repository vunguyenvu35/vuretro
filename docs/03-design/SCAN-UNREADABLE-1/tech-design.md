---
id: TD-SCAN-UNREADABLE-1
status: review
date: 2026-12-28
author-role: ta
sources: docs/04-wbs/backlog.md (SCAN-UNREADABLE-1); docs/01-business-analysis/spec/pc-game-removal.md (REQ-LO-01 to 06); code of main at 5a1bedc, read only (crates/library/src/scan.rs, adapters/storage.rs, adapters/native_installer.rs, adapters/catalog.rs; crates/core/src/service.rs, detect.rs; ui/src/components/Welcome.svelte, Storage.svelte)
links: docs/04-wbs/context/SCAN-UNREADABLE-1.md; the design of SEC-AUDIT-1.3, section 2a (branch design/SEC-AUDIT-1.3, not on main yet)
---
Role: ta

# Tech design: SCAN-UNREADABLE-1, a folder that cannot be read is not an empty folder

The choices are taken on recommendation, for the user's final review. Revision 2 (2026-12-28) answers Q-04 to Q-06 of `pc-game-removal.md` (section 9). The coordinating session gave its recommendations and reports that the user approved tonight's recommendations in advance.

## 1. Is the fault real? Yes

Read from the code; only the first line was tried, with a made-up folder.

| Finding | Where |
|---|---|
| A folder without read permission still counts as a folder (tried in the shell: `-d` says yes, listing is refused) | `catalog.rs:65` `is_dir()` |
| The scan drops every error, so it returns no games | `scan.rs:24-28` `filter_map(Result::ok)` |
| Then the list of Windows games looks complete, and each game's folder in `native/pc` is "left behind"; Clean deletes it with its saves, after the person's click | `service.rs:686-700`, `storage.rs:78-86`, `:220` |
| The same for one subfolder, for a link whose target is gone, and for `roms/` itself | same |
| **A drive that is not plugged in** is handled when its folder is gone: "unknown", nothing offered | `service.rs:688-691` |
| It is not handled when the empty mount folder is still there | same |

**What is safe already.** No scan removes anything: play time, favorites and names in `library.json` stay, and nothing is marked missing. The games are only not shown, and come back when the folder can be read. Games are recognised by name, not by content, so an unreadable game file is still listed.

## 2. The rules

| # | Rule |
|---|---|
| U1 | **Unreadable is not empty.** If any part of `roms/` or of the linked folder cannot be listed, the library is "not known completely". |
| U2 | **Then nothing is offered for cleaning, and Clean refuses** (REQ-LO-03, as it already does for a missing folder). Checked again at the click. |
| U3 | **"Not known" also means:** `roms/` or the linked folder is missing; the linked folder holds no file at all (an unplugged drive can leave its empty folder); `roms/` holds no file and no folder is linked; a link inside leads nowhere. **Holds no file** looks through all subfolders and does not count `.DS_Store`, `.localized`, `._*`, `Thumbs.db`, `desktop.ini` or anything in the folders of U4. |
| U4 | **Folders of the system do not count**, or a linked drive would never be known: `.Trashes`, `.Spotlight-V100`, `.fseventsd`, `.DocumentRevisions-V100`, `.TemporaryItems`, `System Volume Information`, `$RECYCLE.BIN`, `lost+found`. A link back to a folder that it is in does not count either: that folder is listed anyway. Links that lead only to each other, or to themselves, lead nowhere (U3). |
| U5 | **A scan changes nothing in the library and forgets nothing.** Games come back by themselves at the next refresh. |
| U6 | **The reason is logged**: one line in `logs/data.log` (SEC-AUDIT-1.3) with the kind `library not known`, the folder or link, with `~` for the home folder, and the kind of error. Written when the reason changes, not at every look. A path is no content of a data file, so the log's rule allows it. |

**What it costs the person:** while a folder cannot be read, or if `roms/` is missing, a folder that really was left behind is not offered. The same for a person who removed their last game and links no folder.

## 3. What the person sees

| Where | What | New? |
|---|---|---|
| Disk space | The games' folders stay under "Windows games", with no Clean button | no |
| Clean, if the folder became unreadable after the list was shown | "The library cannot be read completely (is a linked folder missing?): nothing is deleted until it can" | no, today's words |
| Library | The games of that folder are not shown | as today |

**No new message in this item.** One place stays misleading: with no other games, the page says "vuretro found no games it recognizes in {folder}" (`Welcome.svelte:19`). Better words would be: "vuretro cannot read this folder. Its games and saves are kept, and show again when it can." That needs a new field from app to page (`service.rs`, `model.rs`, three page files), so it is proposed as its own small row, naming the folder that is the reason (U6), after STEAM-STARTING-1 and PLAY-LOCK-01.

## 4. Where it is built

SEC-AUDIT-1.3, run E3, adds a check in `native_installer.rs` (its design, 2a): before the list of Windows games goes to `storage.rs`, it becomes "unknown" if the settings or the linked folder are not known. This item adds the reason "not listed whole" to the same check. **So neither `service.rs` nor `ports.rs` changes, and there is no wait for STEAM-STARTING-1.**

| Part | Change |
|---|---|
| `crates/library/src/scan.rs` | `pub fn scan_listed(root: &Path) -> (Vec<GameEntry>, Listing)` with `Whole`, `Empty`, `Not(PathBuf, io::Error)`: one walk gives the games and the listing. `scan` returns its games |
| `crates/library/src/adapters/native_installer.rs` | the check asks it for `roms/` and the linked folder. `Empty` is unknown for the linked folder; for `roms/` it is unknown when no folder is linked. It writes the line of U6 |

Rejected: `Catalog::scan` returning a `Result`. It changes the port, its fake and the five places in `service.rs` that scan, for the same protection.

**Cost:** both folders are walked once more, only when Disk space is opened or Clean is pressed. Budget: at most twice today's time for that page with 5,000 files; measured in the run.

**Platforms:** the error comes the same way on all three systems. macOS privacy protection (Documents, removable drives) should appear as "not permitted" on listing; not tried here.

## 5. Tests

| # | Test | Rule |
|---|---|---|
| L1 | Linked folder with mode 000, its Windows game has a folder in `native/pc` with a save: not offered, Clean refuses, the save is there. **Red today** (unix, skipped as root) | U1, U2 |
| L2 | The same for one subfolder, and for `roms/`. **Red today** | U1 |
| L3 | Listed while readable, then made unreadable, then Clean: refused | U2 |
| L4 | Linked folder missing; empty; `roms/` missing: unknown. `roms/` empty and the linked folder good: known. `roms/` empty (also with an empty `pc/` in it) and no linked folder: unknown | U3 |
| L5 | A dead link inside: unknown. A link in a circle: known | U3, U4 |
| L6 | Unreadable `.Trashes` and `System Volume Information` in the linked folder: known, a real leftover is still offered | U4 |
| L7 | Readable again: the games are listed, play time and favorites as before, `library.json` byte for byte unchanged by the scans | U5 |
| L8 | Healthy library: a real leftover is offered and cleaned as today | REQ-LO-01 |
| L9 | Linked folder with only `.DS_Store`, `._x`, `.Trashes/y` and an empty subfolder: unknown. One ordinary file more: known | U3, U4 |
| L10 | Unreadable subfolder: one log line that names it; the page opened three times: still one; another reason: a second line; no user name in the path when it is under the home folder | U6 |

Windows in CI: L4, L5 without links, L7 to L9. **Real machine:** macOS refusing access to a linked folder in Documents; the user can try it in two minutes, or it stays unverified.

## 6. Level, ADR, split

- **Level 1**, as in the backlog: REQ-LO-03 already asks for it, nothing new is shown. **No ADR.**
- **Waits for SEC-AUDIT-1.3 step 1.** Until both are merged the offer can still come: **do not press Clean on "Left behind by a removed game" while a linked folder cannot be read.**

| Run | Role | Work | Minutes |
|---|---|---|---|
| S0 | BA | REQ-LO-03: done. S0b: take in section 9 (03c, 03h, a line for the log) | 10 |
| E1 | Engineer | L1 to L10 red where marked, then the code, timing, handoff | 45 |
| V1 | Tester | fmt; clippy and tests of `library`; build of `src-tauri` and `runner`; one rule broken on purpose | 30 |

It can be tested in one round with DATA-SAFE-SAVES-1 if both are ready: they share no file but `lib.rs` of `library`.

## 7. Choices, taken on recommendation

| # | Choice | Taken | The other way |
|---|---|---|---|
| 1 | An empty linked folder, no `roms/`, or an empty `roms/` with no linked folder | Not known: nothing offered | Known: more to clean, but an unplugged drive can cost saves |
| 2 | A message on the library page | Not in this item; its own row | In this item: about 2 more runs, waits for STEAM-STARTING-1 |

## 8. Not verified

Nothing of vuretro was built or run; the offer was not reproduced (L1 must show it red). Real macOS privacy refusal, network drives, and iCloud files that are not downloaded (older systems rename them, and such a game would look removed) were not tried. The user's data folder was not opened.

## 9. Answers to the BA's questions

| Q | Answer |
|---|---|
| Q-04 | Yes, 03h as written, and wider: only files count, in all subfolders, without `.DS_Store` and the like (U3, L9) |
| Q-05 | The folder or link goes into the log now (U6, L10); to the person with the later row |
| Q-06 | Yes: an empty `roms/` with no linked folder is not known. The last leftovers are then not offered (U3, L4) |

## 10. Conformance of the build (code 33fc615, by reading)

**Conforms to U1 to U6. Nothing must change before the merge.** Read: `scan.rs`, `native_installer.rs`, `store.rs`, `saves.rs` and the tests of L1 to L7. Nothing was run; not a PASS. The numbers are those of the handoff, section 4.

| # | Ruling |
|---|---|
| 1. One walk | Accepted, better than two: the games and the listing come from the same look. Section 4 is corrected |
| 2. The games of `roms/` compared too | Accepted: it closes the moment between the list and the check |
| 3. The check runs also when the service says "unknown" | Accepted: U6 needs it |
| 4. Links that lead only to each other | Accepted: they lead nowhere, and what they once led to may have been a folder of games. U4 is corrected; the BA's words for 03d are right |
| 5. The error number in the log line; the line again after the logs were cleaned | Accepted |

**No `roms/` beside a readable linked folder stays "not known".** The app makes `roms/` only when something is imported or installed, so a person who only links a folder has none, and is never offered a real leftover. That is caution, not knowledge: from the outside, a `roms/` that never was looks like one that was moved away, and then its games, with their saves, would be offered. Room on the disk is lost at worst. The log names the folder; the first import or an empty folder `roms` in the data folder ends it. It can wait for LIB-UNREADABLE-MSG-1, which can say so on the page.
