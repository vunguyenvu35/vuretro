---
id: ANALYSIS-when-to-run-cargo
status: final (approved by the user 2026-12-09, CD-005; applied on branch process-v3, awaiting the Tester)
date: 2026-12-09
author-role: pm
sources: Cargo.toml, crates/*/Cargo.toml, src-tauri/Cargo.toml, src-tauri/tauri.conf.json, Makefile, .github/workflows/ci.yml, .githooks/pre-commit, package.json, grep of include_str!/include_bytes! and of file reads in tests
links: AGENT.md:31, docs/06-governance/process.md:38, docs/06-governance/process.md:103, .claude/agents/tester.md:10
---
Role: pm

# When must cargo (and npm) run before a push?

## 1. Problem
AGENT.md:31 and process.md:103 say "Before any push" run fmt, clippy, `cargo test --workspace` (and the same in `src-tauri`; ui tests when the UI changed). The docs-only push b348de6 ran all of it (593 tests) although no file that any check reads had changed. The rule is by event (a push), not by what changed. The fix is a rule by changed path, with a safe default.

## 2. Evidence: what each kind of path feeds into

| Fact | Evidence |
|---|---|
| Root workspace is virtual with 9 members, so `cargo clippy --all-targets` / `cargo test` at the root already cover every member | Cargo.toml:1-2 |
| `src-tauri` is a SEPARATE workspace with its own Cargo.lock and `[workspace]` table; it depends by path on play, core, library, controls, settings, procon (not on runner, test-core, libretro-sys directly) | src-tauri/Cargo.toml:9-11, 24-37 (path deps); `ls src-tauri` shows Cargo.lock |
| A root-level `cargo` command therefore never compiles or lints `src-tauri` | src-tauri/Cargo.toml:9-11 comment |
| Dependency order: controls, settings, procon, libretro-sys are bases; core depends on controls+settings; library and play on core+controls+settings; runner on nearly all; test-core on libretro-sys. Almost every crate has a dependent, so `-p <crate>` saves little except for leaves (runner, test-core) | crates/*/Cargo.toml `path =` lines |
| `crates/core/tests/architecture.rs` reads the other crates' Cargo.toml and asserts the dependency rule: any Cargo.toml edit in `crates/` needs this test | crates/core/tests/architecture.rs:7-12 |
| Data embedded at compile time: `crates/core/data/systems.json` | crates/core/src/registry.rs:172 |
| Data embedded: `crates/library/data/pc_games.json`, `game_fixes.json`, parsed with `.expect(...)` "checked by tests" | crates/library/src/adapters/pc_recipes.rs:200-201, game_fixes.rs:34-35; their test modules at pc_recipes.rs:435, game_fixes.rs:163 |
| The icon `src-tauri/icons/128x128@2x.png` is embedded by 3 places in 3 crates (runner, library, src-tauri) | crates/runner/src/appicon.rs:7, crates/library/src/adapters/bundle.rs:11, src-tauri/src/main.rs:33,240 |
| A src-tauri test reads its own source (`include_str!("menu.rs")`), so it only matters when menu.rs changes | src-tauri/src/menu.rs:137 |
| No Rust test reads `docs/`, `docs/01-business-analysis/spec/`, `ui/` or `scripts/` (grep over crates/ and src-tauri/src found only the embeds above and `../evil`-style test strings) | grep, this session |
| The UI is built by vite; its output `ui/dist` is git-ignored and is what Tauri embeds | .gitignore:18, src-tauri/tauri.conf.json:8 (`frontendDist: ../ui/dist`), :11 (`beforeBuildCommand: npm run build`) |
| `npm test` runs a hard-coded list of test files; a new `*.test.js` is not run until added to the script | package.json "test" script |
| One UI test reads a component's source (`Library.svelte`), so UI tests are tied to ui/src only | ui/src/lib/gameMenu.library.test.js:7,106 |
| CI (currently off, per the user 2026-12-07) runs: fmt, clippy, test at root (ci.yml:26-28), smoke test (ci.yml:39), then in the app job `npm ci`, `npm test`, `npm run build`, and only `cargo check` for src-tauri (ci.yml:62-65). So CI does NOT run clippy or tests in src-tauri, while AGENT.md demands them | .github/workflows/ci.yml |
| `audit.yml` triggers on Cargo.toml/Cargo.lock changes | .github/workflows/audit.yml (paths block) |
| `.githooks/pre-commit` already runs `cargo fmt --all --check` when a staged file is `.rs` (if `make hooks` was run) | .githooks/pre-commit |
| Toolchain is `stable` with rustfmt and clippy; a change means a different compiler and new lints | rust-toolchain.toml |
| `vendor/minifb` is a path patch of a dependency of the root workspace | Cargo.toml `[patch.crates-io]` |
| Makefile `smoke` builds test-core and runs scripts/smoke.sh; `make ci` = lint + test + smoke | Makefile (`smoke`, `ci`) |

