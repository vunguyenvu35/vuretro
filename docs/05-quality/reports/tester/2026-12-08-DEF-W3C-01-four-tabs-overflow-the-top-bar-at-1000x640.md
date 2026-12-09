---
id: DEF-W3C-01
status: new
date: 2026-12-08
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V10, V11, V12, V69)
links: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3c.md
---
Role: tester

# DEF-W3C-01 — With the "Recently added" tab present, the top bar overflows at 1000x640: a tab and the clock wrap onto two lines and the icons shrink
- Severity: major   Priority (PM): P2 (proposed)
- Commit: branch ui-09-w3c (uncommitted, from main 711a21f)   Environment: macOS, Chrome 158.0.8127.108 headless via CDP, mock backend (`#home`)   Frequency: always
- Found in: W3 step 5, tester pass r1, measurement of V69 at the four windows   Owner: Engineer (Designer to rule on the fix)   Status: new
## 1. Steps to reproduce
1. `npm run build`, serve `ui/dist`, open it with the mock at `#home` (the mock has games added in the last 7 days, so the tab "Recently added" exists, as it does for any user who imported a game this week).
2. Window 1000x640 (the narrow window of the spec table, `--u` 0.85). Open Home.
3. Read the top bar: `getBoundingClientRect()` of each tab, `.clock`, `[data-search]`, `[data-settings]`.
## 2. Expected result
V10 tab width = text width + 56u (Recently added: 199.3 px at u 0.85); V11 Search and Settings 56u square (47.6 px); clock single line; V12 centres on the bar centre; V69 "no control or text is hidden or reflowed" at 1000x640 and 640x400.
## 3. Actual result
- "Recently added" is 156.9 px wide and its text wraps onto two lines ("Recently / added"); the clock "11:18 PM" wraps to "11:18 / PM" (clock box 87.7 x 59.2 px, expected one line of about 29.6 px); Search and Settings are 43.7 x 47.6 px (not square, not 47.6 wide). The row's content (Back 123 + separator + 4 tabs 592 + right group 216 = about 966 px) is wider than the 900 px bar.
- With 3 tabs (no recently added game) the same window is fine; 1280x800, 1920x1080 and 640x400 are fine with 4 tabs.
- Evidence: `docs/03-design/UI-09/real/w3c-open-1000x640.png`; the mockup `mockup/home-1000x640.png` draws only 3 tabs, so the 4-tab case at this width was never designed.
## 4. Failing test / test to add
A `home:open`-style measurement at 1000x640 with the 4 tabs: every tab, the clock and both icons single-line and at their V10/V11 sizes. The shipped `home:open` runs only at 1280x800, which is why it is green.
## 5. Notes on cause
`.tab`, `.clock` and `.right` in `TopBar.svelte` can shrink and wrap (no `white-space: nowrap`, no `flex: none`). The Designer should say what gives when the bar is too narrow (for example tabs at a smaller padding, or the label "Added"), since V69 forbids reflow.
