---
id: SPEC-KEYFOCUS
status: approved (built: merged to main as 4c46fcb on 2026-12-23, per the backlog row STEAM-KEYFOCUS-1; acceptance AC-01..03 on a build from main still open)
date: 2026-12-23
author-role: ba
sources: >
  DOCREF-SPECFIX-1 of 2026-12-23 (BA: status note and section 8 proposed priorities; no requirement changed);
  CD-035 (docs/06-governance/decisions/CD-035.md; the stakeholder, 2026-12-23: "theo khuyến nghị, làm K1 và thử nghiệm winemac.so đã vá", option A);
  docs/04-wbs/backlog.md row STEAM-KEYFOCUS-1 (draft acceptance 1-4);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md section 5 (K1) and section "Rules" (RULE-WINE-55..58);
  docs/03-design/STEAM-KEYFOCUS-1/tech-design.md (TA, draft; sections 2-6, ruling on "do not drive other apps");
  docs/01-business-analysis/spec/steam.md (format; REQ-STEAM-*); AGENT.md (non-negotiables, "no manual configuration").
  Nothing was run by the BA. No reference source with a restricted licence was read.
links: STEAM-KEYFOCUS-1; CD-035; STEAM-1; STEAM-TRAY-1; docs/03-design/STEAM-KEYFOCUS-1/tech-design.md; docs/01-business-analysis/spec/steam.md
---
Role: ba

# A Windows game gets the keyboard without a click (STEAM-KEYFOCUS-1, K1)

Status: approved by the stakeholder on 2026-12-23 ("theo khuyến nghị, duyệt spec K1 và chấp nhận Q-03", relayed by the PM). Backlog item: [STEAM-KEYFOCUS-1](../../04-wbs/backlog.md). Sourcing labels: **observation** = seen on the stakeholder's Mac or read in the code/docs; **documentation** = Apple or Wine knowledge reported by the Domain expert or the TA, not re-read by the BA; **decision** = the stakeholder's choice; **hypothesis** = not confirmed, with the question (Q-NN) that settles it.

## 1. Problem
When the person starts a Windows game from vuretro (from the PC library, or Play on a Steam game), the game's window appears but the keys still go to vuretro. The game reacts only after the person clicks into its window. Seen on 2026-12-23 on the stakeholder's Mac, macOS 14+, in the app's own Steam prefix (**observation**, backlog STEAM-TRAY-1 and STEAM-KEYFOCUS-1).

