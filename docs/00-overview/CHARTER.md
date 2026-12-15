---
id: CHARTER
status: approved
date: 2026-12-15
author-role: pm
sources: AGENT.md, docs/00-overview/PLAN.md, docs/00-overview/context.md, docs/06-governance/risks.md, docs/01-business-analysis/spec/
links: docs/00-overview/PLAN.md, docs/06-governance/risks.md, docs/04-wbs/backlog.md, docs/06-governance/decisions/CD-020.md
---
# vuretro charter and scope (approved, tailored-light)

Approved by the stakeholder on 2026-12-15. Everything below is taken from existing repository documents; the five points the documents did not settle are decided in section 10. The PM decided no scope: the stakeholder accepted the PM's recommendations.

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
- Playing console games through libretro cores: data-driven registry of systems (32 in `crates/core/data/systems.json` on 2026-12-15; PLAN.md still says 20), per-system core choice, in-app core installer, core options, save slots with thumbnails, rewind, cheats, disc swap, CRT scanlines (PLAN M1-M3).
- Library: scan, DAT identification, collections, cover art (opt-in sources and own images), gamepad navigation (M4).
- Windows PC games through Wine on macOS: recipes (`pc_games.json`), known fixes (`game_fixes.json`), renderer and engine choice.
- Controls (keyboard, gamepad, rebinding), BIOS check and import.
- Packages: macOS `.dmg`, Windows and Linux packages (M1).
- Planned, not started: RetroAchievements and netplay (M5). Hardware-render cores: the OpenGL path exists in the runner (`hw.rs`, `gl_screen.rs`, ARCHITECTURE "Hardware rendering") and the 3D systems (N64, PSP, GameCube, PS2, 3DS) are registered but off and locked in the app (`HARDWARE_RENDERER = false` in `crates/core/src/service.rs`); turning them on is M5 and not started.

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

![The player uses the vuretro app. The app starts the runner process, which loads libretro cores, and starts Wine directly. The app and the runner both read and write local files. The app optionally reaches the internet for the core installer and cover art.](../assets/diagrams/charter-context.svg)

*The app starts Wine itself (spawn_native), not through the runner. Source: `docs/assets/diagrams/charter-context.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

Network is not needed to play; it is used for the in-app core installer (HTTPS download) and opt-in cover art (libretro-thumbnails, ScreenScraper). The Wine and torrent-download paths may use other network access; not checked here.

## 10. Decided questions (2026-12-15)
The stakeholder answered all five questions: "theo khuyến nghị của PM cho cả 5 câu" (take the PM's recommendation on all five), 2026-12-15. Each answer below is "PM recommendation accepted by the stakeholder". No question is open.

1. **Target users.** Decided: vuretro is first a personal tool for the stakeholder; it is designed so that other retro fans and PC-on-Mac players could use it without configuring anything. Evidence: AGENT.md ("one person's project"; "users should not have to configure anything by hand"). That the audience may widen is an opinion, no evidence of other users.
2. **Wine and platforms.** Decided: Windows games through Wine are supported on macOS only. Windows plays Windows games natively and Linux Wine support is out of scope until the stakeholder adds it. Consoles through libretro stay on macOS, Windows and Linux. Evidence: AGENT.md and PLAN.md describe Wine "on macOS"; CI covers three platforms; R-02 (Wine verified on one machine). Treating native Windows play of PC games as outside the Wine feature is the PM's reading of these documents, not a stated rule.
3. **M5.** Decided: M5 (RetroAchievements, hardware-render cores, netplay) is a planned roadmap, not a commitment: no M5 item starts until it is Selected in the backlog. Evidence: PLAN.md lists M5 as planned, not started; the code has the hardware-render path in the runner but the app keeps 3D games locked (corrected 2026-12-15 after the Tester's DEF-DOC16-02; the decision itself is unchanged). The PM's five recommendations are recorded in [CD-021](../06-governance/decisions/CD-021.md). Ordering is an opinion.
4. **Distribution.** Decided: a personal tool for now; no commercial distribution. Packages from M1 are built for use, and a public release or publishing happens only when the stakeholder asks. Evidence: AGENT.md (release and publishing are the user's decision); no commercial plan appears in any document. Opinion, no evidence of a wish to sell.
5. **Success criteria.** Decided: keep the PLAN "Verified by" criteria and the rule "spec, tests and Tester PASS before merge"; no extra numeric targets now. The stakeholder may add targets at a milestone review. Evidence: the project has one verification machine for Wine (R-02), so numeric targets could not be checked honestly. Opinion on timing.
