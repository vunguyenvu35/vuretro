---
id: TEST-STEAM-STARTING-1-page-r2
status: final
date: 2026-12-28
author-role: tester
sources: screen-spec.md at ada884d (VSS-1 to 36), steam-starting.md at 3fd9322 (REQ-STEAMSTART-12 to 14, AC-ST-14 to 18), handoff r2
links: STEAM-STARTING-1; DEF-034 slice B; 2026-12-28-test-STEAM-STARTING-1-page.md (r1)
---
Role: tester

# Test report: STEAM-STARTING-1, the page only, r2
- Tested: head `0501339`, code `6d00022`, in clean `git archive` extracts. The worktree was clean and the head as handed over.
- One Mac, macOS arm64, headless Chrome. Estimate 30 minutes, actual about 15. No child agents.

- **Not covered: the code that came after it.** While this test ran, six commits landed on the branch (`dc98fee` to `7ade213`): Open Steam now shows its card above the setup card and the core download card (Q-05). That code changes the same files and was not tested here. The verdict below is for `6d00022` only, not for the head of the branch.

## 1. Verdict: PASS for the page at `6d00022`
No blocker or major defect is left; P1 to P6 are fixed. One minor defect is open (R1). **The item is not passed:** it must not be merged before the backend is joined and tested.

## 2. Checks
| Check | Result |
|---|---|
| `npm run build` | run: built, no warning |
| Unit tests of the handoff's section 2 | run: 488 pass, 0 fail |
| The item's 27 scenarios at 1280 x 800 and at 1000 x 640 | run: 54 ok |
| 38 neighbouring scenarios at 1280 x 800, 11 at 1000 x 640: quick exit, wait card, setup dialog, menus, Home, sidebar | run: 49 ok |
| Own sequences with a mock that sends any status, both sizes; the game-open and dialog-keys cases also at 1920 x 1080 and 1440 x 700 | run: R1 and the notes of section 4 |
| The fix broken in three places in a copy (P2, P3, a failure read in the dialog) | run: `lift`, `retry` and `dialog` each failed, as they should |
| `home:pad` | skipped: unsteady on `main` too (r1) |
| Whole `npm test`, other scenarios | skipped: scoped testing (CD-006) |
| cargo | skipped: no Rust changed, and not allowed |

## 3. Defects
| r1 | Now |
|---|---|
| P1, dialog shows nothing | **fixed.** The dialog says it at once, with Steam stopped and running; then "longer", the failure, Try again. It no longer says that the window is open |
| P2, Stop covered | **fixed.** Stop could be clicked in every case: card, notice and failure, Library and Home, four window sizes |
| P3, retry shows nothing | **fixed**, with Steam running, starting, stopping and stopped, from the card and from the menu |
| P4, "Steam is running" after it closed | **fixed**, in the card and in the dialog |
| P5, focus lost | **fixed**: import with sidebar and rail, for A and for the notice; empty Home |
| P6, wide sidebar | **fixed** at 231 and 440 px, with a message and with a game open |
| P7, two presses within milliseconds | open, not changed; trivial |

### R1, minor, open: on Home, a failure with a log sticks out behind Play's waiting card
- **Steps:** Home, Open Steam, then Play on a Steam game. The opening fails with a log while Play still waits.
- **Seen:** two cards on one place. 86 px of the failure card show above Play's card: title, X and two lines, cut in the middle of the text. Its Open Steam button and log are covered. Both sizes. Play's Stop waiting works.
- **Wanted:** VSS-21, one card in the place; Play's card wins there.
- **My r1 report was wrong here:** it said that this failure is hidden behind Play's card. That is so only without a log.
- Suggest: on Home the message card waits while Play's card is drawn, as it already does behind A.

## 4. Is there still a press that shows nothing?
Not found, apart from what was accepted for this round (A0, Q-05). Tried: the Add games menu in the Library and on Settings, Cores, Controls and Macros; a Steam game's menu; Home with and without a game; the dialog; the opening's failure card; the card of a failed Play; under one and two toasts; while Play waits; with the wide sidebar.

Three cases to know:
- **A failed Play's card** ("Steam was not ready") has Open Steam too. With Steam running, nothing changes for up to 3 s. This is A0, because the exception P3 names only the opening's own failure. A person will not see the difference between the two cards. For the Designer.
- That same card stays after Steam's window came; on Home it comes back after A. Its text is about the past Play and still true.
- **The status cannot be read at all** (`steam_status` is rejected): the card shows for a moment and goes when the press is answered. The backend should not do this; see section 6.

Also held: three presses in the dialog, one call. Not set up, busy and a plain error in the dialog: one toast, and the dialog is back at its start. An opening already "longer than usual" when the sign-in step comes. Signed in by itself during the opening: "Steam is ready", and after Close the card is there. Window at once, dialog closed in its first second: the card for the rest of that second. The notice waits for the dialog. Keyboard only in the dialog; no motion with reduced motion.

**Pictures.** I looked at six of my own: dialog "longer" and failed with a log, failure with a game open on Home, wide sidebar, toast over A on Home, and R1. All but R1 are as the spec says. On Home without a game a toast covers the lower part of A; title and bar stay visible. In the small window the failure's log path is cut and scrolls, as 6.1 allows.

## 5. Verdict per row
| Rows | Verdict |
|---|---|
| VSS-1, 3 to 6, 8, 9, 11 to 18, 22 to 25, 30, 31, 31b, 32 to 36 | PASS |
| VSS-2, 7, 10, 19, 20, 28, 29 | the page's part PASS; times, limits and memory wait for the backend |
| VSS-21 | PASS but for one row: Play's card with a failure on Home (R1, minor) |
| VSS-26, 27, V-M1, V-M2 | wait for the backend and the user's Mac |
| AC-ST-14, 15, 16, 17, 18 | PASS on the page |

VSS-28's T5d, the components notice and the core download card are covered by unit tests only.

## 6. What the joined test must cover
1. **The sign at the press, with the real backend:** within 100 ms from the menu, the dialog and the failure card; with Steam stopped, running, and closing.
2. **All times:** 3, 10, 30, 60, 120, 300 and 900 s; the update window; the window up to 30 minutes after "no window"; a sleeping Mac.
3. **Order:** `seq` over answers and events; the event "opening" before the answer of the press; double presses with a refused Uninstall (P7).
4. **`steam_status` never fails** during an opening, and each press ends in a window, a sign or a message (REQ-STEAMSTART-12).
5. **A real reload** in every stage, after a failure closed in the card and closed in the dialog, and after the notice was shown.
6. **The real first setup:** when the dialog reaches the sign-in step, is an opening reported or not; `ready` coming before the window; Steam closed at that step.
7. **Play and Open Steam failing together:** which card stays, whether the game's name and log are lost, and R1.
8. **The status `stopped`** arrives while "no window" shows, so that the text changes (P4).
9. **The notice:** once per run, gone 10 to 13 s after Steam stopped, a gap of 9 s, held after a failure.
10. **In the app's own web view:** `blur` and `focus` when Steam's window comes in front (the notice's 12 s), the focus on a clicked dialog button, and the measured heights above the Playing banner.
11. On the user's Mac: V-M1 and V-M2.

## 7. Not verified
The app and its web view, the real Steam, a real gamepad, a screen reader, another OS. The clock was moved by script. The disabled buttons of an import were disabled by script.
