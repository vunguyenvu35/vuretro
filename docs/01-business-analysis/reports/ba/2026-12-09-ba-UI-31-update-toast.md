---
id: REP-2026-12-09-ba-UI-31-update-toast
status: draft
date: 2026-12-09
author-role: ba
sources: docs/06-governance/decisions/CD-009.md; docs/06-governance/decisions/CD-011.md (read in the main checkout; not on this branch); docs/03-design/UI-09/screen-spec.md section 16.8 (V127-V138); docs/03-design/UI-31/technical-design.md section 3.1; docs/01-business-analysis/spec/ui-09-home.md; ui/src/lib/update.svelte.js; ui/src/lib/ui.svelte.js; ui/src/components/Toasts.svelte
links: UI-31, CD-009, CD-011, SPEC-UI-09
---
Role: ba

# UI-31: the update toast (CD-009 B, aligned with CD-011 and screen-spec 16.8)

## Revision 10 of `docs/01-business-analysis/spec/ui-09-home.md` (status stays `draft`)
- Q14a = A (CD-011): the toast shows on whichever screen is current; once per session in total (R83, R87, R89).
- Q14b = A (CD-011): text only, no control. R85 rewritten: no "Open About"/"View"/"Install", nothing implies an action, `Toasts.svelte` unchanged; About by Help > About, Settings > About..., the Library pill.
- Copy: `Update {version} available` (Designer, Q15 closed), R83 with V127.
- New R89 (M): on Home the toast needs shelf/empty-tab state, `app.loaded`, >= 1500 ms (+/- 100) after the first tile got focus, no banner/game, nothing open, no other toast. It waits; if the user leaves Home it shows on the new screen at once (consistent with 16.8.1, 16.8.4); on Library/Settings only `app.loaded`.
- Banner and Welcome: the Designer's stricter rulings accepted. No toast over the banner or the Welcome; it waits (not used up) and shows after they end on Home, or on the next screen opened. R88 reduced to the accepted risks (stack of 4, background window), S.
- R84: 4440 ms with the entrance, slot on Home, stack on Library/Settings. R87: no "different version" case (the start-up check runs once).
- Counts: 89 requirements (78 M, 10 S, 1 C); before 88 (77/10/1). Front matter, revision note, change note (revision 10), mapping row, hand-off lists updated.
- Questions: Q14a, Q14b, Q15, Q16 closed in section 15; Q13 (Tester) and Q17 (TA: where the memory lives, helper shape: show/wait from R89 and the view, re-evaluated on view and state changes) stay open.

## Hypotheses
- Q16 closure (background or unseen toast counts as shown): BA choice, consistent with 16.8.1; no user decision.
- A toast waiting behind a long game session may show late or never: accepted, the pill and About remain.
- 1500 ms and the Welcome overlap are the Designer's design choices from a drawn picture, not run on a real page (16.8.6).
- Copy is not user-tested.

## Not verified
Nothing was run: no real build, no real update, no real window.

## Files
- /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/ui-31/spec/ui-09-home.md
- /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/ui-31/docs/work/reports/2026-12-09-ba-UI-31-update-toast.md
