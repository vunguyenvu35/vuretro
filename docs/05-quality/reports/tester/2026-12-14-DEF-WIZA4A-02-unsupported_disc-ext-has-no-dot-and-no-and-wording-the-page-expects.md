---
id: DEF-WIZA4A-02
status: draft
date: 2026-12-14
author-role: tester
sources: crates/library/src/archive/decide.rs (decide step 1), crates/library/src/archive/job.rs, ui/src/lib/pcarchive.js (issueText), docs/03-design/WIZ-ARCHIVE/screen-spec.md T86
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step4a.md
---
Role: tester

# DEF-WIZA4A-02 — `unsupported_disc{ext}` carries "mdf" / "bin+cue", the page and T86 expect ".mdf" / ".bin and .cue"
- Severity: minor (flag is off; becomes visible when the PM flips `ARCHIVE_FORMATS_VISIBLE`)   Priority (PM): P2 (fix before the flag is flipped)
- Commit: wiz-archive-step4a d5e8eae on main e0c57b4 (scratch clone)   Environment: macOS   Frequency: always
- Found in: r1, own case unsupported_disc and the 5a contract check   Owner: Engineer (4a) with Designer/TA to say who formats   Status: new

## 1. Steps to reproduce
Archives: `[game.mdf, game.mds]`; `[Crack/game.exe, disc/game.bin, disc/game.cue]`; `[Crack/game.exe, game.chd]` through `job::unpack` / `inspect`. (Printed as `TESTER-DISC ...`.)

## 2. Expected result
Screen spec T86: "This archive holds a {ext} disc image / Only .iso disc images can be added for now...", `{ext}` = ".bin and .cue" or ".mdf". The 5a page (`issueText`, fixture `ext: '.bin and .cue'`) puts `issue.ext` into the title unchanged.

## 3. Actual result
4a emits `ext` = `"mdf"`, `"mds"`, `"bin+cue"`, `"cue"`, `"chd"` (no dot, plus sign). The page would say "This archive holds a mdf disc image" and "a bin+cue disc image"; `mds`, `cue`, `chd` have no wording in T86 at all. The Rust `Display` text is a different sentence again.

## 4. Failing test / test to add
A test that the issue returned for the mdf and bin+cue archives renders, through the page's `issueText`, to the T86 title (needs one agreed value shape). Either 4a sends the display form (".mdf", ".bin and .cue") or 5a maps the ids; the Designer should also give wording for `.mds`, `.cue` alone and `.chd` (or the BA decides they are the console hint).

## 5. Notes on cause
Contract drift between 4a and 5a (the 5a handoff assumed nothing about `ext`).
