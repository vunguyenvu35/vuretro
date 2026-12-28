---
id: TEST-STEAM-STARTING-1-page-r3
status: final
date: 2026-12-28
author-role: tester
sources: screen-spec.md (VSS-21, VSS-37, 6.1), the joined handoff, ui/src/lib/steamOpening.contract.json
links: STEAM-STARTING-1; 2026-12-28-test-STEAM-STARTING-1-page-r2.md
---
Role: tester

# Test report: STEAM-STARTING-1, the page on the joined branch, r3
- Tested: head `b87774e`, code `d6793c3`, in clean `git archive` extracts. The worktree was clean and the head as handed over.
- Three commits came on top while the test ran (`6091577`, `b45172c`, `31e3a23`). They change documents and Rust; the page and its scripts are the same, so this verdict holds for the page at `31e3a23` too.
- One Mac, macOS arm64, headless Chrome. Estimate 25 minutes, actual about 10. No child agents. Neither the app nor Steam was started.

## 1. Verdict: PASS for the page
No blocker or major defect. R1 is fixed. One new minor defect (R2). The Rust side, the real start and the verdict on the item belong to the other Tester.

## 2. Checks
| Check | Result |
|---|---|
| `npm run build` | run: built, no warning |
| Page tests of the handoff, with the contract | run: 493 pass, 0 fail |
| The item's 30 scenarios at 1280 x 800 and 1000 x 640 | run: 60 ok |
| 16 neighbouring scenarios at both sizes: wait card, quick exit, setup dialog, Home | run: 32 ok |
| The backend's 14 recorded statuses into the page's module in 3119 orders | run: 1 wrong end, the last status lost (R2) |
| The same statuses on the real page, and own sequences, both sizes | run: section 4 |
| Whole `npm test`, other scenarios | skipped: scoped testing (CD-006) |
| cargo, the app, Steam | skipped: the other Tester's part |

## 3. Defects
| ID | Weight | State |
|---|---|---|
| R1, failure behind Play's card on Home | minor | **fixed**: only Play's card is drawn; the failure is there again when it goes |
| P7, two presses within milliseconds | trivial | open, as before |
| R2, new, below | minor | open |

### R2, minor: when the page misses the end of an opening, "Opening Steam…" stays until someone presses
- **Steps:** an opening shows; its last status (`window`, `unknown`, `closed` or `noWindow`) does not reach the page.
- **Seen:** the card stays with no limit, because all limits are the backend's. A press of Open Steam reads the status again and puts the page right, but **that press opens nothing**: after a missed `window` the card goes within 1 s. The next press works. X hides the card; the menu row still says "Opening Steam…".
- **How it can happen:** `initSteam` does not wait until its listener is registered before it reads the status. A change between the two is missed. Read in the code, not seen; it needs a page load in just that moment.
- `31e3a23` sends again when the sending itself fails in the app. It does not cover this gap.
- Suggest: wait for the listener, then read. Reading the status now and then while the card shows would cover every cause.

## 4. What was tried
**Above the setup and the core download card (VSS-37).** PASS at both sizes, sidebar 224, 340, 440 and rail, and on Home.
- Overlap 0 px. Gap 10 px in the Library; on Home 10 px or more. The other card did not move. The X can be clicked.
- Where the cards do not meet (440 px; the core card also at 340), A keeps its usual place.
- When the other card goes, A is at its usual place. A due notice waits for the other card and then comes.
- With a failure beside the setup card, its Open Steam can be clicked, and the retry stands above the setup card. On Home with a game open as well, Stop can be clicked.
- On Home the setup card lies over Play. That is so without this item.

**R1.** Failure "closed" and "no window", with a log, both sizes: hidden behind Play's card, also after going to the Library and back; there again after Stop waiting. When the opening fails and then Play fails, Play's message stays, with the game's name and the log.

**A second opening right after the first ended.** After each of the four ends: one card in every frame, its own time, and it ends with its own window. In the module also 0, 300 and 990 ms after the end. If the first was hidden with X, the second shows.

**The recorded statuses.**
- In order: every stage, both failures, the late window and the notice show as they should.
- One moved to any later place, one sent twice, 3000 shuffles with the last status last: always the right end, and never one notice too many.
- One lost: right again with the next status. Until then the page shows the state before.

**Pictures.** I looked at four of my own: above the setup card in the Library and on Home, above the core card, and a failure on Home beside the setup card. They are as section 6.1 says.

## 5. Not verified
Tauri's own delivery of answers and events, the app's web view, a real reload, the real Steam, a real gamepad, a screen reader, another OS. The clock was moved by script. The components notice beside these cards is covered by unit tests only.
