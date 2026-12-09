---
id: REPORT-UI-31-update-toast
status: final
date: 2026-12-09
author-role: designer
sources: docs/06-governance/decisions/CD-009.md and CD-011.md (main repo), docs/01-business-analysis/spec/ui-09-home.md R83-R88 (read only), docs/03-design/UI-31/technical-design.md, docs/03-design/UI-09/screen-spec.md (15.3, 15.8, 16), ui/src/components/Toasts.svelte, ui/src/lib/update.svelte.js, ui/src/lib/ui.svelte.js
links: docs/04-wbs/backlog.md (UI-31)
---
Role: designer

# UI-31, the update toast (CD-009 B, CD-011 Q14a A and Q14b A)

Design: `docs/03-design/UI-09/screen-spec.md` section 16.8, checks V127-V138 (12).

- Copy (Q15, final): `Update {version} available`, one line, text only; no View, no action. About is reached by Help > About, Settings > About..., the sidebar pill.
- Look: the existing information toast, no component change. Optional follow-up for the PM: the check mark reads as "done"; an up-arrow icon would be cosmetic.
- Quiet: no focus, no sound, role=status; Home toast box stays pointer-events:none; Esc/B unchanged.
- Duration 4200 ms (R84 c), reduced motion = no entrance animation. Contrast computed: text 12.7-15.1:1, icon 7.1-8.6:1 on chip, X glyph 3.6-4.3:1 (control, 3:1 rule).
- Screens: whichever is current when the check finishes. One rule, once per session in total, never repeated on another screen. Home keeps the earlier conditions (shelf/empty-tab state, never F0, 1500 ms after first tile focus, no game running, nothing open, no other toast, not in the Welcome). If the user leaves Home while it waits, it shows on the Library or Settings at once (not cancelled). Library and Settings use the existing bottom-right stack (20 px from right/bottom, up to 380 px), away from the sidebar and tab list.

## For the PM and BA (16.8.4)
Two Designer collision rulings are stricter than BA R88 (a) and (b): no toast during the playing banner (waits), and none over the Welcome (at 1280x800 and narrower the first button row lies in the slot and the toast would hide the focused button). Recommended as ruled; if R88 stays as written, V105-V106 cover the banner case and the Welcome case needs the slot moved. Also: an earlier 6000 ms duration idea was dropped because R84 (c) says 4200 ms.

## Not verified
No real window or capture; contrast computed from tokens; 1500 ms is a design choice; Welcome overlap from the drawn picture and V118; what the toast covers in the Library's bottom-right corner and its stacking with an open dialog not looked at; `app.playing` timing and the Home state flag names for the Engineer; whether the existing toast has a flat fill when blur is off not checked. No new mockup (no new layout); the Engineer's `home:update-toast` scenario will produce the real pictures. CD-011 is in the main repo, status draft there when read (the decision came by message).

## Files changed
- docs/03-design/UI-09/screen-spec.md (16.8 reworked; 16.7 bullet; change note)
- docs/03-design/UI.md (check count line)
- docs/03-design/reports/designer/2026-12-09-designer-UI-31-update-toast.md
