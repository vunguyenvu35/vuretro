# Contributing to vuretro

Thank you for helping. This page is for a person who has never seen the project. It says how to set up, how the work is organised, and what "done" means here. It only links to the detailed rules; it does not copy them.

vuretro is a cross-platform retro gaming app (Rust workspace + Tauri + Svelte). It plays consoles through libretro cores and runs Windows games through Wine on macOS. The main development platform is macOS; CI is built for macOS, Ubuntu and Windows (the stakeholder has switched GitHub CI off for now, so checks are run locally).

## 1. Set up

Sources: [DEVELOPMENT](docs/08-implementation/DEVELOPMENT.md), the [Makefile](Makefile), `scripts/setup.sh`.

| OS | You need |
|---|---|
| macOS (primary) | Stable Rust (`rustup`), Xcode Command Line Tools, Node |
| Windows | Stable Rust (MSVC), Git Bash or MSYS2 to run `make` |
| Linux | Stable Rust and `sudo apt install libasound2-dev libudev-dev libx11-dev libxkbcommon-dev` |

```bash
git clone git@github.com:vunguyenvu35/vuretro.git && cd vuretro
make setup     # installs what is missing (Rust; checks Node and Xcode CLT) and turns on the git hooks
make dev       # opens the app; the first run compiles the Tauri shell (a few minutes)
make           # lists every command
```

The git hook (`.githooks/pre-commit`) stops a commit whose Rust code is not formatted. Skip it once with `git commit --no-verify` only if you must.

**Useful targets** (all from the Makefile): `make test` (unit tests), `make fmt`, `make lint` (fmt check + clippy, same as CI), `make check` (lint + test), `make smoke` (runner with the fake core, no ROM needed), `make demo` (runner alone), `make cores` (download the libretro cores), `make scan ROMS=<folder>`, `make check-bios DIR=<folder>`, `make app-build` (installable bundle).

**macOS note (CXXFLAGS).** On some installs of the Command Line Tools `c++` cannot find its headers and the build of `unrar_sys` stops at "'new' file not found". The Makefile already sets this for you. If you run `cargo` yourself, set it in your shell first:

```bash
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
```

## 2. How the project is organised

- `crates/` Rust crates (core, library, runner, settings, controls, play), `src-tauri/` the desktop shell (a separate Cargo workspace), `ui/` the Svelte UI, `scripts/` helper scripts.
- `crates/library/data/*.json` data files (recipes of PC games, known fixes per game).
- `docs/` is numbered by the life of the work; start from [docs/README.md](docs/README.md).
- Read next: [ARCHITECTURE](docs/02-architecture/ARCHITECTURE.md) (how the parts fit), [GLOSSARY](docs/01-business-analysis/GLOSSARY.md) (the project's words), [DATA-DICTIONARY](docs/02-architecture/DATA-DICTIONARY.md) (files the app stores), [USAGE](docs/09-user-guide/USAGE.md) (what the app does), [TROUBLESHOOTING](docs/09-user-guide/TROUBLESHOOTING.md).

## 3. How the work is done (the short version)

The project is built by a team in which each member has one role (analyst, architect, designer, engineer, tester, project manager). If you contribute from outside, you do not need to take a role, but your change is looked at the same way. The full rules are in [process.md](docs/06-governance/process.md) and [AGENT.md](AGENT.md).

1. **Spec first.** A change of behaviour starts from a written requirement with an ID in [docs/01-business-analysis/spec/](docs/01-business-analysis/spec/) and the [backlog](docs/04-wbs/backlog.md). New ideas go to the backlog as "New"; the owner sets the priority. Open an issue or describe the change before a big patch.
2. **Tests next.** Write the failing tests, commit them, then write the code. Never change an expected value in a test to make it pass.
3. **Then code.** Small, in scope. A defect you find outside your change is logged in the backlog, not fixed silently.
4. **Checked by someone else.** The author does not declare the work done; a second person (the Tester role) does.
5. **Decisions that are not yours.** A new dependency, a changed stored format or public API, or an architecture change needs a decision by the owner on the architect's proposal (an ADR in [docs/02-architecture/adr/](docs/02-architecture/adr/)). Ask before you do it.

## 4. Branches and commits

- Work on a branch, not on `main`. Never rewrite history that was shared or merged, and never force-push.
- A commit message says what changed **for the user**, in one sentence, in English. Examples from the log: "DOC-16.2: the charter is approved by the stakeholder, with the five scope questions decided as the PM recommended"; "CD-022 decided: MIT everywhere, so the app's declared licence is now MIT, with a licence-note item for the rar feature added". Start with the backlog item ID when there is one (`UI-PCART`, `DOC-16.6`).
- Code, comments, identifiers and docs are in English.

## 5. Run the checks that cover your change

Run only what covers the files you changed; the full suite runs only when the owner asks for it ("test all"). The authoritative table is "Which checks to run" in [process.md](docs/06-governance/process.md). In short:

| You changed | Run |
|---|---|
| Docs, `*.md`, `LICENSE` only | nothing; re-read the diff |
| Rust in `crates/X` | `cargo fmt --all --check`, `cargo clippy -p vuretro-X --all-targets -- -D warnings`, `cargo test -p vuretro-X`, plus clippy and tests of crates that depend on it; for core, library, controls, settings or play also `cargo check` in `src-tauri` |
| `src-tauri/src/**` | the same commands with `--manifest-path src-tauri/Cargo.toml` |
| `ui/src/**` | `node --test <the test files of the touched components>` and `npm run build` |
| `scripts/*.sh`, `Makefile` | `make smoke` (or `bash -n` for a script) |

Say in your pull request or report which checks you ran (with the result) and which you skipped and why. Never claim a check you did not run. If you are unsure, widen to the crate and its dependents and say what was not run. Use the `CXXFLAGS` line above for any `cargo` command on macOS.

A change that a person sees on screen also needs a screen spec and a mockup in `docs/03-design/<ITEM>/` before the code, and screenshots of the real page (`npm run build`, then `node scripts/ui-shots.mjs --item <ITEM>`).

## 6. Definition of done

From [process.md](docs/06-governance/process.md) (Definition of Done): the spec is updated; tests are green; the change is checked by another person; no licence or non-negotiable rule is broken; the guide, `UI.md`, ARCHITECTURE and CHANGELOG are updated when the user sees the change; **and (rule PRO-33) the affected document of the standard set is updated with the item** (SRS, architecture/SAD, data dictionary, interface spec, test plan, traceability matrix, glossary), or the item says why none is affected. The reviewer checks that document too.

## 7. Rules you must not break

- **No ROMs, no BIOS files, no Apple Game Porting Toolkit** in the repository or in a release. Users import their own. Test data must be synthetic.
- **No secrets** (API keys, passwords, tokens) in the repository, in a commit, in an issue or in a prompt to an agent.
- **Licence.** vuretro is [MIT](LICENSE) (decision CD-022). Do not copy code from a project whose licence is incompatible. Record the source of anything you put in `vendor/`. Where the owner has named a reference source as restricted, only the analyst reads it (see AGENT.md, "Non-negotiable").
- **Users should not have to configure anything by hand.** Detect the machine and the game and set up automatically; a manual choice is only an override.
- Security problems: see [SECURITY.md](SECURITY.md); do not open a public issue.
