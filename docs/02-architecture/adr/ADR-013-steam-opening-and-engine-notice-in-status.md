---
id: ADR-013
status: accepted
date: 2026-12-28
author-role: ta
sources: docs/03-design/STEAM-STARTING-1/screen-spec.md section 8; docs/03-design/STEAM-STARTING-1/tech-design.md; DEF-034 tech design section 10 (branch defect/DEF-034)
links: STEAM-STARTING-1; DEF-034 (slice B); ADR-004; ADR-007; ADR-008; ADR-011; ADR-012
---
Role: ta

# ADR-013: The Steam status tells the page that Steam is opening, how that ended, and whether this run has the Dock fix
- Status: Accepted (2026-12-28); built on `feature/STEAM-STARTING-1` (b87774e), not merged when this was written
- Date: 2026-12-28   Proposed by (role): ta   Decided by: the user (vuvn), 2026-12-28, "Duyệt", to "Duyệt cách làm ADR-013: phần lõi app theo dõi việc mở Steam?" (in chat, relayed by the coordinator), after a table of the three options with option A recommended   Links: [design](../../03-design/STEAM-STARTING-1/tech-design.md), [screen spec](../../03-design/STEAM-STARTING-1/screen-spec.md)

## Context (problem, forces, constraints)
Two signs need facts that the page does not get today: "Steam is opening" (STEAM-STARTING-1) and "Steam runs without the fix" (DEF-034, option B). They must survive a page reload, and they must be the same for Open Steam, Uninstall in Steam and Play. A contract between modules changes, so it needs an ADR.

## Options (each: pros, cons, cost)

| Option | Pros | Cons | Cost |
|---|---|---|---|
| **A. Fields in `SteamStatus`, plus one small command** (recommended) | one source; readable after a reload with `steam_status`; the existing `steam-state` event carries every change; additive | the status is sent a few times more during an opening | small |
| B. New events only | the status stays as it is | lost on a page reload, so a query is needed anyway | small, then more |
| C. The page keeps it all | no contract change | cannot see the window, the cause or a cold start; forgets on a reload | does not meet the screen spec |

## Decision (one sentence)
Option A: `SteamStatus` gets `opening`, `openEnd` and `engineNotice` (the `stockEngine` of the DEF-034 design, with the value `shown` once the notice was drawn), all in memory only, and the command `steam_sign_shown` tells the backend that a sign was shown or closed.

*Clarified 2026-12-28 (TA), after the acceptance: `engineNotice` reads `shown`, not empty, once the notice was drawn, so that the page can tell when that Steam run ends. Fields and command are as accepted.*

*Clarified 2026-12-28 (TA), spec Q-04: `openEnd.result` has a fourth value, `unknown`: vuretro could not tell the window and the card went by the 30 s rule. It is not a failure, and the notice follows it. Same fields.*

*Clarified 2026-12-28 (TA), before the backend is built ([design](../../03-design/STEAM-STARTING-1/tech-design.md), section 5.1):*
- *`engineNotice` is due only once Steam's window was seen or could not be told, for a run that Open Steam or Uninstall started, or whose last opening failed. Until then it reads `none`.*
- *A failed `openEnd` that the person closed is never sent again. A refused or cancelled press leaves no `openEnd`.*
- ***One field is added to the accepted three:** `seq`, a number that grows with every status, so that the page can drop an answer that arrives after a newer event. Without it the opening card can be lost for the whole wait, or the notice can show twice. In memory only; the person sees nothing of it. Decided on recommendation, for the final review; not part of the user's "Duyệt" above.*

## Consequences (good, bad, follow-up work, remaining risks)
- Good: the times and the causes are decided in one place and tested without a page. A page that ignores the fields works as before.
- Good: no stored file changes, so there is no version and no migration. No new dependency.
- Bad: during an opening the app reads the Mac's list of windows twice a second: owner, layer, size, visibility. Never titles or pictures.
- Follow-up: INTERFACE-SPEC, SECURITY-PRIVACY and the SAD, with the merge.

## Validation (spike, test, measurement) and results if run
Unit tests named in the design. Nothing was run for this ADR.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
That the window list needs no permission is Apple's documentation, and the app's own Mac driver patch (r3.1) already reads it inside Steam's processes. It was not tried from vuretro. Which process owns Steam's update window is an inference (design section 2).

## Conditions for revisiting
A third sign of the same kind; Steam draws its update window from its UI process; macOS asks for a permission to read the list.
