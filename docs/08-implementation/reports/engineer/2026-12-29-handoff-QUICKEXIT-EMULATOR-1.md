---
id: HANDOFF-QUICKEXIT-EMULATOR-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/04-wbs/backlog.md (QUICKEXIT-EMULATOR-1), docs/01-business-analysis/spec/pc-quickexit.md (REQ-QEXIT-07, -12)
links: docs/03-design/PC-QUICKEXIT-1/screen-spec.md
---
Role: engineer

# Handoff — QUICKEXIT-EMULATOR-1 r1
- Branch `design/QUICKEXIT-EMULATOR-1`, from `origin/main` (`8640b5d2`). Tested commit `0e291379`, tree `82b28550`; after it only this report. Not pushed.
- Estimate 5 min, actual about 5 min. No child agents. No context note (small change).

## 1. Done
- The sentence "A release with a built-in Steam emulator runs without it." is out of the card (QX3, QX3b). What is left reads on its own; no new words: "OnlineFix files were found next to the game (OnlineFix.dll, OnlineFix.ini). This copy needs the Windows Steam client running."
- `c8ea908b`: the tests. `0e291379`: the text, the spec (REQ-QEXIT-07, -12, test 7) and the screen spec (QX3, QX3b, sections 6 and 10).
- The user guide lost the advice before (DOC-ONLINEFIX-1). The changelog never quoted it.

## 2. How to check
```sh
node --test ui/src/lib/quickExit.test.js ui/src/components/QuickExitCard.render.test.js ui/src/lib/gameExited.contract.test.js
npm run build
```

## 3. Self-check — not a PASS confirmation
- With the sentence still there: 2 of 35 tests fail (QX3 / QX3b, VQ-42). Without it: 35 pass.
- `npm run build`: done; the built page does not hold the sentence.
- Run in the worktree, not on a `git archive` extract. Skipped: cargo (no Rust file changed), the other UI tests.

## 4. For others to look at
- **BA, Designer:** I edited your spec and screen spec on the coordinator's instruction. Please read the lines.
- **Designer:** `mockup.html` (five places) and its pictures still show the sentence; the screen spec says so. Not changed.
- **Same advice elsewhere in the interface:** none found in `ui/src` or in the texts of the Rust code.
- RULE-WINE-02 in the spec stays: it is an observed fact, not a text for the person.

## 5. Not verified
- The card was not seen in the app or in a browser, only drawn by the render test. It is now one sentence shorter; no new screenshot was made.
