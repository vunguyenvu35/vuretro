---
id: ADR-006
status: accepted-partial
date: 2026-12-15
author-role: ta
sources: docs/03-design/BASE-RETRY/tech-design.md (section 6); CD-024 (A1); formulae.brew.sh, api.anaconda.org and cabextract.org.uk metadata and tarballs read 2026-12-15 (nothing run)
links: docs/03-design/BASE-RETRY/tech-design.md, ADR-005, THIRD-PARTY-NOTICES.md, docs/04-wbs/backlog.md (BASE-CABEXTRACT)
---
Role: ta

# ADR-006: cabextract is a pinned, checksum-verified universal macOS executable fetched into the app's tools folder, built and published by the project
- Status: Accepted for the source choice only (option A, vuvn, 2026-12-15). OPEN CONDITIONS before merge: see "Open conditions" below. The binary build and the release publication are NOT authorised.
- Date: 2026-12-15   Proposed by (role): ta   Decided by: the user (source choice, 2026-12-15)   Links: tech-design BASE-RETRY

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

## Open conditions (visible, not decided)
1. Licence reading: GPL-2.0-or-later in the source headers versus the GPLv3 `COPYING` text; the stakeholder must confirm the reading before merge. Until then the strictest reading applies (satisfy both).
2. Source offer wording (what the release and the notices say about where the source is, and for how long) awaits the stakeholder's confirmation before merge.
3. NOT authorised yet: running configure/make from the downloaded tarball (ask first), and uploading or publishing a release asset (a stakeholder action, asked separately when the binary is ready).
4. Pin: tarball 1.12, 494,099 bytes, SHA-256 `8f39ad5f9c076b9c62c67dea4f8649e75dcc16899a2d8122ca32ba68262cb713` (TA, read-only; upstream has no signature). The pin of the built binary is set only after the build.

## Consequences (good, bad, follow-up work, remaining risks)
Good: no manual setup, one version for everyone. Bad: a build step to remember at each version. Follow-up: the build script and release, the `THIRD-PARTY-NOTICES.md` row, ARCHITECTURE list of pinned items (line 182), real pin constants. Risks: the licence version reading (headers say 2 or later, `COPYING` is 3, packagers say 3 or later); the binary is not yet built, so both CPUs and the "no Gatekeeper prompt" are unproved.

## Validation (spike, test, measurement) and results if run
Environment: this Mac (arm64), network read only, 2026-12-15.
| Item | Result |
|---|---|
| Upstream current version | 1.12; tarball 494,099 bytes, SHA-256 `8f39ad5f...cb713` |
| Homebrew 1.12 bottles | arm64 only (tahoe, sequoia, golden_gate) and Linux |
| conda-forge 1.12 files | osx-64 and linux-64 only |
| Build, run, signature, both CPUs | not done |
Conclusion: only a project-built binary (A) covers both Macs with one stable URL. Remaining work: build and test the universal binary on both CPUs.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
Package listings can change after today. No binary was downloaded or run. The licence reading is mine, not legal advice. Whether the repository's release assets are publicly downloadable is not known.

## Conditions for revisiting
An upstream release with signed macOS binaries; Homebrew or conda-forge covering both CPUs with permanent URLs; a licence finding that stops the project from distributing the binary.
