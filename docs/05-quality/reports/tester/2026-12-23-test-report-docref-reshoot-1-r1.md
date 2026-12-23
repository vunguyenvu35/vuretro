---
id: TEST-DOCREF-RESHOOT-1-r1
status: final
date: 2026-12-23
author-role: tester
sources: docs/04-wbs/backlog.md (DOCREF-RESHOOT-1); docs/08-implementation/reports/engineer/2026-12-23-handoff-docref-reshoot-1.md; `git diff main...25cae3c`
links: DOCREF-RESHOOT-1, DOCREF-IMAGES-1, DOCREF-UIMD-2, DEF-DSPEC-01, DOC-EXPORT-1
---
Role: tester

# Test report: DOCREF-RESHOOT-1 r1
- **Build tested:** 25cae3c (base 00dce47), from a clean `git archive` extract.
- **Trial merge:** onto main f740e7f, in a scratch clone.
- **Date:** 2026-12-23.
- **Environment:** macOS, headless Chrome through `ui-shots`, mock backend.
- **Intake (PRO-34):** the worktree was clean and its head matched. The Engineer's own extract check was on e891072; 25cae3c adds only the handoff file.

## 1. Verdict: PASS
The eight pictures come from the current UI and can be reproduced. The three scenarios work and fail when they should. The captions are right and the merge is clean. The two defects are minor and trivial.

| Acceptance | Result |
|---|---|
| (1) 8 images re-made, looked at whole, caption removed | Met |
| (2) 3 new scenarios, with tests | Met |
| (3) UI.md links the new Home screenshot | Met (line 55, `app-home.png`) |
| (4) docx rebuilt | **Open**, deferred until DOC-EXPORT-1 is merged; not counted as a FAIL |
| (5) linkcheck adds no problem | Met |

## 2. Checks
Scope: `scripts/*.mjs`, PNG images and Markdown.

- `npm ci` and `npm run build` on the extract: run, both succeeded.
- `node --test scripts/ui-shots.test.mjs scripts/ui-shots.steamplay.test.mjs`: run, 120 pass, 0 fail.
- Tests-first commit 4a037bf, `ui-shots.test.mjs`: run, exactly the 3 new tests fail (112 of 115 pass).
- Mutations on a scratch copy: run, 5 mutations, all caught.

| Mutation | Unit tests | Real scenario |
|---|---|---|
| Focus check removed | 1 fails | not run |
| Sideways-scroll check removed | 1 fails | not run |
| Page scenarios boot the Library | 1 fails | `cores` FAILS |
| `home:empty` boots the loaded Home | 1 fails | `home:empty` FAILS |
| `renderer_ready` default disabled | 0 fail | `cores` FAILS ("3D not supported yet"); `controls` still ok |

- The 7 scenarios behind the 8 images: run twice, all `ok`, exit 0.
- Pixel comparison, committed against both retakes: run.

| Image | Difference |
|---|---|
| app-library, app-cores, app-controls, SET-13 display, UI-03 rail-tip-hover | 0 pixels |
| app-welcome, app-home | only the clock digits (20 x 14 px box) |
| SCREEN-INVENTORY home-open | the clock, plus thin edge and label differences on the shelf tiles; the enlarged first tile looks the same, so I read it as sub-pixel rendering |

- Freshness: run. No file under `ui/`, `scripts/` or `package*.json` changed between 00dce47 and main f740e7f, so the shots still show current main.
- Captions: run (`git grep` at base and head).
  - Every "Re-shoot pending" note for the 8 images is gone from README, UI.md, DEVELOPMENT.md, SCREEN-INVENTORY.md and the ch5 report.
  - The other ten SCREEN-INVENTORY rows keep theirs.
  - Dated audit reports still say "pending", which is right for a record.
- `docs-linkcheck`: run, 142 problems on main and 142 after the merge, identical output.
- Trial merge with main f740e7f: run, no conflict, 18 files. `ui-shots.test.mjs` on the merged tree: 115 pass, 0 fail.
- cargo fmt, clippy and tests: skipped, no Rust file changed.
- Rest of `npm test`: skipped, no `ui/` file changed.
- Full suite and all other `ui-shots` scenarios: skipped, "test all" was not asked (CD-006).

## 3. Defects

### DEF-RESHOOT-01 (minor): the Cores & BIOS picture shows card data the real app does not send
- **Commit:** 25cae3c. **Frequency:** always. **Owner:** Engineer, in `ui/src/lib/mock.js`, which was out of bounds for this item.
- **Steps:** open `docs/assets/images/app-cores.png` and compare it with `crates/core/data/systems.json`, `bios_ready` in `crates/core/src/model.rs:143` and `docs/09-user-guide/USAGE.md:68`.
- **Expected:** a documentation picture does not contradict the user guide.
- **Actual:**
  - **PlayStation:** the picture shows a red "BIOS missing" and `scph5501.bin` as required. In the registry none of its three BIOS files is required, so a real installation with that core reads "Ready". USAGE.md says "Optional". The same mock data puts the padlock on "Sample Racer" in `app-library.png`.
  - **PC (Windows):** Core is empty; the backend sends `wine`. Files lists `.exe`, which the registry does not have, and leaves out `.7z`.
  - **PlayStation and Nintendo 64:** the real cards show a core selector because the registry has alternative cores; the mock has one core each.
