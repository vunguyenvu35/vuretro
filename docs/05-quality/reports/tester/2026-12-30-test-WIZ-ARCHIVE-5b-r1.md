---
id: TEST-WIZ-ARCHIVE-5B-R1
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE)
---
Role: tester

# Test report: WIZ-ARCHIVE step 5b, round 1

Model: Claude Sonnet 5.6 (`claude-sonnet-5-6`). Date: 2026-12-30. No child agents; `test-runner` not used.

## Verdict: PASS
**Tree tested:** worktree `wiz-archive-5b`, branch `design/WIZ-ARCHIVE-5B`, head `39096fccda00ad866313ec0a14cda6e48981041c`, tree `ca834646d7a4ec58abc54606ce71bf9bf573c5e5` (code `140b7d61`), with main `c63eb9e7` merged in. Main was still `c63eb9e7` at the end. Page key `12f827866688d7c1`, taken with `get` (REUSED). Tested on a clean `git archive` extract.

0 blocker, 0 major, 4 minor. This is round 1 and no FAIL. One criterion is not met as written (criterion 3, "discarded once", defect D-1). The verdict does not cover the real app, WebKit, a real archive, a real gamepad, Linux or Windows.

## Criteria
| Criterion | Result | Evidence |
|---|---|---|
| 1. Scoped Rust set and page tests | PASS | See Checks |
| 2. VW20 to VW28d at 1000 x 640 and 1280 x 800 | PASS | `library:archive-ask` ok at both sizes. My measures at both: rows 44 px, gaps 6, list on the column edges, button 12 px under it, no sideways scroll |
| 2. One, two, five and more than five rows | PASS | 1, 2, 5: no scroll. 7 rows (the backend sends at most 5): content scrolls 34 px at 1000 x 640 and 2 px at 1280 x 800 |
| 2. Long paths | PASS | Folders differing only at the end, Vietnamese names, a last folder wider than the row, `<b>&amp; "x"` in a name: file name never cut, full path in `title`, one line |
| 2. Mouse, keyboard only, pad only from the file button to the end | PASS | All three reached Done and closed the wizard; the install got the chosen job and path. Mouse hits at the corners and middle of a row. Keyboard on the Install step needs 41 Tabs to Summary (observation 2) |
| 2. "None of these", `busy` and again, failure after the answer | PASS | Job discarded and no answer sent; T43 and focus on the file button. `busy` twice then success, and `busy` then "None of these". `io`, `not_readable` and a plain string end in the notice, Next off |
| 2. Answer that comes late | PASS | After Cancel, Esc and B with the answer pending, then success, `busy` or `io`: nothing comes back. A late unpack reply after a cancel is discarded once. "Choose another file" is off while an answer is pending |
| 3. Leaving discards | PASS | Cancel, Esc, B, another file, from the question and from the result: the files are asked to go every time. Quit: by reading, the page sends nothing and the next start sweeps |
| 3. Discarded **once** | **not met (minor, D-1)** | Every way that closes the wizard sends the discard twice |
| 3. A new unpack waits; closing never waits | PASS | Discard held open: same wizard, new wizard, after "None of these", after a cancelled wait, after a rejected discard, two picks in a row. No `inspect` before the discards ended; the wizard closed at once |
| 4. D-1 of 4b fixed | PASS (test ineffective, D-2) | `discard_pc_archive` is `async` with `blocking` (read, compiled, clippy clean). The window was not seen in the app |
| 4. D-2 of 4b fixed | PASS | With the root forgotten at the answer, `a_picked_game_keeps_the_root_of_the_question` fails |
| 5. Guides and CHANGELOG | PASS but one sentence (D-3) | Formats, 5 rows, 2 GB, margin, 500,000 entries, warning rule match the code. "Cmd+Q asks during unpacking": by reading. No "not available in this build yet" left where a person sees it |
| 6. Library behind | Not made worse | Keys in the list and during an answer stay in the wizard: Backspace opened nothing, Down stayed in the list. The logged fault remains from buttons and from the page body |

## Defects
### D-1 (minor): closing the wizard discards the same job twice
- Steps: get the question or the result card, then press Cancel, Esc or B.
- Seen on the built page with the calls counted: `discard_pc_archive` twice with the same job, in all of question, result and answer pending. "Choose another file" and "None of these", which do not close, send it once.
- Cause (likely, by reading, not proven by a rebuild): `cancel()` releases and closes in one go; the new `releaseArchive()` in the `onMount` teardown then still sees the old state (Svelte 5.57).
- Effect: none seen. `discard_pc_archive` of an unknown job does nothing (read). C2 of the design says "once"; the unit tests and the page scenario do not see it.

