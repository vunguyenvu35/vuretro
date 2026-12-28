---
id: SRS
status: draft
date: 2026-12-23
author-role: ba
sources: AGENT.md, docs/00-overview/CHARTER.md, docs/00-overview/PLAN.md, docs/02-architecture/ARCHITECTURE.md, docs/02-architecture/adr/ADR-001-date-added-field.md, docs/02-architecture/adr/ADR-002-native-games-on-home.md, docs/02-architecture/adr/ADR-003-torrent-engine.md, docs/02-architecture/adr/ADR-004-archive-job-and-staging.md, docs/06-governance/risks.md, docs/06-governance/decisions/CD-020.md, docs/06-governance/decisions/CD-027.md, docs/06-governance/decisions/CD-035.md, docs/01-business-analysis/spec/*.md (15 specs, including base-runtimes-retry, keyfocus, play-lock, pc-quickexit, steam added 2026-12-23 by DOCREF-SRS-1, and steam-engine-patch added 2026-12-23 by DOCREF-SRS-2), docs/01-business-analysis/GLOSSARY.md (Q-06, Q-07), docs/04-wbs/backlog.md (rows DOCREF-SRS-1, DOCREF-SRS-2, DOCREF-ENGINE-FACTS-1, STEAM-TRAY-1), docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md (answers OQ-10 to OQ-12), docs/01-business-analysis/reports/ba/2026-12-23-reference-ch2-requirements.md, docs/05-quality/reports/tester/2026-12-23-reference-ch6-quality.md, docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md
links: docs/README.md, docs/00-overview/CHARTER.md, docs/01-business-analysis/GLOSSARY.md, docs/01-business-analysis/USE-CASES.md, docs/04-wbs/backlog.md
---
# vuretro software requirements specification (SRS)

Tailored-light ISO/IEC/IEEE 29148 (CD-020 Q2). Status: draft; only the stakeholder approves it. DOC-16.3; brought up to the specs added after it by DOCREF-SRS-1 and DOCREF-SRS-2 (2026-12-23). This page is an index and a frame: it does not restate, renumber or invent functional requirements. Each functional requirement lives in its spec under [spec](./spec/wiz-archive.md) and keeps its id.

## 1. Purpose and scope
**Purpose.** One place that says what vuretro must do and how well, and where each requirement is written.
**Scope.** The product, its goals, what is in and out of scope and the stakeholders are in the approved [CHARTER](../00-overview/CHARTER.md) and are not repeated. In short: a cross-platform retro gaming app that plays consoles through libretro cores and runs Windows games through Wine on macOS, including Windows games installed by the Windows Steam client run under Wine (CD-027); it ships no ROMs, BIOS, Apple Game Porting Toolkit or Steam files.
**Audience.** The stakeholder, the PM, the Designer, the TA, the Engineer and the Tester.

## 2. Definitions
All terms are in the [GLOSSARY](./GLOSSARY.md). Used here: REQ = a functional requirement in a spec; RULE (and DR-, RULE-KF-) = a domain rule in a spec; NFR = a non-functional requirement in section 7 of this page; hypothesis = not confirmed (spec questions carry Q-NN ids).

## 3. Product perspective
vuretro is a desktop app (Tauri shell with a Svelte UI) that starts one runner process per game. The runner loads a libretro core or starts Wine. Sources: [CHARTER](../00-overview/CHARTER.md) section 9, [ARCHITECTURE](../02-architecture/ARCHITECTURE.md). The charter says the diagram is still to be checked against the code by the TA (DOC-16.5).

![The player uses the Tauri and Svelte UI. The UI calls the core use cases, which start one runner process per game and start Wine directly through spawn_native. The runner loads libretro cores. The core use cases and the runner both read and write the data directory. The UI optionally reaches the internet. A torrent download is planned and not built; it is drawn as a planned box.](../assets/diagrams/srs-product-perspective.svg)

*The core use cases start Wine (spawn_native), not the runner. Source: `docs/assets/diagrams/srs-product-perspective.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md). The picture predates the Steam feature: the Steam client, its shared setup and Valve's download host are not drawn (see section 11).*

## 4. User classes
Source: CHARTER section 10 (decided 2026-12-15); no other user study exists.
| Class | Description | Source |
|---|---|---|
| Owner-player | The stakeholder: plays consoles and Windows games, adds games and BIOS, decides scope. The first user. | CHARTER section 10, point 1 |
| Other retro fans and PC-on-Mac players | Possible later users who must be able to use the app without configuring anything. No evidence that such users exist (hypothesis, no question ID yet; see OQ-01). | CHARTER section 10, point 1 |
| Gamepad-only player | Someone who uses the whole UI with a gamepad. | PLAN M4 "Verified by"; spec ui-09-home |
| Steam owner on a Mac | A person with Windows games on their own Steam account who wants to play them from vuretro on a Mac (US-1 to US-4 of the steam spec). A variant of the owner-player, not a separate study. | [steam](./spec/steam.md) section 2 |

## 5. Operating environment
- Platforms: macOS (development and primary), Ubuntu and Windows (CI targets). Source: AGENT.md.
- Windows games through Wine: macOS only; Windows plays them natively and Linux Wine is out of scope until added. Source: CHARTER section 10, point 2 (the PM's reading, accepted by the stakeholder).
- Steam (the Windows Steam client under Wine): macOS only; nothing about Steam on the Windows and Linux builds. Source: REQ-STEAM-01 (decision D-Q07).
- The keyboard-focus behaviour applies on macOS 14 and later; older macOS, Windows and Linux behave as before. Source: REQ-KEYFOCUS-01, -04.
- Wine on Apple Silicon needs Rosetta 2; D3DMetal is Apple chips only; DXMT needs macOS 14 or later. Source: [PC-INSTALL](../09-user-guide/PC-INSTALL.md), documentation, not re-checked by the domain expert (see OQ-06).
- Network is not needed to play. It is used for the core installer (HTTPS), opt-in cover art, the optional torrent download (planned, not built), the app's pinned helper tool `cabextract` on first need (REQ-BASE-07), and, only when the person sets up Steam, Valve's installer from Valve's server and the traffic Steam makes itself (REQ-STEAM-02). Source: CHARTER section 9 and the specs named.
- Verified so far: Wine on one machine only (R-02), CI is switched off (R-01); see [risks](../06-governance/risks.md).

## 6. Functional requirements (index)
Index of the REQ ids written in the specs, by capability area. One row per section of a spec (id range, one-line statement taken from the section heading or, where a spec has no sub-headings, from its requirement titles); the full text, source and criterion of each id are in the spec. The ids are not changed here. Counts are of distinct REQ ids found in the files: the first seven specs on 2026-12-15 by reading; the five specs added on 2026-12-23 (DOCREF-SRS-1) and steam-engine-patch (DOCREF-SRS-2, same day) by pattern search of the spec files and reading of each requirement.

### 6.0 Specs indexed and their status
Status as each spec's front matter states it on 2026-12-23. "approved" is the stakeholder's; this page does not change any status.
| Spec | Status (front matter) | Ids |
|---|---|---|
| [wiz-archive](./spec/wiz-archive.md) | approved | REQ-WIZA |
| [pc-game-removal](./spec/pc-game-removal.md) | draft | REQ-RM, REQ-LO |
| [pc-game-window](./spec/pc-game-window.md) | draft | REQ-WIN |
| [pc-tile-art](./spec/pc-tile-art.md) | approved (2026-12-14) | REQ-PCART |
| [torrent-download](./spec/torrent-download.md) | review | REQ-TOR |
| [ui-40-home-system-filter](./spec/ui-40-home-system-filter.md) | approved (2026-12-11) | REQ-UI40 |
| [settings-layout](./spec/settings-layout.md) | approved | REQ-SET |
| [ui-09-home](./spec/ui-09-home.md) | draft | UI-09-R<n> (own scheme) |
| [ui-09-home-shelf-drag](./spec/ui-09-home-shelf-drag.md) | draft | DRG<n> (own scheme) |
| [base-runtimes-retry](./spec/base-runtimes-retry.md) | review | REQ-BASE |
| [pc-quickexit](./spec/pc-quickexit.md) | approved (2026-12-21, revision 2) | REQ-QEXIT |
| [steam](./spec/steam.md) | approved (2026-12-21) | REQ-STEAM |
| [play-lock](./spec/play-lock.md) | approved (2026-12-23); built, in test, not merged (2026-12-29); the additions of 2026-12-29 are for the final review | REQ-LOCK |
| [keyfocus](./spec/keyfocus.md) | approved (2026-12-23) | REQ-KEYFOCUS |
| [steam-engine-patch](./spec/steam-engine-patch.md) | draft (on `main` since 0a05bdf; build in progress, not merged, per the backlog row STEAM-TRAY-1) | REQ-STEAMPATCH |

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
| REQ-LO-10 to 19 | Installs that did not finish are offered for cleaning, never cleaned by themselves (not built yet) | [pc-game-removal](./spec/pc-game-removal.md) D |
| REQ-REN-01 to 06 | Changing the renderer leaves nothing of the old one, and touches only vuretro's own libraries (not built yet) | [renderer-change](./spec/renderer-change.md) |
| REQ-WIN-01 to 12 | The window of a Windows game: centred, with a title bar and three buttons (REQ-WIN-12: data and docs) | [pc-game-window](./spec/pc-game-window.md) |
| REQ-PCART-01 to 04 | Which picture wins on a PC tile | [pc-tile-art](./spec/pc-tile-art.md) 4.1 |
| REQ-PCART-10 to 16 | Extracting the exe icon | [pc-tile-art](./spec/pc-tile-art.md) 4.2 |
| REQ-PCART-20 to 28 | When the icon is extracted, and the cache | [pc-tile-art](./spec/pc-tile-art.md) 4.3 |
| REQ-PCART-30 to 35 | Generated tile art | [pc-tile-art](./spec/pc-tile-art.md) 4.4 |
| REQ-PCART-40 to 44 | Look, accessibility and states of the tile | [pc-tile-art](./spec/pc-tile-art.md) 4.5 |
| REQ-PCART-50 to 52 | Performance and privacy of tile art | [pc-tile-art](./spec/pc-tile-art.md) 4.6 |
| REQ-BASE-01 to 06 | A failed base-runtimes step is recorded, logged in a per-game file, retryable (by hand and once per engine change), its setup text is true, and nothing that exists breaks; the item's scope limits | [base-runtimes-retry](./spec/base-runtimes-retry.md) "Requirements" |
| REQ-BASE-07 to 11 | The app provides `cabextract` itself: pinned, checked by SHA-256 before use, plain message when it cannot, nothing installed system-wide, licence record | [base-runtimes-retry](./spec/base-runtimes-retry.md) "Requirements" |
| REQ-QEXIT-01 to 06, 17 | Detecting a quick exit (a PC game that ends by itself in under 15 s) and its known causes | [pc-quickexit](./spec/pc-quickexit.md) "Detecting a quick exit" |
| REQ-QEXIT-07 to 12 | What the person sees: one plain message with the log path, a self-explaining log line, no raw output, information only, no crack and no source | [pc-quickexit](./spec/pc-quickexit.md) "What the person sees" |
| REQ-QEXIT-13 to 16 | Scope (PC games only) and consistency (failed launches, `game-exited`, user guide) | [pc-quickexit](./spec/pc-quickexit.md) "Scope and consistency" |
| REQ-KEYFOCUS-01 to 09 | A Windows game started from vuretro (PC library or Steam) gets the keyboard without a click on macOS 14+, only when vuretro is in front, with nothing changed or shown | [keyfocus](./spec/keyfocus.md) 3 |

Domain rules (not REQ ids): RULE-WIZA-01 to 22 in wiz-archive; RULE-PCART-01 to 06 in pc-tile-art; RULE-WINE-01, 02, 05 to 11 in pc-quickexit; RULE-WINE-57, 58 and RULE-KF-01, 02 in keyfocus; the domain expert's answer to Q-06 in base-runtimes-retry (no rule id). RULE-WINE-07 to 11 have different meanings in pc-quickexit and steam (OQ-13).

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

REQ-TOR-55 to 59 do not exist. The spec's scope section cites REQ-TOR-58, which is not defined (OQ-14).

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

### 6.5 Playing: one game at a time (every kind of game)
The play-lock spec has no sub-headings under "Requirements"; the rows group its requirement titles.
| Ids | Statement | Spec |
|---|---|---|
| REQ-LOCK-01 to 05 | While a game is open or starting every way to start another game is locked and stays visible, with a line of its own while the other game is still starting (S20); every kind counts as open (native games and the demo too); what stays free; Stop is never locked, one Stop per view | [play-lock](./spec/play-lock.md) "Requirements" |
| REQ-LOCK-06 to 10 | The lock lifts at once when the game has ended (limit: about 3 s after Stop for a game with a launcher); a race never shows backend jargon; the backend refusal stays as the safety net; after a reload the page knows a game is open, or being set up by Play (limit: not while a core is downloading); no setting | [play-lock](./spec/play-lock.md) "Requirements" |
| REQ-LOCK-11 to 14 | The primary play button shows the state (Home "Stop game" with a confirm, Library "Playing"); a press on the open game's own Play reaches nothing; the Playing banner's second line is the stop keys only; scope limits | [play-lock](./spec/play-lock.md) "Requirements" |

Domain rules (not REQ ids): DR-LOCK-01 to 03 in play-lock.

### 6.6 Steam (Windows Steam client under Wine, macOS only)
| Ids | Statement | Spec |
|---|---|---|
| REQ-STEAM-01 to 03 | Scope and boundaries: macOS only, no Steam file shipped, no crack and no source | [steam](./spec/steam.md) 5.1 |
| REQ-STEAM-04 to 07 | Setting up Steam, automatically: one action, free-space check, plain progress, retry | [steam](./spec/steam.md) 5.2 |
| REQ-STEAM-08, 09, 10a | Logging in only in Steam's own window; telling Ready without reading credentials (hypothesis, Q-14 of the spec); account controls stay in Steam | [steam](./spec/steam.md) 5.3 |
| REQ-STEAM-10, 11 | Where Steam lives: one shared Steam setup per Mac user, separate from Steam for Mac | [steam](./spec/steam.md) 5.4 |
| REQ-STEAM-12 to 14 | Steam games in the library (REQ-STEAM-12 hypothesis); Remove opens Steam's uninstall; Open Steam | [steam](./spec/steam.md) 5.5 |
| REQ-STEAM-15 to 21 | Playing a Steam game: Play through Steam, play time of the game only, the one-game lock, following the game after the hand-off, Stop leaves Steam running, quick exit, automatic choices (REQ-STEAM-15, 18, 21 hypotheses) | [steam](./spec/steam.md) 5.6 |
| REQ-STEAM-22 to 26 | Updates, space, removal, failures: Steam updates itself, space shown, plain failure messages, Remove Steam, Steam closed with vuretro | [steam](./spec/steam.md) 5.7 |
| REQ-STEAM-27 | Documentation changes with the feature | [steam](./spec/steam.md) 5.8 |

REQ-STEAM-10a is an id of its own (it sits before REQ-STEAM-10 in the spec). Domain rules (not REQ ids): RULE-WINE-01, 07, 09, 11 to 15, 17, 19 to 21 in steam section 4, numbered as in the reports they come from (OQ-13).

Steam on its own engine copy (STEAM-TRAY-1; spec draft, build in progress and not merged). The spec adds to steam and does not change it:
| Ids | Statement | Spec |
|---|---|---|
| REQ-STEAMPATCH-01 to 05 | What the person sees: at most one Steam Dock icon, no Steam menu-bar item, Steam reached through Open Steam, lifecycle unchanged, Steam and its games behave as before | [steam-engine-patch](./spec/steam-engine-patch.md) 5.1 |
| REQ-STEAMPATCH-06 to 09 | Automatic, and only for vuretro's Steam: the two Dock values written into the Steam prefix only, nothing else changed, the engine copy made by itself (clone or nothing), stored engine name unchanged | [steam-engine-patch](./spec/steam-engine-patch.md) 5.2 |
| REQ-STEAMPATCH-10 to 12 | Fallback to the stock engine with no error shown, no engine switch under a running Steam, an existing Steam setup moves over by itself | [steam-engine-patch](./spec/steam-engine-patch.md) 5.3 |
| REQ-STEAMPATCH-13 to 15 | Engine updates (one patched build per pin), Steam updates not blocked, no Metal renderer on the Steam engine copy | [steam-engine-patch](./spec/steam-engine-patch.md) 5.4 |
| REQ-STEAMPATCH-16, 17 | Removal: Remove Steam removes the copy; deleting the data folder leaves nothing | [steam-engine-patch](./spec/steam-engine-patch.md) 5.5 |
| REQ-STEAMPATCH-18, 19 | Licence and provenance: the patched build ships with its LGPL source; upstream offer in parallel | [steam-engine-patch](./spec/steam-engine-patch.md) 5.6 |
| REQ-STEAMPATCH-20 | Gate: nothing merged before the trial result, the stakeholder's go, the spec's approval and the Tester's PASS | [steam-engine-patch](./spec/steam-engine-patch.md) 5.7 |

Domain rules (not REQ ids): RULE-WINE-53, 54, 58 (corrected), 59 to 61, 63 to 66 and the spec-local RULE-STP-01 to 05 in steam-engine-patch section 4 (RULE-STP-04 = RULE-WINE-64); their renumbering is the domain expert's (steam-engine-patch Q-10, OQ-13).

### 6.7 Counts
| Spec | Distinct REQ ids |
|---|---|
| wiz-archive | 48 |
| pc-game-removal (RM 8, LO 9) | 17 |
| pc-game-window | 12 |
| pc-tile-art | 34 |
| torrent-download | 71 |
| ui-40-home-system-filter | 29 |
| settings-layout | 24 |
| base-runtimes-retry | 11 |
| keyfocus | 9 |
| play-lock | 14 |
| pc-quickexit | 17 |
| steam (01 to 27 and 10a) | 28 |
| steam-engine-patch (01 to 20) | 20 |
| Total REQ ids | 334 (235 before DOCREF-SRS-1, plus 79, plus 20 in DOCREF-SRS-2) |
Rows with other id schemes: ui-09-home 89, ui-09-home-shelf-drag 29 (not counted as REQ). The Tester's chapter 6 of the reference document counted 313, before steam-engine-patch; the difference of one is most likely REQ-STEAM-10a (hypothesis, not checked with the Tester).

### 6.8 Capabilities with no written spec
These parts of the product are described in [USAGE](../09-user-guide/USAGE.md), [PC-INSTALL](../09-user-guide/PC-INSTALL.md) and PLAN.md, but no spec with REQ ids exists in the spec folder: console play through cores (the one-game lock is now covered by play-lock), the core installer, BIOS check and import, save slots and rewind, controls and macros, cheats, library scan and DAT identification, cover art, backup and restore, recipes and game fixes, renderers. Not invented here; see OQ-03.

## 7. Non-functional requirements
No numeric target exists in the repository for any item below unless a number is quoted; where none exists the row says "no target set". Rows NFR-REL-04, NFR-SEC-05 to 08, NFR-PRIV-03, NFR-USE-05, NFR-PORT-04 and NFR-LIC-04, 05 were added on 2026-12-23 (DOCREF-SRS-1), and the sources of NFR-USE-01 were extended; each restates only what its source requirements or decisions say.

| ID | Requirement | Source | Verification |
|---|---|---|---|
| NFR-PERF-01 | A game runs in a separate runner process, and the UI reads runner events on its own thread so the runner never waits for the UI. | ARCHITECTURE (Overview, Runner reports) | Inspection of the code and one real run |
| NFR-PERF-02 | Audio uses a lock-free queue and bounded buffer latency. Latency number: no target set. | PLAN (Phase notes on audio) | Inspection; listening test; no number to check |
| NFR-PERF-03 | The Home screen, the system filter and tile art must not slow the UI. Numbers are left to the TA in the specs: no target set in this SRS. | ui-09-home 3.9; REQ-UI40-27 to 29; REQ-PCART-50 to 52 | Test and measurement as each spec says |
| NFR-PERF-04 | Frame rate of console games and of Wine games: no target set. (Memory note: a Wine game ran slowly in vuretro on one machine; not a requirement.) | none in the repo | Not verifiable until a target is set; OQ-04, OQ-15 |
| NFR-REL-01 | If a core crashes, only the running game is lost and the UI stays alive. | ARCHITECTURE (Overview) | Demonstration with a crashing core or the fake core |
| NFR-REL-02 | Battery saves are written every 30 seconds and on exit; the progress event comes every 30 s so a crash loses little. | PLAN (Save SRAM); ARCHITECTURE (Runner reports) | Test with the fake core; inspection |
| NFR-REL-03 | Unpacking and removal leave no half-state: staging folders carry a marker and a lock and are swept at the next start; a folder that cannot be deleted is reported. | ADR-004; REQ-WIZA-40 to 46; REQ-RM-03; REQ-LO-01 to 09 | Tests named in those specs |
| NFR-REL-04 | No process of vuretro's Steam setup is left running after vuretro quits: Steam's own shutdown comes first, the prefix's wineserver only after it. Stopping processes is scoped to one prefix: a base-runtimes retry stops only that game's wineserver and never stops processes by name (`pkill`). | REQ-STEAM-26; REQ-BASE-03 | Tests named in those specs (fake processes); real Mac check R-4 of the steam spec |
| NFR-SEC-01 | No secrets in the repository or in agent instructions. | AGENT.md (Non-negotiable) | Inspection of commits and files |
| NFR-SEC-02 | Running a Windows installer runs unknown code: the person agrees once per computer; a game's access to the person's files (`Z:`, user folders) is off by default. Wine is not a sandbox and is not described as one. | PC-INSTALL (Safety); glossary entries Agreement, Host access | Inspection of the wizard and profile defaults; test |
| NFR-SEC-03 | Disc protection is only reported, never bypassed. | PC-INSTALL (Safety) | Inspection |
| NFR-SEC-04 | Downloaded cores come over HTTPS; the buildbot publishes no checksums, so integrity is checked only by archive and native-library checks. A stronger check: no target set. | PLAN (In-app core installer) | Inspection; OQ-05 |
| NFR-SEC-05 | A helper tool the app fetches (`cabextract`) is compared with a SHA-256 fixed in the app before it is used; a file that does not match is never run and never kept; no setting or fallback skips the check; a copy already in the app tools folder is checked again before it is trusted. | REQ-BASE-07, REQ-BASE-09 (spec in review) | Tests named for REQ-BASE-09 |
| NFR-SEC-06 | Valve's Steam installer is verified before it runs and is never run when verification fails. The method (pinned checksum, Valve's code signature, or both) is the TA's (steam spec Q-11); no checksum rule is set by this SRS. | REQ-STEAM-04 (step 3 and its check); REQ-STEAM-02 | Test 1 of the steam spec section 10 |
| NFR-SEC-07 | Nothing is installed or changed system-wide: no Homebrew, `sudo`, `/usr/local` or `/opt/homebrew`, no change to the person's PATH or shell files; no macOS system setting, entitlement or Info.plist is changed by the keyboard-focus fix; Steam for Mac and its folder are never read, written or started. Only vuretro's own engine copy, tools folder and prefixes change. | REQ-BASE-10; REQ-KEYFOCUS-05; REQ-STEAM-11; CD-035 section 4 (constraints) | Review of the diff; checks named in those requirements; manual check on a clean Mac (REQ-BASE-10, not yet run) |
| NFR-SEC-08 | vuretro does not drive other apps: it does not script, click, type into or send keystrokes to another app's window (Steam's included); bringing a window forward or yielding the front uses no UI automation. Apple's cooperative-activation call is allowed (TA ruling recorded in the keyfocus spec). | REQ-KEYFOCUS-06; REQ-STEAM-08; REQ-STEAM-14 | AC-05 of the keyfocus spec (diff has no osascript, Apple Events, Accessibility or synthetic input); review |
| NFR-PRIV-01 | Network is optional for play. Cover art from online sources is opt-in (`fetch_art`). Tile art for PC games is made on the machine and sends nothing. | CHARTER section 9; USAGE (Cover); REQ-PCART-50 to 52 (privacy) | Inspection; network capture is not defined |
| NFR-PRIV-02 | Planned (not built): torrent download is to be hidden until switched on; upload is disabled (ADR-003 proposes the `disable-upload` feature; ADR-003 is "Proposed", not yet accepted). | REQ-TOR-01 to 05, 30 to 34; ADR-003; CD-012 | Test of the switch; inspection of the build |
| NFR-PRIV-03 | vuretro handles no Steam credentials: the person logs in only in Steam's own window; vuretro shows no credential field, passes no credential on a command line (no `-login`), feeds none to any Valve tool, never reads, copies, uploads or logs the content of Steam's credential or token files, and never writes the account name into its own logs. Account controls stay in Steam. | REQ-STEAM-08; REQ-STEAM-10a; CD-027 section 3; decision D-LOGIN (steam spec) | Review and test 4 of the steam spec section 10 |
| NFR-USE-01 | No manual configuration: detect the machine and the game and set up automatically; manual choices only as an override. The newer specs apply it: the play lock, the quick-exit message and the keyboard-focus fix have no setting; "Set up Steam" asks no question. | AGENT.md (Operating model); CHARTER section 1; REQ-LOCK-10; REQ-QEXIT-11; REQ-KEYFOCUS-07, 08; REQ-STEAM-04 | Demonstration on a clean machine: add a game and play with no setting changed (not yet run on a clean machine) |
| NFR-USE-02 | The whole UI can be used with a gamepad only. | PLAN M4 "Verified by"; ui-09-home | Demonstration with a gamepad |
| NFR-USE-03 | Reduced motion and accessibility rules for Home and Settings. | ui-09-home 3.9, 3.10; REQ-SET-19 to 22; REQ-PCART-40 to 44 | As each spec's criteria say |
| NFR-USE-04 | Plain, honest wording in messages (for example what is deleted, what unpacking does). | REQ-RM-05; REQ-WIZA-20 to 24 | Look at the screen |
| NFR-USE-05 | Messages never show raw tool output (Wine, winetricks, MoltenVK, Steam lines, exception or exit codes, hashes); the detail goes to a log, and the message may give the log path. | REQ-QEXIT-10; REQ-STEAM-06; REQ-STEAM-24; REQ-BASE-08 | Tests named in those requirements (raw-line fixtures never appear in a message) |
| NFR-PORT-01 | Console play works on macOS, Ubuntu and Windows; the code builds on all three. | AGENT.md; CHARTER sections 3, 5 | CI on three platforms (currently off, R-01); local build on macOS only |
| NFR-PORT-02 | Windows games through Wine on macOS only; the Windows build never uses Wine. | CHARTER section 10 point 2; REQ-TOR-69; glossary (Wine) | Inspection; test on macOS |
| NFR-PORT-03 | The data directory depends on the operating system; paths in code are not hard-coded to one OS. | ARCHITECTURE (Data directory) | Test per platform; only macOS tried |
| NFR-PORT-04 | Steam is macOS only: on the Windows and Linux builds nothing about Steam is shown. The keyboard-focus fix changes nothing on macOS before 14, on Windows or on Linux. | REQ-STEAM-01; REQ-KEYFOCUS-04 | Tests named in those requirements; not run on a real macOS 13 machine (keyfocus AC-04) |
| NFR-LIC-01 | vuretro ships no ROMs, BIOS files or Apple's Game Porting Toolkit; the person imports their own. | AGENT.md (Non-negotiable); CHARTER section 4 | Inspection of packages and repository |
| NFR-LIC-02 | No code is copied from a project with an incompatible licence; restricted sources go through the clean-room rule; vendored sources are recorded in `vendor/`. | AGENT.md; CD-004 | Review of the clean-room log and `vendor/` |
| NFR-LIC-03 | The licence text of UnRAR is added to the notices (a separate item). Status: proposed in ADR-003, not confirmed. | ADR-003 | Inspection of the notices file |
| NFR-LIC-04 | vuretro ships no Steam file and no crack; the only Steam program it downloads is Valve's official installer, from Valve's server, on the person's machine; everything else Steam fetches itself. No vuretro text names a download site, release group or way to get a game copy or crack. | REQ-STEAM-02; REQ-STEAM-03; REQ-QEXIT-12; CD-027 section 3 | Review of the repository, the app bundle and the strings |
| NFR-LIC-05 | A third-party program the app fetches has a source and licence record in THIRD-PARTY-NOTICES.md before it is fetched (`cabextract`, GPL-2.0-or-later). | REQ-BASE-11 (licence flag; how it is recorded is the PM's, spec Q-08) | Inspection of THIRD-PARTY-NOTICES.md |
| NFR-QA-01 | Every behaviour change has a spec, tests and a Tester PASS before merge. | AGENT.md (Hard rules); CHARTER section 6 | Review of the item's reports |

## 8. Constraints
- C-01: Rust workspace, Tauri and Svelte; hexagonal layers with ports. Source: AGENT.md, ARCHITECTURE.
- C-02: Windows games through Wine on macOS only (CHARTER section 10); Steam on macOS only (REQ-STEAM-01).
- C-03: Verification of Wine behaviour limited to one machine (R-02); GitHub CI off until the user asks (R-01).
- C-04: Work is item by item as Kanban; an item is worked only when Selected. Source: AGENT.md.
- C-05: Language: user talks Vietnamese; code, docs and commits in English. Source: AGENT.md.
- C-06: Scope and priority changes are decided by the stakeholder only. Source: AGENT.md.

## 9. Assumptions
- A-01: Most features are verified by tests with fakes; real-game checks are limited (PLAN, 2026-11-18; CHARTER section 5).
- A-02: The stakeholder is the first and for now the main user (CHARTER section 10). Hypothesis.
- A-03: The documents named in "sources" are current. Known conflicts between them: see OQ-13 and OQ-14 (OQ-10 to OQ-12 were answered by the TA on 2026-12-23).
- A-04: M5 (RetroAchievements, hardware-render cores, netplay) is not a commitment; no M5 requirement is in this SRS (CHARTER section 10).

## 10. Open questions
| ID | Question | Source of the gap |
|---|---|---|
| OQ-01 | Are there other users than the stakeholder, and what do they need? Their class is a hypothesis. | CHARTER section 10 (no evidence) |
| OQ-02 | Should ui-09-home (UI-09-R<n>) and ui-09-home-shelf-drag (DRG<n>) get `REQ-` ids or stay as they are? The BA did not renumber. Decision for the PM and stakeholder. | Observation of the spec files |
| OQ-03 | Which of the capabilities in 6.8 get specs (with REQ ids) and in what order? A priority matter for the stakeholder. | Section 6.8 |
| OQ-04 | Does the stakeholder want performance targets (frame rate, start time, UI response)? None exist. | NFR-PERF-02 to 04; CHARTER section 10, point 5 (no numeric targets for now) |
| OQ-05 | Should the core installer verify integrity beyond HTTPS and archive checks? The buildbot gives no checksums. | NFR-SEC-04 |
| OQ-06 | Wine, macOS and game limits in section 5 come from the user guides and were not re-checked by the domain expert. Ask the domain expert through the PM. | GLOSSARY Q-09 |
| OQ-07 | Resolved 2026-12-15 (user decision, recorded in GLOSSARY Q-06 and Q-07): save states have 10 slots, and "Insert a coin when Start is pressed" is off by default; USAGE.md was corrected. Kept for the record. | GLOSSARY Q-06, Q-07 |
| OQ-08 | ADR-003 (torrent engine) is "Proposed": NFR-PRIV-02 and NFR-LIC-03 depend on it. | ADR-003 |
| OQ-09 | PLAN.md says 20 systems; the registry has 32 (CHARTER section 3). Which number belongs in a requirement? | CHARTER section 3 |
| OQ-10 | Which Wine engine is the app's default today? GLOSSARY ("Engine") and USE-CASES UC-13 say the fetched Sikarugir Wine 10.0 (`default`); the steam spec section 4 (RULE-WINE-09 line) calls Wine Staging 11.21 "the app's default engine". Not settled here: a fact for the TA to read from the code (DOCREF-ENGINE-FACTS-1 (a)); if it turns out to be a choice, it is the stakeholder's. **Answered 2026-12-23 (a fact, no stakeholder decision needed)** by the [TA ruling](../02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md) section 1: the default (`default`) is the Wine the app fetches, Wine Staging 11.21 from Gcenx, or a Wine already on the Mac; Sikarugir 10.0 only for a game whose profile asks for DXMT with no engine (at Play) and for Steam. GLOSSARY "Engine" and UC-13 corrected (DOCREF-SRS-2). | Observation of the documents (Ch2 #6) |
| OQ-11 | Which games does `game_fixes.json` apply to? GLOSSARY ("Fix"): Windows games (Rosetta stutter); pc-game-window (REQ-WIN-12 data note): native macOS games, not Wine games; REQ-STEAM-21 and UC-13: Wine games. Not settled here (DOCREF-ENGINE-FACTS-1 (b), TA). **Answered 2026-12-23 (a fact)** by the [TA ruling](../02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md) section 2: Windows games of the library and the wizard (one prefix each), applied only when the app runs translated by Rosetta; not Steam games (REQ-STEAM-21 is not built), native macOS games or a Windows host. GLOSSARY "Fix" and UC-13 corrected (DOCREF-SRS-2); the REQ-WIN-12 note belongs to DOCREF-SPECFIX-1; the Rosetta test is the defect DEF-014. | Observation of the documents (Ch2 #7) |
| OQ-12 | Does a folder game marked `preinstalled` get the base runtimes? REQ-WIZA-58 says the runtimes rule covers the pre-installed-folder branch; REQ-BASE-06 says today's rule `preinstalled` as `nobase` (BASE-PREINST) stays. Not settled here (DOCREF-ENGINE-FACTS-1 (c), TA; a choice goes to the stakeholder). **Answered 2026-12-23 (a fact)** by the [TA ruling](../02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md) section 3: a game added from a folder (`preinstalled`), or an archive's installed game, gets the base runtimes (REQ-WIZA-58, built); only a game an installer installed is `nobase`. BASE-PREINST (make `preinstalled` games `nobase`) is not built and stays a pending stakeholder choice (P-12). The REQ-BASE-06 wording belongs to DOCREF-SPECFIX-1. | Observation of the documents (Ch2 #18) |
| OQ-13 | Domain rule ids: RULE-WINE-07 to 11 mean different things in pc-quickexit and steam (steam spec Q-26); the Wine domain-rules file (domain-wine.md in the spec folder; planned, not yet written), where pc-quickexit, steam, keyfocus and steam-engine-patch say their rules are to move, does not exist; the base-runtimes-retry domain answer (Q-06) has no rule id. Owner: the domain expert (RULE-WINE-RENUM-1, DOCREF-DOMRULES-1). | Observation of the specs (Ch2 #9, #10, #19) |
| OQ-14 | torrent-download section 2 cites REQ-TOR-58, which is not defined (REQ-TOR-55 to 59 do not exist). Which requirement was meant? Spec fix by the BA under DOCREF-SPECFIX-1. | Observation of the spec |
| OQ-15 | STEAM-1's in-game CPU budget (at most 1 % of one core, measured by the Tester at 0.87 % in slice 3 r10) is written in the TA's tech design, not in any spec or NFR. Should it become an NFR? A performance target is the stakeholder's (see OQ-04). | Ch6 (PERF-04 row); STEAM-1 tech design |
| OQ-16 | Spec status lags the code: base-runtimes-retry is still "review" though BASE-RETRY was merged (fb41290); REQ-STEAM-09, 12, 15, 18 and 21 are still marked hypotheses though STEAM-1 slices 1 to 3 are merged with the TA's designs. Updating a spec is DOCREF-SPECFIX-1; approving one is the stakeholder's. This SRS shows the status the specs state. | Observation of the specs and the backlog |
| OQ-17 | steam-engine-patch (draft) holds requirements of a non-functional kind: nothing changed outside vuretro's data folder or the Steam prefix (REQ-STEAMPATCH-07, 17), a SHA-256 check of the patched build before use (REQ-STEAMPATCH-10, 13), and the LGPL source shipped with a Wine-derived binary (REQ-STEAMPATCH-18). Section 7 was not extended for them in DOCREF-SRS-2 because the spec is still a draft. Should NFR-SEC-05, NFR-SEC-07 and the NFR-LIC rows cite them once the stakeholder approves the spec? Owner: the BA, through the PM; no requirement's meaning changes either way. | Observation of the spec (DOCREF-SRS-2) |

## 11. What was not verified
- The product-perspective diagram is a generated SVG (rendered once in headless Chrome by the Designer, 2026-12-15); not checked on GitHub dark mode or in other renderers. It does not show the Steam client, the shared Steam setup or Valve's host; a new picture is the Designer's (not requested by this item).
- The REQ ids and counts were read from the spec files (search by pattern and reading), not extracted by a program; one-line statements are section headings or grouped requirement titles, not summaries of every requirement. For the five specs added on 2026-12-23 every requirement was read once; their acceptance criteria were not re-checked against the code.
- The NFR sources were read in PLAN.md, ARCHITECTURE.md, the ADR titles and decisions, the charter, the five newer specs, CD-027 and CD-035; the code was not read, so a statement about code behaviour rests on documents.
- Build and merge states quoted in section 10 come from backlog rows, not from git.
- `scripts/docs-linkcheck.mjs` was not run for this page by the BA (no way to run commands in the DOCREF-SRS-1 and DOCREF-SRS-2 sessions); links were written by hand, and the two paths the PM's run reported were rewritten by reading the checker's rules (DOCREF-SRS-2).
- The answers to OQ-10 to OQ-12 restate the TA's ruling; the BA did not read the code for them. The steam-engine-patch rows were read from the spec only; whether any REQ-STEAMPATCH is built was not checked (the backlog row says the build is in progress).
- No reference source with a restricted licence was used.
