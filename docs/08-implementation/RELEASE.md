---
id: RELEASE
status: draft
date: 2026-12-15
author-role: pm
sources: [Makefile, src-tauri/tauri.conf.json, src-tauri/tauri.bundle.conf.json, .github/workflows/release.yml, .github/workflows/ci.yml, .github/workflows/audit.yml, scripts/prepare-sidecar.sh, CHANGELOG.md, docs/00-overview/PLAN.md, docs/06-governance/process.md, docs/08-implementation/DEVELOPMENT.md, "git tag"]
links: [DEVELOPMENT.md, ../../CHANGELOG.md, ../00-overview/PLAN.md, ../06-governance/process.md]
---

# Release process (DOC-16.11)

**Not checked by the Tester.** This is the PM's reading of the repository files named in each section, written 2026-12-15. No build, tag or publish was run to write it. Where a fact could not be read from a file it is in [Open questions for the stakeholder](#open-questions-for-the-stakeholder), not guessed.

**Who decides.** Version numbers, tags, packaging and publishing are the stakeholder's decision only (AGENT.md, "Stakeholders and decision rights"). The PM prepares the checklist and the notes; it does not tag or publish unasked.

**CI state.** GitHub CI is OFF by the stakeholder's standing instruction since 2026-12-07, until he asks for a build (AGENT.md; process.md step 5 and the branch rule). So today every check below runs locally, and a release build runs only when he asks for one.

## 1. What a release is, as it really works

| Part | What the files say | Source |
|---|---|---|
| Trigger | Pushing a git tag `v*` runs the Release workflow; it can also be started by hand (`workflow_dispatch`) | `.github/workflows/release.yml` |
| Build matrix | macOS (`universal-apple-darwin`), Windows (`x86_64-pc-windows-msvc`), Ubuntu 22.04 (`x86_64-unknown-linux-gnu`) | release.yml |
| Sidecar | `scripts/prepare-sidecar.sh <triple>` builds `vuretro-runner` in release mode and puts it where Tauri's `externalBin` expects it; for macOS it joins arm64 and x86_64 with `lipo` | `scripts/prepare-sidecar.sh`, `src-tauri/tauri.bundle.conf.json` |
| Bundle config | `tauri.conf.json` (`bundle.targets: "all"`) plus `tauri.bundle.conf.json` (sidecar, category Game, `createUpdaterArtifacts: true`) | both files |
| Output | A **draft** GitHub release named `vuretro <tag>` with the installers and `latest.json` (`uploadUpdaterJson: true`) | release.yml |
| Local build | `make app-build` builds one installable bundle for the host OS; without `TAURI_SIGNING_PRIVATE_KEY` it turns the updater artifacts off | `Makefile` |
| `make release` | Only `cargo build --workspace --release`; it is not a packaging step | `Makefile`, DEVELOPMENT.md |

## 2. Versioning scheme actually used

- Form `0.MINOR.PATCH` with tags `vX.Y.Z` (`git tag`: v0.1.0 to v0.1.7, all annotated). Every release so far raised the third number; there is no written rule for when to raise the second or to reach 1.0. See open question 1.
- The version lives in `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and the root `Cargo.toml` (`[workspace.package]`), plus the lockfiles (`Cargo.lock`, `src-tauri/Cargo.lock`, `package-lock.json`). The 0.1.7 release commit `e600948` changed exactly these files and `CHANGELOG.md` (`git show --stat`). DEVELOPMENT.md names only `package.json` and `tauri.conf.json`; it is out of date on this point (to be fixed by the Engineer or PM under DOC-16, not here).
- The release commit is titled `Release X.Y.Z: bump versions, changelog` (v0.1.6 and v0.1.7). The tag is placed on that commit (`v0.1.7` points at `e600948`).
- The updater only installs a version higher than the installed one (DEVELOPMENT.md, "Releasing").
- Today: `src-tauri/tauri.conf.json` and `Cargo.toml` say **0.1.7**; CHANGELOG has an "Unreleased" section on top of it.

## 3. Release checklist

Run in order. The stakeholder asks for the release first; nothing here starts by itself.

**A. Before the version bump**
1. The stakeholder names the version and the date (decision; the PM writes a decision request if he has not).
2. Backlog: no item "In progress" that belongs in this release; no open blocker or major defect against `main` (process.md, quality gates).
3. CHANGELOG "Unreleased" lists only what was merged with a Tester PASS; each line states what was and was not verified (AGENT.md, "Say honestly what was not verified").
4. PLAN.md milestone state matches reality (PLAN, "Done when": M1 needs "a clean machine of each OS installs a package, installs a core from the app, adds a ROM and plays", "CI builds the installers" and "an update from N to N+1 works"). None of these is recorded as verified yet; see section 5.

**B. Checks the Tester must have passed (scope per process.md "Which checks to run")**
A release is a state of `main`, not a diff, so the stakeholder's "test all" rule applies: the full suite runs only when he asks for it. For a release the PM asks him to confirm whether to run it. The full suite is defined in process.md as:
- `cargo test --workspace`, plus `cargo fmt --all --check` and `cargo clippy --all-targets -- -D warnings` (the commands of `ci.yml`; `make check`, `make ci` also run the smoke test);
- the `src-tauri` tests and clippy (`--manifest-path src-tauri/Cargo.toml`);
- the whole `npm test` and `npm run build`;
- `make smoke` (the runner with the test core; also a step of `ci.yml`);
- the audit of crate advisories (`audit.yml`, `cargo audit`) when a `Cargo.toml` or `Cargo.lock` changed since the last release.
The Tester's report names each check as run (result) or skipped (reason). Anything not run is stated in the release notes as not verified.

**C. Bump and tag (stakeholder-approved only)**
1. Raise the version in the files and lockfiles of section 2; turn "Unreleased" into a `## X.Y.Z` section using the template in section 6; commit `Release X.Y.Z: bump versions, changelog`; PM pushes to `main` after a PASS (AGENT.md).
2. `git tag vX.Y.Z && git push origin vX.Y.Z` (DEVELOPMENT.md). This starts the Release workflow, so it is done only on the stakeholder's word, and only when CI is switched on for the build.