Cause (**hypothesis**, Q-01): on macOS 14 and later, switching the front app is cooperative. A Wine game asks only Wine apps of its own prefix to step aside (RULE-WINE-57, confirmed in Wine's source). vuretro is not asked, does not step aside, and keeps the keyboard.

Fix chosen (**decision**, CD-035 = A, path K1): while vuretro is in front, it lets Wine take the front when the game opens.

## 2. Domain rules used
| ID | Rule | Source |
|---|---|---|
| RULE-WINE-57 | On macOS 14+, a Wine process asks only other Wine apps of the same `WINEPREFIX`/`WINECONFIGDIR` to yield activation; a non-Wine launcher that does not yield may keep the keyboard | Domain expert, confirmed in Wine 10.0 source; effect on vuretro is hypothesis (Q-01) |
| RULE-WINE-58 | The shipped Sikarugir 10.0 `winemac.so` matches upstream 10.0, so upstream behaviour applies | Domain expert, read in the binaries |
| RULE-KF-01 | Every Wine process identifies to macOS as the app `org.winehq.wine` | Domain expert, verified in the engine's embedded Info.plist (observation) |
| RULE-KF-02 | How long macOS keeps a "yield" in force is not documented | Domain expert and TA (documentation: unknown); see Q-02 |

## 3. Requirements
| ID | Requirement | Source |
|---|---|---|
| REQ-KEYFOCUS-01 | On macOS 14 and later, when the person starts a Windows game from vuretro's PC library while vuretro is the front app, the game receives keyboard input as soon as its window shows, without a click. | decision (CD-035); backlog acceptance (1) |
| REQ-KEYFOCUS-02 | The same holds when the person presses Play on a Steam game in vuretro (game not yet running, or already running), while vuretro is the front app when the game appears. Steam's own sign-in or wait windows are not affected. | decision (CD-035); backlog acceptance (1); TA design section 2 |
| REQ-KEYFOCUS-03 | If vuretro is not the front app at the moment the game is about to appear (the person switched to another app), vuretro changes nothing: the game does not take the front from that other app because of vuretro. | TA design section 2; AGENT.md spirit ("nothing is taken from them") |
| REQ-KEYFOCUS-04 | On macOS older than 14, and on Windows and Linux, behaviour is exactly as today. | backlog acceptance (3) |
| REQ-KEYFOCUS-05 | Only which app is in front changes. No Wine prefix, registry, vuretro setting, macOS system setting, entitlement or Info.plist is changed. | backlog acceptance (2); CD-035 constraint |
| REQ-KEYFOCUS-06 | No permission prompt or new system dialog appears, and vuretro does not script, click, type into or otherwise drive another app (Apple's cooperative-activation call only; TA ruling: allowed). | TA design sections 4-5; project rule (memory, ADR-008) |
| REQ-KEYFOCUS-07 | Nothing new appears on vuretro's screens: no button, setting, message or toggle. The person only notices that typing works at once. | AGENT.md ("no manual configuration"); TA design section 6 (UI: none) |
| REQ-KEYFOCUS-08 | The fix is automatic; there is nothing to turn on or off. | AGENT.md |
| REQ-KEYFOCUS-09 | Automated tests cover the new logic: the yield happens only when supported (macOS 14+) and vuretro is in front; for a PC game, before the launch; for a Steam game, once after the game is seen and never during Steam's waits, on failure or on cancel; no-op off macOS. | backlog acceptance (4); TA design section 6 |

## 4. Acceptance criteria
AC-01 (REQ-KEYFOCUS-01). Checked by the stakeholder on this Mac (macOS 14+), 3 runs, one Windows game from the PC library.
- Given vuretro is in front and the mouse is not moved after Play, when the game's window shows, then keys typed (for example a menu key or arrow keys) act in the game without a click. Pass = 3 of 3 runs.

AC-02 (REQ-KEYFOCUS-02). Checked by the stakeholder on this Mac, 3 runs, one Steam game started with Play in vuretro (for example Spacewar or Pentasma).
- Given vuretro is in front, when the game's window shows, then keys act in the game without a click. Pass = 3 of 3 runs. At least one run with Steam already running, at least one with Steam not yet started.

AC-03 (REQ-KEYFOCUS-03). Checked by the stakeholder on this Mac, 1 run each kind (PC game, Steam game).
- Given the person presses Play and then brings another app (for example Finder) to the front before the game's window shows, when the game's window shows, then the other app stays in front.

AC-04 (REQ-KEYFOCUS-04). Checked by the Tester.
- The automated test for "unsupported" passes (no yield when the macOS 14 call is missing); the Windows/Linux build compiles with the no-op and their launch code is unchanged in the diff. Not checked on a real macOS 13 machine (none available; say so in the report).

AC-05 (REQ-KEYFOCUS-05, -06). Checked by the Tester from the diff and on this Mac.
- The diff touches no prefix, registry, settings file, entitlements or Info.plist; it adds no osascript, Apple Events, Accessibility or synthetic input call.
- During AC-01..03, no macOS permission prompt or new dialog appears (stakeholder confirms).

AC-06 (REQ-KEYFOCUS-07, -08). Checked by the Tester.
- No UI file changes in the diff; no new setting key.

AC-07 (REQ-KEYFOCUS-09). Checked by the Tester: the unit tests listed in the TA design section 6 exist and pass.

## 5. Must not happen (summary)
- A game taking the front when vuretro was not in front (AC-03).
- Any change on macOS before 14, on Windows or on Linux (AC-04).
- A permission prompt; a change to a setting, prefix or registry; driving another app (AC-05).
- Anything new on screen (AC-06).

## 6. Out of scope
- The two Steam icons in the Dock and Steam's tray menu that does not close: STEAM-TRAY-1 (D1 + T3 winemac spike, CD-035).
- Games that never ask macOS to come to the front: the person still clicks once, as today (TA risk table).
- K1b (activating the game by its process once known): a later change only if real runs show K1a misses (Q-02).
- The canonical `WINEPREFIX` string between Steam and games (RULE-WINE-57 note): not part of this item.

## 7. Open questions
| ID | Question | Owner | Status |
|---|---|---|---|
| Q-01 | Is the cause really vuretro not yielding (hypothesis)? Settled by AC-01/AC-02: if keys reach the game after the change, confirmed. | Tester + stakeholder (real run) | open, hypothesis |
| Q-02 | If a slow game (for example a Steam game after a long start) still needs a click in some runs, what then: accept it as a known limit, or do K1b as a follow-up item? | stakeholder (decision request through the PM, if it happens) | open, only if AC-01/02 fail in some runs |
| Q-03 | While the yield is in force, a Steam window (a Steam dialog) could also come to the front over vuretro. The TA finds this acceptable (opinion). Is it acceptable to the stakeholder? | stakeholder (through the PM) | decided 2026-12-23 by the stakeholder: accepted (while the yield is in force a Steam dialog may come to the front over vuretro; acceptable) |
| Q-04 | Domain expert to confirm RULE-KF-01 and RULE-KF-02 stay valid for the engine version shipped at merge time. | Domain expert | open |

## 8. Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The BA's proposal only; not decided, and the approval of 2026-12-23 is not changed by it.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-KEYFOCUS-01, 02 | M | The fix itself (CD-035, backlog acceptance 1) |
| REQ-KEYFOCUS-03..06 | M | Guards: nothing taken from another app, no change elsewhere, no system setting, no driving other apps |
| REQ-KEYFOCUS-07, 08 | M | Automatic, nothing new on screen (AGENT.md) |
| REQ-KEYFOCUS-09 | M | Tests for the new logic (backlog acceptance 4) |

Not verified: every effect of the fix (built and merged since this line was written, as 4c46fcb per the backlog row STEAM-KEYFOCUS-1, but not run by the BA and not yet accepted by the stakeholder on a real build); behaviour on macOS 14.0 versus later minor versions; behaviour on a macOS 13 machine.
