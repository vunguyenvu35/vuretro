---
id: ADR-006
status: accepted
date: 2026-12-15
author-role: ta
sources: docs/03-design/BASE-RETRY/tech-design.md (section 6); CD-024 (A1); formulae.brew.sh, api.anaconda.org and cabextract.org.uk metadata and tarballs read 2026-12-15 (nothing run)
links: docs/03-design/BASE-RETRY/tech-design.md, ADR-005, THIRD-PARTY-NOTICES.md, docs/04-wbs/backlog.md (BASE-CABEXTRACT)
---
Role: ta

# ADR-006: cabextract is a pinned, checksum-verified universal macOS executable fetched into the app's tools folder, built and published by the project
- Status: Accepted in full (option A, vuvn, 2026-12-15; licence reading, source-offer wording and README note decided 2026-12-15, CD-024 section 9). The binary is built and published; the code that uses it is merged (fb41290, Tester PASS r2, 2026-12-15); not yet tried on a real Mac (first launch fetch, Gatekeeper/quarantine check, both CPU slices).
- Date: 2026-12-15   Proposed by (role): ta   Decided by: the user (2026-12-15)   Links: tech-design BASE-RETRY

## Context (problem, forces, constraints)
Winetricks needs `cabextract` for `corefonts` and `vcrun2015`; the Mac has none (CD-024). The user decided that the app fetches a pinned, checksummed binary, with nothing installed by hand and nothing system-wide. Upstream ships source only. The licence is GPL (see the tech design, 6.3).

## Options (each: pros, cons, cost)
| Option | Pros | Cons | Cost and duty |
|---|---|---|---|
| A. The project builds one universal binary from the pinned upstream tarball and publishes it, with the source and licence, as an asset of its own release (recommended) | Both CPUs; a URL we control; GPL source offer in the same place; no archive to unpack | A build and an upload per version; the repository must be public (not checked) | One-off, low; the project is the distributor |
| B. Homebrew bottle from `ghcr.io` | No build | No Intel bottle in the 1.12 list; one per macOS release; token handshake; may be withdrawn | Medium, fragile |
| C. conda-forge `.conda` from `conda.anaconda.org` | Third-party hosting | No arm64 file for 1.12 in the listing; needs a zip and zstd reader | Does not cover Apple silicon |
| D. Build on the user's Mac | No hosting | Needs a compiler: manual setup | Rejected by the rules |
Common to all: SHA-256 and size cap checked before use, also on the stored file; a mismatch is deleted and never run; the file lives in `native/wine/tools/bin` and is put first on PATH for the winetricks child only; the system cabextract, if any, is only a fallback that winetricks finds by itself.

## Decision (one sentence)
Option A. The stakeholder (vuvn) chose option A on 2026-12-15 ("huong A", Q-07): the project builds one universal binary from the pinned upstream tarball and publishes it, with the source and the licence text, as an asset of its own repository release; the strictest reading of the licence is applied (source offered, licence text given).

## Conditions (1 and 2 decided, 3 and 4 as recorded)
1. Licence reading: DECIDED 2026-12-15 (CD-024 section 9): the strictest reading is kept (source and licence texts provided; no choice between GPL v2-or-later and v3).
2. Source offer wording: DECIDED 2026-12-15: source = the attached tarball plus `build.sh`, asked through the repository's issues, standing for as long as the release exists. A one-sentence note is in the repository README.
3. Build and publication: DONE 2026-12-15 (see "Actual pins and release"). The BASE-RETRY code that fetches the binary is merged (fb41290, Tester PASS r2). Not yet verified: a real first-launch fetch, the Gatekeeper/quarantine check of the downloaded tool, both CPU slices.
4. Pin: tarball 1.12, 494,099 bytes, SHA-256 `8f39ad5f9c076b9c62c67dea4f8649e75dcc16899a2d8122ca32ba68262cb713` (upstream has no signature). Binary pin: see below.

## Actual pins and release (recorded 2026-12-15 from the Engineer's build record, not rebuilt by the TA)
| Item | Value |
|---|---|
| Release | `tools-cabextract-1.12`, https://github.com/vunguyenvu35/vuretro/releases/tag/tools-cabextract-1.12 (not an app update) |
| Binary `cabextract` (universal arm64 + x86_64, minos 11.0, ad-hoc signed) | 220,384 bytes, SHA-256 `6eae609f414527523dd9f151df9ae01e45013ee245eb4c78eee08af6fa94093c` |
| Source tarball | 494,099 bytes, SHA-256 `8f39ad5f9c076b9c62c67dea4f8649e75dcc16899a2d8122ca32ba68262cb713` |
| `COPYING` (GPLv3) | SHA-256 `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986` |
| `COPYING.LIB-LGPL-2.1.txt` (added: the tarball has no COPYING.LIB) | SHA-256 `20e50fe7aae3e56378ebf0417d9de904f55a0e61e4df315333e632a4d3555d95` |
| Build | Apple clang 21.0.0, macOS SDK 26.5, `SOURCE_DATE_EPOCH=1700000000`; two runs gave identical bytes; `make check` 13/13 on the arm64 slice; andale32.exe extracted with identical results from both slices (x86_64 under Rosetta); links only `libiconv` and `libSystem` |
Licence wording seen in the tarball: `COPYING` = GPLv3; `src/cabextract.c` = "version 2 or later"; `getopt`, `fnmatch`, `md5` = GPL v2 or later; `mspack/*.c` = LGPL 2.1. Notices row: THIRD-PARTY-NOTICES section 4.

## Consequences (good, bad, follow-up work, remaining risks)
Good: no manual setup, one version for everyone. Bad: a build step to remember at each version. Follow-up: the build script and release (done), the `THIRD-PARTY-NOTICES.md` row (done), ARCHITECTURE list of pinned items (done), real pin constants in code (with the BASE-RETRY code, not merged). Risks: the licence version reading (headers say 2 or later, `COPYING` is 3, packagers say 3 or later); both CPUs were tested by extraction (x86_64 under Rosetta, not on an Intel Mac); "no Gatekeeper prompt" for a file fetched by the app is unproved.

## Validation (spike, test, measurement) and results if run
Environment: this Mac (arm64), network read only, 2026-12-15.
| Item | Result |
|---|---|
| Upstream current version | 1.12; tarball 494,099 bytes, SHA-256 `8f39ad5f...cb713` |
| Homebrew 1.12 bottles | arm64 only (tahoe, sequoia, golden_gate) and Linux |
| conda-forge 1.12 files | osx-64 and linux-64 only |
| Build, run, signature, both CPUs | done later the same day by the Engineer, see "Actual pins and release" |
Conclusion: only a project-built binary (A) covers both Macs with one stable URL. Remaining work: build and test the universal binary on both CPUs.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
Package listings can change after today. The TA ran and downloaded no binary; the build facts above come from the Engineer's record and were not re-checked by the TA (release page contents and asset hashes not re-downloaded). The licence reading is mine, not legal advice. Whether the repository's release assets are publicly downloadable is not known.

## Conditions for revisiting
An upstream release with signed macOS binaries; Homebrew or conda-forge covering both CPUs with permanent URLs; a licence finding that stops the project from distributing the binary.
