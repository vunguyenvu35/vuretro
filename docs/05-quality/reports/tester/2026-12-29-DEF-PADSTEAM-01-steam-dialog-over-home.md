---
id: DEF-PADSTEAM-01
status: final
date: 2026-12-29
author-role: tester
sources: the Tester's hand-back of 2026-12-29, filed word for word by the PM
links: docs/04-wbs/backlog.md (DEF-PADSTEAM-01); docs/05-quality/reports/tester/2026-12-29-test-PAD-CONFIRM-BEHIND-1-r1.md
---
Role: tester

# DEF-PADSTEAM-01
Severity: minor. The text is that of the [test report](2026-12-29-test-PAD-CONFIRM-BEHIND-1-r1.md).

**Steam dialog over Home: the pad leaves it.** Steps: Library, Add games, Set up Steam, then the menu "Home" (view-home, Cmd+Shift+H), then use the pad. Seen: focus is on a Home tile, every direction moves behind the dialog and none returns to it, and A does nothing. B closes the dialog, so nobody is stuck. Expected: the pad stays in the dialog.
Cause (read): `overlay` in `ui/src/components/Home.svelte:232` lacks `steam.open`, and Home takes directions before the dialog limit applies. The gap predates this change, and A no longer presses what is behind. The ticket's "All are covered" is not true for this case.