Not verified in this analysis: (a) whether `cargo clippy` in `src-tauri` fails when `ui/dist` does not exist (tauri-build normally checks `frontendDist`; I did not run it); (b) wall-clock cost of each command on this machine; (c) CI behaviour, because CI is off.

## 3. Decision table: changed path to required checks

"Rust checks" = `cargo fmt --all --check` + `cargo clippy --all-targets -- -D warnings` + `cargo test --workspace` at the root. "Tauri checks" = the same three with `--manifest-path src-tauri/Cargo.toml`. Several rows can apply to one change: take the union.

| Changed path (anything else not listed: use row 15, "unsure") | Required checks | Why (evidence) |
|---|---|---|
| 1. Only `docs/**`, `docs/01-business-analysis/spec/**`, `*.md` at the root, `docs/work/**` (backlog, reports, templates, decisions, ADRs), `AGENT.md`, `CLAUDE.md`, `.claude/agents/**`, `LICENSE`, `CHANGELOG.md` | None. Re-read the diff; check the links/front matter of what was edited | No Rust or JS test reads these paths (grep, section 2) |
| 2. `crates/**/*.rs` (any crate) | Rust checks, whole workspace. Narrowing allowed only for a leaf crate (`runner` or `test-core`): `cargo fmt --all --check`, `cargo clippy -p <crate> --all-targets -- -D warnings`, `cargo test -p <crate>`. Plus Tauri checks if the changed crate is one of core, library, controls, settings, play, procon, or if a pub item changed | Almost every crate has dependents (section 2); src-tauri is a separate workspace that consumes six of them |
| 3. `src-tauri/src/**/*.rs`, `src-tauri/build.rs`, `src-tauri/capabilities/**`, `src-tauri/tauri*.conf.json` | Tauri checks only; Rust checks are not needed (nothing in the root workspace depends on src-tauri). `tauri.bundle.conf.json` only affects `make app-build`: say "bundle not built" | src-tauri/Cargo.toml:9-11 |
| 4. `crates/core/data/systems.json` | `cargo test --workspace`. fmt and clippy not needed (JSON is not formatted or linted by them). Tauri tests too (src-tauri uses core) | Embedded at registry.rs:172 |
| 5. `crates/library/data/pc_games.json`, `game_fixes.json` | `cargo test -p vuretro-library` is the minimum (its tests validate the files, pc_recipes.rs:435, game_fixes.rs:163); `cargo test --workspace` when unsure. No fmt/clippy | Embedded at pc_recipes.rs:200, game_fixes.rs:34; `.expect()` panics at runtime if invalid |
| 6. `src-tauri/icons/128x128@2x.png` | `cargo check --workspace` and `cargo check` in src-tauri (the file must exist and decode; `main.rs:240` decodes it at run time, so also the src-tauri tests) | include_bytes at the three places in section 2 |
| 7. `Cargo.toml` or `Cargo.lock` (root or `crates/*`), `rust-toolchain.toml`, `vendor/**` | Full: Rust checks + Tauri checks (+ smoke). `src-tauri/Cargo.lock` change: Tauri checks, and Rust checks if a `crates/` path dep or a shared version changed. The `architecture.rs` test must be in the run | architecture.rs:7-12; the two Cargo.lock files are independent; toolchain change alters rustc/clippy |
| 8. `src-tauri/Cargo.toml` / `src-tauri/Cargo.lock` | Tauri checks; add Rust checks when `crates/` is touched too (see row 7) | separate workspace |
| 9. `ui/src/**`, `ui/index.html`, `vite.config.js`, `svelte.config.js`, `package.json`, `package-lock.json` | `npm test` and `npm run build`. No cargo, with one exception: `cargo check --manifest-path src-tauri/Cargo.toml` is needed only if the change is meant to be embedded in a build the Tester will run as the app (the embed reads `ui/dist`, which is rebuilt by `npm run build`, not by cargo). A change to `package.json` "test" must be checked by running `npm test` | package.json; tauri.conf.json:8,11; .gitignore:18 |
| 10. A change a person sees on screen | Row 9 plus `node scripts/ui-shots.mjs` after `npm run build`, as process.md already requires (Design gate) | process.md:65 |
| 11. `scripts/*.mjs` or `scripts/ui-shots*` | `npm test` (scripts/ui-shots.test.mjs is in the list) | package.json "test" |
| 12. `scripts/smoke.sh`, `scripts/*.sh`, `Makefile`, `cores/*.sh` | `make smoke` for smoke.sh or the Makefile `smoke`/`ci` targets (builds test-core, needs the runner); other shell scripts: `bash -n` and run the script if it is safe and offline; say what was not run | Makefile `smoke`; ci.yml:39 |
| 13. `.github/workflows/**` | Cannot be run locally. Read the diff, check the YAML parses, and report "workflow not run (CI is off)". A change to `ci.yml` commands: also run those commands locally. `audit.yml` is triggered by row 7 paths | ci.yml; the user's CI-off note |
| 14. `.githooks/**` | Run the hook once on a staged `.rs` change and on a staged non-`.rs` change | .githooks/pre-commit |
| 15. Unsure, a path not in this table, a mix you cannot classify, a change that moves or renames files, or a generated file | Run everything: Rust checks + Tauri checks + `npm test` + `npm run build` (+ smoke) | Safe default |

