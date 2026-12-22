---
id: DEF-STEAM1-04
status: draft
date: 2026-12-22
author-role: tester
sources: crates/library/src/adapters/wine_installer.rs at a42c53a (around `make_prefix_at`, diff c0e7190..a42c53a)
links: STEAM-1 slice 1; TEST-STEAM-1-S1-r1
---
Role: tester

# DEF-STEAM1-04 — The doc comment of `make_prefix` now sits on the new `make_prefix_at`, and `make_prefix` has none
- Severity: trivial (code documentation only; no behaviour)   Priority (PM): P4 (proposed)
- Commit: a42c53a   Environment: diff read   Frequency: always
- Found in: r1, diff review   Owner: Engineer   Status: new

## 1. Steps to reproduce
`git diff c0e7190 a42c53a -- crates/library/src/adapters/wine_installer.rs`: the new `make_prefix_at` and its two doc lines were inserted between the existing three-line doc comment of `make_prefix` ("Make the Windows (the prefix) of a game. ...") and `fn make_prefix`.

## 2. Expected result
Each function keeps its own doc comment (the project's code-comment convention).

## 3. Actual result
`make_prefix_at`'s rustdoc starts with "Make the Windows (the prefix) of a game ..." followed by its own text; `make_prefix` has no doc comment.

## 4. Failing test / test to add
None (move the new function above the old doc comment).
