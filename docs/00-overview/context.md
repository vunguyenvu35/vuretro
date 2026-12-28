---
id: CONTEXT
status: approved
date: 2026-12-09
author-role: pm
sources: AGENT.md, docs/README.md, docs/08-implementation/DEVELOPMENT.md, Makefile
links: AGENT.md, docs/06-governance/process.md
---
# vuretro in one page (for agents; the PM keeps it current)

- **Team goal (the user, 2026-12-28):** "mục tiêu, bằng mọi cách phải hoàn thành dự án này. Đây là mục tiêu tôi đặt cho team agent này. Hãy ghi nhớ". Carry selected work through and look for another way when blocked; the safety rules, the Tester's PASS and the user's decisions stay as they are. "Finished" now means a finished version for the Mac, a fixed list of 37 items (the user, 2026-12-28: "A: bản hoàn chỉnh Mac", [CD-046](../06-governance/decisions/CD-046.md)); order and file overlaps: [plan](../06-governance/reports/pm/2026-12-28-plan-option-a.md). Anything new is logged and joins only on the user's word. Until the end the team follows expert recommendations without stopping, and logs each in the [final review](../06-governance/reports/pm/final-review-option-a.md); limits in CD-046 section 6, and section 8 for the evening of 2026-12-28. Details: [PLAN.md](PLAN.md), "Team goal".
- **What:** a cross-platform retro gaming app (Rust workspace + Tauri + Svelte). Consoles play through libretro cores; Windows games run through Wine on macOS (DXVK, DXMT, D3DMetal). Development on macOS; CI on macOS, Ubuntu and Windows (GitHub CI is switched off until the user asks for a build: local checks only).
- **Code:** `crates/` (core, library, runner, settings, controls, play), `src-tauri/`, `ui/`. Data files: `crates/library/data/pc_games.json`, `game_fixes.json`.
- **Docs:** `docs/01-business-analysis/spec/` requirements; `docs/02-architecture/ARCHITECTURE.md` (SAD), `UI.md`, `PLAN.md`; `docs/06-governance/` process, decisions, templates; `docs/04-wbs/backlog.md`; `docs/02-architecture/adr/`; `docs/03-design/<ITEM>/`; `docs/<NN>/reports/<role>/` (reports by role).
- **Commands:** `make dev`, `make test`, `make fmt`; before a push only the checks that cover the changed files (scoped; decision table "Which checks to run" in `docs/06-governance/process.md`, rule in `AGENT.md`; docs only: none; the full suite only when the user says "test all"); UI shots `node scripts/ui-shots.mjs` after `npm run build`. Full list in `docs/08-implementation/DEVELOPMENT.md`.
- **Never:** ship ROMs, BIOS or Apple's GPTK; put secrets in the repo; decide scope, priority, defaults or releases for the user; fix an out-of-scope defect silently.
- **Principle:** the user configures nothing by hand; detect the machine and the game; manual only as an override.
- **Charter and scope:** [CHARTER.md](CHARTER.md) (draft until the user approves the scope wording).
- **Where to look next:** the backlog item, its spec, and the files the instruction names.
