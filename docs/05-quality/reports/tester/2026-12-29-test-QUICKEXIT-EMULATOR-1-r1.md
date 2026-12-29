Role: tester

# Test report: QUICKEXIT-EMULATOR-1 r1

**Verdict: PASS, 0 defects.** The sentence "A release with a built-in Steam emulator runs without it." is gone from the card, nothing else in the interface changed, and every variant reads correctly.

- **Tested:** commit `6f670767`, tree `6f7fcd9c`, on a clean `git archive` extract. The branch already contains the current `origin/main` (`8640b5d2`), so the merged tree is the same tree. The worktree was clean before and after.
- **Environment:** one Mac, headless Chrome, mock data. No child agents.

## 1. Checks
Scope from `git diff --name-only origin/main...HEAD`: one source file (`quickExit.js`), two test files, the spec, the screen spec and the handoff.

| Check | Result |
|---|---|
| `quickExit`, `QuickExitCard.render` and `gameExited.contract` tests, plus six neighbouring test files (`steamPlay`, the three `steamOpening` files, `playLock.render`, `ui-shots`) | run: 259 passed, 0 failed, 0 skipped |
| `npm run build` | run: done. The built page has no "Steam emulator" text and still has the sentence about the Windows Steam client |
| Card on the real page (`scripts/ui-shots.mjs`) | run: 11 scenarios at 1280x800 and 4 at 1000x640, all ok |
| Extra sizes | run: Home at 640x400, Library at 720x800, all ok |
| cargo | skipped: no Rust file changed, and you asked for none |
| Other UI tests, full suite | skipped: nothing they cover changed; the full suite is only for "test all" |

## 2. What I checked
- **Only that sentence is gone.** The code diff removes one constant and its use. The other texts are unchanged.
- **The card in each variant:**

| Variant | Body text | Seen |
|---|---|---|
| OnlineFix, with file names | "OnlineFix files were found next to the game (OnlineFix.dll, OnlineFix.ini). This copy needs the Windows Steam client running." | Library and Home |
| OnlineFix, three files and a long title | the same with three names | Library and Home |
| OnlineFix, no file names | "OnlineFix files were found next to the game. This copy needs the Windows Steam client running." | Library, looked at; Home, drawn and measured only |
| Steam client only | unchanged | Library |
| No known cause | unchanged | Library |

- **No-file-names variant:** the project has no scenario for it. I drew it by changing the mock data in my own copy.
- **Layout:** the card is one text line shorter in the Library (197 px, before 216). There is no gap, cut text or overlap. Esc, the X, Play and the toast above the card still work.
- **Spec and screen spec:** QX3 and QX3b match the code word for word. REQ-QEXIT-07, REQ-QEXIT-12 and test 7 agree with it. Read line by line, nothing else was lost: the ban on links and sources, the file names as a fact, and the reason for the Steam-only text are all still there.
- **The advice elsewhere:** not in `ui/src`, the Rust texts, the user guides or the changelog. RULE-WINE-02 in the spec stays; it is an observed fact and is not shown to anyone.

## 3. Broken on purpose (2, in a copy)
| Break | Result |
|---|---|
| The sentence put back only when there are no file names | caught, 1 test |
| Similar advice in other words on the Steam-only card | caught, 2 tests |

## 4. Does the old mockup block?
**No.** I agree that it is follow-up work for the Designer. The screen spec's text is right and says that `mockup.html` and its pictures are behind. Three more things belong in the same follow-up:
1. **The pictures in `real/` also show the old sentence.** I saw it in `real/library-quick-exit.png`. The screen spec names only the mockup, so a reader could take them for the page of today.
2. **Some heights in the screen spec are out of date for OnlineFix.** These are the measured values in section 3 (229, 303, 194.5 and 233 px) and in D-A and D-B of section 11 (216 and 320 px). I measured 197 px in the Library and 175 px on Home at 1280x800. No pass criterion depends on them. VQ-21, the scrolling at 640x400, still holds: 160 px of content in 123 px.
3. **The BA and the Designer should read the lines** that the Engineer changed in their files, as the handoff asks.

**For the PM:** the backlog row still says "waits for the user" and names REQ-QEXIT-08. The requirement that changed is REQ-QEXIT-07. The changelog needs no correction, because its entry never quoted the sentence.

## 5. Not verified
- The card in the real app window, after a real game that closes at once.
- A screen reader and a gamepad.
- Windows and Linux.

## 6. State left
My scratch folder is removed, including the pictures. Nothing in the repository was changed, committed or pushed.
