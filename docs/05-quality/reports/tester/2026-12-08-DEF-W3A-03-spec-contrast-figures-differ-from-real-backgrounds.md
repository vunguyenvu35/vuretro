Role: tester
---
id: DEF-W3A-03
status: open
date: 2026-12-08
author-role: tester
severity: minor
sources: docs/03-design/UI-09/screen-spec.md (V91, V92, V93, V95), docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3a.md
links: ui/src/components/Library.svelte (.lrow), ui/src/components/Sidebar.svelte (nav button.active)
---
# DEF-W3A-03: some contrast figures of V91 and V93 do not match the real page backgrounds

- Severity: minor (spec wording; the rendered page is better than the spec in every case, and every measured pair is at or above 4.5:1). Owner: Designer (spec), not the Engineer.
- V95 asks for the rendered numbers within +/- 0.1 of V89-V93. Measured on the real page (headless Chrome, 1280x800, dark theme, background read from pixels with the icon hidden; foreground is the computed colour `rgb(110,168,254)`):
  - V91 list row `.sico`: the spec says `--surface` 7.75 at rest and `--surface-2` 7.40 on hover. Real: the row has no fill at rest (`--bg` `#090b10`, **8.15**) and `.lrow:hover` is `--surface` (**7.75**). The icon colour is right; the backgrounds named in the spec are not the ones the CSS uses.
  - V93 rail, active state: the spec repeats the four numbers of V92 (5.73 for the active tint). Real rail active background at the icon centre is `#151c29` (**7.07**, worst corner 6.55); the expanded sidebar active is 5.81 (spec 5.73, within tolerance).
  - Expanded sidebar rest 7.75 and hover 7.40, rail rest 7.75 and hover 7.40, tile 5.26 (spec 5.25), tile hover border 8.15: all match.
- Expected: the Designer corrects the figures (or says they are minima), so V95 can be answered literally.
