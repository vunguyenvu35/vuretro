Role: tester

# DEF-001: Designer numeric values are not labelled as defaults (PRO-20)

- Status: CLOSED in round 2 (commit 85eda3f): the list header now says the numbers are starting defaults chosen by the PM, not approved by the user, to refine per screen with the reason recorded in the screen spec. Verified by the Tester.
- Severity: major (an explicit requirement of the user's brief, requirement 5, is not met)
- Where: `.claude/agents/designer.md`, list "Domain knowledge to apply"
- Found with: `grep -n -i 'default\|refine\|starting' .claude/agents/designer.md` returns only the unrelated line 22.
- Expected: the numbers (scale 1.08-1.15, ring 3 px, 3:1, 24 px at 1080p, 4.5:1, 5% margins, 150-250 ms) are stated as defaults the Designer refines per screen. They were chosen by the PM and were not approved by the user.
- Actual: the list gives them as plain rules ("about" on some, none on others). A Designer could read them as fixed, user-approved values.
- Suggested fix (for the Engineer/PM, not done by the Tester): one sentence before the list, for example "These numbers are starting defaults, not fixed rules: refine them per screen and record the reason in the screen spec."
