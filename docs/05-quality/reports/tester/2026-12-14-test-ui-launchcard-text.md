Role: tester

---
id: TEST-UI-LAUNCHCARD-TEXT-r1
status: final
date: 2026-12-14
author-role: tester
sources: branch ui-launchcard-text @ 2984cd5 (worktree .claude/worktrees/eng-launchcard); docs/03-design/UI-LAUNCHCARD/screen-spec.md (uncommitted, authority); engineer handoff incl. Round 2
links: UI-LAUNCHCARD-TEXT (docs/04-wbs/backlog.md)
---
# Test report r1: UI-LAUNCHCARD-TEXT

**Verdict: PASS headless** (0 blocker, 0 major; 1 minor defect, 2 notes). Visual criteria were not run (no real window, no screenshot); see "Not verified". Round 1 of this item.

## Scope (CD-006)
`git diff --name-only main`: handoff .md, package.json, `ui/src/components/DownloadBanner.svelte`, `ui/src/lib/launchcard.js`, `ui/src/lib/launchcard.test.js`. No `.rs` file: no cargo.

## Checks
| Check | Result |
|---|---|
| `npm test` (repo root) | run: 577 pass, 0 fail |
| `npm run build` (repo root) | run: built |
| cargo fmt/clippy/test | skipped: no Rust file changed |
| `npm run check` (svelte-check) | skipped: not in the decision table for this change; build compiled the component |
| `node scripts/ui-shots.mjs` | skipped: it drives the real app and has no scenario for the setup card; UI automation not allowed |
| Mapping vs real lines (check 1) | run, below |
| Edge inputs and SSR render (checks 2, 3) | run, below |
| CSS facts (check 4) | read from source; run via tests only for the formulas |
| Mutations (check 5) | run on a copy in the scratchpad; branch untouched (`git status` clean) |

## 1. Real lines vs `stepText`
Source: every `log(...)` literal in `crates/library/src` plus `launch.rs` (emits only `"Starting"` and `line.trim()`), 55 distinct strings, `{}` replaced by `X`. Each run through `stepText`. All spec examples map as specified (fonts, runtimes, winetricks incl. "Getting winetricks…" and "Installing X (winetricks)", "Making the Windows of the game", "Making a Windows to copy…", renderer, cnc-ddraw, "Running X", "Running the installer…").

Real lines that fall to the generic "Getting things ready" (all are spec row 7 by the table, so no defect; listed for the PM, as a few name a clear step): "Unpacking the libraries", "Unpacking the engine", "Unpacking the disc image", "Mounting the disc image", "Copying the game's files from the disc", "Downloading Wine (N MB) from github.com/Gcenx", "Unpacking the game's files", "Setting up the CD drive", "Writing the settings of the game", "Still installing… N files, M MB written…", "The installer's window closed (...): waiting for its work to finish", "1/4 … 4/4" native-port steps. A later item could add mappings; as is the card is honest but vague for the long "Downloading Wine" and "Unpacking" waits.

Real lines that map to a specific string that is arguably wrong (substring side effects of the spec table; DEF-001 minor):
- `Could not set up D3DMetal: <err>` -> "Getting the graphics parts" (spec section 4 says error lines show the generic line).
- `<verb> was not installed, going on without it: <err>` -> by the verb (e.g. corefonts -> "Installing fonts", vcrun -> runtimes).
- `winetricks could not be fetched, going on without it` -> "Setting up Windows components..." (a failure line).
- `What is left running is the installer's servers: ending them` -> "Starting the game" (installer phase, not a game start).
- `Running the installer ... follow it in the window that opens` -> "Starting the game" (per spec row 6; the installer is not the game).
- `Making the engine for DXMT` -> "Getting the graphics parts" (fine).
- Lines that carry an error text (`: {e}`) can map by words inside the error (e.g. a path with "dxvk"); the string shown is still one of the 7, never echoed.

## 2. Edge inputs (via `stepText` and SSR)
Winetricks banner with 64-hex hash: "Setting up Windows components for this game"; no sha256/hash/WINEARCH/version in the output. 200 x "A", 500 x "A", empty, undefined, null, number 42, object: "Getting things ready" (the card hides for empty/undefined/null, as the `{#if}` needs a truthy value; 42 and the object render the generic card, no crash). A path/version string "/Users/x/prefix/dxvk 2.5 C:\foo" -> "Getting the graphics parts", not echoed. `<img src=x onerror=1>` -> generic, nothing injected. Over-200 with a keyword -> generic. Case-insensitive: confirmed.

