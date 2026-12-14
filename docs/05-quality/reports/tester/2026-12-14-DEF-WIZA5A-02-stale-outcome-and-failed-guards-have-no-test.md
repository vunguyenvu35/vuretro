---
id: DEF-WIZA5A-02
status: draft
date: 2026-12-14
author-role: tester
sources: .claude/worktrees/eng-wizarchive-5a (branch wiz-archive-step5a, commit 1c4160f)
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step5a.md
---
Role: tester

# DEF-WIZA5A-02: the stale-reply guard of the outcome and failed events is not covered by any test (mutation survives)
- Severity: minor   Priority (PM): to set
- Commit: 1c4160f   Environment: macOS, node test runner, scratch scripts (headless, no browser)   Frequency: always
- Found in: r1, own check 6 (mutation on pcarchive.js)   Owner: Engineer (fix), Engineer (ruling)   Status: fixed (re-tested r2, headless)
## 1. Steps to reproduce
Copy ui/src/lib to a scratch folder; in pcarchive.js remove `if (ev.seq !== s.seq) return s;` from the `outcome` case, or `ev.seq !== s.seq ||` from the `failed` case; run `node --test pcarchive.test.js`.
## 2. Expected result
Screen spec / tech-design: a reply that answers an older pick is dropped. A test should fail when the guard goes.
## 3. Actual result
Both mutants: 36 pass, 0 fail (baseline 36 pass). Only the `planned` guard is tested (test "a stale reply ... is ignored"). By hand the real code is right: a stale outcome and a stale failed (seq of the old pick) leave the new job in `unpacking`. The other mutations were killed (cancel threshold always-cancel / always-confirm, planned guard, progress going backwards, a percentage in the bytes line, long-wait sentence ignoring the flag, listing cancel, unknown kind, route ignoring the switch, cancelled shown as error).
## 4. Failing test / test to add
After pick(one), cancel, pick(two), planned(two): `outcome` with seq of one and `failed` with seq of one must both leave phase `unpacking` and the plan unchanged.
## 5. Notes on cause
Test gap only; no wrong behaviour seen.

## Round 2 (head 7b87a66): FIXED
New test "a stale outcome or a stale failure ... leaves the new job alone". Mutants re-run (scratch copy): stale `outcome` guard removed: 1 more test fails (killed); stale `failed` guard removed: killed. Both survivors of r1 are now caught.