### D-2 (minor, test gap): the test for the async discard (C9) cannot fail
- Steps: in `src-tauri/src/commands/pc.rs` make `discard_pc_archive` synchronous again, run `cargo test --manifest-path src-tauri/Cargo.toml a_discard_does_not`: **1 passed**.
- Cause: `src.find("pub async fn discard_pc_archive(")` finds that same string inside the test (the file includes itself), and the text after it holds both strings the test looks for.
- Effect: nothing guards the fix of D-1 of 4b. C9 should not be counted as covered. The handoff says it was never run red.
- Fix idea: search only the part before `#[cfg(test)]`.

### D-3 (minor): USAGE names a menu entry that does not exist there
- `docs/09-user-guide/USAGE.md` line 52, added by this step: "**Add games ▸ Add a Windows game from its installer…**".
- The Add games menu (the "…" beside the button) says "Install a Windows game…". "Add a Windows game from its installer…" is in the right-click menu on empty space in the library; there is also the button "+ Windows game".

### D-4 (minor): the question takes an Enter while "Stop unpacking?" is open over it
- Steps: archive of 2 GB or more, press "Cancel unpacking", and let the unpack finish while the box is open. Press Enter.
- Seen: focus had moved from "Keep unpacking" to the first row behind the box. Enter answered the question ("Installer found") and the box stayed open.
- Also: "Stop and delete" then does nothing (no cancel, no discard); the question stays although the box said the files are deleted.
- Effect: an answer the person did not see; nothing is installed or lost, and the person can still choose another file or cancel. The result card of 5a behaves the same way (read), so only the question part is new.

## Observations (not counted as defects)
1. Choosing a `setup.exe` from the question leaves the focus on the page body, where Enter goes to the library behind (the logged fault). The result card of 5a does the same.
2. On the Install step the focus is on the body and Tab walks through the library behind the wizard. Older than this step.
3. Enter held past the answer goes on: the focus moves to Next and the key repeat presses it, as far as the install (seen with made repeat events). The `e.repeat` guard covers the list only. Next buttons of older steps also take repeats.

## Checks
| Check | Result |
|---|---|
| `tools/build-once.sh get` | run: REUSED, key `12f827866688d7c1` |
| `cargo fmt --all --check`, and `src-tauri` | run: ok |
| clippy `-D warnings`: library, runner | run: ok |
| tests: library, runner | run: 1276 passed, 0 failed, 36 ignored |
| clippy `-D warnings` and tests: `src-tauri` | run: ok; 99 passed, 0 failed |
| page tests, the 14 files of the handoff | run: 287 passed, 0 failed |
| `library:archive-ask`, 1000 x 640 and 1280 x 800 | run: ok, ok |
| my page cases | run through `ui-shots.mjs` in a second copy of the extract: the scenario file replaced by mine, the seven archive calls of the mock hooked in the built bundle |
| pictures | looked at: list, long paths, seven rows, box over question |
| whole `npm test`; core, play, settings, controls, procon | skipped: not changed |
| real app, real archive, Wine, Linux, Windows | skipped: not allowed or not possible here |

Rust ran as one script under one hold, sources touched first, temporary HOME for cargo. `pgrep -lx SecurityAgent` showed nothing around the browser runs.

## Breaks (extract only)
| # | Break | Result |
|---|---|---|
| 1 | The game's folder forgotten at the answer | caught |
| 2 | The discard synchronous again | **not caught** (D-2) |
| 3 | A reply that comes after leaving is not discarded | caught (2 tests) |
| 4 | No discard when the wizard closes by other means (teardown line removed) | **not caught** by the 4 page test files run (91 passed). The page scenario does not count discards (read) |
| 5 | "None of these" keeps the files | caught (C3) |

The clean code was restored and the two narrow tests rebuilt and passed before the lock was given back.

## Not verified
- The real app: the async discard with the real window, the path cut in WebKit, quitting with the question open, a real gamepad, real key repeat.
- A real archive that ends in a question, and `resolve_pc_archive` through Tauri.
- 720 x 600. Pad, keyboard and leaving cases at 1280 x 800 (run at 1000 x 640 only).
- Closing the window by the system while the question is open (by reading only).

## State left
Worktree clean at `39096fcc`; nothing changed or committed. My scratch folder is removed. The shared cargo folders now hold builds from my extract, so the next build must touch its sources first, as PRO-40 says. The app's data folder was not touched, the app was not started, nothing was installed. About 13 minutes of work.
