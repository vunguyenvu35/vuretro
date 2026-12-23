---
id: ADR-009
status: accepted
date: 2026-12-23
author-role: ta
sources: docs/01-business-analysis/spec/steam.md (REQ-STEAM-02, -04 step 3, -24; Q-11, Q-17); docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md (E1 set-up: URL, size, SHA-256, earlier Valve Corp. signature check); ADR-006 (precedent: fetched third-party program, pinned); code read at e27da39: wine_installer.rs download_checked 716, saved_copy; engines.rs download_file; docs/02-architecture/ARCHITECTURE.md section 2 (hosts), INTERFACE-SPEC 6.2; build state checked on main at 82836a3 on 2026-12-23 (git log, the files named in the Status line; DOCREF-SAD-1), decision text unchanged
links: STEAM-1; docs/03-design/STEAM-1/tech-design.md section 3; ADR-006; ADR-008
---
Role: ta

# ADR-009: Valve's Steam installer is fetched from Valve's CDN on the person's Mac and run only if its SHA-256 is on a pinned list
- Status: Accepted (2026-12-21); built: slice 1 merged 8ceb5d5 (2026-12-22; `INSTALLER_URL`, `INSTALLER_MAX` = 8 MiB and `INSTALLER_PINS` with one value in `crates/library/src/adapters/steam/mod.rs`)
- Date: 2026-12-21   Proposed by (role): ta   Decided by: the stakeholder (vuvn), 2026-12-21, in his own words "theo khuyến nghị, duyệt hết ADR" (relayed by the PM), accepting option A (pinned SHA-256 list, in the spirit of C) as recommended   Links: tech-design STEAM-1 section 3.1 step 5

## Context (problem, forces, constraints)
The only Steam program vuretro may download is Valve's official installer, from Valve's server, on the person's machine (REQ-STEAM-02); it must be verified before it runs, and a failed verification gives a plain message and blocks nothing on retry (REQ-STEAM-04). Every other download of the app is pinned by SHA-256 (ARCHITECTURE section 7). Valve's URL is not versioned (`https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe`), so a pinned value breaks when Valve replaces the file. The file is a Windows PE with an Authenticode signature by Valve Corp.; macOS has no system API to verify Authenticode. In E1 (2026-12-21) the file was 2,380,800 bytes, SHA-256 `7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb`, the same file whose Valve Corp. signature the Domain expert had checked earlier. After installation, Steam updates itself from Valve with its own checks (not vuretro's concern, REQ-STEAM-22).

## Options (each: pros, cons, cost)
| Option | Pros | Cons | Cost and duty |
|---|---|---|---|
| **A. Pinned SHA-256 list in the code** (one or more accepted values, size cap 8 MiB, HTTPS to that one host; a saved copy in the offline set is used when its hash matches) (recommended) | the same rule as every other download; tiny code (reuses `download_checked`); no new crate; a changed file is never run | when Valve replaces the installer, setup is refused until a vuretro update adds the new value; someone in the project must verify the new file's signature off-line before pinning it | low code; a maintenance duty per Valve change (frequency unknown) |
| B. Verify the Authenticode signature in the app (PE certificate table, PKCS#7, image hash, chain to a pinned root, signer "Valve Corp.") | survives Valve's updates without an app release | several new crates (`cms`, `x509-cert`, an RSA/ECDSA verifier, or a PE/Authenticode crate), a root set to pin and renew, revocation and timestamp rules; easy to get subtly wrong; an ADR-level dependency change | about 3-5 days plus review; ongoing upkeep of roots |
| C. A then B: A now; B added only if Valve's changes prove frequent | cheapest now; the decision is made on evidence | the first Valve change after release blocks new setups until an update | A now, B later if needed |
| D. winetricks' `steam` verb (fetches the same URL with its own pin) | no code | the app's pinned winetricks (20240105) has an old pin that the current file will not match; it also applies settings we do not want (RULE-WINE-12) | rejected |

New external host for the SAD context and the allow-lists: `cdn.cloudflare.steamstatic.com` (download of `SteamSetup.exe` only, when the person uses "Set up Steam"). The Steam client then talks to Valve's servers itself; that traffic is Steam's, started by the person's own use of Steam, not by vuretro.

## Decision (one sentence)
Accepted: option A (in the spirit of C: B is reconsidered only if Valve's changes make A a burden), with the host above recorded in ARCHITECTURE section 2, INTERFACE-SPEC 6.2 and SECURITY-PRIVACY sections 5 and 8 (done 2026-12-21, marked "accepted, not built").

## Consequences (good, bad, follow-up work, remaining risks)
- Good: one verification rule across the app; nothing unverified ever runs; no new dependency.
- Bad: a Valve change blocks new Steam setups (existing setups are not affected: Steam updates itself) until a vuretro release carries the new value; the message must say that a vuretro update is needed (Designer's wording, `installerUnverified`).
- Follow-up: a short procedure in DEVELOPMENT.md (or a TA skill) to refresh the pin: download the file in an empty folder, verify its Authenticode signature off-line with a tool on a machine where that is possible, record size, hash and signer here under "Pins"; the pin constant lives in `adapters/steam/setup.rs`.
- Done on acceptance (TA, 2026-12-21): the host and the pin rule are in ARCHITECTURE section 2 and 7, INTERFACE-SPEC 6.2, SECURITY-PRIVACY sections 5 and 8, all marked "accepted, not built". Still to do: the pin-refresh procedure (Engineer or TA skill, with slice 1).
- Remaining risk: Valve may serve different bytes per region or CDN edge (not observed; one download only).

## Pins
| Date | Size | SHA-256 | Signer check |
|---|---|---|---|
| 2026-12-21 (E1) | 2,380,800 | `7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb` | Valve Corp., checked by the Domain expert before E1 (tool and chain details are in the DE's BBTAG diagnosis report, not re-checked by the TA) |

## Validation (spike, test, measurement) and results if run
Environment: the stakeholder's Mac, E1, 2026-12-21. Item → result: download from the URL above → 2,380,800 bytes, the hash above; installed with `/S` in a Windows 10 Sikarugir prefix → exit 0 at once, Steam then updated itself and showed its login form. Conclusion: the pinned file installs a working client on this Mac. Remaining work: unit tests (a wrong hash or an over-size body never reaches the run step); a real setup at R-1.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
The TA downloaded and ran nothing. How often Valve replaces `SteamSetup.exe` is not known. The signer check was done by the Domain expert, not by the TA. Manual check needed: at R-1, the setup downloads the file and the hash matches; if it does not, the pin procedure above runs before release.

## Conditions for revisiting
Valve replaces the installer more than about twice a year (then option B or C's second step); Valve publishes a versioned URL or a signed hash list; macOS gains a supported way to verify Authenticode.
