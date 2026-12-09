---
id: DEF-UI31-01
status: open
date: 2026-12-09
author-role: tester
sources: own CDP probe (headless Chrome, mock backend) on the built ui/dist of feature/UI-31-home-default at 47db7ed and, as baseline, main's Home.svelte with the new mock
links: docs/05-quality/reports/tester/2026-12-09-test-UI-31.md, ui/src/components/home/HomeEmpty.svelte:10, docs/03-design/UI-09/screen-spec.md (V124)
---
Role: tester

# DEF-UI31-01 - empty library: a key pressed during loading is undone when the Welcome buttons mount (V124, frame F2)

- Severity: minor   Priority (PM): P3
- Steps: open `/#empty,lateload6000` (empty library, list arrives after 6000 ms); press Tab at about 400 ms; watch `document.activeElement`.
- Actual (frame log): `loading | body` -> 420 ms `loading | topbar: Back to the Library` -> 6039 ms `empty | welcome: Import ROMs...`. The focus the user moved into the bar is taken by the first Welcome button when the data arrives. With games (`#home,lateload6000`) the focus stays on the bar item: fixed by this item.
- Expected: V124 says it for the Welcome too: "...tile 0 (F1) or the first Welcome button (F2); if the user already moved the focus to a bar item during loading, it stays there".
- Cause (read): `HomeEmpty.svelte:10` `onMount(() => first?.focus(...))` is unconditional; `firstFocus()`/`movedByUser` is only applied in Home.svelte's effect for the shelf. The TA named the same gap.
- Not a regression: main's Home.svelte behaves the same (`#home,empty,lateload6000` on main's Home: the Welcome button also takes the focus). Not covered by `home:cold` (it tests the games case only).
- Impact: low; a key pressed in the sub-second cold start of an empty library moves the focus to a sensible first button.
- Fix owner: Engineer (guard the HomeEmpty focus with the same rule, add the empty case to `home:cold`). Not fixed by me.