**D. Packaging per OS (what release.yml builds; file names from CHANGELOG 0.1.4 to 0.1.7)**

| OS | Files | Status as the files record it |
|---|---|---|
| macOS (Apple Silicon and Intel) | `Vuretro_X.Y.Z_universal.dmg` | Built by release.yml; signed and notarised only if the secrets `APPLE_CERTIFICATE` and its companions exist, otherwise unsigned. All published notes up to 0.1.7 say "unsigned packages" |
| Windows | `Vuretro_X.Y.Z_x64-setup.exe`, `Vuretro_X.Y.Z_x64_en-US.msi` | Built by release.yml; no Windows signing step exists in the workflow (PLAN M1: "signing needs a certificate") |
| Linux | `Vuretro_X.Y.Z_amd64.AppImage`, `.deb`, `.rpm` | Built on Ubuntu 22.04 by release.yml; Flatpak: no manifest yet (PLAN M1) |

**E. Signing, notarisation, updater (as it really is)**
- Update packages are signed with the key in the secret `TAURI_SIGNING_PRIVATE_KEY` (no password); the public half is `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`. A copy of the private key is meant to be in a password manager (DEVELOPMENT.md); whether it is, and whether the secret is set in the GitHub repository, cannot be read from the repo (open questions 2 and 3).
- Updater feed: `https://github.com/vunguyenvu35/vuretro/releases/latest/download/latest.json` (`tauri.conf.json`). It exists only for a **published** release; while the release is a draft every installed copy answers "latest version" (DEVELOPMENT.md).
- macOS signing and notarisation: the steps exist in release.yml and run only when `APPLE_CERTIFICATE` is set; there is no record in the repo that it ever was (PLAN M1 item still open, CHANGELOG "unsigned").
- Whether an update from N to N+1 has ever been tried is not recorded (PLAN M1 acceptance).

**F. After the build**
1. Open the draft release; check the three OS file sets of section D are attached with `latest.json`.
2. Install one package per OS you can reach and open the app; report which OSes were not tried.
3. Paste the release notes (section 6) into the release body; the stakeholder publishes the draft (his decision; publishing is what switches the updater feed on).
4. PM records the release in the CHANGELOG, PLAN (milestone state) and the backlog, and reports to the stakeholder.

## 4. Rollback

What the files support, and what they do not.
- **Before publishing:** the release is a draft; delete the draft and, if the tag should go, delete it (`git push origin :refs/tags/vX.Y.Z` and `git tag -d vX.Y.Z`). Tags and `main` are never rewritten once handed over (AGENT.md), so deleting a tag that was only pushed to start a failed build is the stakeholder's call (open question 4).
- **After publishing:** the updater serves whatever `releases/latest` points to. Unpublishing or re-marking the previous release as latest changes what new checks get. A copy that already updated cannot be downgraded by the updater, which installs only a higher version (DEVELOPMENT.md). So the fix is a new, higher patch release made from `main` after a corrective change, never a rewrite of history.
- **Lost signing key:** no update can be signed and every installed copy must be replaced by hand (DEVELOPMENT.md).
- No rollback has ever been done or tried; this section is the PM's reading, not an exercised procedure.

