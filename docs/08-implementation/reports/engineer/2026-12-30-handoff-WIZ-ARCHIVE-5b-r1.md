---
id: HANDOFF-WIZ-ARCHIVE-5b-r1
status: draft
date: 2026-12-30
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (11h, then "Step 5b" in 11g); docs/03-design/WIZ-ARCHIVE/screen-spec.md (S8, T40 to T43, VW20 to VW28d, 8b)
links: docs/04-wbs/context/WIZ-ARCHIVE.md; docs/05-quality/reports/tester/2026-12-30-test-WIZ-ARCHIVE-4b-r1.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE 5b r1
- Branch: `design/WIZ-ARCHIVE-5B`; `main` c63eb9e7 merged in (edc06d5c). Tested head: 140b7d61; after it only this report. Run on: macOS, one Mac.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped tests on a clean `git archive` extract of 140b7d61: passed (section 3).
- Page build (PRO-41): key `12f827866688d7c1`.
- Estimate 35 + 45 + 35 min; three runs (5b-1a, 5b-1b, 5b-2). No child agents. Context note updated: yes.

## 1. Done
| Part | Where | Commits (tests, code) |
|---|---|---|
| States and words of the question, gate of Next, assumed size with its margin | `pcarchive.js`, `pcwizard.js` | 7c83b10a, 6073b42e |
| The list; the answer; leaving; a new file waits for the last discard | `PcWizard.svelte`, `archiveFlow.js` (new), `api.js` | c8888c40, 18646b25 |
| **D-1 of the test of 4b:** `discard_pc_archive` is async with `blocking`, off the main thread | `src-tauri/src/commands/pc.rs` | c8888c40, 18646b25 |
| **D-2:** an answer test with the root `Pack`; and a test that a discard during the read waits (`answer_with` split off `resolve_pc_archive`, same behaviour) | `archive/job.rs`, `native_installer.rs` | 18646b25 |
| Two corrections of the Designer (VW28b to d) | `PcWizard.svelte` | 7c0c9ad0, 9857fa22 |
| Preview `#archive=ask` (extra word `busy`), page scenario, picture | `mock.js`, `scripts/ui-shots.archive.mjs`, `docs/03-design/WIZ-ARCHIVE/real/` | 18646b25 and later |
| Guides (REQ-WIZA-60, 61), TROUBLESHOOTING, CHANGELOG | `docs/09-user-guide/`, `CHANGELOG.md` | ad2de3b8 |

## 2. How to run and check
Page, in a clean worktree under `.claude/worktrees/` at the head:
```sh
export BUILD_ROLE=tester
tools/build-once.sh get
node scripts/ui-shots.mjs --out /tmp/wiz5b --size 1000x640 library:archive-ask
node --test ui/src/lib/{archiveFlow,pcarchive,pcwizard,pcwizard.render,layout,mock.registry,mock.overrides,gamepadNav,gamepadNav.hooks,appImports}.test.js \
  ui/src/components/uiDefects.style.test.js scripts/ui-shots.test.mjs scripts/ui-shots.archive.test.mjs scripts/docs-restructure.test.mjs
```
Run `get` before `node --test`: the page tests make a `node_modules/` with a cache in the worktree, and that changes the key.

Rust: the script of the handoff of 4b (`2026-12-30-handoff-WIZ-ARCHIVE-4b-r1.md`, section 2) with `P="-p vuretro-library -p vuretro-runner"`.

| ID | Tests |
|---|---|
| C1, C5 | `pcarchive.test.js` (names begin with C1, C5) |
| C2, C3, C8 | `archiveFlow.test.js` |
| C4, VW20 to VW28d | `library:archive-ask` (measures, real keys, a made-up pad); words in `pcarchive.test.js` |
| C6 | by reading the guides |
| C7 | `pcarchive.test.js`, `archiveFlow.test.js`, `library:archive-ask` |
| C9 | `commands/pc.rs`: `a_discard_does_not_run_on_the_main_thread` (reads the source) |

