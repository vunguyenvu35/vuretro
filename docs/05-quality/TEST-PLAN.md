---
id: TEST-PLAN
status: draft
date: 2026-12-15
author-role: tester
sources: AGENT.md, docs/06-governance/process.md (Which checks to run, Clean handoff PRO-34), docs/06-governance/decisions/CD-006.md, docs/06-governance/decisions/CD-020.md, docs/06-governance/risks.md, docs/01-business-analysis/SRS.md (section 7), docs/05-quality/templates/test-report.md, docs/05-quality/templates/defect-report.md, docs/02-architecture/ARCHITECTURE.md, Makefile, package.json, .github/workflows/ci.yml, .githooks/pre-commit, scripts/smoke.sh, scripts/ui-shots.mjs, docs/04-wbs/backlog.md (FLAKY-ENV-NESTED), docs/03-design/DIAGRAM-STYLE.md
links: docs/README.md, docs/01-business-analysis/SRS.md, docs/06-governance/process.md, docs/05-quality/templates/test-report.md, docs/05-quality/templates/defect-report.md, docs/04-wbs/backlog.md
---
Role: tester

# vuretro test plan

Tailored-light ISO/IEC/IEEE 29119-3 (CD-020). Status: draft; DOC-16.12. It describes how testing is done today, from the repository as it is on 2026-12-15. It sets no new rule: where process.md already decides, this page links and does not copy. Every claim names its file; what could not be found is in section 15.

## 1. Purpose, scope and objectives
- Purpose: one place that says what is tested, at which level, by whom, with which entry and exit rules, and what is not tested.
- Objectives (from [AGENT.md](../../AGENT.md) and [CHARTER](../00-overview/CHARTER.md)): no behaviour change merges without a spec, tests and the Tester's PASS (NFR-QA-01); `main` stays green; every report says honestly what was not verified.
- In scope: the Rust workspace (`crates/*`), the Tauri shell (`src-tauri/`), the Svelte UI (`ui/`), the data files (`crates/*/data/*.json`), the helper scripts (`scripts/`, `Makefile`, `cores/*.sh`), and the documents when a rule or a link in them changes.
- Out of scope: third-party code (libretro cores, Wine, DXVK/DXMT/D3DMetal, vendored `minifb`); only how vuretro calls them is tested. Torrent download is planned, not built (SRS 6.2): nothing to test yet.

## 2. Test items
| Item | Where | Notes |
|---|---|---|
| Rust crates: `core`, `library`, `runner`, `settings`, `controls`, `play`, `procon`, `libretro-sys`, `test-core` | `crates/` | `test-core` is the fake libretro core used by the smoke test; `libretro-sys` is bindings only |
| Tauri app | `src-tauri/` (separate workspace) | commands, menu, covers |
| Svelte UI | `ui/src/` | logic modules and components |
| Data files | `crates/core/data/`, `crates/library/data/` | recipes, fixes, registry; checked through the crate tests |
| Scripts | `scripts/*.mjs`, `scripts/*.sh`, `Makefile`, `cores/*.sh`, `.githooks/` | `ui-shots`, `smoke.sh`, docs tools |
| Documents | `docs/**` | re-read and link-checked (`scripts/docs-linkcheck.mjs`), no cargo or npm (decision table) |

## 3. Features to test and not to test
To test: every item that has a spec in `docs/01-business-analysis/spec/` (requirements are indexed in the [SRS](../01-business-analysis/SRS.md), section 6; ids `REQ-<topic>-NN`) and every defect fix.

Not tested today (and why):
| Not tested | Why |
|---|---|
| Ubuntu and Windows builds and tests | CI is off (section 7); no such machine in the project |
| Wine games on a second machine | R-02: verified on one machine only |
| Frame rate, start time, audio latency | no target exists (SRS NFR-PERF-02 to 04, OQ-04) |
| Torrent download | not built (ADR-003 Proposed) |
| Cores' own behaviour | third-party |
| ROM and BIOS content | never shipped; the project has none (NFR-LIC-01) |

## 4. Test levels
![Six test levels run from left to right. Four are automated and run on the macOS machine: unit tests with cargo, integration tests and the smoke test with the fake core, UI component tests with node, and headless screenshots of the real built UI. Two are manual and run on one machine: a real window check and a real game check. GitHub CI, which would repeat the Rust and UI checks on macOS, Ubuntu and Windows, is switched off.](../assets/diagrams/test-levels.svg)
*Test levels and where each runs. Source: `docs/assets/diagrams/test-levels.mjs`.*

