---
id: DEF-022
status: draft
date: 2026-12-23
author-role: tester
sources: docs/03-design/SCREEN-INVENTORY.md
links: TEST-DEF-RESHOOT-01-04-r1
---
Role: tester

# DEF-022 — SCREEN-INVENTORY.md gives two different builds for `home-open.png`
- **Severity:** trivial   **Priority (PM):**
- **Commit:** 0d1a4ac   **Environment:** document   **Frequency:** always
- **Found in:** TEST-DEF-RESHOOT-01-04-r1, caption check   **Owner:** Designer (proposed)   **Status:** new
## 1. Steps to reproduce
Read lines 151, 158 and 210 of `docs/03-design/SCREEN-INVENTORY.md`.
## 2. Expected result
All three name the build the picture was made from.
## 3. Actual result
- Line 158 says a8adca0 (DEF-RESHOOT-01), which is right.
- Line 151 still says "a fresh build of 00dce47, DOCREF-RESHOOT-1".
- Line 210 still credits DOCREF-RESHOOT-1.
## 4. Test to add
None; documentation only.
## 5. Notes on cause
The picture was re-made a second time, and only its table row was updated.
