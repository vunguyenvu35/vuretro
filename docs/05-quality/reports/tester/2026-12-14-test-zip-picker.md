Role: tester

---
id: TEST-WIZ-PICKER-TEXT-r1
status: final
date: 2026-12-14
author-role: tester
sources: [docs/08-implementation/reports/engineer/2026-12-14-handoff-zip-picker.md, docs/04-wbs/backlog.md (WIZ-PICKER-TEXT)]
links: [docs/09-user-guide/PC-INSTALL.md]
---

# Test report: WIZ-PICKER-TEXT (option B), round r1

Branch `fix-zip-picker`, worktree `.claude/worktrees/eng-zip-picker` (3 commits on c1dcf81). Verdict for what was verified: **PASS** (0 defects). Not verified in the real app, see the end.

## Scope (CD-006)
`git diff --name-only <merge-base c1dcf81> HEAD`: PcWizard.svelte, pcwizard.render.test.js, PC-INSTALL.md, the handoff. `api.js` unchanged (checked with `git diff --quiet`). (`git diff main` also lists tech-design.md and backlog.md; that is only main having moved on since the branch point, not branch changes.) UI + docs only: no cargo.

## Checks
| Check | Result |
|---|---|
| `npm test` (UI suite, includes pcwizard.test.js and pcwizard.render.test.js) | run: 521 pass, 0 fail; the new test passes |
| `node --test ui/src/lib/pcwizard.render.test.js` | run: 2 pass |
| `npm run build` | run: ok (built in 1.9 s) |
| Picker filter in api.js `pickInstaller` | run (read): `extensions: ['exe', 'msi', 'iso']`, unchanged |
| Mutation 1, scratch copy (outside the repo): filter given `'zip'` | run: the new test FAILS, the other passes |
| Mutation 2, scratch copy: sentence changed to drop "Add games" | run: the new test FAILS |
| The control exists | run (read): `Sidebar.svelte:329-342` has the button "Add games" with its menu (also Welcome has an import button) |
| Wording vs product | run (read): USAGE.md says `.zip`/`.7z`/`.rar` can hold games for any system and are imported with the system selected; PC-INSTALL.md line 5 says an archive in the `pc` folder is played. REQ-TOR-53 is the download case, cited as "a later feature" for the wizard: not a promise. Sentence in the wizard promises only "added with Add games"; the guide adds "select the system" nuance only in USAGE |
| Docs front matter and links | run: PC-INSTALL.md change is one paragraph, no links added, front matter untouched. `node scripts/docs-linkcheck.mjs`: 15 problems on the branch and 15 on main (same baseline), none in PC-INSTALL.md |
| `node scripts/ui-shots.mjs`, screenshot of the Requirements step | skipped: not run (needs the app/browser harness; the step is not reachable by the render harness) |
| cargo fmt/clippy/test | skipped: no Rust touched |

## Notes
- The test reads source text (api.js and the .svelte file) with regexes, not the rendered step; the Engineer loosened only whitespace in the regex after the first run. It is a pin on the text, not a behaviour test. The regexes catch the two mutations tried.
- The Engineer's first run of `node --test` on the render test alone works from the worktree root; from `ui/` it fails with `$state is not defined` (no vite config there): a harness quirk, not a defect.

## Clutter (Designer's rule)
One added sentence in the Requirements paragraph that already lists the accepted files; it answers the question the greyed-out zip raises, at the moment it is raised, and adds no control, link or new element. Not redundant. It makes the paragraph about 1.5 lines longer; acceptable. Small suggestion (not a defect): "Add games" is plain text, not a link, and the name matches the sidebar button label.

## Defects
None.

## Not verified
- The real app and a real file dialog (whether the zip is greyed out as described; Linux/Windows extension case-sensitivity).
- The layout and look of the new sentence on screen (no screenshot made, so the design-gate comparison was not done; this item has no screen spec of its own).
- That importing a Windows game archive through Add games works end to end (read only the guide; not run).
