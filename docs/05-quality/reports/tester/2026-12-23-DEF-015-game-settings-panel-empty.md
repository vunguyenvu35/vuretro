---
id: DEF-015
status: draft
date: 2026-12-23
author-role: tester
sources: ui/src/components/Library.svelte, ui/src/components/ScopedSettingsEditor.svelte, ui/src/lib/settingsTabs.js
links: TEST-DEF-DSPEC-01-04-r1
---
Role: tester

# DEF-015 — "Settings for this game" in the Library details shows no settings
- **Severity:** major (proposed; the feature cannot be used from this panel)   **Priority (PM):**
- **Commit:** 961d700 and 87cac63, the same on both   **Environment:** macOS, headless Chrome, mock backend   **Frequency:** always (both games tried)
- **Found in:** TEST-DEF-DSPEC-01-04-r1, T-SET-11   **Owner:**   **Status:** new
## 1. Steps to reproduce
1. Open the Library and select Sample Shooter (Neo Geo) or Mega Man X8 (PC).
2. In Details, open "Settings for this game".
## 2. Expected result
The settings a game can override (window size, picture look, rewind and so on), with their switches. SET-13 7c T-SET-11 also expects this switch in the panel.
## 3. Actual result
Only the text "Nothing on this tab can differ for Sample Shooter." and 0 switches.
## 4. Test to add
With no tab given, the editor offers every overridable field.
## 5. Notes on cause (read, not proven by a fix)
`Library.svelte` passes no `tab`. `overridableFields(undefined)` in `settingsTabs.js` then returns an empty list, so the editor shows its empty message. I found no backlog row for it in a search for "Settings for this game".
