---
id: TEST-PLAY-LOCK-01-r1
status: final
date: 2026-12-29
author-role: tester
sources: docs/01-business-analysis/spec/play-lock.md; docs/03-design/PLAY-LOCK-01/screen-spec.md; docs/03-design/PLAY-LOCK-01/tech-design.md; docs/08-implementation/reports/engineer/2026-12-29-handoff-PLAY-LOCK-01-r1.md
links: docs/04-wbs/context/PLAY-LOCK-01.md
---
Role: tester

# Test report: PLAY-LOCK-01 r1
- Head tested: cecf66296aa8f240be9f90ca17f17a8f477fadfc (worktree clean at the start). Merged in a throwaway clone with main 329ebd4263e403af0151b779eeb435a043ffe791.
- **Tree tested: 5cb0a4643f03d198eec3078ec9f0e6de19e2af64.** Main adds documents only.
- Parts, to compare with the merge (`git rev-parse HEAD:<part>`): crates 4561ef7a, src-tauri ee10dddf, ui 14444519, scripts b5fb2f93, vite.config.js 1e5bd27f, package.json 2162e9dc. During the test the BA committed 4c4adaa on the branch: three documents, the parts above are the same.
- Environment: one Mac (macOS), headless Chrome with the mock backend for the page. Estimate 45 min, no child agents.

## 1. Verdict: PASS
0 blocker, 0 major, 2 minor. No order of real events that I could make starts a second game or locks for good. What only a real game can show is in section 5.

## 2. Figures
| Check | Result |
|---|---|
| `cargo fmt --all --check`, root and src-tauri | run, ok |
| clippy `-D warnings`, all targets: core, library, runner, play; src-tauri | run, ok |
| tests: core, library, runner, play; src-tauri | run: 1690 passed, 0 failed, 35 ignored. One script under one hold of the lock, sources touched first. No test had to be repeated for slowness |
| `npm test` | run once: 950 of 950, no hang |
| `npm run build` | run, ok |
| the 19 scenarios of the item at 1280x800, 1000x640, 1920x1080 | run: 57 of 57 |
| 14 older scenarios of the touched screens, 1280x800 | run, ok: library quick-exit:toast, quick-exit:play, steam-open:playing, confirm-remove, menu:windows, menu:blocked; home keys, open, system, pad, reduced, steam-wait, steam-open:wait, quick-exit |
| clippy and tests of controls, settings, procon, test-core | skipped: not changed, and they do not depend on the changed crates |
| full suite, `make smoke` | skipped: scoped testing (CD-006), and neither the Makefile nor the smoke script changed |

## 3. Defects
**PL-T1, minor: when the end of a game is not told to the page, Stop does not free it.**
- Steps: a game is open; it ends and `game-exited` does not reach the page (simulated); press Stop in the notice.
- Seen: `stop_game` answers that nothing is open, and the page ignores that. After 11 s the notice still says "Playing" and every Play is locked. In the random model 20 of 100 runs with half of these events dropped ended locked.
- Way out today: anything that reloads the list (a favourite: tried, it frees at once; menu Refresh and an import: read, the same call) or the page.
- Why minor: I found no real way to lose the event. A reload just as the game ends lost it 26 times in the model and the page recovered each time, because it asks after it loads. By reading only: a panic in the thread that watches the game would also lose it, and before `finish()` it would keep the slot too; that code is older than this item.
- Suggestion: ask again (`refresh`) when Stop is answered with "nothing is open".

**PL-T2, minor, for the Designer: Home can show no Stop at all.**
- Steps: Home, a game open that has a tile; search for something that matches nothing.
- Seen: no pill, and the notice has no button (as WP-D3 says), so 0 Stops until the search is cleared. By reading, an empty tab does the same. The stop keys and the Library still work.
- It follows the written criteria ("at most 1 on Home"), but not the promise of the mockup ("never zero").

**Older than this item, for the backlog (low):** in the Library no confirm dialog gives the focus back, with Escape, Cancel or a click beside it, and Escape also closes the details panel. The dialog and the Library code on main have no way to do it. So the handoff's "holds for every dialog" is true for the click itself, not for where the focus goes. On Home it does come back.