Notes on the table.
- `cargo fmt --check` is cheap and `.githooks/pre-commit` already enforces it on `.rs` commits, so it is always run with any `.rs` change. It is not skipped for the sake of time.
- Clippy and tests are the expensive part; they are what rows 1, 4, 9 save.
- Finding (a gap, not part of this request): CI never runs clippy or tests for src-tauri (ci.yml:65 is `cargo check`), and AGENT.md:31 asks for them. The table keeps the AGENT.md intent (Tauri checks for src-tauri-relevant changes). I list this as a possible backlog item, for the user to prioritise, not as a change.

## 4. Who decides, and what the reports must say

- Engineer: runs the checks of the table for its change before the handoff (process.md:38 gate), names them in the handoff report.
- Tester (at verification): decides the checks by the table from `git diff --name-only`, may only widen it, never narrow it below the table; the test report lists, per check, "run: result" or "skipped: reason (table row N)". A check skipped without a row or a reason makes the report incomplete (the PM returns it).
- PM (at push): confirms that the checks named in the Tester's PASS cover the table for the files that are actually in the push (including the merge result: after a merge, the changed paths are those of the merged diff against the previous `main`). If the push contains paths the report did not cover, the PM runs the missing checks, or runs the full set. The PM may widen, and may narrow only through the table.
- Safe default: when unsure, run everything (row 15). Nothing is pushed unverified; "skipped" is always said, never silent.
- Level 2 merges: process.md:40 says the PM runs "the full suite on the merged result". Kept as is: a feature merge is a Rust/UI change, so the table gives the full set anyway; for a merge whose diff is docs only, rows 1 applies.

## 5. Proposed replacement text (NOT applied)

### 5.1 AGENT.md, replaces line 31 (the "Before any push" bullet)

```
- Before any push, run the checks that the changed paths require (decision table: `docs/06-governance/process.md`, "Which checks to run"). Docs, specs, templates and agent files only: no cargo, no npm. Rust code or data in `crates/`: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (and the same with `--manifest-path src-tauri/Cargo.toml` when src-tauri or a crate it uses changed). UI only: `npm test` and `npm run build`. Cargo.toml/Cargo.lock/toolchain: everything. When unsure, run everything. The Tester names every check run or skipped (with the table row) in the test report; the PM checks that this covers the pushed files; nothing is pushed on checks that were not run. On macOS with a broken Command Line Tools, set `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"` (the Makefile does).
```

### 5.2 docs/06-governance/process.md

(a) Replace line 103 ("Before any push: ...") with:

```
Before any push: the checks of the table "Which checks to run" below, for the files in the push; when unsure, everything.
```

(b) Add a new section after "Quality gates (checklist)" (before "Cadence"):

```
## Which checks to run (decision table)
"Rust checks" = `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` at the root. "Tauri checks" = the same with `--manifest-path src-tauri/Cargo.toml` (a separate workspace; the root commands do not cover it). Take the union of all rows that match the changed files (`git diff --name-only`).

