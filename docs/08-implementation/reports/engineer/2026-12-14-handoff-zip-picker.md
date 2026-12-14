Role: engineer

# Handoff: zip greyed out in the install wizard's chooser (option B)

Branch `fix-zip-picker`, worktree `.claude/worktrees/eng-zip-picker`. Not pushed, not merged.

## Cause
`pickInstaller()` (ui/src/lib/api.js) filters `exe, msi, iso`; the wizard backend cannot read archives, so zip is not offered (adding it would fail in Wine). Stakeholder chose B: keep the filter, say so in the text.

## Changed
- `ui/src/components/PcWizard.svelte`: one sentence on the Requirements step pointing .zip/.7z/.rar to Add games. No new control.
- `docs/09-user-guide/PC-INSTALL.md`: a note under "Installers".
- `ui/src/lib/pcwizard.render.test.js`: test pinning the filter list and the sentence (committed first, failed, then passed).

## Commands
    node --test ui/src/lib/pcwizard.render.test.js
    npm run build

## Self-check (not a PASS confirmation)
See results appended below.

## Not checked
- Not seen in the real app; no real dialog opened; screenshot not taken (`node scripts/ui-shots.mjs` not run).
- Test reads the source files (the Requirements step cannot be reached by the render harness).
- Linux/Windows chooser case sensitivity of extensions not checked.
- Archive support in the wizard (option A) is not built; to be logged by the PM.

## Results
- node --test pcwizard.render.test.js + pcwizard.test.js: all pass (the new test first failed; I then loosened only the whitespace in its regex, because tag stripping leaves a space before the comma; the filter and wording asserted are unchanged).
- npm run build: ok.
- Not run: full UI suite, cargo (no Rust touched).
