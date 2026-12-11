---
id: SKILLS-README
status: active
date: 2026-12-11
author-role: pm
sources: user's approval of option A, 2026-12-11 (PRO-31); the handbook v1.1.0 has no skills section, so this is a vuretro extension
links: docs/06-governance/process.md (Revisions, PRO-31), .agent/README.md, AGENT.md
---
# Skills: packaged procedures, one folder per role

A skill is a short, verified procedure a role reuses: when to use it, the steps, the evidence required, the pitfalls, and what to say was not verified. It is written from a lesson that was checked (a run, a log, a test) or from a cited source. A skill is help, never a rule: it never overrides `AGENT.md` or `docs/06-governance/process.md`.

## Format
File: `.agent/skills/<role>/<skill-id>.md`, English, under about 80 lines, no secrets, no private paths (only the standard app data dir pattern). Front matter: `id`, `role`, `status` (proposed, active, retired), `date`, `sources` (report, log or URL that proves it), `links`, `when-to-use` (one sentence). Body headings: When to use, Steps, Evidence required, Pitfalls, Not verified.

## Rules
- One owner role per skill; only the owner edits it. Anyone else proposes a change as a backlog line.
- Written only from verified lessons or a cited source; no invented procedures. A step that was not tried is marked "not tried".
- A skill that is wrong or stale is fixed or set to `retired` by its owner; the PM records it in the backlog.
- Adding or changing this folder's rules is a process change (process.md "Revisions").

## How a delegation uses a skill
The PM or the main session names the skill file in the delegation prompt ("use `.agent/skills/engineer/safe-game-experiments.md`"). The role reads it with its other inputs and says in its report which skill it used and any step it did not follow, with the reason.

## Tools with their own skill system
A tool such as Claude Code may point its own skill entries to these files instead of copying them (one source of truth). `.claude/skills` is not created and `.claude/agents` is not changed by this folder.

## Index
| Role | Skill | Owner | Status |
|---|---|---|---|
| domain-expert | `wine-game-window-diagnosis`: why a PC game does not open or shows wrong (profile.json, ready, wine-command.log, VURETRO_WINEDEBUG, +loaddll, COM-created DirectDraw bypassing cnc-ddraw, mac driver display modes, game switches such as `-win`, UE4 games ignoring -windowed with the mode in an encrypted SYSTEM.sav, borderless explorer desktop has no title bar) | domain-expert | active |
| engineer | `safe-game-experiments`: run a game by hand with the app's launch form and a timeout, stop only own processes with the prefix's `wineserver -k`, never pkill/osascript, back up and restore prefix files, check `ps` for the user's running game and which build the user's app runs (main or a branch), data-first fixes via `game_windows.json` / `game_desktops.json`, tests first | engineer | active |
| tester | `scoped-checks-and-honest-reports`: derive scope from `git diff` and the decision table, dependency edges from `Cargo.toml`, CXXFLAGS, what to list as not verified, an occluded window capture is white so it proves nothing | tester | active |
| pm | `merge-and-backlog-hygiene`: merge with the Tester's verdict in the message, scoped checks on main, backlog states "partly merged" vs Done, never Done without the user's on-screen check, fix stale wording | pm | active |

Status "proposed" means the owner has not written the file yet.