| Changed path | Required checks |
|---|---|
| `docs/**`, `docs/01-business-analysis/spec/**`, `*.md`, `docs/work/**`, `AGENT.md`, `CLAUDE.md`, `.claude/agents/**`, `LICENSE` | none (re-read the diff) |
| `crates/**/*.rs` | Rust checks (whole workspace); only a leaf crate (`runner`, `test-core`) may use `-p <crate>` for clippy and test, fmt stays whole; plus Tauri checks when core, library, controls, settings, play or procon changed |
| `src-tauri/src/**`, `src-tauri/build.rs`, `src-tauri/capabilities/**`, `src-tauri/tauri*.conf.json` | Tauri checks only |
| `crates/core/data/*.json` | `cargo test --workspace` (+ Tauri tests); no fmt or clippy |
| `crates/library/data/*.json` | `cargo test -p vuretro-library` at least; `--workspace` when unsure; no fmt or clippy |
| `src-tauri/icons/128x128@2x.png` | `cargo check` in the root and in src-tauri, and the src-tauri tests |
| `Cargo.toml`, `Cargo.lock`, `crates/*/Cargo.toml`, `rust-toolchain.toml`, `vendor/**` | everything: Rust checks, Tauri checks, smoke |
| `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` | Tauri checks (+ Rust checks if `crates/` also changed) |
| `ui/src/**`, `ui/index.html`, `vite.config.js`, `svelte.config.js`, `package*.json` | `npm test`, `npm run build`; no cargo (`ui/dist` is git-ignored and only embedded when the app is built) |
| a change a person sees | the UI row plus `node scripts/ui-shots.mjs` (Design gate) |
| `scripts/*.mjs` | `npm test` |
| `scripts/*.sh`, `Makefile`, `cores/*.sh` | `make smoke` when smoke or the Makefile changed; otherwise `bash -n` and a safe offline run; say what was not run |
| `.github/workflows/**` | cannot run locally: read the diff, check the YAML, report "workflow not run"; run locally any command of ci.yml that changed |
| `.githooks/**` | run the hook on a staged `.rs` and on a staged non-`.rs` change |
| anything else, a rename or move, a generated file, or you are unsure | everything: Rust checks, Tauri checks, `npm test`, `npm run build` |

Who decides: the Engineer runs the rows that match before the handoff and names them. The Tester takes the rows from the diff, may widen but never narrow them, and the test report lists each check as "run: result" or "skipped: reason (row)"; a skip without a reason returns the report. The PM, at the push, compares the checks named in the PASS with the rows for the files actually pushed (for a merge: the merged diff against the previous `main`) and runs what is missing. Nothing is pushed on a check that was not run; a skip is always stated in the report to the user.
```

(c) process.md:38 (Engineer gate) and :40 (PM gate) keep their wording; "Tests green locally, fmt/clippy clean" is read as "the checks of the table". Optional one-word edit: replace "fmt/clippy clean" with "the checks of the table green". This is a wording alignment, not a new rule.

### 5.3 Parts that go beyond what the user asked (flagged)

1. `.claude/agents/tester.md:10` says the Tester runs fmt, clippy, `cargo test --workspace`, in src-tauri, ui tests. It would conflict with the new rule, so it should be changed to "run the checks the decision table requires for the diff and name every check run or skipped". This edits a role definition, which the user did not explicitly name; I propose it but will not apply it without approval.
2. The report requirement ("run/skipped with row") adds a field to `docs/05-quality/templates/test-report.md` (which has a "skipped" figure at line 14 but no per-check list). Optional.
3. The src-tauri gap (CI runs only `cargo check` there, ci.yml:65): not part of the request; to be logged as a backlog item if the user wants it.
4. The leaf-crate narrowing (`-p runner`/`test-core`) and the JSON-only "no fmt/clippy" rows are my judgement of risk, not something the user stated; the user may prefer "whole workspace tests for any crates/ change" as the stricter default (delete the narrowing in rows 2 and 5).
5. Rows 1 to 15 are a new mandatory process table, and changing an AGENT.md hard rule needs the user's approval; the user asked for this change, but the exact table is mine.

## 6. What I did not do
- Did not edit AGENT.md or process.md, did not commit, did not touch `.claude/worktrees/process-v2`.
- Did not run any cargo or npm command (analysis from files only), so the "narrowing is safe" claims rest on the dependency data in section 2, not on timing or on a failing-then-passing experiment.
