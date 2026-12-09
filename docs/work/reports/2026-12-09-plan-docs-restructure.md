---
id: PLAN-DOCS-RESTRUCTURE
status: decided
date: 2026-12-09
author-role: pm
sources: the user's request of 2026-12-09 (a screenshot of a target docs tree); git ls-files docs (404 files); grep of "docs/" in the repository
links: docs/work/backlog.md (DOC-14), AGENT.md, docs/work/process.md
---
Role: pm

# Plan: reorganise docs/ into the numbered layout (DOC-14)

## 1. Intake
- Request: "organise the docs folder with this structure, do it". Target top level of `docs/`: `00-overview`, `01-business-analysis`, `02-architecture`, `03-design`, `04-wbs`, `05-quality`, `06-governance`, `08-implementation`, `09-user-guide`, `assets`, `features`, `presentation`, `README.md`. There is no `07`; I did not invent one.
- Type: change (debt in the shape of the documents). Level 2. Reason: it changes every path in AGENT.md, process.md and the role files (the user's rules), the screenshot script's output folder and its tests, and `.gitignore`/`Makefile`; "needs the stakeholder's decision" applies to the placements in section 6.
- Size: 404 tracked files under `docs/`, of which 114 are reports and 87 files are design shots; 125 files inside `docs/` hold 371 `docs/` references. Mechanical, but wide.
- Not verified: nothing was moved or run. Counts come from `git ls-files` and grep on `main` at 72228f9 plus the notes below.

## 2. Mapping old -> new (proposal)
Mark: J = judgement call (the user may change it).

| Old path | New path | |
|---|---|---|
| `docs/README.md` | `docs/README.md` (stays; index rewritten) | |
| `docs/context.md` | `docs/00-overview/context.md` | |
| `docs/dev/PLAN.md` | `docs/00-overview/PLAN.md` (the master plan) | J: or `04-wbs` |
| `spec/*.md` (3 files, outside docs) | stay in `spec/` (see 6, Q1) | J |
| `docs/work/templates/change-request.md` | `docs/01-business-analysis/templates/change-request.md` | J |
| `docs/dev/ARCHITECTURE.md` (the SAD) | `docs/02-architecture/ARCHITECTURE.md` | |
| `docs/work/adr/**` (README, ADR-001, ADR-002, .gitkeep) | `docs/02-architecture/adr/**` | |
| `docs/work/templates/adr.md` | `docs/06-governance/templates/adr.md` (with all templates) | J (see 6, Q2) |
| `docs/dev/UI.md` | `docs/03-design/UI.md` | |
| `docs/work/design/<ITEM>/**` (7 folders: DES-17, SET-13, STO-18, UI-03, UI-06, UI-09, UI-10; plus UI-31, UI-32 in flight) | `docs/03-design/<ITEM>/**` (the TA's `tech-design.md` / `technical-design.md` move with them) | J: tech-design could go to `02-architecture/` |
| `docs/work/backlog.md` | `docs/04-wbs/backlog.md` | |
| milestones M1-M5 (in PLAN.md) | stay inside PLAN.md | |
| `docs/work/reports/*` test reports (42), DEF reports (40) | `docs/05-quality/reports/` | |
| `docs/work/reports/*` handoff (29), plans, status, analysis, ba, designer, retro, gap analysis | `docs/08-implementation/reports/` for handoffs; `docs/06-governance/reports/` for process, gap analysis, retro, status | J: reports are split by type; the alternative is one folder `docs/work/reports` kept whole |
| `docs/work/templates/test-report.md`, `defect-report.md` | `docs/05-quality/templates/` | J |
| `docs/work/process.md` | `docs/06-governance/process.md` | J (see 6, Q3: AGENT.md names it) |
| `docs/work/decisions/**` (CD-001..CD-009) | `docs/06-governance/decisions/**` | |
| `docs/work/risks.md` | `docs/06-governance/risks.md` | |
| other `docs/work/templates/*` (decision-request, delegation-prompts, retro, role-definition, small-work-ticket, status-report, screen-spec) | `docs/06-governance/templates/` | J: screen-spec to `03-design/templates/`, handoff-report and implementation-plan to `08-implementation/templates/` |
| `docs/dev/DEVELOPMENT.md` | `docs/08-implementation/DEVELOPMENT.md` | |
| `docs/work/templates/handoff-report.md`, `implementation-plan.md` | `docs/08-implementation/templates/` | J |
| `docs/guide/{USAGE,PC-INSTALL,MACROS,NETPLAY}.md` | `docs/09-user-guide/` | |
| `docs/assets/{brand,images}` | `docs/assets/` (unchanged; the screenshot shots under design stay beside their specs) | |
| `docs/bios/README.md` (tracked) and `docs/bios/*` (git-ignored user files), `docs/rooms/` (git-ignored ROM archive, 1 file seen locally) | see 5, Q4 | J |
| `docs/features/` | new, empty at first: one folder per shipped feature for its user-facing notes and links to spec, design, tests | J: no source file maps here; the user may mean per-feature bundles |
| `docs/presentation/` | new, empty at first: slides, pitch, brand story | J: no source file maps here |

The `work/` name disappears: its contents go to 01, 03, 04, 05, 06, 08. `dev/` and `guide/` disappear.

## 3. Files outside `docs/` that name docs paths
| File | What to rewrite |
|---|---|
| `AGENT.md` | Read-in-this-order links, Structure section, `docs/work/...` in the hard rules, the report path convention |
| `CLAUDE.md` | no docs path (points to AGENT.md); no change |
| `.claude/agents/*.md` (pm, ba, designer, ta, engineer, tester, domain-expert) | every `docs/...` pointer, templates, output folders |
| `README.md` (root), `CHANGELOG.md` | links to guides and docs |
| `spec/ui-09-home.md`, `spec/settings-layout.md`, `spec/pc-game-removal.md` | `links`, `sources` and body references |
| `scripts/ui-shots.lib.mjs:162` (default output folder `docs/work/design/<ITEM>/{mockup,real}`) and its help text at :140, `scripts/ui-shots.mjs:8`, comments in `ui-shots.hover.mjs`, `ui-shots.tip.mjs` | code behaviour: the output folder changes to `docs/03-design/<ITEM>/...` |
| `scripts/ui-shots.test.mjs` (about 8 asserts, for example lines 59-103) | asserted paths (`outputPath`, `mockup:` file); the test must change with the script. This is the only test that reads a docs path as data |
| `Makefile:135-136`, `.gitignore:14-17` | `docs/bios`, `docs/rooms` (only if those move: see 5, Q4) |
| `crates/library/src/bin/bios_check.rs:5` | a doc comment naming `docs/bios` (changes a `.rs`: crate checks of `vuretro-library`, comment only) |
| `ui/src/components/PcWizard.svelte`, `home/HomeScene.svelte`, `ui/src/lib/{homeHero,slowFrames,systems,railtip,pcwizard}.js`, `railtip.test.js`, `homeHero.test.js` | comments that cite `docs/work/design/...` or `docs/guide/PC-INSTALL.md` (no code reads them): rewrite for accuracy. UI row: node tests of the touched files and `npm run build` (comment-only change, so the Tester may judge "none" with the reason) |
| `src-tauri/**`, `.githooks/`, `.github/` | no `docs/` path found. Not run: no deeper search of `src-tauri` string URLs beyond `menu.rs` (it points to the repository README on GitHub, not to docs) |

Inside `docs/` the 125 files with 371 references all need rewriting (the `links` and `sources` front matter, relative links, plain text paths). Report file names stay `YYYY-MM-DD-<type>-<topic>.md`; only the folder changes (section 6, Q2).

## 4. Risks
1. In-flight branches. `.claude/worktrees/ui-31` (commits 3a20675, 38752e8: spec, UI.md, USAGE, `docs/work/design/UI-31/technical-design.md`, `docs/work/design/UI-09/screen-spec.md`, designer and BA reports) and `.claude/worktrees/ui-32` (empty, from 72228f9) edit files that move. Git follows renames when the other side changed only content, but a rewrite of links in the same files will conflict. Other worktrees exist (`ui-28`, an agent worktree) and also touch docs.
2. Dangling links: 371 references; a missed one is silent. Needs a link-check script (relative links resolve, `docs/...` text paths exist) run before and after.
3. History: `git mv` only, one commit per group of folders, no `--force`.
4. Rule files: AGENT.md and process.md change only by a dated entry in "Revisions" approved by the user (PRO-22). This request, once the user approves the table, is that approval for the paths; the Revisions entry is still written.
5. Large local files: `docs/rooms/*.7z` and `docs/bios/*` are git-ignored; a move of the folders must not delete them (a `git mv` does not touch untracked files; moving them by hand is an `rm`-class step and needs care).
6. The screenshot harness writes to a docs path and its test asserts it: the script and test change together, or the next run writes to the old folder.
7. Template paths are in delegation prompts that other agents already hold in context: after the move, prompts cite the new paths.

## 5. Flow, roles, checks
- Level 2, branch `change/DOC-14-docs-layout` in its own worktree, started from `main` after the two in-flight branches have merged (see 6).
- Steps: (a) PM: the user approves the mapping (Q1-Q4 below) and the PM writes the final table in the item. (b) Engineer: `git mv` by group; rewrite links with a script that reads the table; write `scripts/check-doc-links.mjs` (every relative Markdown link and every `docs/...`, `spec/...` text path resolves; lists the unresolved) and a `node --test` for it; update `scripts/ui-shots.lib.mjs` and its test; rewrite AGENT.md, process.md, `.claude/agents/*.md`, README files, `.gitignore`, `Makefile`; new `docs/README.md` index. (c) Tester: compares `git diff -M --stat` (every old path is a rename or a documented deletion, no file lost), diffs content with link and front-matter changes filtered out (nothing else changed), runs the link check, `node --test scripts/ui-shots.test.mjs`, and the node tests and build for the UI comment edits when the Tester judges them needed; no cargo except `cargo fmt --check` and `cargo check -p vuretro-library` for the one comment in `bios_check.rs`; no full suite. (d) PM: review, merge, push, report. The BA and Designer are not needed, the TA only to confirm "no ADR: no architecture change".
- Scoped checks per the decision table: `docs/**`, `spec/**`, `*.md`: none (re-read the diff) plus the link check; `scripts/*.mjs`: `node --test scripts/ui-shots.test.mjs`; `ui/src/**` comments: the node tests of the touched files and `npm run build`; `.rs` comment: crate checks of `vuretro-library`; `Makefile`, `.gitignore`: read and `make -n check-bios`.

## 6. Open questions for the user (the answers decide the table)
Q1. Do the plain-language specs `spec/*.md` stay at the repository root, or move to `docs/01-business-analysis/`?
| Option | Pros | Cons | Fits when |
|---|---|---|---|
| A. Stay in `spec/` | AGENT.md says "spec/ at the root"; the BA's path is short; fewer rewrites | `01-business-analysis` holds only templates and BA reports | the numbered tree is for process documents |
| B. Move to `docs/01-business-analysis/` | One tree for all documents | Every spec link and the BA's habits change; the folder `spec/` disappears | you want everything under `docs/` |
Recommendation: B, because the target tree has a business-analysis folder and the specs are exactly that. Opinion, no evidence.

Q2. Where do reports (test, defect, handoff, status) live: by type in the numbered folders (section 2), or all in one folder?
| Option | Pros | Cons | Fits when |
|---|---|---|---|
| A. By type: tests and defects in `05-quality`, handoffs in `08-implementation`, process reports in `06-governance` | Matches the numbered meaning | A flow's reports (BA, Designer, handoff, test) are scattered over four folders; the naming convention gains a folder rule | you read by kind |
| B. All reports in `docs/06-governance/reports/` | One place; the convention is unchanged | `05-quality` has no test reports in it | you read by date or item |
Recommendation: A for test and DEF reports (`05-quality`), and the rest in `08-implementation/reports`. Opinion, no evidence.

Q3. Do `AGENT.md` and `process.md` move? `AGENT.md` stays at the root (Claude Code reads it through CLAUDE.md). `process.md`: `docs/06-governance/process.md` (recommended) or stays at `docs/work/process.md` which then keeps the name `work/`. Recommendation: move it; the name `work/` disappears. Opinion, no evidence.

Q4. `docs/bios` (BIOS files, git-ignored) and `docs/rooms` (a ROM archive, git-ignored): these are your own files, not documents. Options: A. leave them where they are, outside the numbered tree (they stay in the same `docs/` folder, listed in the index as "local, not tracked"); B. move them outside `docs/` (for example `local/`), changing `Makefile` and `.gitignore`. Recommendation: A (a move of untracked user files is not needed for a documentation layout, and it avoids a risky step). Opinion, no evidence.

## 7. When to start
After UI-31 and UI-32 have merged to `main` (their documents then land on the old layout and move once with the rest), or earlier if the user prefers: the move is mechanical but every open branch with docs edits would conflict. If the user does not want to wait, the in-flight branches would have to rebase onto the new layout after the move (allowed only for unshared branches). Recommendation: wait for UI-31 (its docs phase is finished and it is small) and for the BA/Designer/TA phase of UI-32 to be committed, then pause new documents for the move (one day at most, no other doc-writing role at that time).

## 8. Decision (the user, 2026-12-09, "theo khuyến nghị", as recommended)
- Q1 = B: `spec/*.md` move to `docs/01-business-analysis/`.
- Q2 = A: reports by type (test and DEF reports in `05-quality`, handoffs in `08-implementation`, process reports in `06-governance`).
- Q3: `process.md` moves to `docs/06-governance/`; `AGENT.md` stays at the repository root; the name `work/` disappears.
- Q4 = A: `docs/bios` and `docs/rooms` stay in place.
- Timing: the move starts only after UI-31 has merged and UI-32's BA, Designer and TA documents are committed. Not started.