## 3. Rendered card (server-side render, 12 values of `app.preparing`)
Title "Setting the game up…", status `<small class="status">`, footnote `<small class="note">` with the exact sentence, separate elements; `role="progressbar"` with `aria-label`, no `aria-value*`; exactly one `aria-live` (wrapper, `role="status"`); "Starting", empty, null, undefined: nothing rendered; raw line, hash, path, `<img>` never in the HTML. 

## 4. CSS facts (source)
- `.banner.prep { width: min(350px, calc(100vw - 40px)); box-sizing: border-box; }`: 350 at wide viewport, 260 at 300 px (derived).
- Shared `.banner` has `width: 320px`, no `box-sizing`: download card 320 + 28 + 2 = 350 outer, unchanged. Diff of the card: only the `prep` markup changed; one shared rule changed (below).
- `.banner :is(strong, small, span, div) { min-width: 0; overflow-wrap: anywhere; word-break: normal; }` is a SHARED rule: it also applies to the download-a-core card's text (size unchanged, wrapping gained). Note N-1, harmless, outside the letter of "unchanged".
- Reduced motion: `animation: none; margin-left: 32.5%; opacity: .6` on a 35% block = centred static block at 60%. Normal: `slide 1.2s ... infinite alternate`, 0 to 65% margin + 35% width = stays in the track (`overflow: hidden`).
- Contrast (computed from `app.css` tokens): `--muted` #8b93a7 on `--surface` #0f121a = 6.09:1; `--text` = 15.56:1. Only a dark theme exists in `app.css` (no light tokens found), so "light" is not applicable.

## 5. Mutations (copy in scratchpad, `node --test launchcard.test.js`)
| Mutation | Caught? |
|---|---|
| winetricks row before fonts | yes |
| winetricks row before runtimes | yes |
| `running` row before `making` | no (equivalent: no line holds both) |
| graphics row before winetricks | no (no real line holds both; test gap, low risk) |
| drop `overflow-wrap: anywhere` | **NO** (DEF-002) |
| drop `min-width: 0` | **NO** (DEF-002) |
| drop reduced-motion static block | **NO** (DEF-002) |
| `box-sizing: border-box` on shared `.banner` | yes (VW-LC-3b test) |
| drop border-box from `.banner.prep` | yes |
| width 640 | yes |
| render raw `{app.preparing}` | yes (3 tests) |
| add `aria-valuenow` | yes |
| over-length limit 200 -> 300 | yes |

## 6. VW-LC criteria
| ID | Status |
|---|---|
| 1 scrollWidth = clientWidth | NOT RUN (needs layout); CSS wraps (`overflow-wrap: anywhere`), derived only |
| 2 descendant right edges <= card | NOT RUN; derived from CSS only |
| 3 width 350 / 260 | derived from CSS; formula tested by source read, actual px NOT RUN |
| 3b download card 350 | derived from CSS, formula tested by source read, px NOT RUN |
| 4 at 300 px | NOT RUN; derived from CSS only |
| 5 banner text | tested (unit + SSR) |
| 6 200 x A | tested (unit + SSR) |
| 6b forced 200-char unbreakable in the status element, `overflow-wrap` computed | NOT RUN (no computed style; the CSS rule exists but no test pins it, DEF-002) |
| 7 fonts | tested |
| 8 runtimes | tested |
| 9 "Starting" hides | tested |
| 10 progressbar, no valuenow | tested |
| 11 role=status, aria-live=polite | tested |
| 12 contrast muted | computed from tokens (6.09:1, dark only); not rendered |
| 13 contrast title | computed from tokens (15.56:1) |
| 14 reduced-motion animation none | derived from CSS only |
| 15 animation 1.2 s | derived from CSS only |
| 16 20 / 20 px offset | derived from CSS only (`left/bottom: 20px`) |
| 17 footnote own element, exact text | tested |

## Defects
- DEF-001 (minor): see docs/05-quality/reports/tester/2026-12-14-DEF-001-launchcard-failure-lines-mapped.md
- DEF-002 (minor, test gap): see docs/05-quality/reports/tester/2026-12-14-DEF-002-launchcard-css-rules-unpinned.md

## Not verified
No real window, no screenshot, no real first launch of a Windows game, no computed layout (all of VW-LC-1, 2, 3, 4, 6b, 14, 15, 16 are CSS-derived). Real preparation was not run (lines come from reading the Rust source, not from an execution; lines built by variables other than `log("literal")` / `log(&format!("literal"))` forms, e.g. text from `plan::` functions, were read by hand). Design-gate screenshot comparison not done (no mockup exists for this item either).
The handoff's note stands: the raw line is shown nowhere; a diagnosis log is a separate suggestion.
