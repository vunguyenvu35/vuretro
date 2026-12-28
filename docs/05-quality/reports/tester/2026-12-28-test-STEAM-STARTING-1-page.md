---
id: TEST-STEAM-STARTING-1-page-r1
status: final
date: 2026-12-28
author-role: tester
sources: screen-spec.md (VSS-1 to 29), tech-design.md 3 to 5.1, steam-starting.md, the engineer's handoff of the page's part
links: STEAM-STARTING-1; DEF-034 slice B; docs/08-implementation/reports/engineer/2026-12-28-handoff-steam-starting-1-ui.md
---
Role: tester

# Test report: STEAM-STARTING-1, the page only, r1
- Tested: head `7fb4322`, code `bafbd71`, in clean `git archive` extracts. `main` for comparison: `876b1c8`. One Mac, macOS arm64, headless Chrome, load 30 to 80.
- The worktree was clean at the start. Three commits of others came on top during the test (`7fe4f2e`, `1bbd756`, `b645a29`): documents only, the code is the same. The VSS rows below are read as in `b645a29`.
- Estimate 40 minutes, actual about 20. No child agents.

## 1. Verdict: FAIL
Two major defects: Open Steam in the sign-in dialog shows nothing at all, and the failure card can lie over the Stop button of an open game. The rest of the page does what the spec says. This verdict is for the page only; the item gets its own test with the backend.

