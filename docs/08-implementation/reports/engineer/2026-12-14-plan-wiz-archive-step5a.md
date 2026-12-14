---
id: SDP-WIZ-ARCHIVE-S5A
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/screen-spec.md (T01..T90, VW1..VW48); tech-design.md 6, 11a (step 5a), 11b; docs/01-business-analysis/spec/wiz-archive.md; the 4a worktree (read only: pcprofile.rs, src-tauri/src/commands/pc.rs)
links: docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-step5a.md
---
Role: engineer

# Implementation plan: WIZ-ARCHIVE step 5a (wizard UI, archive path)   Branch: wiz-archive-step5a
## 1. Scope: requirements, rules, ADRs, screens
REQ-WIZA-01, 02, 03, 20..24 (display), 30..35, 46 (text), 50..59 messages, 19; screen states S1..S3, S4, S5..S7, S9..S13, S15 (the ask list S8 and the close dialog S14 are 5b). `ui/` only, on a mock; no Rust, no new package. The temporary `io` issue of 4a shows as T89.
## 2. Approach: modules touched; API, stored format or IPC changes
- `ui/src/lib/pcarchive.js` (new, pure): `routeFor`, `pickerOptions`, `archiveReducer` (idle, listing, unpacking, stopping, placed, failed, cancelled), `cancelAction`, `workingView`, `progressText`, `resultView`, `tightView`, `issueText`, `archiveInstall`, `summaryLine`.
- `ui/src/lib/pcarchive.fixtures.js` (new): one fixture per state, shared by the tests and the mock.
- `api.js`: `inspectPcArchive`, `unpackPcArchive`, `cancelPcArchive`, `discardPcArchive`, `installPcArchive`, `onPcArchiveProgress`, `pickInstaller(formats)`. `mock.js`: the same commands, scenario chosen by `#archive=<name>`, fake progress events; `pc_options.archive_formats` from `#archive`. `pcwizard.js`: `normalizeOptions` keeps `archive_formats`; `archive` field on the wizard.
- `PcWizard.svelte`: picker and Requirements text behind `options.archive_formats`, working card, result card, tight block with Continue, failure and info notices, Install step wiring, summary line.
- No IPC, format or dependency change: the contract is the 4a one (commands, `pc-archive-progress`, `ArchiveIssue{kind}`).
## 3. Order of work and estimate
Red commit (pcarchive tests, updated render test) then code until green, then build, then screenshots if the harness runs offline. About half a day.
## 4. Tests
New: `pcarchive.test.js` (node, every state and every issue kind, strings exact). Updated: `pcwizard.render.test.js` (the old assertion that the picker is exe/msi/iso only and points archives to Add games is replaced by the T01..T04 behaviour: with the switch off it is unchanged); `pcwizard.test.js` for the normalised options. Existing wizard tests stay green.
## 5. Risks
The 4a contract is uncommitted: assumptions in the handoff (pick value, size of the archive for T82). Visual criteria VW are not measured here.
## 6. Handoff conditions
`node --test` of the touched tests, `npm run build`; each check run or skipped; spec gaps for the Designer/TA; what was not verified (real backend, real screenshots, gamepad).