Counts below are `#[test]` / `test(` / `it(` occurrences found by grep on 2026-12-15, not results of a run; parameterised or generated cases can make the real count differ (section 10).

| Level | What it checks | Command | Automated today? | Who runs it |
|---|---|---|---|---|
| L1 Unit | functions and modules, with ports faked (`core`, `play`) | `cargo test -p <crate>` (`make test` = `cargo test --all`) | Yes, 888 tests (883 in the workspace, 5 in `src-tauri`) | Engineer (handoff), Tester, PM after merge |
| L2 Integration | `core` tests `crates/core/tests/architecture.rs` (reads the crates' Cargo.toml, guards layering) and `service.rs`; runner against the fake core: video, save state round trip, SRAM, core options | `cargo test -p vuretro-core --test architecture`; `make smoke` (`scripts/smoke.sh`) | Yes | same |
| L3 UI component | pure logic of the UI and four rendered components (`Shelf`, `SystemFilter`, `Tile`, `ArtPlate`) and the `PcWizard` render test, plus tests of the scripts | `npm test` (a fixed `node --test` file list in `package.json`) | Yes, 618 tests in 39 files (498 in `ui/src`, 120 in `scripts/`; counted on main 61526d7, 2026-12-15) | same |
| L4 Headless UI shots | the real built UI with a mock backend in headless Chrome, 1280x800; used for the design gate and the measurable visual criteria | `npm run build`, then `node scripts/ui-shots.mjs --item <ITEM> [scenario]` | The tool is automated; the judgement against mockup and screen spec is manual (Designer, Tester) | Engineer makes shots; Tester compares |
| L5 Manual real window | windowed runner and hardware paths | `--window-selftest`, `--hw-selftest` of the runner (ARCHITECTURE section 12, Design detail) | No; run by hand on a real machine | Tester or Engineer, when a change touches it |
| L6 Real game | a console game or a Windows game under Wine, played for real | by hand, per the item | No; one machine only (R-02) | Tester, Domain expert |

Static checks (not a level): `cargo fmt --all --check` (also the pre-commit hook `.githooks/pre-commit`), `cargo clippy --all-targets -- -D warnings` (`make lint`), `npm run build`, `cargo audit` (workflow `audit.yml`, off with CI).

Mutation checks: the Tester adds independent cases and mutation checks (process.md, "Cadence": CD-004 Q2 A). No tool or schedule for them is written down (section 15).

## 5. Scoped checks (decision table)
Testing is scoped (CD-006): the checks follow `git diff --name-only`, not the whole suite. The table "Which checks to run" in [process.md](../06-governance/process.md) is the only copy; do not copy it here. Summary:
- docs, specs, templates, agent files: no cargo, no npm; re-read the diff.
- `crates/**/*.rs`: crate checks (fmt, clippy `-D warnings`, tests) of each changed crate plus its direct dependents; `cargo check` in `src-tauri` for crates it depends on.
- `src-tauri/**`: Tauri checks with `--manifest-path src-tauri/Cargo.toml`.
- data JSON: the crate test filtered to the file; `Cargo.toml` of a crate: the `architecture` test.
- `ui/src/**`: `node --test` on the touched components and `npm run build`; a change a person sees adds the ui-shots scenarios of that screen.
- unsure: widen to the nearest covering scope and say what was not run. The full suite only when the user asks "test all".
Each test report lists every check as `run: result` or `skipped: reason`; a skip without a reason is a gap ([test-report template](templates/test-report.md)).

## 6. Entry and exit criteria
Entry (to start testing a handoff; process.md, "Clean handoff", PRO-34):
1. The handoff report is complete: head hash, scoped checks and results named.
2. `git status` of the worktree is clean; the Tester tests a clean `git archive` extract of the stated head. An uncommitted fix or a different head is a defect against the handoff and is not tested.
3. For an item with a screen: the Designer's screen spec and mockup exist and the real-page screenshots are saved in `docs/03-design/<ITEM>/real/`.
4. For a behaviour change: spec, TA design (level 2) and the failing-first tests exist.

Exit (the Tester's verdict, process.md step 4 and [tester.md](../../.claude/agents/tester.md)):
- PASS: all cases green, 0 blocker and 0 major defects, no case left unrun, every check listed as run or skipped with a reason. Only the Tester declares PASS; only the PM merges.
- FAIL: back to the Engineer; the next round is r2.
- A second FAIL escalates the item to level 2 through the PM (process.md, escalation conditions).
- Never done: changing source code, or the expected values of tests, to turn a result green.

Severities as the defect reports use them: blocker, major, minor, trivial (the [template](templates/defect-report.md) and process.md name the words; sampled reports use minor and major). Working definitions, proposed here because no file defines them (needs the stakeholder's or PM's acceptance):
| Severity | Working definition |
|---|---|
| blocker | the feature or the app cannot be used, data is lost or a security rule is broken; no workaround |
| major | an acceptance criterion fails or an important flow is broken; a workaround exists |
| minor | a small deviation from the spec with little user effect |
| trivial | wording, cosmetics, no effect on use |
PASS needs none of blocker or major open; minor and trivial go to the report and the backlog.

## 7. Environments
| Environment | Status |
|---|---|
| macOS (the Tester's and Engineer's machine; the primary platform) | the only place where checks run |
| Ubuntu 22.04, Windows (matrix of `.github/workflows/ci.yml`: fmt, clippy, `cargo test --all`, smoke, `npm test`, `npm run build`, `cargo check` of `src-tauri`) | covered only by CI, which the stakeholder switched off on 2026-12-07 until a build is wanted; so not covered today (R-01, NFR-PORT-01) |
| Release packages (`.github/workflows/release.yml`, on a `v*` tag) | not run locally; not tested by this plan |
| Wine on macOS with a renderer (wined3d, DXVK, DXMT, D3DMetal) | one machine only (R-02); a game that runs there is not proof for another GPU |
| Headless Chrome for ui-shots | local; throwaway profile; touches no user data (DEVELOPMENT.md) |
On macOS with a broken Command Line Tools, set `CXXFLAGS` as in AGENT.md (the Makefile does).
When CI is switched on again, it adds L1 to L3 and the smoke test on three systems; it does not replace L4 to L6.

## 8. Test data
- Synthetic fixtures made by the tests themselves (temporary folders, generated archives, the fake core `crates/test-core`, UI fixtures such as `ui/src/lib/pcarchive.fixtures.js` and the mock backend `ui/src/lib/mock.js`).
- Real Windows executables and installers: opened read-only for inspection; never changed, never run unless the item is a real run on the Tester's machine.
- No ROM, no BIOS and no Apple Game Porting Toolkit is shipped or committed (NFR-LIC-01); a real-game check uses files the person or the tester supplies, kept outside git (`docs/bios`, `docs/rooms` are not in git).
- Reports and screenshots carry no private data (defect template, section 3).
- `crates/library/data/*.json` and `crates/core/data/*.json` are both test subjects and test input.

## 9. Roles and responsibilities
| Role | Test duty |
|---|---|
| Engineer | tests first (red, then green); scoped checks and the clean handoff (PRO-34); never declares done |
| Tester | independent cases, mutation checks, scoped runs, test and defect reports, the only PASS |
| Designer | measurable visual criteria; reviews shots against the mockup |
| TA | testability of the design; names the architecture guards |
| BA / Domain expert | verifiable criteria in specs; real-game judgement for Wine |
| PM | merges after PASS; runs the table's checks on `main` after the merge; keeps CI decisions with the user; watches CI when it is on |
| Stakeholder | accepts, sets priority, decides about CI and releases |
Source: process.md, AGENT.md.

## 10. Defect handling
1. The Tester writes one file per defect: `docs/05-quality/reports/tester/<date>-DEF-<id>-<topic>.md` from the [template](templates/defect-report.md) (severity, commit, environment, frequency, steps, expected per requirement, actual, failing test to add). Status runs new, in progress, fixed, re-tested, closed.
2. The PM sets the priority P1 to P4 and returns the item to the Engineer.
3. The Engineer fixes with a new commit (history is never rewritten after handover), adds the failing test, and hands off again with a clean head.
4. The Tester retests in the next round (r2) on a clean `git archive` extract and records closed or still open.
5. A defect outside the item goes to `docs/04-wbs/backlog.md`, never fixed silently.
6. Evidence that the clean-extract rule matters: DEF-WIZA3B-01 and DEF-WIZA3B-03 (a fix that lived only in the worktree), WIZ-ARCHIVE 3b r1 and r2.
7. A flaky result is recorded as a defect (DEF-WIZA3B-02 is one) and never retried until green without saying so.
`docs/05-quality/reports/tester/` holds the test reports and the DEF files; the number of files changes with every round, so it is not counted here (`ls docs/05-quality/reports/tester | wc -l` gives it).

## 11. Risks to testing
| Risk | Effect | Mitigation today |
|---|---|---|
| R-01 CI off | an Ubuntu or Windows break is not seen before a release | local macOS checks; the user turns CI on before a release |
| R-02 Wine checked on one machine | a fix may not hold on another GPU or macOS version | say it in every report; ask for a second machine before a release |
| Stale builds in a shared cargo target (several worktrees) | a test can run old code | tests run on a clean extract (PRO-34); a fresh target for the Tester's run is a practice, not a written rule (section 15) |
| FLAKY-ENV-NESTED: `frontend::env_tests::other_threads_do_not_count_as_nested` in `crates/runner` failed once in a parallel run, passed on four reruns; probable env-var race; open in the backlog | false FAIL or false green on `runner` | rerun and report; the backlog item asks for a deterministic test |
| Lock-retry tests flaky (DEF-WIZA3B-02) | same | recorded as a defect |
| Counts by grep, not by run | the real number of cases may differ | run `cargo test -- --list` when exact numbers are needed |
| Visual checks depend on one headless Chrome | a look defect on another renderer is missed | state it in the report |

## 12. Coverage statement per area
Counts: occurrences of `#[test]` (Rust) and of `test(` / `it(` at line start (UI), by grep, 2026-12-15; not executed for this plan. "Files" = files that contain a test.

| Area | Tests | Files | Level | No tests / thin |
|---|---|---|---|---|
| `crates/core` | 173 (+ `tests/architecture.rs`, `tests/service.rs`) | 13 | L1, L2 | none found |
| `crates/library` | 467 | 36 | L1 | the largest suite; none found |
| `crates/runner` | 73 | 17 | L1, smoke (L2), L5 by hand | window, audio and Wine launch paths run only by hand (L5, L6); one flaky test |
| `crates/settings` | 15 | 4 | L1 | small suite |
| `crates/controls` | 40 | 4 | L1 | none found |
| `crates/play` | 107 | 13 | L1 | none found |
| `crates/procon` | 8 | 1 | L1 | small suite; hardware paths not testable without a pad |
| `crates/libretro-sys` | 0 | 0 | none | bindings only; no tests |
| `crates/test-core` | 0 | 0 | used by smoke | a test tool; exercised only through `make smoke` |
| `src-tauri` | 5 (covers 1, main 1, menu 3) | 3 | L1 | almost all Tauri commands, events and the gamepad watcher have no test |
| `ui/` logic (`ui/src/lib`) | 498 UI tests in 37 files (33 in `lib`, 4 in `components`; counted on main 61526d7, 2026-12-15; with the render tests) | 33 | L3 | no test file for these 11 modules: `api`, `heroCanvas`, `homeState.svelte`, `lazyCovers`, `links`, `mock`, `scope`, `store.svelte`, `ui.svelte`, `update.svelte`, `welcome` (counted 2026-12-15: each non-test `.js` in `ui/src/lib` without a `<name>.test.js` or a test of its pure sibling, e.g. `motion.test.js` for `motion.svelte.js`; fixtures excluded; may be covered indirectly, not checked) |
| `ui/` components (`.svelte`) | 4 rendered (`Shelf`, `SystemFilter`, `Tile`, `ArtPlate`) plus the `PcWizard` render test (counted in `lib`; main 61526d7, 2026-12-15) | 4 | L3, L4 | the other 40 or so components have no test; they are seen only through ui-shots (L4) and by hand |
| `scripts/` | 120 (`ui-shots.test.mjs` 100, `docs-restructure.test.mjs` 20) | 2 | L3 | `smoke.sh` runs through `make smoke`; `setup.sh`, `prepare-sidecar.sh`, `build-road-rash.sh`, `docs-linkcheck.mjs`, `cores/*.sh` have no test |
| Data JSON | read by crate tests (`pc_recipes`, `game_fixes`, registry) | | L1 | content correctness on a real game is L6 |
Totals by grep (main 61526d7, 2026-12-15): 888 Rust tests (883 in the root workspace, 5 in `src-tauri`), 618 node tests (498 UI, 120 scripts), 1,506 in all. There is no code coverage tool in the repository (no `llvm-cov`, `tarpaulin` or `c8` in `Makefile` or `package.json`), so line coverage is unknown.

## 13. Non-functional requirements: how each is tested (gap table)
IDs and wording are from [SRS section 7](../01-business-analysis/SRS.md). "Gap" = no repeatable check exists today.

| NFR | Tested today? | How, or why not |
|---|---|---|
| PERF-01 runner separate from UI | partly | inspection; the architecture test guards crate layering; one real run by hand |
| PERF-02 audio latency | gap | inspection and listening only; no target |
| PERF-03 Home and tile art do not slow the UI | gap | no measurement script; ui-shots show look, not speed; spec numbers not found in a test |
| PERF-04 frame rate | gap | no target (OQ-04); one machine's note only |
| REL-01 a crashing core loses only the game | partly | the fake core and `scripts/smoke.sh` cover save state, SRAM, options; a crash demonstration is not in the script (not found) |
| REL-02 saves every 30 s and on exit | partly | smoke step 2 checks SRAM persists across runs; the 30 s timer is not shown to be tested |
| REL-03 no half-state after unpack or removal | yes, for the covered specs | `library` tests named in ADR-004 and the specs (WIZ-ARCHIVE reports); lock tests are flaky (DEF-WIZA3B-02) |
| SEC-01 no secrets in the repository | gap | inspection only; no secret scanner in the repository |
| SEC-02 installer agreement, host access off by default | partly | settings and profile default tests may exist; wizard flow is L4 and by hand |
| SEC-03 disc protection only reported | gap | inspection only |
| SEC-04 HTTPS for cores | gap | inspection; no test of the downloader's URL scheme found |
| PRIV-01 network optional, art opt-in | gap | inspection; no network capture defined |
| PRIV-02 torrent hidden, no upload | not applicable yet | not built |
| USE-01 no manual configuration | gap | needs a clean-machine run; never done (SRS) |
| USE-02 gamepad-only UI | partly | `gamepadNav`, `homeNav`, `shellNav` logic tests (L3); a real pad run is by hand |
| USE-03 reduced motion and accessibility | partly | `motion.test.js`; look criteria on shots; no automated accessibility audit |
| USE-04 plain wording | gap | human reading only |
| PORT-01 three operating systems | gap | CI off; macOS only |
| PORT-02 Wine only on macOS | partly | inspection and macOS tests; the Windows build is not run |
| PORT-03 data dir per OS | gap | macOS only |
| LIC-01 no ROM, BIOS or GPTK shipped | gap | inspection; no check of packages |
| LIC-02 no copied code, clean-room, `vendor/` records | gap | review only |
| LIC-03 UnRAR licence text in notices | gap | proposed, not confirmed; inspection |
| QA-01 spec, tests, PASS before merge | yes, by process | the Tester's reports; no tool enforces it |

## 14. Deliverables and schedule
Deliverables: test report per item per round `docs/05-quality/reports/tester/<date>-test-report-<topic>-r<N>.md`; one defect file per defect; screenshot comparison in the report for a screen. No calendar: this is a Kanban project (AGENT.md); testing happens at step 4 of the delegation process for every selected item.

## 15. Open questions
| # | Question | Who |
|---|---|---|
| TP-1 | Severity definitions are not written anywhere (section 6 proposes them). Accept or change? | PM / stakeholder |
| TP-2 | Exact test counts: run `cargo test --workspace -- --list` and `npm test` once ("test all") to replace the grep counts? Not run for this plan (docs only). | stakeholder ("test all") |
| TP-3 | Is a code coverage tool wanted (`cargo llvm-cov`, `c8`)? None exists; it would be a tool install (PM only). | stakeholder / TA |
| TP-4 | Are the 40 or so `.svelte` components without tests acceptable, or should more render tests be added? | stakeholder / Designer |
| TP-5 | Should `src-tauri` commands and events get tests? Only 5 exist. | TA |
| TP-6 | Should the Tester's runs always use a fresh cargo target (stale shared target, section 11)? Not written in process.md. | PM |
| TP-7 | Who owns mutation checks, with what tool and how often (CD-004 Q2 A names them, no procedure)? | PM |
| TP-8 | NFRs with "no target set" (PERF-02 to 04): without a number they cannot be tested (SRS OQ-04). | stakeholder |
| TP-9 | Which tests cover NFR-REL-01 (a crashing core) and the 30 s save timer? Not found by grep; not read in depth. | Engineer |
| TP-10 | When CI is turned back on, should it also run `src-tauri` tests and the architecture test explicitly? `ci.yml` runs `cargo check` for `src-tauri` but not its tests (`cargo test --all` is the root workspace only). | PM / user |
| TP-11 | Before a release, which L5 and L6 checks, on which second machine (R-02)? | stakeholder |

## 16. What was not verified
Counts are by grep, nothing was executed for this plan; the claim that a component or script "has no test" is from file names and grep, not from a coverage run; the SVG was rendered in Chrome headless on macOS only. This page is a draft and is not declared PASS by its author; another round checks it.