## 5. Gaps against the plan (so nobody assumes more than is true)

From PLAN.md M1 and the `.github` files: real-game checks on three OSes, signing (macOS and Windows), Flatpak and the update test are open. CI is off, so the `ci.yml` and `audit.yml` runs on `main` are not happening; the checks in section 3B are local.

## 6. Release-notes template

Taken from the shape of the CHANGELOG sections 0.1.4 to 0.1.7.

```markdown
## X.Y.Z

<One or two sentences: what is new in this version for the user.> <State plainly if packages are unsigned or the release is early.>

| System | File |
|---|---|
| macOS (Apple Silicon and Intel) | `Vuretro_X.Y.Z_universal.dmg` |
| Windows | `Vuretro_X.Y.Z_x64-setup.exe` or `Vuretro_X.Y.Z_x64_en-US.msi` |
| Linux | `Vuretro_X.Y.Z_amd64.AppImage`, `.deb` or `.rpm` |

### New
- **Feature:** what the user can now do, in plain words. Say what was checked and what was not (for example "automated tests only, not tried on a real game").

### Fixes
- What was wrong for the user and how it behaves now.

### Not verified / known limits
- What was not run or not tried (OS, real game, signing).

Report problems with the text of `runner.log` from the Vuretro data folder.
```

## 7. Release history

Reconstructed from `git tag` (all eight are annotated tags; dates are the tag dates) and `CHANGELOG.md`. Read-only; nothing was run. Whether each tag produced a published GitHub release, and which file sets were attached, is not recorded in the repo (open question 5). The CHANGELOG sections are the notes of record; this table only summarises them.

| Version | Tag date | Notes (summary of CHANGELOG.md) |
|---|---|---|
| 0.1.0 and 0.1.1 | 2026-11-18 | First builds, tagged while the release workflow was set up. 0.1.1 is the first with a macOS package. PLAN M1 notes the v0.1.0 run built Windows and Linux packages; macOS failed for lack of per-architecture sidecars (fixed in `prepare-sidecar.sh`). |
| 0.1.2 | 2026-11-18 | A big step: 21 systems set up, in-app core installer, several cores per system, save slots, rewind, CRT scanlines, cheats, core options, DAT identification, collections, cover art, gamepad-driven UI, per-system and per-game settings. Early release: only SNES and GBA played, with test ROMs; packages unsigned. Not yet: 3D systems, Sega CD, DOS, auto-update, signed installers, Flatpak. |
| 0.1.3 | 2026-11-18 | Same features as 0.1.2; the app is named "Vuretro" in window title, menu, Dock and installer names. Unsigned. |
| 0.1.4 | 2026-11-18 | Backup and restore, CSV export, BIOS detection on import, better preview pictures, crash fix for the arcade core (MAME 2003-Plus), UI fixes. Unsigned. |
| 0.1.5 | 2026-11-19 | Arcade coin on Start, Neo Geo BIOS mode, core options for late-announcing cores, fast-forward and slow motion, resume where left off, full screen and whole-number scaling, LCD grid, gamepad shortcuts and vibration, ROM patches (IPS, UPS, BPS), library fixes. Unsigned. |
| 0.1.6 | 2026-11-19 | Smooth pixels (Scale2x), "Use the recommended look" per system, fix for Scale2x with whole-number scaling. Unsigned. |
| 0.1.7 | 2026-11-19 | Help, About and Support (Ko-fi) in the app, links limited to the project's own pages, issue forms for contributors. Unsigned. |
| Unreleased | not tagged | The PC (Windows) system through Wine and its renderers, native games, Disk space page, Home changes, install wizard with archives, known fixes. Not a release; version number and date are the stakeholder's decision. |

## Open questions for the stakeholder

1. Versioning: should the second number rise for a feature milestone (for example the PC (Windows) work now in "Unreleased"), and when is 1.0? Today only the patch number has moved.
2. Is the repository secret `TAURI_SIGNING_PRIVATE_KEY` set, and is a copy of `~/.tauri/vuretro.key` kept in a password manager? (Not readable from the repo.)
3. Do an Apple Developer account and certificate (signing and notarisation) and a Windows code-signing certificate exist, or are unsigned packages the plan for now? What is the plan for store or Flatpak publishing, if any?
4. May a tag pushed only to start a failed build be deleted, or is every tag kept forever?
5. Which tags have a published GitHub release, and with which files? (The repo has the tags and notes but not the release pages.)
6. When you ask for a release, do you want the full suite ("test all") as the gate, or the scoped checks of the merged diffs plus one installation test per OS?
7. When CI is switched on for a release, may the PM start the Release workflow by hand, or do you push the tag yourself?
