---
id: CHARTER
status: draft
date: 2026-12-15
author-role: pm
sources: AGENT.md, docs/00-overview/PLAN.md, docs/00-overview/context.md, docs/06-governance/risks.md, docs/01-business-analysis/spec/
links: docs/00-overview/PLAN.md, docs/06-governance/risks.md, docs/04-wbs/backlog.md, docs/06-governance/decisions/CD-020.md
---
# vuretro charter and scope (draft, tailored-light)

Draft for the stakeholder's approval. Everything below is taken from existing repository documents; what they do not say is listed under "Open questions". The PM decides no scope.

## 1. Purpose and vision
A cross-platform retro gaming app (Rust workspace + Tauri + Svelte). It plays consoles through libretro cores and runs Windows games through Wine on macOS (renderers DXVK, DXMT, D3DMetal; engines and per-game fixes). Goal in PLAN.md: "a retro gaming app with a real UI, running on macOS, Windows and Linux". Principle: the user configures nothing by hand; the app detects the machine and the game; manual choices are only an override.

## 2. Stakeholders and decision rights
| Decision type | Who decides |
|---|---|
| New requests, changed requirements, acceptance | the user (vuvn) |
| Scope, priority, what is shown by default, releases, publishing | the user |
| Architecture (ADR) | the user, on the proposal of the TA |
| Production/release (tags, packages, publishing) | the user, when asked |
| Pushing a change that has the Tester's PASS to `main` | the PM |

The user is the stakeholder; the team is agents with one role each (PM, BA, Designer, TA, Engineer, Tester, domain expert); see [process.md](../06-governance/process.md).

## 3. In scope (as documented)
- Playing console games through libretro cores: data-driven registry (20 systems), per-system core choice, in-app core installer, core options, save slots with thumbnails, rewind, cheats, disc swap, CRT scanlines (PLAN M1-M3).
- Library: scan, DAT identification, collections, cover art (opt-in sources and own images), gamepad navigation (M4).
- Windows PC games through Wine on macOS: recipes (`pc_games.json`), known fixes (`game_fixes.json`), renderer and engine choice.
- Controls (keyboard, gamepad, rebinding), BIOS check and import.
- Packages: macOS `.dmg`, Windows and Linux packages (M1).
- Planned, not started: RetroAchievements, hardware-render cores, netplay (M5).

## 4. Out of scope (explicit)
- Shipping ROMs, BIOS files or Apple's Game Porting Toolkit; users import their own.
- Copying code from projects with an incompatible licence.
- Secrets in the repository.
- Anything not listed in section 3 until the stakeholder adds it to the backlog.

## 5. Constraints and assumptions
- Development platform macOS; CI targets macOS, Ubuntu, Windows. GitHub CI is switched off until the user asks for a build (R-01).
- Wine behaviour was verified on one machine only (R-02).
- Licences: clean-room rule for restricted reference sources (CD-004); vendored sources recorded in `vendor/`.
- One-person project run as Kanban with milestones; an item is worked on only when Selected.
- Assumption: most features are verified by tests with fakes; real-game checks are limited (PLAN, 2026-11-18).
- Talk to the user in Vietnamese; code, docs and commits in English.

## 6. Success criteria
From PLAN.md "Verified by" (no separate business targets are documented):
- M1: install from a package, open it, get cores, add a ROM and play without a terminal.
- M2 to M5: verified per milestone as listed in the PLAN roadmap table (real play, `make cores` with ROMs, big ROM folder, per feature).
- Every change has a spec, tests and a Tester PASS before merge.

## 7. Milestones
Phases 0-2 (foundation) and M1 to M5: see [PLAN.md](PLAN.md) (roadmap table and status). Day-to-day items: [backlog](../04-wbs/backlog.md).

## 8. Top risks
Register: [risks.md](../06-governance/risks.md). Currently R-01 (CI off, platform-specific breaks unseen) and R-02 (Wine verified on one machine).

## 9. Context diagram
Sources: AGENT.md, PLAN.md and the core installer and cover-art notes in PLAN.md; to be checked against the code by the TA in DOC-16.5.

```mermaid
flowchart LR
  U([User / player])
  subgraph APP[vuretro]
    UI[Tauri + Svelte UI]
    RUN[vuretro-runner]
  end
  CORES[libretro cores]
  WINE[Wine + DXVK / DXMT / D3DMetal]
  FILES[(Local files: ROMs, BIOS, saves, config, library.json)]
  NET[(Internet, optional: core buildbot, cover art sources)]
  U --> UI
  UI --> RUN
  RUN --> CORES
  RUN --> WINE
  UI <--> FILES
  RUN <--> FILES
  UI -.core install, cover art, opt-in.-> NET
```

Network is not needed to play; it is used for the in-app core installer (HTTPS download) and opt-in cover art (libretro-thumbnails, ScreenScraper). The Wine and torrent-download paths may use other network access; not checked here.

## 10. Open questions for the stakeholder
1. Vision and target users: PLAN.md states a goal but no target user; who is vuretro for (you only, retro fans, PC-on-Mac players)?
2. Is "Windows games through Wine" supported on macOS only, or also Linux, and is Windows native play in scope?
3. Is M5 (RetroAchievements, hardware-render cores, netplay) in scope, or a wish list?
4. Are commercial distribution, public release and publishing in scope, or is this a personal tool?
5. Success criteria: do you want measurable targets (supported systems, games verified on real hardware, platforms) beyond PLAN "Verified by"?
