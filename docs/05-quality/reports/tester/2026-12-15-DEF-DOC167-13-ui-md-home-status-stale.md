Role: tester

# DEF-DOC167-13: UI.md Home status paragraph still says "draft, not approved" and "when it is built"

- Item: DOC-16.8 (UI.md fix round); found in round 3
- Severity: minor
- Document: `docs/03-design/UI.md` line 45 (first line of the paragraph under "### Home (couch screen) — built ...")

## What is wrong
The heading now says "built", and UI-39, UI-40, UI-32 and UI-PCART were corrected, but the paragraph below the heading still says: "Status: the design is a draft that the user has not approved (design gate)" and ends "When it is built, this section gets the real screenshot." The Home screen is built and merged (`ui/src/components/home/*`, Shelf, Tile, TopBar, SystemMenu exist; tests in `ui/src/components/home/*.render.test.js`). Two statements on the same screen now contradict each other (heading "built", paragraph "when it is built").

## How found
`grep -niE "when it is built|draft|not approved" docs/03-design/UI.md` on main 61526d7 plus the uncommitted working copy.

## Expected
Say that Home is built and merged and that the stakeholder has not accepted it (same wording as the UI-39 line), and drop or reword "when it is built". Whether the design was approved is for the Designer or the PM to confirm from the backlog; the Tester did not decide it.

## Not a blocker
Wording only; no code or figure depends on it.
