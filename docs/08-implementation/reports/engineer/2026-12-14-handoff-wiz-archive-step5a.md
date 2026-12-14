---
id: HANDOFF-WIZ-ARCHIVE-S5A
status: draft
date: 2026-12-14
author-role: engineer
sources: screen-spec.md (T01..T90, VW1..VW48), tech-design.md 6, 11a, 11b; the 4a worktree (uncommitted, read only)
links: docs/08-implementation/reports/engineer/2026-12-14-plan-wiz-archive-step5a.md
---
Role: engineer

# Handoff: WIZ-ARCHIVE step 5a (wizard UI, archive path)   Branch: wiz-archive-step5a (worktree .claude/worktrees/eng-wizarchive-5a)
This is not a PASS confirmation. Work is on a mock; nothing was run against the real 4a backend.

## What was built (ui/ only, no Rust, no new package)
- `ui/src/lib/pcarchive.js` (pure): route by extension behind `archive_formats`, picker options (T01, T02), reducer (idle, listing, unpacking, stopping, placed, failed, cancelled; stale replies dropped by `seq`), cancel rule (ask from 2 GB, `plan.long_wait`), working card text (T10..T17, T13, T15, T60, T84), bytes line and bar fraction (no percentage), result cards (T30..T35), tight-space block and Continue (T22), `issueText` for every `ArchiveIssue` kind (T20..T24, T50..T59, T85..T90), install hand-over, summary line (T82).
- `pcarchive.fixtures.js`: one fixture per state; used by tests and mock.
- `api.js`: `inspectPcArchive`, `unpackPcArchive`, `cancelPcArchive`, `discardPcArchive`, `installPcArchive`, `onPcArchiveProgress`, `pickInstaller(formats)`. `pcwizard.js`: `archive_formats` in `normalizeOptions`, `archive` and `longWait` on the wizard.
- `PcWizard.svelte`: Requirements text and button (T03, T04, "Choose another file..." under a result), working card with bar and clock, footer "Cancel unpacking", stop confirm (S4), result card, T22 block, error and info notices (role alert / status), focus moves, Install step uses `install_pc_archive`, failure text through `issueText`, runtimes warning (T62) and archive line (T82, size missing, see gaps).
- `mock.js`: all five commands plus fake `pc-archive-progress`. Browser demo: `npm run dev`, open `/#archive=<scenario>` (then Add a Windows game, Requirements, Choose a file). Scenarios: blazblue (default), small, rar, installer, disc, tight, assumed, moved, nobytes, fail-<kind> (every kind in the screen-spec table), plus `,hold` (stays at a third until Cancel) and `,rtfail`. Without `#archive` the switch is off (`archive_formats` empty) and the old wizard is unchanged.
- The old render test (picker is exe/msi/iso only; sentence points to Add games) was replaced by one that checks both modes: the spec changed (T03/T04), the old text stays when the switch is off.

## Commands
```
cd .claude/worktrees/eng-wizarchive-5a
node --test ui/src/lib/pcarchive.test.js ui/src/lib/pcwizard.test.js ui/src/lib/pcwizard.render.test.js
npm test            # 560 tests
npm run build
```
Commits: plan + red tests (pcarchive, then picker/normalizeOptions), then code.

## Self-check results
- Run: pcarchive/pcwizard/render tests (pass), `npm test` (560 pass, 0 fail), `npm run build` (ok, no warnings printed).
- Skipped: cargo (no Rust touched); `scripts/ui-shots.mjs` (its scenarios are fixed in `scripts/ui-shots.lib.mjs`, out of my files; no wizard scenario exists; the Tester or PM must add one or drive the `#archive=...` mock).
- Added `ui/src/lib/pcarchive.test.js` to the `npm test` list in root `package.json` (one line).

## Assumptions on the 4a contract (Tester: check against merged 4a)
1. `install_pc_archive(job, pick, profile)`: `pick` = `rel` for installer/disc, `program_rel` for game (4a ignores `pick` today: `_pick`).
2. `unpack_pc_archive(file, name)` gets `plan.name`; the page keeps the `job` of the outcome. `pc-archive-progress` carries `job: null` during the unpack (as in 4a).
3. Args are camelCase-free snake names as in 4a commands (`file`, `name`, `job`, `pick`, `profile`).
4. `PcInstallError` serialises as string or `{kind}`; the page reads both. Outcome `ask` (4a never returns it) is shown as the temporary io, and its job is discarded.
5. `warn_after_unpack.free_after` is the "{M} GB are free" of T22.
6. `archive_formats` empty = whole feature hidden (4a keeps `ARCHIVE_FORMATS_VISIBLE=false`; the PM flips it after 5a merges).