## 2. Checks
| Check | Result |
|---|---|
| `npm run build` | run: built, no warning |
| Unit tests of the handoff's section 2 | run: 476 pass, 0 fail |
| The item's 16 scenarios at 1280 x 800 | run: 16 ok |
| 9 of them at 1000 x 640 (`order` and Home `failed` added to the handoff's list) | run: 9 ok |
| 37 neighbouring scenarios: Steam menu, details, wait card, setup dialog, quick exit, Home, sidebar | run: 37 ok |
| Own sequences with a mock backend that sends any status (section 4) | run: the defects of section 3 |
| `home:pad`, 8 runs each in turn | run: `main` 3 of 8 failed, this change 2 of 8. Same message ("a held Right skipped tiles"). Unsteady on `main` too, so not from this change |
| Whole `npm test`, other ui-shots scenarios | skipped: scoped testing (CD-006) |
| cargo | skipped: no Rust changed, and not allowed in this task |

## 3. Defects
They are described here and not in files of their own, because this task allows one file. The PM gives the numbers.

### P1, major: Open Steam in the dialog "Sign in to Steam" shows nothing
- **Steps:** set Steam up until the dialog says "Sign in to Steam". Close Steam's window or quit Steam. Press Open Steam in the dialog.
- **Seen:** no card, no text, no change in the dialog, for as long as the dialog is open; tried up to 121 s. The dialog goes on saying "Steam's window is open", which is then false. A failure shows only dimmed behind the dialog. After Close, the opening card is there.
- **Wanted:** a sign at once (REQ-STEAMSTART-01, VSS-1). This is the user's own complaint.
- **Against `main`:** worse when Steam is stopped, because `main` shows the toast "Starting Steam. Its window opens in a moment." With Steam running, `main` shows nothing either.
- **Cause:** `App.svelte` gives `steamSetup: steam.open || steam.running`, and `steamOpening.js` then draws nothing.
- **For the Designer first:** section 4 says the dialog's button follows the same rule; section 6 says A does not show during setup. At the sign-in step the setup is over. The spec must say what shows there.

### P2, major: the failure card covers the Playing banner and its Stop button
- **Steps:** press Open Steam, start any game while it opens (S4 invites to: "You can keep using Vuretro"), and let the opening fail.
- **Seen:** the failure card lies over the banner, in the Library and on Home, at both sizes. The banner cannot be seen, and a click on the place of Stop reaches the card. Closing the card gives the banner back. The stop keys were not tried.
- **Wanted:** VSS-21 and section 6: on Home the Playing banner keeps the slot "because of its Stop button". For off Home the spec does not say what happens, as both cards are bottom right.
- **Against `main`:** not possible there; a message card came only after a game had ended.
- **Related:** on Home a failure during Play's waiting card is drawn too, hidden behind that card. It is seen when Play's card goes.

### Minor
| # | What | Note |
|---|---|---|
| P3 | On the "no window" failure card, a press of Open Steam takes the card away and then nothing shows for up to 3 s; the menu row says "Open Steam" | as written in A0, but it is a retry after a failure. Suggest: show the card at once when the press comes from the failure card |
| P4 | F2 goes on saying "Steam is running" after Steam was quit | the page knows it (`state: stopped`) |
| P5 | VSS-14, last resort: with Add games and "…" disabled (an import), or on an empty Home, the focus goes to nothing | rule added at `7fe4f2e`, after the handoff; the Designer saw it in the code, now confirmed on the page |
| P6 | At 1000 px, a sidebar wider than 230 px puts the opening card over the left part of a message card: 70 px at 300, 210 px at 440 | section 10 says "can come near"; the default is 224 |
| P7 | Steam runs, Open Steam and then Uninstall are pressed before the first status arrives, and Uninstall is refused: the card never comes for that opening | needs two presses within milliseconds; trivial in practice |

### Spec question, no defect
On Home with a game open, Open Steam shows nothing but the changed menu row, which can be seen only by opening the menu again. Section 6 accepts this. `main` showed a toast there when Steam was stopped. It is one more press that seems to do nothing, so the Designer should confirm it.

## 4. Own cases that held
- Older answers after newer events, an older failure, an older notice after `shown`: ignored.
- A second press before any answer, at `quiet`, at `opening`, hidden, at `slow`: one call, one card. After the window came, a press opens anew.
- Steam ends at once: F1. A plain error: one toast, no card left. Not set up: toast, and the row reads "Set up Steam…".
- F2 closed, then a late window: the notice comes, the failure does not come back.
- 14.8 minutes: S4 stays. F2 still there 30 minutes later.
- Loaded in each stage, in the Library, and in `slow` on Home: the right card or none.
- Notice behind another app for 10 minutes: still there, then its 12 s. Held by the pointer, then Home: its time goes on.
- Keyboard only: Tab, Enter on the row, focus on "…", 17 Tabs to the X, Enter hides the card, Esc does nothing to it.
- Reduced motion on Home: 0 animations.
- Unchanged against `main`: Open Steam and Uninstall with Steam running. Changed on purpose: after the press the focus is on "…", not nowhere.

**Texts.** S1 to S3, B0 to B2 and F1 were true in every case tried. S4 says "may". F2 is untrue in P4, and the dialog's own text in P1. When Play and the opening fail together, the later failure replaces the other: the game's name and its log can be lost. Look at this with the real order of events.

**Pictures.** I looked at the rail, failure, notice with a game open and small Home pictures, and at my own of the dialog, the failures, the keyboard and reduced motion. Place, size, wrapping and texts of the cards agree with `mockup/board.png`. The rest of the 17 were measured by the scenarios, not looked at by me; the Designer looked at them.

## 5. Verdict per VSS row
"Page PASS" means that the page does its part with the mock, and the backend's part waits.

| VSS | Verdict | VSS | Verdict |
|---|---|---|---|
| 1 | **FAIL** from the dialog (P1); PASS from the menus | 16 | PASS |
| 2 | page PASS; the 3 s wait for the backend | 17 | PASS |
| 3 | PASS | 18 | PASS |
| 4 | PASS | 19 | page PASS; override and "found running" wait for the backend |
| 5 | PASS | 20 | page PASS; the 10 to 13 s and the 9 s gap wait for the backend |
| 6 | PASS | 21 | **FAIL** (P2) |
| 7 | page PASS; the 120 s wait for the backend | 22 | PASS, lowest 6.09:1 |
| 8 | PASS | 23 | PASS in the page; no screen reader |
| 9 | PASS | 24 | PASS |
| 10 | page PASS; limits and log wait for the backend | 25 | PASS |
| 11 | PASS | 26 | waits for the backend |
| 12 | PASS, with a fake pad | 27 | waits for the backend |
| 13 | PASS | 28 | page PASS for T13 and T4; T5d by unit test only |
| 14 | **FAIL**, last resort only (P5, minor); the rest PASS | 29 | page PASS; what is remembered waits for the backend |
| 15 | PASS | V-M1, V-M2 | wait for the user's Mac |

## 6. What the joined test must still cover
- P1 and P2 again, with the real order of events; the card within 100 ms of the press with the real backend.
- All limits: 3, 10, 30, 60, 120, 300 and 900 s, and the late window.
- `seq` over answers and events, with a real reload in every stage.
- Play and Open Steam failing together: which card stays, and whether the log is lost.
- Quick double presses with a refused Uninstall (P7).
- `front` in the app's own web view: does it get `blur` and `focus` when Steam's window comes in front? The 12 s of the notice depend on it.

## 7. Not verified
The app and its web view, the real Steam, a real gamepad, a screen reader, another OS. The clock was moved by script. The components notice and the core download card beside these cards were covered by unit tests only.
