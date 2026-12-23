---
id: TA-REPORT-DOCREF-IFDD-1
status: final
date: 2026-12-23
author-role: ta
sources: src-tauri/src/main.rs, src-tauri/src/commands/*.rs, src-tauri/src/front.rs, crates/core/src/{ports,steam,steam_library,pcprofile,model,service}.rs, crates/library/src/adapters/{wine_installer,cabextract,engines,archive,gptk,game_fixes}.rs, crates/library/src/adapters/steam/, crates/library/data/steam_hidden.json, ui/src/lib/{api,mock}.js, ui/src/App.svelte, ui/src/lib/steam.svelte.js; git log at 82836a3
links: docs/04-wbs/backlog.md (DOCREF-IFDD-1), docs/02-architecture/reports/ta/2026-12-23-reference-ch4-architecture.md (4.13), docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md (A.2, A.3), docs/02-architecture/INTERFACE-SPEC.md, docs/02-architecture/DATA-DICTIONARY.md, docs/02-architecture/SECURITY-PRIVACY.md, docs/06-governance/PENDING-DECISIONS.md (P-15)
---
Role: ta

# DOCREF-IFDD-1: interface spec, data dictionary and security notes brought up to `main`

Level 1, docs only. All facts re-checked against the code at `82836a3` by reading and grep; no program, cargo or npm was run. One repo script was run: `node docs/assets/diagrams/interface-command-event-map.mjs` (regenerates figure 1 of INTERFACE-SPEC; no dependency outside the repo). Only facts and status changed; no decision or contract was changed.

## Change per finding

| Id | Result | What changed |
|---|---|---|
| D-01 (Steam "accepted, not built") | fixed for IS, DD, SP | IS 2.8 retitled as built, with files and merge commits; DD 1, 3, 10, 12.6 and SP 1, 2, 5, 6, 7, 8 say "as built". SAD, ADR README and ADR-008..011 belong to DOCREF-SAD-1 and were not touched |
| D-02 (command count) | fixed | IS: 115 commands (115 names in `generate_handler!`, `main.rs:135`), per file library 23, pc 22, config 20, launch 19, covers 10, cores 7, steam 6, backup 4, update 2, steam_play 1, steam_library 1; rows for `retry_pc_base` and `pc_base_status`; error mix 60 String / 47 infallible / 3 archive / 5 `SteamIssue`; 35 async / 80 plain; 21 events; 12 ports, 114 methods; figure 1 regenerated |
| D-03 (`pc-prepared` payload) | fixed | IS 2.4: `Prepared {baseStep: boolean}` (`launch.rs:11-17`) and when each of the four emitters sets it |
| D-07 (cabextract) | fixed for SP and IS | SP: cabextract row in section 8 (pin, size, path), section 5 network row, section 2.4 trust exception (a downloaded native program run on the host by winetricks), section 6 storage. IS 6.2 network row. The SAD half belongs to DOCREF-SAD-1 |
| D-11 (ADR-005/006 files) | fixed | DD 1 layout, 12.2 `winetricks.out` (format, caps, `0600`, redaction), 12.3 table of `ready` marks with `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>`, 12.4 `winetricks-cache` (`W_CACHE`) and `tools/bin/cabextract` |
| D-12 (Steam logs, `setup.rs`, `steam_hidden.json`) | fixed | DD 12.6 log table (`steam.log` rotated to `steam.log.1` when the app starts Steam and Steam is not running; caps 1 MiB and 256 KiB); `state.json` owner is `SetupRecord` plus `SteamAdapter` (`steam/mod.rs`), steps in `setup.rs`; `steam_hidden.json` described in section 17 as built |
| D-14 (SP ownership) | not decided (proposal below) | `author-role: engineer` and `Role: engineer` left as they are; the update is marked in SP as the TA's, facts only |
| D-18 (docs older than the merges; KEYFOCUS) | fixed for IS, DD, SP | IS new section 2.9 (`Activation`, `yield_to_wine`, `yield_to_wine_now`, callers) and interface I-11; dates and "facts as of" lines updated. The SAD half belongs to DOCREF-SAD-1 |
| D-19 (SP command files) | fixed | SP 4 lists 11 command files including `steam.rs`, `steam_play.rs`, `steam_library.rs` |
| X-01, X-02 | fixed for this item's three documents | as above |
| X-08 | ownership half: proposal below | |
| Q-A13 (open questions) | partly | DD Q-12 answered, Q-13 answered (with a limit), Q-15 half answered, Q-16 partly answered, Q-14 re-checked still open. SP Q1..Q9: none answered by the code (re-check note added). IS section 10 is "not verified", not questions: updated with what this pass did not re-read |
| C-12 (from DOCREF-ENGINE-FACTS-1, via the main session) | fixed | DD 12.5 `engine` row: null is the Wine of `locate_wine` (`VURETRO_WINE`, the fetched Wine Staging 11.21, `wine`/`wine64` on PATH, CrossOver), Sikarugir for a `dxmt` profile with no named engine (`engines.rs:145-151`), Sikarugir 10.0 always for Steam |

## Facts that differ from the chapter (Ch4 4.13) or from the documents' earlier text

1. `steam_status` and `steam_space` return `Result<_, String>` (join error only); IS 2.8 had them infallible.
2. `SteamHost` has 12 methods, not the 10 of tech-design STEAM-1 7.3 (`has_processes`, `signed_in` added). `GameProcess` has 5 (with `ran_for`), `NativeInstaller` 33.
3. The Steam installer URL, cap and pins are constants in `adapters/steam/mod.rs`, not in `setup.rs` (`setup.rs` only checks them).
4. `state.json` field `done` has a serde default (DD said required).
5. The Steam processes' standard output and error go to `steam.log` (`steam/real.rs:51-60`); SP said that output would be discarded if a name was seen. The discard fallback is not built; the Tester's slice 3 r9 run found no account name in the logs (one Mac).
6. Steam mock routes as built (`#steam=notSetUp|signedOut|ready|failed-<kind>|incomplete|stopped|working|engine40|nonmac`, `#steamgames`, `#steamplay=...`) differ from the list proposed in the tech design.
7. When the cabextract download fails and the Mac has its own `cabextract`, that one is used, not pinned (`cabextract.rs:105`). Worth a line in a later SP review (an open question for the stakeholder, not raised in the file because the task was facts only).
8. `cabextract.rs` header still says "ADR-006 (Proposed)"; ADR-006 is Accepted. A code comment: for the Engineer, low.
9. `native/templates/` (per-engine Windows template) is not in the DD layout; added to Q-16.
10. STEAM-TRAY-1 (`a662676`, own engine copy for Steam) was not on `main` at `82836a3`; nothing of it is described. `main` has moved since (`0a05bdf`, STEAM-TRAY-1; ADR-012 accepted under CD-038): after the PM's rebase, DD 12.6 (engine of the Steam setup) and SP 2.6 may need a follow-up line.

## Ownership of SECURITY-PRIVACY (for the PM to put to the stakeholder)

Facts: the file sits in `docs/02-architecture/` (the TA's folder in process.md "Who owns which file", which lists only ARCHITECTURE.md and `adr/` there by name); its front matter and first line say engineer; it was written under DOC-16.9 (owner: Engineer); its history (686ec39, 172f62a, 9c31635) shows the TA adding Steam parts but no hand-over; its approval waits for P-15.

| Option | Pros | Cons | Cost |
|---|---|---|---|
| A. TA takes it over: `author-role: ta`, first line `Role: ta`, row added to process.md's ownership table | one owner for SAD, IS, DD and SP, which already share the network table; the TA keeps it current after each ADR, as now in practice | the Engineer's first-person wording ("I searched") would need a light rewording; the legal wording still needs the stakeholder | small: front matter, one table row in process.md (PM), wording pass |
| B. Keep the Engineer as owner, move the file to `docs/08-implementation/` | folder matches the author | breaks links from SAD, IS, DD, README plans; the content is architecture-level (threat model, trust boundaries); the TA would still edit it at each ADR | link updates across docs |
| C. Keep as is, record the exception in process.md (Engineer owns, file stays in 02) | no change to the file | the mismatch the register flagged stays; two roles edit one file | one line |

Recommendation: **A**, done after P-15 or together with it, so the stakeholder approves one owner's text. The TA does not change the author line until the stakeholder decides.

## Checks

- Docs only: no cargo, no npm (CD-006). No Tester for docs (the stakeholder's standing note).
- Run: grep and file reads at `82836a3`; `node docs/assets/diagrams/interface-command-event-map.mjs` (wrote the SVG; it warned that the commands box text needs about 102 px of a 100 px box; the last text line sits inside the box, not checked by eye in a browser).

## Not verified

- Nothing was run: no command invoked, no event seen, no Steam or Wine started. Behaviour on a real Mac is only what the STEAM-1, BASE-RETRY and STEAM-KEYFOCUS-1 test reports say; not re-checked.
- IS rows, DD sections and SP evidence lines not touched by those merges were not re-read; older SP `file:line` references may have moved.
- The `ready` mark list (DD 12.3) is from reading the writers found by grep; a mark written elsewhere could be missing.
- Figure 2 of IS (launch flow) was not redrawn and does not show the yield or the payload.
- Windows and Linux behaviour of the new parts (all macOS-gated) was not examined beyond the `cfg` branches.