## Spec gaps and points for the Designer / TA (not decided by me)
- T82 needs the archive's size; `ArchivePlan` has none. The line shows the path only (`summaryLine(s, null)`). Needs a field (TA/4a) or a decision to drop the size.
- T58 (`name_in_use`): "the existing text, kept unchanged" is not in the spec; I show the Display sentence `A game named "{name}" is there already` as title, no body. Designer to give title and body.
- T89 vs tech-design 3.10: the screen spec shows the system reason line, the TA says `io` detail is for the log only. I followed the screen spec (reason line, 120 chars). TA/Designer to settle.
- Fallback for an unknown `kind` or a plain object: title "This archive could not be added" (my words, not in T-table).
- Apostrophes: T03 straight ('), the rest typographic, as the spec table has them.
- T56: the name is plain text (no backticks/code style). T72/T73 (log lines) are assumed to come from the backend log; the page adds none. T61 likewise (backend line, shown in the install log).
- S12 (copy-failure notice with Back primary) and VW35: install failure on the archive path shows the line in the existing `.bad` paragraph, "Try again" hidden because the staging is gone after any install; Back goes to Requirements with the archive reset. The S12 block layout (B3) is not built as a notice block; the Designer should say if the `.bad` line is acceptable.
- VW6: spec says the button is below the notice and its paragraph keeps its top; built that way (paragraph, notice, button).
- S8 (ask), S14 (close dialog), T40..T43, T83: 5b, not built.

## Not verified
Not run against the real 4a backend or in Tauri; no real screenshots; none of the VW px measurements (widths, heights, outlines, contrast, reduced motion) were measured; gamepad navigation (VW28 not in 5a) and focus moves not tried in a browser; cancel confirm via the real ConfirmDialog (400 px, Esc = keep) not seen on screen; the Esc handler order against ConfirmDialog relies on `defaultPrevented` and was not exercised; rar stop text T84 only tested as logic; the bar and clock only SSR-compiled, not looked at. A real-Mac hand check of the BlazBlue zip remains with the Tester.

## Out-of-scope notes for the PM
`scripts/ui-shots.lib.mjs` needs a wizard/archive scenario for VW checks (Tester/PM).

## Round 2 (Tester FAIL: DEF-WIZA5A-01/02/03, and the Designer's rulings R1..R9 of screen-spec 8b)
This is not a PASS confirmation. The earlier "Spec gaps" section above is superseded by the rulings.
- R1 / DEF-01: every visible string uses typographic ’ and “ ” (T03, T56, T58, T60, T62, T87). The fixtures were re-derived from the table. Tests compare rendered strings with literals of the table (the updated spec is uncommitted in the main checkout and is not on this branch, so the tests hold literals, not a parse of the file; if the Designer changes a character, change it in `pcarchive.test.js`), and a test fails on any straight ' or " in the page strings.
- R2: T58 title with “{name}” and the new body. R3: T89 has no reason line; `issueText` returns only `{title, body}` and the system text is not in the output (tested) nor anywhere in the component source (tested). R4: T91 fallback for an unknown kind, an object without a kind, and null; a plain string is the body under the T91 title. R5: T56 name inside “ ”, plain text.
- R6: an install failure on the archive path is the S9 notice block (`role="alert"`, ⚠ title) in the Install step; Try again stays hidden; Back is primary and returns to an idle Requirements step (archive reset); Summary is disabled and not primary. The plain installer path keeps its `.bad` line.
- R7: "Archive chosen..." removed. R8: `summaryLine(state)` has no size (T82 text as in the table). R9: while a stop runs the footer buttons are off and focus goes to the card (`tabindex="-1"`); on the S10 note focus goes to "Choose a file…"; the note has `role="status"`.
- DEF-02: added tests for a stale `outcome`, a stale `failed` and a stale `cancelled` after another pick. Both survived mutants (guard removed in `outcome`, in `failed`) now fail the tests (checked by hand).
- DEF-03: the focus ring rule is `.btn.ring:focus-visible`, and `ring` is set only when `archive_formats` is not empty, so the old wizard keeps its look.
- Checks: run: `node --test` of pcarchive, pcwizard, pcwizard.render (60 pass, 0 fail); `npm test` (564 pass, 0 fail); `npm run build` (ok). Skipped: cargo (no Rust); screenshots (no wizard scenario in ui-shots).
- Not verified (new): the notice block, the Back-to-Requirements path, the focus moves and the ring are checked by source tests and compile only, not seen in a browser. The old test expectations for T60 and T87 changed because the spec table changed (R1), not to make the code pass.
