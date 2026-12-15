---
id: SRS
status: draft
date: 2026-12-15
author-role: ba
sources: AGENT.md, docs/00-overview/CHARTER.md, docs/00-overview/PLAN.md, docs/02-architecture/ARCHITECTURE.md, docs/02-architecture/adr/ADR-001-date-added-field.md, docs/02-architecture/adr/ADR-002-native-games-on-home.md, docs/02-architecture/adr/ADR-003-torrent-engine.md, docs/02-architecture/adr/ADR-004-archive-job-and-staging.md, docs/06-governance/risks.md, docs/06-governance/decisions/CD-020.md, docs/01-business-analysis/spec/*.md
links: docs/README.md, docs/00-overview/CHARTER.md, docs/01-business-analysis/GLOSSARY.md, docs/04-wbs/backlog.md
---
# vuretro software requirements specification (SRS)

Tailored-light ISO/IEC/IEEE 29148 (CD-020 Q2). Status: draft; only the stakeholder approves it. DOC-16.3. This page is an index and a frame: it does not restate, renumber or invent functional requirements. Each functional requirement lives in its spec under [spec](./spec/wiz-archive.md) and keeps its id.

## 1. Purpose and scope
**Purpose.** One place that says what vuretro must do and how well, and where each requirement is written.
**Scope.** The product, its goals, what is in and out of scope and the stakeholders are in the approved [CHARTER](../00-overview/CHARTER.md) and are not repeated. In short: a cross-platform retro gaming app that plays consoles through libretro cores and runs Windows games through Wine on macOS; it ships no ROMs, BIOS or Apple Game Porting Toolkit.
**Audience.** The stakeholder, the PM, the Designer, the TA, the Engineer and the Tester.

## 2. Definitions
All terms are in the [GLOSSARY](./GLOSSARY.md). Used here: REQ = a functional requirement in a spec; RULE = a domain rule in a spec; NFR = a non-functional requirement in section 7 of this page; hypothesis = not confirmed (spec questions carry Q-NN ids).

## 3. Product perspective
vuretro is a desktop app (Tauri shell with a Svelte UI) that starts one runner process per game. The runner loads a libretro core or starts Wine. Sources: [CHARTER](../00-overview/CHARTER.md) section 9, [ARCHITECTURE](../02-architecture/ARCHITECTURE.md). The charter says the diagram is still to be checked against the code by the TA (DOC-16.5).

![The player uses the Tauri and Svelte UI. The UI calls the core use cases, which start one runner process per game and start Wine directly through spawn_native. The runner loads libretro cores. The core use cases and the runner both read and write the data directory. The UI optionally reaches the internet. A torrent download is planned and not built; it is drawn as a planned box.](../assets/diagrams/srs-product-perspective.svg)

*The core use cases start Wine (spawn_native), not the runner. Source: `docs/assets/diagrams/srs-product-perspective.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

## 4. User classes
Source: CHARTER section 10 (decided 2026-12-15); no other user study exists.
| Class | Description | Source |
|---|---|---|
| Owner-player | The stakeholder: plays consoles and Windows games, adds games and BIOS, decides scope. The first user. | CHARTER section 10, point 1 |
| Other retro fans and PC-on-Mac players | Possible later users who must be able to use the app without configuring anything. No evidence that such users exist (hypothesis, no question ID yet; see OQ-01). | CHARTER section 10, point 1 |
| Gamepad-only player | Someone who uses the whole UI with a gamepad. | PLAN M4 "Verified by"; spec ui-09-home |

## 5. Operating environment
- Platforms: macOS (development and primary), Ubuntu and Windows (CI targets). Source: AGENT.md.
- Windows games through Wine: macOS only; Windows plays them natively and Linux Wine is out of scope until added. Source: CHARTER section 10, point 2 (the PM's reading, accepted by the stakeholder).
- Wine on Apple Silicon needs Rosetta 2; D3DMetal is Apple chips only; DXMT needs macOS 14 or later. Source: [PC-INSTALL](../09-user-guide/PC-INSTALL.md), documentation, not re-checked by the domain expert (see OQ-06).
- Network is not needed to play. It is used for the core installer (HTTPS), opt-in cover art, and the optional torrent download (planned, not built). Source: CHARTER section 9.
- Verified so far: Wine on one machine only (R-02), CI is switched off (R-01); see [risks](../06-governance/risks.md).

## 6. Functional requirements (index)
Index of the REQ ids written in the specs, by capability area. One row per section of a spec (id range, one-line statement taken from the section heading); the full text, source and criterion of each id are in the spec. The ids are not changed here. Counts are of distinct REQ ids found in the files on 2026-12-15 by reading; no tool was run.

### 6.1 Windows games (Wine)
| Ids | Statement | Spec |
|---|---|---|
| REQ-WIZA-01 to 04 | The archive picker and the Requirements step of the PC wizard | [wiz-archive](./spec/wiz-archive.md) 4.1 |
| REQ-WIZA-10 to 19 | Look inside an archive first, unpack second, decide third | [wiz-archive](./spec/wiz-archive.md) 4.2 |
| REQ-WIZA-20 to 24 | Honest wording and progress during unpacking | [wiz-archive](./spec/wiz-archive.md) 4.5 |
| REQ-WIZA-30 to 35 | Free-space check before unpacking | [wiz-archive](./spec/wiz-archive.md) 4.3 |
| REQ-WIZA-40 to 46 | Staging, cancel and cleanup | [wiz-archive](./spec/wiz-archive.md) 4.4 |
| REQ-WIZA-50 to 59 | Formats, nested archives, protected and split archives | [wiz-archive](./spec/wiz-archive.md) 4.6 |
| REQ-WIZA-60 to 62 | Documentation of the archive feature | [wiz-archive](./spec/wiz-archive.md) 4.7 |
| REQ-WIZA-70 to 72 | The "game is there already" (copy) branch: its own message and an early check | [wiz-archive](./spec/wiz-archive.md) 4.8 |
| REQ-RM-01 to 04, 08 | Removing a Windows game deletes its `native/pc/<id>` folder, only that folder | [pc-game-removal](./spec/pc-game-removal.md) A |
| REQ-RM-05 to 07 | Remove asks first and says the saves inside the game's Windows are lost | [pc-game-removal](./spec/pc-game-removal.md) B |
| REQ-LO-01 to 09 | Folders left behind are found and handled | [pc-game-removal](./spec/pc-game-removal.md) C |
| REQ-WIN-01 to 12 | The window of a Windows game: centred, with a title bar and three buttons (REQ-WIN-12: data and docs) | [pc-game-window](./spec/pc-game-window.md) |
| REQ-PCART-01 to 04 | Which picture wins on a PC tile | [pc-tile-art](./spec/pc-tile-art.md) 4.1 |
| REQ-PCART-10 to 16 | Extracting the exe icon | [pc-tile-art](./spec/pc-tile-art.md) 4.2 |
| REQ-PCART-20 to 28 | When the icon is extracted, and the cache | [pc-tile-art](./spec/pc-tile-art.md) 4.3 |
| REQ-PCART-30 to 35 | Generated tile art | [pc-tile-art](./spec/pc-tile-art.md) 4.4 |
| REQ-PCART-40 to 44 | Look, accessibility and states of the tile | [pc-tile-art](./spec/pc-tile-art.md) 4.5 |
| REQ-PCART-50 to 52 | Performance and privacy of tile art | [pc-tile-art](./spec/pc-tile-art.md) 4.6 |

Domain rules (not REQ ids): RULE-WIZA-01 to 22 in wiz-archive, RULE-PCART-01 to 06 in pc-tile-art.

### 6.2 Downloading (torrent; planned, not built, no code exists)
| Ids | Statement | Spec |
|---|---|---|
| REQ-TOR-01 to 05 | Feature switch and visibility | [torrent-download](./spec/torrent-download.md) 4.1 |
| REQ-TOR-06 to 12 | Adding a download | [torrent-download](./spec/torrent-download.md) 4.2 |
| REQ-TOR-13 to 20 | Queue, progress, pause and resume | [torrent-download](./spec/torrent-download.md) 4.3 |
| REQ-TOR-21 to 25 | Free disk space, checked first | [torrent-download](./spec/torrent-download.md) 4.4 |
| REQ-TOR-26 to 29 | Where downloaded files live | [torrent-download](./spec/torrent-download.md) 4.5 |
| REQ-TOR-30 to 34 | Upload and network | [torrent-download](./spec/torrent-download.md) 4.6 |
| REQ-TOR-35 to 43, 75, 76 | Unpacking | [torrent-download](./spec/torrent-download.md) 4.7 |
| REQ-TOR-44 to 53 | Looking at the content and handing it over | [torrent-download](./spec/torrent-download.md) 4.8 |
| REQ-TOR-54, 60 to 65 | Warnings and notices | [torrent-download](./spec/torrent-download.md) 4.9 |
| REQ-TOR-66 to 68 | After the hand-over: keeping or deleting the download | [torrent-download](./spec/torrent-download.md) 4.10 |
| REQ-TOR-69 | Windows build | [torrent-download](./spec/torrent-download.md) 4.11 |
| REQ-TOR-70 to 74 | Cross-cutting | [torrent-download](./spec/torrent-download.md) 4.12 |

Domain rules (not REQ ids): RULE-WINE-T01 to T11 in torrent-download section 5.

### 6.3 Home screen and library
| Ids | Statement | Spec |
|---|---|---|
| REQ-UI40-01 to 04 | The system-filter control and its list | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.1 |
| REQ-UI40-05 to 11 | What the filter does | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.2 |
| REQ-UI40-12 to 13 | Memory and reset | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.3 |
| REQ-UI40-14 to 16 | When the data changes | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.4 |
| REQ-UI40-17 to 19 | Empty states | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.5 |
| REQ-UI40-20 to 25 | Placement, focus and input | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.6 |
| REQ-UI40-26 | Relation to the Library's sidebar filter | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.7 |
| REQ-UI40-27 to 29 | Non-regression, performance, tests | [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) 3.8 |

Specs that use their own id scheme, not `REQ-` (listed here so they are not lost; not renumbered, see OQ-02):
| Ids | Statement | Spec |
|---|---|---|
| UI-09-R<n> and related, 89 table rows | The console-style Home screen: entry and exit, shelf, focus, hero, Play, info, top bar, input, reduced motion, accessibility, licence | [ui-09-home](./spec/ui-09-home.md) section 3 |
| DRG1 to DRG29 (29 rows) | Dragging the Home shelf with the mouse | [ui-09-home-shelf-drag](./spec/ui-09-home-shelf-drag.md) section 3 |

### 6.4 Settings
| Ids | Statement | Spec |
|---|---|---|
| REQ-SET-01 to 06 | Settings structure (tabs) | [settings-layout](./spec/settings-layout.md) 3 |
| REQ-SET-07 to 12 | The "Applies to" scope bar, reset and the header | [settings-layout](./spec/settings-layout.md) 3 |
| REQ-SET-13 to 18 | Remembering the tab, and entry points | [settings-layout](./spec/settings-layout.md) 3 |
| REQ-SET-19 to 22 | Keyboard, gamepad, accessibility | [settings-layout](./spec/settings-layout.md) 3 |
| REQ-SET-23 to 24 | Documents and tests | [settings-layout](./spec/settings-layout.md) 3 |

### 6.5 Counts
| Spec | Distinct REQ ids |
|---|---|
| wiz-archive | 48 |
| pc-game-removal (RM 8, LO 9) | 17 |
| pc-game-window | 12 |
| pc-tile-art | 34 |
| torrent-download | 71 |
| ui-40-home-system-filter | 29 |
| settings-layout | 24 |
| Total REQ ids | 235 |
Rows with other id schemes: ui-09-home 89, ui-09-home-shelf-drag 29 (not counted as REQ).

### 6.6 Capabilities with no written spec
These parts of the product are described in [USAGE](../09-user-guide/USAGE.md), [PC-INSTALL](../09-user-guide/PC-INSTALL.md) and PLAN.md, but no spec with REQ ids exists in the spec folder: console play through cores, the core installer, BIOS check and import, save slots and rewind, controls and macros, cheats, library scan and DAT identification, cover art, backup and restore, recipes and game fixes, renderers. Not invented here; see OQ-03.

## 7. Non-functional requirements
No numeric target exists in the repository for any item below unless a number is quoted; where none exists the row says "no target set".

| ID | Requirement | Source | Verification |
|---|---|---|---|
| NFR-PERF-01 | A game runs in a separate runner process, and the UI reads runner events on its own thread so the runner never waits for the UI. | ARCHITECTURE (Overview, Runner reports) | Inspection of the code and one real run |
| NFR-PERF-02 | Audio uses a lock-free queue and bounded buffer latency. Latency number: no target set. | PLAN (Phase notes on audio) | Inspection; listening test; no number to check |
| NFR-PERF-03 | The Home screen, the system filter and tile art must not slow the UI. Numbers are left to the TA in the specs: no target set in this SRS. | ui-09-home 3.9; REQ-UI40-27 to 29; REQ-PCART-50 to 52 | Test and measurement as each spec says |
| NFR-PERF-04 | Frame rate of console games and of Wine games: no target set. (Memory note: a Wine game ran slowly in vuretro on one machine; not a requirement.) | none in the repo | Not verifiable until a target is set; OQ-04 |
| NFR-REL-01 | If a core crashes, only the running game is lost and the UI stays alive. | ARCHITECTURE (Overview) | Demonstration with a crashing core or the fake core |
| NFR-REL-02 | Battery saves are written every 30 seconds and on exit; the progress event comes every 30 s so a crash loses little. | PLAN (Save SRAM); ARCHITECTURE (Runner reports) | Test with the fake core; inspection |
| NFR-REL-03 | Unpacking and removal leave no half-state: staging folders carry a marker and a lock and are swept at the next start; a folder that cannot be deleted is reported. | ADR-004; REQ-WIZA-40 to 46; REQ-RM-03; REQ-LO-01 to 09 | Tests named in those specs |
| NFR-SEC-01 | No secrets in the repository or in agent instructions. | AGENT.md (Non-negotiable) | Inspection of commits and files |
| NFR-SEC-02 | Running a Windows installer runs unknown code: the person agrees once per computer; a game's access to the person's files (`Z:`, user folders) is off by default. Wine is not a sandbox and is not described as one. | PC-INSTALL (Safety); glossary entries Agreement, Host access | Inspection of the wizard and profile defaults; test |
| NFR-SEC-03 | Disc protection is only reported, never bypassed. | PC-INSTALL (Safety) | Inspection |
| NFR-SEC-04 | Downloaded cores come over HTTPS; the buildbot publishes no checksums, so integrity is checked only by archive and native-library checks. A stronger check: no target set. | PLAN (In-app core installer) | Inspection; OQ-05 |
| NFR-PRIV-01 | Network is optional for play. Cover art from online sources is opt-in (`fetch_art`). Tile art for PC games is made on the machine and sends nothing. | CHARTER section 9; USAGE (Cover); REQ-PCART-50 to 52 (privacy) | Inspection; network capture is not defined |
| NFR-PRIV-02 | Planned (not built): torrent download is to be hidden until switched on; upload is disabled (ADR-003 proposes the `disable-upload` feature; ADR-003 is "Proposed", not yet accepted). | REQ-TOR-01 to 05, 30 to 34; ADR-003; CD-012 | Test of the switch; inspection of the build |
| NFR-USE-01 | No manual configuration: detect the machine and the game and set up automatically; manual choices only as an override. | AGENT.md (Operating model); CHARTER section 1 | Demonstration on a clean machine: add a game and play with no setting changed (not yet run on a clean machine) |
| NFR-USE-02 | The whole UI can be used with a gamepad only. | PLAN M4 "Verified by"; ui-09-home | Demonstration with a gamepad |
| NFR-USE-03 | Reduced motion and accessibility rules for Home and Settings. | ui-09-home 3.9, 3.10; REQ-SET-19 to 22; REQ-PCART-40 to 44 | As each spec's criteria say |
| NFR-USE-04 | Plain, honest wording in messages (for example what is deleted, what unpacking does). | REQ-RM-05; REQ-WIZA-20 to 24 | Look at the screen |
| NFR-PORT-01 | Console play works on macOS, Ubuntu and Windows; the code builds on all three. | AGENT.md; CHARTER sections 3, 5 | CI on three platforms (currently off, R-01); local build on macOS only |
| NFR-PORT-02 | Windows games through Wine on macOS only; the Windows build never uses Wine. | CHARTER section 10 point 2; REQ-TOR-69; glossary (Wine) | Inspection; test on macOS |
| NFR-PORT-03 | The data directory depends on the operating system; paths in code are not hard-coded to one OS. | ARCHITECTURE (Data directory) | Test per platform; only macOS tried |
| NFR-LIC-01 | vuretro ships no ROMs, BIOS files or Apple's Game Porting Toolkit; the person imports their own. | AGENT.md (Non-negotiable); CHARTER section 4 | Inspection of packages and repository |
| NFR-LIC-02 | No code is copied from a project with an incompatible licence; restricted sources go through the clean-room rule; vendored sources are recorded in `vendor/`. | AGENT.md; CD-004 | Review of the clean-room log and `vendor/` |
| NFR-LIC-03 | The licence text of UnRAR is added to the notices (a separate item). Status: proposed in ADR-003, not confirmed. | ADR-003 | Inspection of the notices file |
| NFR-QA-01 | Every behaviour change has a spec, tests and a Tester PASS before merge. | AGENT.md (Hard rules); CHARTER section 6 | Review of the item's reports |

## 8. Constraints
- C-01: Rust workspace, Tauri and Svelte; hexagonal layers with ports. Source: AGENT.md, ARCHITECTURE.
- C-02: Windows games through Wine on macOS only (CHARTER section 10).
- C-03: Verification of Wine behaviour limited to one machine (R-02); GitHub CI off until the user asks (R-01).
- C-04: Work is item by item as Kanban; an item is worked only when Selected. Source: AGENT.md.
- C-05: Language: user talks Vietnamese; code, docs and commits in English. Source: AGENT.md.
- C-06: Scope and priority changes are decided by the stakeholder only. Source: AGENT.md.

## 9. Assumptions
- A-01: Most features are verified by tests with fakes; real-game checks are limited (PLAN, 2026-11-18; CHARTER section 5).
- A-02: The stakeholder is the first and for now the main user (CHARTER section 10). Hypothesis.
- A-03: The documents named in "sources" are current. Known conflicts: see OQ-07.
- A-04: M5 (RetroAchievements, hardware-render cores, netplay) is not a commitment; no M5 requirement is in this SRS (CHARTER section 10).

## 10. Open questions
| ID | Question | Source of the gap |
|---|---|---|
| OQ-01 | Are there other users than the stakeholder, and what do they need? Their class is a hypothesis. | CHARTER section 10 (no evidence) |
| OQ-02 | Should ui-09-home (UI-09-R<n>) and ui-09-home-shelf-drag (DRG<n>) get `REQ-` ids or stay as they are? The BA did not renumber. Decision for the PM and stakeholder. | Observation of the spec files |
| OQ-03 | Which of the capabilities in 6.6 get specs (with REQ ids) and in what order? A priority matter for the stakeholder. | Section 6.6 |
| OQ-04 | Does the stakeholder want performance targets (frame rate, start time, UI response)? None exist. | NFR-PERF-02 to 04; CHARTER section 10, point 5 (no numeric targets for now) |
| OQ-05 | Should the core installer verify integrity beyond HTTPS and archive checks? The buildbot gives no checksums. | NFR-SEC-04 |
| OQ-06 | Wine, macOS and game limits in section 5 come from the user guides and were not re-checked by the domain expert. Ask the domain expert through the PM. | GLOSSARY Q-09 |
| OQ-07 | Documentation conflicts carried over from the glossary: save-state slot count (GLOSSARY Q-06) and the default of "Insert a coin when Start is pressed" (GLOSSARY Q-07). They affect later requirements on save states and arcade play. | GLOSSARY |
| OQ-08 | ADR-003 (torrent engine) is "Proposed": NFR-PRIV-02 and NFR-LIC-03 depend on it. | ADR-003 |
| OQ-09 | PLAN.md says 20 systems; the registry has 32 (CHARTER section 3). Which number belongs in a requirement? | CHARTER section 3 |

## 11. What was not verified
- The product-perspective diagram is now a generated SVG (rendered once in headless Chrome by the Designer, 2026-12-15); not checked on GitHub dark mode or in other renderers.
- The REQ ids and counts were read from the spec files (search by pattern), not extracted by a program; one-line statements are section headings, not summaries of every requirement. Requirement text and criteria were not re-read in full for this page.
- The NFR sources were read in PLAN.md, ARCHITECTURE.md, the ADR titles and decisions, and the charter; the code was not read, so a statement about code behaviour rests on documents.
- `scripts/docs-linkcheck.mjs` was not run for this page or for the glossary fixes (no way to run commands in this session); links were checked by reading the script's rules.
- No reference source with a restricted licence was used.