- **Why not major:** the PlayStation error was already in the 2026-12-07 picture, UI.md says the screenshots use sample data, and every status shown does exist in the app.
- **Suggested fix:** correct the mock together with `renderer_ready`, then re-shoot `app-cores.png`, `app-library.png` and any other shot that shows the padlock. For a "BIOS missing" example, use a system whose BIOS is required, such as Neo Geo.

### DEF-RESHOOT-02 (trivial): SCREEN-INVENTORY.md still says four pictures were "not remade"
- **Where:** line 169, "Existing pictures in the repository (not remade)", lists app-library, app-welcome, app-cores and app-controls. This change re-made all four.
- **Expected:** the wording matches the change. **Owner:** Engineer or Designer.

## 4. Beyond the suite

**Images opened whole at 1280 x 800.** All eight show the current UI with the brand fonts. I saw no personal data and no unintended overlap. PNG metadata of the five `app-*` images and `display.png` holds no user name or path. Content cut at the bottom edge of Cores, Controls and Display is page scroll, not a fault.

**`renderer_ready` workaround: correct for this field.**
- The backend sends `!hardware` (`model.rs:435`), and `service.rs:744` sets 3D systems to `HARDWARE_RENDERER`, which is `false` (`service.rs:38`).
- So 2D systems get true and Nintendo 64 gets false, as in the picture. "All cores installed" follows the same rule.
- `controls` does not need the workaround: without it the picture is identical (0 pixels).

**Extra runs, all `ok`:**
- the new scenarios in another order and mixed with old ones; `cores` stayed at 0 pixels difference;
- the three new scenarios at 1000x640 and 640x400 (script checks only, pictures not looked at);
- seven neighbouring scenarios: home:cold, home:shell, settings:data, library:menu:normal, sidebar:rail, sidebar:expanded, home:open.

**The Engineer's seven items**

| # | Assessment |
|---|---|
| 1 Workaround for Cores | Confirmed. Fixing the mock is the better solution; do it with DEF-RESHOOT-01. |
| 2 Hard edge of the pink glow in Settings, Display | Confirmed: a straight edge crosses the bottom of the "608 × 448 px" pill. Product defect, minor, cosmetic; not covered by DEF-DSPEC-01 to 04. Log it. |
| 3 "Applies to" card tight under the Controls intro | Confirmed: only a few pixels, against a clear gap in Settings. Product defect, minor, cosmetic. Log it. |
| 4 Empty "Core" on the PC card | Resolved by reading: mock only, the real value is `wine`. Part of DEF-RESHOOT-01. |
| 5 UI.md says "Choose ROM folder" | Confirmed, and more visible now that the picture beside it shows other buttons. Covered by DOCREF-UIMD-2 (c). |
| 6 "Mega Man X8" in the pictures | Confirmed in the Library and Home pictures. UI.md promises "made-up game names", so this is inaccurate and uses a third party's title. Whether to rename it is for the PM or stakeholder. |
| 7 Finding 10 of the ch5 report is out of date | Confirmed; acceptable as a dated record. |

**Other findings**
- **`display.png` will go stale soon.** DEF-DSPEC-01, in progress, makes the chosen tab's bar 2 px; this picture shows 1 px. Re-shoot it after that fix, ideally before the docx rebuild.
- UI.md's Home text omits the "Recently added" tab visible in the new picture. Already logged as DOCREF-UIMD-2 (a).
- The sidebar says "SYSTEMS 6" but shows five rows. The mock has six systems, and Nintendo 64 is the sixth icon in the rail picture. I take the missing row to be below the list's scroll edge; I did not scroll to confirm.
- The UI-03 screen spec, line 34, still says "(to be made)" for `rail-tip-hover.png`. This predates the change.

## 5. Not run, and why
- **docx rebuild:** deferred, see acceptance (4). The docx still holds the old images.
- **Real app with the real backend:** not started, as instructed. Statements about real cards come from reading the code and registry.
- **Linux and Windows:** not available here.

## 6. Traceability
Acceptance 1, 2, 3 and 5 are covered and met. Acceptance 4 is not covered and stays open.

## 7. Residual risks and recommendations
1. The branch can be merged. Keep the item open for acceptance (4).
2. Log DEF-RESHOOT-01, DEF-RESHOOT-02 and the two cosmetic UI defects (Engineer items 2 and 3).
3. To avoid building the docx twice, fix the mock and merge DEF-DSPEC-01 first, re-shoot the affected pictures, then rebuild.
4. No unit test notices if the `renderer_ready` default is removed; only running `cores` does. This is acceptable, and moot once the mock is fixed.

---
Scratch evidence (retakes, diffs, trial merge) is in `/private/tmp/claude-501/s/837890841234/scratchpad`. No headless Chrome was left running.
