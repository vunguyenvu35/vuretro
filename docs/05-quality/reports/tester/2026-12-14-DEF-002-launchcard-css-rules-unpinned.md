Role: tester

# DEF-002 (minor, test gap): wrapping and reduced-motion CSS are not pinned by any test
Found in: UI-LAUNCHCARD-TEXT r1, mutation run on a scratchpad copy.
Steps: remove `overflow-wrap: anywhere`, or `min-width: 0`, or the reduced-motion static block (`animation: none; margin-left: 32.5%; opacity: .6`) from `DownloadBanner.svelte`; run `node --test ui/src/lib/launchcard.test.js`.
Expected: a test fails (VW-LC-6b, VW-LC-14). Actual: 0 fail for all three; the width, border-box, raw-line and mapping mutations are caught.
Impact: the defect this item fixes (text running out of the card) can return unnoticed. Suggest source-read tests like the width ones (`overflow-wrap: anywhere`, `min-width: 0` on the rule, `animation: none` in the reduced-motion media block). The Tester does not edit tests.
