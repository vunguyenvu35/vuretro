---
id: SPEC-STEAM-STARTING
status: approved (built: merged to main as 1174783 on 2026-12-29 after the Tester's PASS; the stakeholder's own checks AC-ST-A1 to A3 open). Approved 2026-12-28 by the stakeholder, "Duyệt" (section 1), except the lines marked "added by the TA's design"; the lines marked "(D-04)" were decided on recommendation after the page test, approved in advance by the user's word of 2026-12-28 (CD-046 section 8), and are in the final review
date: 2026-12-28
author-role: ba
revised: 2026-12-28 (TA), REQ-STEAMSTART-06 and -07, AC-ST-08 and -09, Q-02 to Q-04. Same day (BA), these checked; the unreadable list without a UI process added (REQ-STEAMSTART-06, AC-ST-10); the limit for an unrecognised window that is not on the screen written out (REQ-STEAMSTART-07, AC-ST-09); AC-ST-08 made more exact; approval recorded. Same day (BA), after the page test: the lines marked "(D-04)" in REQ-STEAMSTART-02, -06, -09, AC-ST-02 and -07, and REQ-STEAMSTART-12 to -14, AC-ST-14 to -18, Q-05, Q-06. 2026-12-29 (BA), after the merge: the Engineer's lines in REQ-STEAMSTART-06 and -09 checked and reworded; the other half of ruling R8 added to REQ-STEAMSTART-06 and -07; AC-ST-19 added; the lines of Q-05 confirmed
sources: >
  the stakeholder, 2026-12-28, relayed by the coordinator: "bấm open steam nhưng không lên", "Có bấm lại", "Làm luôn thông báo Steam
  đang mở", and "Duyệt, hiện suốt" (the screens); docs/03-design/STEAM-STARTING-1/screen-spec.md (Designer);
  docs/03-design/STEAM-STARTING-1/tech-design.md (TA); ADR-013 (Accepted 2026-12-28); docs/01-business-analysis/spec/steam.md (REQ-STEAM-13, -14, -24).
  The BA ran nothing. No restricted source was read (nothing to log in CLEANROOM-LOG.md)
links: STEAM-STARTING-1; DEF-034; docs/01-business-analysis/spec/steam.md; docs/04-wbs/context/STEAM-STARTING-1.md
---
Role: ba

# Steam is opening: the person sees it from the press until Steam's window is there (STEAM-STARTING-1)

This spec says what must be true. How it looks, the exact texts (S1 to S5, F0 to F4, DT0 to DT6) and the measures (VSS-1 to VSS-37) are in the [screen spec](../../03-design/STEAM-STARTING-1/screen-spec.md). The notice about the Dock and menu bar fix is not here: it is REQ-STEAMPATCH-38 in steam-engine-patch.md.

## 1. Problem and decisions