## 3. Self-check results — not a PASS confirmation
| Check | Result |
|---|---|
| Page tests, 14 files, extract | 287 passed, 0 failed |
| `library:archive-ask`, 1000 x 640, worktree | ok |
| fmt, clippy: library, runner, src-tauri, extract | ok |
| Tests: library, runner, extract | 1276 passed, 0 failed, 36 ignored |
| Tests: src-tauri, extract | 99 passed, 0 failed |
| Red first | 5b-1a: 13 of 76 with empty exports. 5b-1b: two files did not load, two tests failed. Designer's corrections: one source test, and VW28b and c on the page |
| **Not run red** | C9; the two Rust tests of D-2 and the lock were written after the code and then seen to fail with the Tester's two breaks; the unit test of `askProblems` |
| Breaks, page: no wait for the last discard; a second answer allowed; leaving without a discard | all caught |
| Whole `npm test`; core, play, settings, controls | skipped: not changed |

## 4. Deviations
1. Quitting while the question is open: the page discards nothing, the files go at the next start (11h).
2. `busy` during an answer shows its title only (confirmed, T90).
3. The keys of the list stay in it: the library behind the wizard took the Down key out of the list (found by the page scenario).
4. The old test "ask ends as a temporary failure" is replaced, as 11h says; the lines of the `io` test about the same text are gone.
5. Sizes under 1 MB are in KB on the result cards too (T41).

## 5. For the PM, not fixed
**The library behind the wizard still gets keys.** `Library.svelte`, `onkey`, listens on the window. Steps, tried in the preview: in the library click a game, press **+ Windows game**, then
- with the focus on a button of the wizard, press **Backspace** (Delete takes the same branch): the question "Remove “Sample Adventure”?" opens over the wizard. **For an imported game a question comes first; nothing is removed without a yes.** With several games picked the same question comes, by reading. For a Steam game vuretro asks nothing and calls Steam's uninstall, by reading; what Steam then shows was not tried.
- with the focus on no control (as after a click on empty space), press **Enter**: the game **starts at once**, without a question.

For the TA: ARCHITECTURE 5.3 (line 145) still says that the sweep and `resolve_pc_archive` are not in `main`.

## 6. Not verified
- The real app, a real archive, a real gamepad, WebKit: only Chrome. The cut of a long path at its start (`direction: rtl` with a `<bdi>`) should be looked at in the app.
- 1280 x 800 and 720 x 600: not looked at.
- The time of the async discard: not measured again.
- Linux and Windows.

## 7. After the test: the four minor findings (branch `design/WIZ-ARCHIVE-5B-FIX`, from 39096fcc)
Code head: bd7d2e62 (tests 95d3277f, code bd7d2e62); after it only documents. Page key: `2ec24c3c29d15de7`. `main` was not merged again.

| Finding | Cause and change |
|---|---|
| D-1 | While Svelte takes a component down, its state reads as it was before the event, so the unmount discarded a second time. Now only the unmount discards; `cancel()` closes |
| D-2 | The test of C9 searches only before `#[cfg(test)]` |
| D-3 | USAGE names "Install a Windows game…" and the button "+ Windows game" |
| D-4 | `archiveFlow.js`, `cancel`: an unpack that ends behind the box waits for the answer. The wizard is `inert` under any box; when the box has gone, the focus returns to the wizard. An unpack that **failed** behind the box shows its failure after either answer |

Found by the red run and fixed with D-4: B in the box closed it and opened it again at once.

| Check | Result (not a PASS confirmation) |
|---|---|
| Red first, page tests | 10 of 27 failed; 8 of them because `flow.cancel` did not exist |
| Red first, `library:archive-ask` on the old code | failed on D-4 and on B. It stopped there, so **its count of discards (D-1) was not seen red** |
| Breaks: no release at the unmount; result does not wait; failure does not wait; second box | all caught; the first by a test that reads the source |
| C9 with the synchronous command | seen to fail |
| Page tests, 15 files, clean extract of bd7d2e62 | 309 passed, 0 failed |
| `library:archive-ask`, 1000 x 640 | ok: 9 ways of leaving (Cancel, Esc, B at the question, the answer, the result) with one discard each; the box with a question and with a result, both answers |
| src-tauri, clean extract: fmt, clippy, tests | ok; 99 passed, 0 failed |
| Whole `npm test`; the other crates | skipped: not changed |

The scenario now takes about two minutes. Not verified: the real app, WebKit, a real archive or pad; the wizard closed by something other than its own buttons and keys was not driven on a page (it takes the same unmount).
