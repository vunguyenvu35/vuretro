Role: tester

---
id: TR-UI-09-DOCS-R6B
status: final
date: 2026-12-08
author-role: tester
sources: docs/01-business-analysis/spec/ui-09-home.md, docs/03-design/UI-09/screen-spec.md, docs/03-design/UI-09/tech-design.md, docs/03-design/UI.md, docs/04-wbs/backlog.md, docs/06-governance/decisions/CD-002.md, docs/05-quality/reports/tester/2026-12-08-test-UI-09-docs-r6.md
links: UI-09 (docs/04-wbs/backlog.md)
---
# Test report: UI-09 documents, re-check r6b (docs only)

**Verdict (docs only): PASS.** 0 blocker, 0 major, 0 minor new defects. DEF-DOC-01..06 are all closed, checked by reading the lines. No code was run (documents only).

## Files changed (git status, `--untracked-files=all`)
Modified: `docs/03-design/UI.md`, `docs/04-wbs/backlog.md`, `docs/03-design/UI-09/screen-spec.md`, `docs/03-design/UI-09/tech-design.md`, `docs/01-business-analysis/spec/ui-09-home.md`. New: `docs/06-governance/decisions/CD-002.md`, `docs/05-quality/reports/tester/2026-12-08-test-UI-09-docs-r6.md`. Nothing under `crates/`, `src-tauri/`, `ui/` or any `*.json`: only documents changed (PASS).

## Closure of DEF-DOC-01..06
| Defect | Evidence read | Result |
|---|---|---|
| 01 counts | screen-spec line 460 "Count: 98 criteria (V1-V98)"; line 578 "The Tester uses V1-V98 (98 criteria)"; `grep -c '^- \*\*V'` = 98 | closed |
| 02 "about about" | V40 (line 381) "Play time <formatPlaytimeApprox>"; copy table (line 538) "Play time <formatPlaytimeApprox>"; grep "about about" and "about <formatPlaytimeApprox>" = no hits; V96 "Play time about 2h" agrees with R37 (function returns "about 2h") | closed |
| 03 status sentence | line 484 now says only that D1-D11 and D12-D15 and the final screen were approved on 2026-12-08; the "user has not yet seen" clause is gone | closed |
| 04 stale 9d.6 and backlog | tech-design 9d.6 (line 379) now "the user decided (D16) ... No further approval is needed ... `homeColorOf` is not needed and is not built". Backlog UI-09 row now says D12-D15 approved, final screen confirmed, D16 yes, recorded in CD-002; still open: calibration and a weak machine. No "Open for the user: D12-D15" left | closed |
| 05 UI.md | UI.md now says "7.75:1 on `--surface`" and "5.25:1 on the tile". Front matter was added at the top (id UI-GUIDE, status, date, author-role, sources, links) | closed |
| 06 V90 numbers | V90 "computed 8.15"; V89 "5.25", "10.55", end 7.99, middle 6.72 | closed |

## Required checks
- **docs/01-business-analysis/spec/ui-09-home.md R1** (line 60): carries "Exception, D16, approved by the user 2026-12-08: the Windows system colour becomes `#6ea8fe` also on Library tiles, Library list rows and the sidebar rail; nothing else in the Library or the rail changes", with source "D16 approved" and V88-V95 / V94 in the Look column. The only other "Library unchanged"-like wording in the spec is the first sentence of R1 itself ("all its features are unchanged"), which the parenthesis qualifies; this does not contradict (features vs. one colour). Other "unchanged" hits (R46 gamepadNav functions, line 238 code facts, line 271 window options) are unrelated. No contradiction remains (PASS; the PM was right).
- **V63, V64, V96, V97, V98 against R21/R37/R38**: V63 empty library: first Welcome button focused, tabs absent, matches R21 and R35. V64 empty tab: three tabs remain and are focusable, matches R21. V98 empty tab, any of Down/Left/Right/Up lands on the selected tab (never Back), matches R21 (D19). V96: 7200 s "about 2h", 2820 s "about 47m", 30 s "about <1m", never "2h 0m": matches R37 (7200 and 8400 give "about 2h", 9900 "about 3h"). V97 `last_played` 0 and `play_secs` 3600: caption system name only, "Play time 1h 0m", no "Last played" row: matches R38. (R37's own Look column says V40, D17: consistent.)
- **Greps** over the five UI-09 docs plus backlog for `95`, `V95`, `98`, `about about`, `Home only`, `homeColorOf`, `gradient`: the only "95" hit in tech-design is an unrelated code fact (not a count); V95 is a real criterion (line 458) and is cited correctly in R1 and UI.md; "98" hits are the correct count, a geometry value (panel height 98) and an unrelated code reference; "about about" none; "Home only" appears only as option A in the D16 row (the rejected option) and unrelated text; `homeColorOf` only in 9d.6 as "not built"; "gradient" hits are the hero/tile feature and consistent with R22/R24 ("gradient with the system logo"). No stale text found. Line 34 of screen-spec keeps the revision-2c history "95 in total" (history, fine).
- **CD-002**: section 2 lists exactly D12-D15 = A, the final screen confirmed, D16 yes (B), ADR-001 = B, ADR-002 = C (status Accepted), and says D1-D11 were approved earlier. Section 3 says D17-D19 were not decided by the user (Designer's, user may overrule). Section 4 states the calibration question is open, with options and a recommendation labelled opinion. Section 5 says the user's wording is quoted from the PM's brief, not verified against the chat. It records only what the user decided; PASS. Front matter present.
- **Backlog UI-09 row**: consistent with CD-002 and screen-spec (D1-D11, D12-D15, D16, ADR-001/002, D17-D19 by Designer, open: calibration and weak machine). "W1, W2, W4 merged on main 2026-12-08" agrees with `git log main` (merge fcf7f46 "W1+W2", hero commit 5126455). UI-12 and UI-13 rows exist.
- **Recomputation** (own script `/private/tmp/claude-501/s/757436132651/scratchpad/c2.py`, WCAG formula): `#6ea8fe` 24 % over `#0b0e16` = `#23334e`; V89 5.254 (doc 5.25), end 7.987 (7.99), title on tile 10.549 (10.55); V90 on `--bg` 8.149 (8.15); V91 on `--surface` 7.751 (7.75), on `--surface-2` 7.396 (7.40); V92 tint `#202d43` 5.729 (5.73). All match to the stated rounding (6 numbers, more than the 3 asked).

## Not verified
- Nothing was run; no page, mockup PNG or `mockup.html` was compared with the text; `systems.js` still lacks the `windows` colour (W3 work), so D16 is tested only as text and arithmetic.
- The user's approvals (D12-D19) have no independent record beyond the PM's CD-002 and the PM's quote of the chat.
- V1-V87 and the whole tech-design were not re-read; only the diff areas and the listed greps were checked.
- The Library `.crt` rule (28 %) versus `.cover` (24 %) question from r6 was not re-checked.
- Not committed (as asked).