After a press on Open Steam, nothing showed for about a minute (one start on the stakeholder's Mac, 2026-12-28). It was taken for a failure, and Open Steam was pressed again.

| ID | Decision | Source |
|---|---|---|
| D-01 | A card "Opening Steam…" stays for the whole wait (option A of the screen spec, section 11) | the stakeholder, 2026-12-28, "Duyệt, hiện suốt" |
| D-02 | Told to the stakeholder on top of the screens, before that answer: the card may go while Steam's window is still black; while Steam updates itself the app waits longer, at most 15 minutes, before it says that Steam did not open; if Steam is not set up or is busy, the existing messages stay; if the window cannot be recognised, the card goes about 30 s after Steam's own UI process started, without claiming a failure | relayed by the coordinator, same day |
| D-03 | **This spec is approved.** They were told: the card shows at once for Open Steam and for an uninstall through Steam, and Play keeps its own card; "longer than usual" after 2 minutes; a clear message with a retry button if Steam closes or never shows a window; the existing messages when Steam is not set up or still being set up; at most 15 minutes while Steam updates itself; about 30 s when a Steam window on the screen is not recognised, except that a minimised one or one on another Space can keep the card up to 5 minutes and then bring the "no window" message; the times rest on one start and may change after measuring. **Not told, so not part of the approval:** the lines marked "added by the TA's design" | the stakeholder, 2026-12-28, "Duyệt", to "Duyệt đặc tả thông báo Steam đang mở?" (in chat, relayed by the coordinator) |
| D-04 | **Changes after the page test.** A retry from a failure card, and a press in the dialog "Sign in to Steam", show the sign at once; the dialog does not say that Steam's window is open; no card of this item covers the Stop button of an open game; the "no window" message does not say that Steam is running after it has closed. The user has not seen these points one by one | [page test](../../05-quality/reports/tester/2026-12-28-test-STEAM-STARTING-1-page.md) (P1 to P4, spec question) and screen spec 3, 4.1, 6.1. Decided on recommendation, approved in advance by the user's word of 2026-12-28 (CD-046 section 8); in the final review |

Words:
- **Opening**: from the press of Open Steam or Uninstall in Steam until one of the ends in section 2.
- **Steam's window**: the sign-in window or the main window; for Uninstall also Steam's own question. Steam's small update window and the menu-bar item do not count.

## 2. Requirements

- **REQ-STEAMSTART-01** (D-01): **The card shows at once.** When Steam does not run, a press on Open Steam or Uninstall in Steam shows the card immediately, before any other work of the start (such as the waits of DEF-034). Uninstall has its own text, S3.
- **REQ-STEAMSTART-02** (screen spec 3): **No card when there is nothing to wait for.** When Steam already runs and its window comes within 3 s, no card shows. If it has not come after 3 s, the card shows.
  - **Two exceptions (D-04)**, because the person has already seen it not work. The sign shows at once, also when Steam runs, and for at least 1 s:
    - Open Steam pressed while a failure card shows, from its button or from a menu: the opening card takes its place, with no moment without a sign;
    - Open Steam pressed in the dialog "Sign in to Steam": the dialog itself shows the sign (REQ-STEAMSTART-13).
- **REQ-STEAMSTART-03** (D-01; screen spec 3, 4): **The card stays for the whole wait.**
  - It does not go on a timer, and not because Steam's process has started. The menu row says the same as the card.
  - The person can go on using vuretro, change page, or hide the card. Hiding it does not stop Steam, and a failure is still shown.
  - After a reload of the page the card is back with its true time.
  - Another press during an opening joins it: Steam is not started again, the time does not restart, and a hidden card shows again. Uninstall pressed during an Open Steam changes the text to S3.
- **REQ-STEAMSTART-04** (D-02; TA design 2): **The card goes when Steam's window is there**, with no message.
  - A minimised window, or one on another Space, counts.
  - A window that is there but still black counts too. vuretro cannot tell the difference.
  - macOS must not ask for a permission. vuretro never reads the titles or the content of windows.
  - How Steam's window is recognised (its owner and its size) is a **hypothesis** until the first look on the stakeholder's Mac, Q-01.
- **REQ-STEAMSTART-05** (screen spec 3): **Longer than usual.** After 120 s without the window the card stays and its text becomes S4. This is information, not a failure. The 120 s rest on one measured start.
- **REQ-STEAMSTART-06** (D-02; REQ-STEAM-24; TA design 3): **Two failures**, each in a message card that stays until the person closes it. It has an Open Steam button, and the log row when there is a log.
  - **Steam closed (F1):** Steam could not be started, or it was completely gone for 10 s with no window seen. A shorter gap is not a failure, because Steam restarts itself when it updates.
  - **No window (F2):** Steam runs, but no window came within 300 s. The 300 s stand still while Steam's update window shows. Even then the message comes at the latest 15 minutes after the press (Q-02). Time in which the Mac sleeps does not count.
  - **Added by the TA's design, 2026-12-28; not part of the stakeholder's approval:** if the Mac does not let vuretro read its list of windows, an update cannot be seen. As long as Steam's UI process has not come, F2 then waits until 15 minutes (900 s) after the press. Once that process has come, REQ-STEAMSTART-07 applies.
  - F2 is not shown when, at that moment, Steam's UI process runs and a window of Steam that vuretro does not recognise is on the screen. The card then goes without a message (REQ-STEAMSTART-07). The update window is not meant here: it shows while the UI process does not run.
  - **Added by the TA's design, 2026-12-28 (ruling R8, tech design 5.3); not part of the stakeholder's approval:** when the time for F2 comes, vuretro says only what its last look found:
    - Steam itself is gone, although its Wine server still runs: F1 (closed), not F2;
    - the look itself failed: no message, the card goes (REQ-STEAMSTART-07);
    - F2 only when that look found Steam running.
  - If the window comes within 30 minutes after F2, the message goes by itself.
  - After a reload of the page, a message that was not closed or replaced is back.
  - (D-04) If Steam closes while the "no window" message shows, the message says that Steam is closed (F4). It never says that Steam is running when vuretro knows that it is not.
  - (D-04) Starting a game also takes the message away, as every message card today. In the dialog "Sign in to Steam" the failure shows in the dialog (REQ-STEAMSTART-13).
  - Each opening ends with at most one message. The old short messages for these cases no longer show (screen spec 7).
- **REQ-STEAMSTART-07** (D-02; TA design 2): **When vuretro cannot tell.** No failure is claimed, and the notice of REQ-STEAMPATCH-38 can still follow (Q-04). The card goes:
  - 60 s after Steam's UI process was first seen, if the Mac does not let vuretro read its list of windows. The stakeholder was told about 30 s (D-02); changed after the first real start, where the window came 39 s after that process: decided on recommendation, approved in advance by the user's word of 2026-12-28 (CD-046), for the final review;
  - when Steam's UI process runs and a window of Steam that does not fit the rule (Q-01) has been on the screen for 30 s in a row (TA ruling, Q-03). A slow start without any window keeps its card;
  - when the time for F2 comes and vuretro's last look failed, so that it does not know whether Steam runs. Added by the TA's design (ruling R8), not part of the stakeholder's approval.

  Limit: if the window that does not fit the rule is minimised or on another Space, vuretro does not notice it. The card then stays up to 5 minutes, and F2 shows although Steam has a window (D-03).
- **REQ-STEAMSTART-08** (D-02; REQ-STEAMPATCH-39): **What is not a failed opening.** If Steam is not set up or is busy, the card goes and the existing message shows. If vuretro quits or the start is given up, nothing shows.
- **REQ-STEAMSTART-09** (screen spec 6): **Never two cards in the same place.**
  - Play's own card comes before the opening card: the wait goes on behind it, and there is no moment without a sign between the two. On Home the card of a failed opening waits behind Play's card too.
  - The setup card and the core download card keep their place. The opening card does not wait for them: it stands above them where they would meet (Q-05). The notice of REQ-STEAMPATCH-38 waits until they are gone.
  - (D-04) The banner of an open game keeps its place too, and the opening card stands above it (REQ-STEAMSTART-14).
- **REQ-STEAMSTART-10** (TA design 2, 7): **Nothing is kept.** An opening is not stored on disk. `steam.log` gets at most 20 lines per opening about Steam's own windows (owner, size, on screen or not, time) and nothing about other apps. vuretro looks for the window only during an opening, and after F2 as above.
- **REQ-STEAMSTART-11**: **User guide.** `PC-INSTALL.md`, "To open Steam", says in one sentence that opening can take a minute or more and that a card shows until Steam's window is there.
- **REQ-STEAMSTART-12** (D-04; page test P1, P3 and spec question): **No press of Open Steam shows nothing.** Wherever Open Steam is pressed (a menu, a game's menu, a card, the dialog; in the Library, on another page or on Home; with or without a game open), within 3 s the person sees one of these: Steam's window, a sign that Steam is opening, or a message why not.
  - Play's own card for a Steam game counts as such a sign.
  - This holds also while the setup card or the core download card shows: that card keeps its place, and the opening card stands above it (Q-05; screen spec 6.1).
- **REQ-STEAMSTART-13** (D-04; page test P1; screen spec 4.1): **The dialog "Sign in to Steam" says itself what happens.**
  - It stays open. From the press it shows that Steam is opening, then "longer than usual", or the failure with Try again. The limits are those of REQ-STEAMSTART-05 to -07.
  - **It never says that Steam's window is open.** vuretro does not know that at this step: in the first measured start the window came 39 s after the sign that the old text relied on. The text tells the person where to sign in, and that the window can take a minute.
  - Closing the dialog does not stop the opening: the card takes over at once. A failure that was read in the dialog is not shown a second time.
- **REQ-STEAMSTART-14** (D-04; page test P2; screen spec 6.1): **The Stop button of an open game is never covered** by the opening card, the notice of REQ-STEAMPATCH-38 or the failure card. The game's banner keeps its place, and these cards stand above it, on Home and elsewhere. They take no focus from the game. The short messages (toasts) that can lie over the banner for a few seconds are as before and not part of this rule (Q-06).

## 3. Acceptance criteria

Automated, with a stand-in Steam and a stand-in clock. The times belong to vuretro's backend; VSS criteria are measured on the page.

| ID | Covers | Given / When / Then |
|---|---|---|
| AC-ST-01 | -01 | Given Steam does not run, When Open Steam is pressed, Then the opening is announced before the engine is chosen and before any wait. The same for Uninstall in Steam, with S3. VSS-1, VSS-15 |
| AC-ST-02 | -02 | Given Steam runs, When the window comes at 2.9 s, Then no card was shown; When there is no window at 3 s, Then the card shows. VSS-2. The two exceptions (D-04) are AC-ST-15 and AC-ST-16 |
| AC-ST-03 | -03 | Given an opening, When Steam's process runs but no window is there, Then the card stays. When the card is hidden, the page is changed or the page is reloaded, Then the opening and its time go on. VSS-9, -11, -13, -14 |
| AC-ST-04 | -03 | Given an opening, When Open Steam is pressed again, Then Steam is not started again and the time does not restart. When Uninstall is pressed, Then the text is S3. VSS-12 |
| AC-ST-05 | -04 | Given lists of windows with, one at a time: the sign-in window; the main window; Steam's question for Uninstall; the main window minimised; the main window on another Space, Then each counts. Given the update window, a Steam toast, or a window of another prefix, Then none counts. When a window counts, the card goes with no message. VSS-8 |
| AC-ST-06 | -05 | Given no window, Then at 119 s the text is S2, at 121 s S4, and no failure shows. VSS-7 |
| AC-ST-07 | -06 | Given the start fails, or Steam is gone for 10 s with no window seen, Then F0 and F1 show once and stay until the person closes them, opens Steam again or starts a game (D-04). Given Steam is gone for 9 s and comes back, Then no failure shows. VSS-10 |
| AC-ST-08 | -06 | Given Steam runs with no window for 300 s, Then F0 and F2 show once. Given the update window shows for 5 minutes in between, Then F2 comes 10 minutes after the press. Given it never goes, Then F2 comes 15 minutes after the press (Q-02). When the window comes after F2, Then the message goes by itself. VSS-10, -27, -29 |
| AC-ST-09 | -06, -07 | Given Steam's UI process runs and a window of Steam that does not fit the rule is on the screen, When 29 s have passed, Then the card is still there; When 30 s in a row have passed, or the time for F2 comes earlier, Then the card goes and no failure shows. Given that window goes after 20 s and comes back, Then the 30 s start again. Given that window is minimised or on another Space the whole time, Then the card stays and F2 shows at 300 s. Given the UI process runs and no window of Steam is on the screen for 200 s, Then the card stays |
| AC-ST-10 | -06, -07 | Given the list of windows cannot be read, When 60 s have passed since Steam's UI process was first seen, Then the card goes and no failure shows. VSS-26. **Added by the TA's design, not part of the stakeholder's approval:** Given the list cannot be read, Steam runs and its UI process does not come, Then no failure shows at 300 s, and F0 and F2 show at 900 s |
| AC-ST-11 | -08 | Given Steam is not set up, or is busy, When Open Steam is pressed, Then the existing message shows and no card stays. VSS-28. Given vuretro quits during an opening, Then nothing shows |
| AC-ST-12 | -09 | Given an opening, When Play is pressed on a Steam game, Then exactly one card shows at every moment. VSS-16, VSS-21 |
| AC-ST-13 | -06, -10 | No message contains a path (except the log row), a program name or a reason code. The log has at most 20 window lines per opening, without titles and without other apps. No stored file changes. VSS-25 |
| AC-ST-14 | -12 (D-04) | Given each place that has Open Steam (Add games menu, a Steam game's menu, a message card, the dialog "Sign in to Steam"), in the Library, on another page and on Home where the place exists, with and without a game open, and with Steam stopped and Steam running without a window, When Open Steam is pressed, Then at most 3 s later a sign that Steam is opening, or a message, is visible without opening a menu. The same while the setup card or the core download card shows (Q-05). VSS-37 |
| AC-ST-15 | -02, -12 (D-04) | Given a failure card shows, with Steam running and with Steam stopped, When Open Steam is pressed, Then the opening card has taken its place at most 100 ms later, with no moment without either, and it stays at least 1 s. VSS-34 |
| AC-ST-16 | -02, -13 (D-04) | Given the dialog "Sign in to Steam", with Steam stopped and with Steam running, When Open Steam is pressed, Then the dialog shows at most 100 ms later that Steam is opening, and one start is asked for. In no state does the dialog say that Steam's window is open. Given a failure, Then it shows in the dialog with Try again. Given the dialog is closed during the opening, Then the card shows at once and nothing is started again. VSS-30, -31, -31b |
| AC-ST-17 | -14 (D-04) | Given a game is open, When the opening card, the notice or the failure card shows, in the Library and on Home, at 1280 x 800 and 1000 x 640, Then it overlaps the game's banner by 0 px and a click on Stop reaches Stop. VSS-32, -33, -36 |
| AC-ST-18 | -06 (D-04) | Given the "no window" message shows, When Steam closes, Then the text is F4 and no text says that Steam is running. VSS-35 |
| AC-ST-19 | -06, -07 (added by the TA's design, R8) | Given Steam itself is gone but its Wine server still runs, When 300 s have passed, Then F1 shows and not F2. Given every look fails, When 900 s have passed, Then the card goes and no failure shows. Tests: `at_the_limit_a_steam_that_is_gone_is_closed_and_not_running_without_a_window`, `an_opening_whose_looks_always_panic_still_keeps_its_limits` |

The other VSS criteria of the card (place, size, contrast, focus, screen reader, motion) are pass/fail as the screen spec states them. VSS-17 to VSS-20 belong to the notice (AC-25).

On the stakeholder's Mac, with their own press:

| ID | Covers | Given / When / Then |
|---|---|---|
| AC-ST-A1 | -01, -03, -04 | Given Steam is closed, When they press Open Steam, Then the card is there from the press until Steam's window, and goes at most about 1 s after it (V-M1) |
| AC-ST-A2 | -04 | During that start macOS asks for no permission (V-M2) |
| AC-ST-A3 | -04, -06 | The log of that start names the owner and size of Steam's windows (Q-01). Steam's own update and a sleeping Mac are recorded if they occur, otherwise reported as **not verified** |

REQ-STEAMSTART-11 is checked by reading.

## 4. Architecture

It changes a contract between modules: the Steam status gets three fields, and there is one new command (ADR-013, accepted by the stakeholder, 2026-12-28). No stored format changes.

## 5. Not in this item

- Play's own waiting card, and the setup's steps.
- Making Steam open faster, or telling a black window from a drawn one.
- A percentage, a countdown, or a button that stops Steam.

## 6. Open questions

| ID | Question | For | Answer, or what holds until then |
|---|---|---|---|
| Q-01 | Do the owner and size rules fit the real Steam: sign-in, main and update window, and the uninstall question? | the Engineer's first run, with one start on the stakeholder's Mac | hypothesis; REQ-STEAMSTART-06 and -07 keep a wrong size from becoming a false failure, except for a window that is not on the screen |
| Q-02 | The stakeholder was told "at most 15 minutes" for a Steam that updates itself. The design adds up to 15 minutes to the normal 5, so the message can come 20 minutes after the press. Is that right, or should 15 minutes be the whole limit? | the PM; then the TA | **Closed 2026-12-28:** 15 minutes from the press is the whole limit, as the stakeholder was told |
| Q-03 | They were told that the card goes after about 30 s "if the window cannot be recognised". The design does this only when the list of windows cannot be read. If the list can be read but the window has an unexpected size, the card can stay up to 300 s. Is that acceptable? | TA | **Closed 2026-12-28 (TA ruling):** the 30 s rule covers it too, as soon as such a window is on the screen (REQ-STEAMSTART-07) |
| Q-04 | Which end does the status report when the card goes by the 30 s rule? ADR-013 names only `window`, `closed` and `noWindow`. The notice of REQ-STEAMPATCH-38 must still follow. | TA | **Closed 2026-12-28 (TA):** `unknown`. It is not a failure, and the notice follows (ADR-013, clarified) |
| Q-05 | Open Steam pressed while the setup card or the core download card shows: the opening card waits behind it (screen spec 6), so only the menu row tells it. Should it stand above that card, as above the game's banner? | Designer | **Closed 2026-12-28, as built:** yes. The opening card stands above it, in the Library and on Home; the notice still waits (screen spec 6, 6.1, VSS-37) |
| Q-06 | A toast can lie over the game's banner, and so over Stop, for its few seconds. This is so without this item. Should it be changed? | the PM, as an item of its own | as before |

## 7. Not verified

- Two known weak points against REQ-STEAMSTART-03 (the card stays for the whole wait), logged and not cured: a window of Steam seen for about 7 s before the main window could end the card early if it stayed 30 s (STEAM-OPEN-ODDWIN-1); one failed look, once Steam's UI process has run for 60 s, ends the card at once (STEAM-OPEN-BADLOOK-1). No failure is claimed in either.
- The BA ran nothing. The length of the wait rests on one start on one Mac, and so do the limits of 30 s, 120 s and 300 s.
- Which process owns Steam's update window is an inference of the TA.
- That macOS asks for no permission is documentation, not tried from vuretro.
