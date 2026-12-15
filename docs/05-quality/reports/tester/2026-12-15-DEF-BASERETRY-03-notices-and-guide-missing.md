Role: tester

# DEF-BASERETRY-03: THIRD-PARTY-NOTICES entry for cabextract is missing, and the guide still has the false promise
- Item: BASE-RETRY, head f091d22. Severity: major (REQ-BASE-11 says the entry must exist "before the change is merged", and the code now fetches a real GPL binary) plus a minor part (guide).
- REQ-BASE-11: `THIRD-PARTY-NOTICES.md` has no cabextract entry (grep: none; `git diff --name-only main...` does not list it). With the pin now set (ab2c4c0) this is a merge gate: name, version 1.12, licence GPL-2.0-or-later, where the source is, how obtained. Owner: PM / domain expert (handoff says so).
- REQ-BASE-04 guide: `docs/09-user-guide/TROUBLESHOOTING.md` line 47 still quotes "The first time takes a few minutes; after that it starts at once." (the banner no longer says it) and has none of the four required points (app fetches the tool, retry item, log place, offline cause). The spec's grep check fails. No manual `brew install cabextract` text found. Owner: BA.
- Expected: both files updated in the same change, then the greps pass.

- Status after r2: CLOSED for the major part (THIRD-PARTY-NOTICES row present and matching the code pin); two minor leftovers in the guide, see test-base-retry-r2 (not blocking).
