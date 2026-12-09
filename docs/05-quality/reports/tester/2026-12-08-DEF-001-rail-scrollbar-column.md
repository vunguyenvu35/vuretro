---
id: DEF-001-DES-17-r6
status: open
date: 2026-12-08
author-role: tester
sources: docs/05-quality/reports/tester/2026-12-08-test-DES-17-r6.md
links: ui/src/components/Sidebar.svelte
---
# DEF-001 (major): rail icons leave the column when the list scrolls
- Where: rail (`aside.rail nav`), r6 `scrollbar-gutter: auto`.
- Steps: fold the sidebar; make the window 400 px high (the list overflows) in Chrome.
- Expected: logo, fold button, list icons and tile icons all centred at x 32; the active box symmetric.
- Actual: list icons at x 27.5 (8 px scrollbar) or 24 (15 px), button/logo/tiles at 31.5. Active box 6-49 or 6-42. Screenshot: docs/03-design/DES-17/real/tester-r6-rail-scrollbar-4x.png
- Why missed: all shot checks run at 800 px high where nothing scrolls.
