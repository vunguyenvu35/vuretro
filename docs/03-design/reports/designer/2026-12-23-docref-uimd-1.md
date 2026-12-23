---
id: REPORT-DESIGNER-2026-12-23-DOCREF-UIMD-1
status: final
date: 2026-12-23
author-role: designer
sources: docs/04-wbs/backlog.md (DOCREF-UIMD-1, STEAM-1, WIZ-ARCHIVE, WIZ-ARCHIVE-5B3B, BASE-RETRY, BASE-RETRY-FMT, UI-09); docs/03-design/reports/designer/2026-12-23-reference-ch5-design.md ("Điểm lệch và khoảng trống" #1-#5, #7, #10); docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md (X-01, X-02); git log of main; ui/src/app.css; ui/src/lib/systems.js; ui/src/lib/shellNav.js; ui/src/lib/controls.js; src-tauri/src/menu.rs; docs/03-design/WIZ-ARCHIVE/screen-spec.md; docs/03-design/UI-PCART/screen-spec.md; docs/03-design/BASE-RETRY/screen-spec.md; docs/03-design/UI-09/screen-spec.md
links: docs/03-design/UI.md
---
Role: designer

# DOCREF-UIMD-1: UI.md brought up to date with the build

Status and facts only; no design decision changed. The open decisions (UI-PCART Library option B, light theme, the two ambers) are untouched.

## Changes per finding

| Finding | Result | Evidence |
|---|---|---|
| Ch5 #1 STEAM-1 "not built" | Fixed: heading and a build-status line: slices 1-3 merged, slice 4 not, not Done | `git merge-base --is-ancestor` true for `8ceb5d5` (slice 1, 2026-12-22), `5e3f3fc` (slice 2), `35150c3` (slice 3); no "slice 4" commit on main; backlog STEAM-1 "Next: slice 4". (`6e20cfb` cited by Ch5 is a docs commit, not a slice merge.) |
| Ch5 #2 WIZ-ARCHIVE "not built" | Fixed: "partly built" plus the merged steps and what is not merged | On main: `0091796` (0+1), `ae653f3` (1b), `2aa7fa0` (3a), `a51f417` (5a), `f5c5201` (4a), `ada22c9` (4a-fix), `9eec646` (flag on). 3b heads `9ae303e`, `de1f677` are NOT ancestors of main (branch `wiz-archive-step3b`); backlog WIZ-ARCHIVE-5B3B r3 FAIL DEF-WIZA3B-04; 4b, step 2, 5b pending |
| Ch5 #3 BASE-RETRY "draft, awaiting approval" | Fixed: "built and merged 2026-12-15 (`fb41290`, PASS r2; fmt fix `a8b5fb1`), not Done"; notes the spec front matter still reads `draft` (the spec itself is not edited here) | both commits ancestors of main; backlog BASE-RETRY and BASE-RETRY-FMT. No approval record found in the screen spec, so none is claimed |
| Ch5 #4 Home "draft, not approved" (also DEF-DOC167-13) | Fixed: spec approved for build (D1-D16, 2026-12-08, CD-002), Home built and merged, backlog item still Selected; real screenshot marked **pending** | UI-09 spec front matter `approved-for-build`; backlog UI-09 (W3c PASS r3 2026-12-09). `SCREEN-INVENTORY/real/home-open.png` (commit 1aabf43, 2026-12-15) viewed: Windows tiles show the generic screen icon, not the UI-PCART plate/monogram (Ch5 #10), so it is not used |
| Ch5 #5 stale Engineer notes | Fixed: `--text-2` "not in app.css yet" and the "Pending Engineer notes" removed; replaced by where each is built | `ui/src/app.css:12` `--text-2: #c4cad8`; `ui/src/lib/systems.js:34` `windows: '#6ea8fe'`; Home row `ui/src/lib/shellNav.js:6`; View > Home Screen `src-tauri/src/menu.rs:71`; Shortcuts `ui/src/lib/controls.js:113` |
| Ch5 #7 criteria ranges | Fixed: VW1-VW49 (49 checks), VW-PCART-1..25, VW-BR-1..32 (with 8b) | ids grepped from each screen spec: VW1..VW49 contiguous; VW-PCART-1..25; VW-BR-1..32 plus VW-BR-8b |
| X-01, X-02 (UI.md part) | Covered by #1-#3 and #7 above | Appendix A rows X-01, X-02 |

## Images (stakeholder instruction 2026-12-23: clear, current images)

Each image UI.md shows was opened and looked at in full:

| Image | Made | Verdict | Action |
|---|---|---|---|
| `docs/assets/images/app-library.png` | 2026-12-07 (ba6119f) | Readable, house style, but stale: old sidebar (Library / Systems / App with Cores & BIOS and Controls only); no Home row, PC (Windows), Native games, Collections, App tiles or Add games menu | Kept, captioned "Re-shoot pending" with the reason |
| `docs/assets/images/app-welcome.png` | 2026-12-07 | Stale sidebar; since UI-31 the first start is Home's Welcome | Kept, captioned "Re-shoot pending" |
| `docs/assets/images/app-cores.png` | 2026-12-07 | Stale sidebar | Kept, captioned "Re-shoot pending" |
| `docs/assets/images/app-controls.png` | 2026-12-07 | Stale sidebar | Kept, captioned "Re-shoot pending" |
| Home (no image) | — | `home-open.png` stale for UI-PCART | "Real screenshot: pending" |

A page-level "Re-shoot pending" note was added under the sample-data note. Re-shooting is the Engineer's (`node scripts/ui-shots.mjs`); the app was not run.

## Checks

- `node scripts/docs-linkcheck.mjs`: before 134 problems, after 134 problems; none in `docs/03-design/UI.md` or this report (all pre-existing, elsewhere).
- No cargo, no npm (docs only).

## Not verified

- The app was not run; no screenshot was taken; whether Home today really draws the UI-PCART plates was not seen.
- The 2026-12-15 capture `home-open.png` shows a "Recently added" tab that UI.md's Home paragraph does not list (tabs Games / Recent / Favorites); not changed here (a design-text point, not one of the cited findings); suggest a follow-up check.
- Whether the BASE-RETRY screen spec was ever approved by the stakeholder: no record found; UI.md says only that it is built and that its front matter reads `draft`.
