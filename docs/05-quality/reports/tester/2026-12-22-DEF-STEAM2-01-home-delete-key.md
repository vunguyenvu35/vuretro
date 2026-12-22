---
id: DEF-STEAM2-01
status: draft
date: 2026-12-22
author-role: tester
sources: docs/03-design/STEAM-1/screen-spec.md (2.4, 2.6, section 7 T5c, VST-61b; revision 2026-12-22); worktree .claude/worktrees/eng-steam2 at 358ea8e (clean git archive extract)
links: STEAM-1 slice 2; TEST-STEAM-1-S2-r1 (2026-12-22-test-steam1-slice2.md)
---
Role: tester

# DEF-STEAM2-01 — On Home, the Delete key on an open Steam game says nothing (no T5c)
- Severity: minor   Priority (PM): P3 (proposed)
- Commit: 358ea8e   Environment: macOS 26 (Apple Silicon), built `ui/dist` with the mock backend (`#home,steamgames`), headless Chrome through the Tester's CDP harness   Frequency: always (3/3)
- Found in: slice 2 round r1, case VST-61b (Home half)   Owner: Engineer (or the Designer, if the Home half of VST-61b is restated)   Status: new

## 1. Steps to reproduce
1. In a clean extract of 358ea8e: `npm run build`; serve `ui/dist`, open `#home,steamgames` at 1280x800.
2. Click the shelf tile "Portal 2" (a playable Steam game in the mock), press "Play Game". The toast "Started Portal 2" shows; the game is now open (`app.playingPath = "steam:620"`; the "…" menu's "Uninstall in Steam…" is disabled, VST-61 passes).
3. Focus the "Portal 2" tile and press Delete (also tried Backspace).

## 2. Expected result
Screen spec VST-61b (revision 2026-12-22): "Steam game open or starting; Delete key pressed on its tile (Library and Home)": one toast T5c `Close Portal 2 first, then uninstall it in Steam.` (info) per press, `steam_uninstall_game` called 0 times, no T2. Section 2.4: "Blocked cases answer a press with one plain toast … the Delete key (⌫) on a Steam game that is starting or open (T5c)".

## 3. Actual result
No toast at all (only the earlier "Started Portal 2"); nothing else happens. Probe output:
`FAIL VST-61b Home: T5c on Delete, no T2  got={"afterPlay":["Started Portal 2"],"focused":"Portal 2","afterDelete":[],"active":"Portal 2"}`.
Cause by reading: the only Delete/Backspace handler for games is in `ui/src/components/Library.svelte:186-190`; `Home.svelte` (and `homeNav.js`) handle no Delete key for any game, and the Home "…" menu shows no ⌫ hint. In the Library the same case passes (two presses gave two T5c toasts, no T2).
No data risk: nothing is uninstalled, and Steam guards its own uninstall.

## 4. Failing test / test to add
A Home case beside the Library one: with a Steam game open, a Delete keydown on its focused Home tile raises exactly one T5c toast per press and does not call `api.steamUninstallGame` (a `Home` render or key-routing unit test); and a ui-shots or probe step on `#home,steamgames`.

## 5. Notes on cause
Either Home gains a Delete-key path for Steam games (T5c when open; whether Delete on a closed Steam game on Home should then open Steam's uninstall as in the Library is a Designer decision, since Home has no Delete key for any game today), or the Designer restates VST-61b to the Library only. Which one is for the Designer/PM; I did not change any expected value.