## 4. Beyond the suite
**1. A second game never starts**
- Rust slot: 8 threads pressed console, console, native and demo at the same moment, 150 rounds, on the real `App`: exactly one opened each time, and the slot was empty after each.
- Page, with a real mouse, keys and a simulated pad object: double click and Enter in grid and list, save slot, details button, Continue card, native games, Windows menu, wizard, demo, Home tile and pill. With a console, Windows, Steam or demo game open: 0 calls to the backend and one plain line, never a red one.
- The open game's own Play: 0 calls, no line.

**2. Never locked for good**
- My own model of the backend, written from the Rust code, drove the real store in 1,000 random orders: 13,804 presses, 3,821 games opened, 997 failed starts, 5,084 reloads at any moment, stops, crashes and slow ends of up to 3 s. No run ended locked, and no wrong state lasted 7 s.
- For a moment after a reload the page does not know the game yet. A press then reaches the backend, which refuses it; the person sees the plain line of S7.
- The Rust tests cover a set-up that fails or panics, a failed start, a cancelled Steam start.

**3. With PC-HANDOFF-1:** the test with real processes passed in my run (the launcher ends, the game goes on, the second is refused, then free). The 3 s after Stop: in the model. A quiet leftover that is let go frees the slot through the same `finish()`: that link is read, and the item's own tests passed.

**4. The Designer's corrections**
- The demo's Stop with a message and the quick-exit card at once, three sizes: the notice is drawn, a click reaches Stop, the message stands above it, the card is hidden meanwhile. I had to force this state: a new start removes the card.
- The open game's whole name in the list, and even sides of the notice: measured by the scenarios at three sizes, and seen.
- Confirm dialogs: a click inside keeps them open; a click beside, on Home, gives the focus back (Stop and Remove). If the game ends while the question is open, it closes and the pill has the focus.

**5. `vite.config.js`:** the built page is identical, all 26 files, with this file and with main's. The settings of `npm run dev` that I compared (server, packages, plugins, build) are the same too. Only Node's test runner sees the change.

**Also measured, which the handoff left open:** a start under 300 ms never dims a cover; with reduced motion the covers do not animate; contrast of the locked pill 10.9 and of the Stop pill 14.9.

**Broken on purpose, 5 of 5 noticed:** Play never refused; an old overview counts; a failed start keeps the lock; no claim during the set-up; the slot never says "open". The last two were in one build, told apart by which tests failed.

**Design gate.** I looked at `wizard-end` at all three sizes: Play is lit, no reason line, no notice; right. I also looked at `wizard`, grid, list, starting, Home open, other, confirm, menu, demo-message and steam-wait, each at one or two sizes, and compared the locked pill, the notice, the "Playing" badge and the buttons with `while-playing-b-other.png` and `while-playing-b-library.png`: they match. Every other picture was measured by its scenario, not looked at by me. The pictures are not in `real/`: only this report was to be committed.

## 5. Not run, and why
- The real app, a real game, Steam, Wine: not allowed in this run. So the stop keys, the real end of a game and a real reload are not tried.
- A real gamepad, VoiceOver, Safari's engine (the app uses it, the pictures are from Chrome), Windows and Linux: not available here.
- The cause of the old hang of `npm test`: not looked for. I ran the suite once and saw none.
- Contrast of the Library's locked buttons, the menu note and the wizard: not measured.

## 6. Traceability
REQ-LOCK-01 to 04, 06 to 13: covered on the page or in Rust as above. REQ-LOCK-05: covered except the stop keys, and see PL-T2. DR-LOCK-01 (Steam stays open after Stop): only the older tests. REQ-LOCK-14: nothing extra was found in the diff.

## 7. Residual risks and recommendations
- Fix PL-T1 soon: it is small, and since this item a stale page locks every Play, where before only Home did.
- A reload while a core is being downloaded shows no lock until the game opens (accepted, tech design R3).
- For the user to try: a console, a Windows and a Steam game, each with another game's Play pressed; Stop from the pill, the notice and the keys; a game with a launcher; restoring a backup while a game is open.
