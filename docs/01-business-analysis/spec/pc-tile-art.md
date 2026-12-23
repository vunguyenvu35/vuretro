---
id: SPEC-PCART
status: approved
date: 2026-12-23
author-role: ba
sources: DOCREF-SPECFIX-1 of 2026-12-23 (BA: section 8a lists the criteria that wait on open numbers; no requirement changed; approval unchanged); stakeholder decision of 2026-12-14 ("theo khuyến nghị D, chọn UI-PCART"); docs/06-governance/decisions/CD-018.md; docs/04-wbs/backlog.md (UI-PCART); ui/src/components/home/Tile.svelte (placeholder, backdrop, pixel-art rule); crates/library/src/pe_icon.rs (reads the biggest icon, `mac_style_icon`, `set_icon`: both rewrite an exe); src-tauri/src/commands/covers.rs (get_covers, generate_covers); crates/library/src/adapters/art.rs; crates/core/data/systems.json (no `thumbnails` for "pc"); AGENT.md (automatic first, manual only as override; nothing shipped)
links: docs/04-wbs/backlog.md (UI-PCART), docs/06-governance/decisions/CD-018.md, docs/06-governance/decisions/CD-019.md
---
# PC game tile art (UI-PCART)

Status: approved by the stakeholder on 2026-12-14 ("theo khuyến nghị, duyệt hết"; CD-019). Draft written 2026-12-14, level 2. Option D of CD-018 is a **user decision** (2026-12-14). Everything else below is the BA's proposal; items not confirmed are marked `hypothesis` with a question ID. Nothing in this document was run; it was written from reading the files named in `sources`. No reference source with a restricted licence was used (no clean-room entry needed).

## 1. What this is, in plain words
Today every Windows game tile on the Home shelf shows the same blue monitor icon with the title under it, so BlazBlue Centralfiction, KC Ultimate Masters, YUGI POC YUGI, GUILTY GEAR STRIVE and NFS13 look alike. After this item, each tile shows the game's own icon taken from its main `.exe` when there is a usable one; when there is not, vuretro draws a tile for the game (system colour, big title or initials, a gradient taken from the title). The person does nothing. A cover the person chose by hand always wins. Nothing is downloaded and nothing is shipped.

Source labels: **user decision**, **documentation**, **observation** (read in code, not run), **hypothesis** (Q-NN).

## 2. Scope
In: the picture a PC tile shows when there is no manual cover; how the exe icon is read, kept and refreshed; the generated tile; games already in the library.
Out (on purpose): online box art (option B of CD-018, not chosen; a later opt-in item, not created); changing tiles of other systems; the manual cover feature itself; the Dock icon feature (`mac_style_icon`) except where it touches the exe (Q-04); the Home hero (unchanged, Q-09); the visual design and the technical design (Designer and TA own them).

## 3. Domain rules
| ID | Rule | Status | Source |
|---|---|---|---|
| RULE-PCART-01 | The "pc" system has no `thumbnails` entry, so the online cover fetch never serves PC games; they always reach the placeholder. | observation | systems.json, Tile.svelte |
| RULE-PCART-02 | A Windows exe stores its icons as a group of several sizes (typically 16, 32, 48, 256 px; older games only up to 32 or 48 px). Many game exes have no icon, and an exe can carry a big icon that is mostly transparent or one flat colour. | documentation (PE format); the share of the user's library with each case is not measured | CD-018 section 3 |
| RULE-PCART-03 | `pe_icon.rs` reads the biggest icon of an exe but exposes no read-only call: its public functions `mac_style_icon` and `set_icon` rewrite the exe's icon, and the reading is inside the private `replace_icon`. If the Dock feature has already run on a game's exe, the exe's own icon may now be the Mac-style tile, not the publisher's icon. | observation | pe_icon.rs 435-470; Q-04 |
| RULE-PCART-04 | The tile already has a contained-picture mode: the picture keeps its aspect ratio over a backdrop made from itself; a small pixel-art picture is drawn with `image-rendering: pixelated`. | observation | Tile.svelte |
| RULE-PCART-05 | A game's "main exe" is the program the app already launches for the game (stored with the game); this item does not choose a new one. | hypothesis (Q-05: confirm the stored field and for games with no stored exe) | observation of install flow |
| RULE-PCART-06 | Wine, macOS and game rules in this item (icon sizes in real games, Unreal/Unity stubs carrying no icon, a wrapper or launcher exe carrying the launcher's icon rather than the game's) were **not** checked by the Domain-expert in this session. | hypothesis (Q-10: ask the Domain-expert through the PM) | BA |

## 4. Requirements
Priorities: M = Must, S = Should. "Shelf" is the Home tile strip.

### 4.1 Which picture wins
| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-PCART-01 | M | For a PC game tile the picture is chosen in this order: (1) the manual cover; (2) the icon extracted from the game's main exe; (3) the generated tile art. Only one is shown. | user decision (D); AGENT.md (manual is the override) | Given a game with all three available, Then the tile shows the manual cover; When the manual cover is removed, Then it shows the exe icon; When the exe has no usable icon, Then the generated art. |
| REQ-PCART-02 | M | Setting a manual cover takes effect at once and never gets replaced by an automatic picture, now or after any later refresh or app update. | AGENT.md | Given a game with an exe icon, When the person sets a cover with chooseCover, Then the tile shows it immediately; after a restart and after the library is reopened, still it. |
| REQ-PCART-03 | M | No tile is ever empty or shows a broken-image mark: the generated art (REQ-PCART-30) is the last step and cannot fail. | CD-018 ("no empty case") | Given any PC game, including one whose exe is missing, Then the tile shows either a picture or generated art; a test that forces every earlier step to fail still gets generated art. |
| REQ-PCART-04 | M | Other systems' tiles are unchanged: console tiles with online or manual covers, and console tiles with the placeholder, look and behave as today. | AGENT.md; scope | Given a shelf with SNES, Genesis and PC games, Then the existing Tile component tests pass unchanged and a console game with no cover still shows today's placeholder (the system icon plus title), not generated art. (Whether console placeholders should later get the same treatment is Q-08.) |

### 4.2 Extracting the exe icon
| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-PCART-10 | M | The icon is read from the game's main exe only by reading it: the exe is never modified, never run, and no other file of the game is opened for this. | user rule (safe); RULE-PCART-03 | Given an exe, When its icon is extracted, Then the exe's size and hash before and after are equal and its modification time is unchanged. |
| REQ-PCART-11 | M | The biggest icon that has real picture content is taken (not the first, not the smallest). | pe_icon.rs behaviour (observation); CD-018 | Given a fixture exe with 16, 32 and 256 px icons, Then the 256 px picture is the one kept; given one with only 16 and 32 px, Then the 32 px picture. |
| REQ-PCART-12 | M | When the exe has no icon resource, or the resource is damaged or in a form the reader does not support, the result is "no icon" (not an error shown to the person) and the generated art is used. A damaged exe never stops the shelf or the app. | CD-018 | Given a fixture exe without icon, and one with a truncated resource, Then no error dialog or crash occurs, the log (if any) names the game, and the tile shows generated art. |
| REQ-PCART-13 | M | An icon that is unusable is treated as "no icon": fully or almost fully transparent (fewer than a stated share of non-transparent pixels, the number is Q-02) or near-uniform (one colour, no visible shape). | CD-018; RULE-PCART-02 | Given a fixture icon with 100 % alpha 0, one with 98 % alpha 0 and a few pixels, one flat grey square, and one normal icon, Then the first three give generated art and the last gives its icon. The threshold used is the one the Designer and TA fix in Q-02. |
| REQ-PCART-14 | M | A small icon (for example 32 px) is shown sharp: scaled only by whole numbers or not scaled, with no smoothing, on a backdrop, never stretched to fill a tile and never blurred. A bigger icon (128 px and up) may be shown smooth. The exact look is the Designer's (Q-01, Q-03). | CD-018 section 3(3); RULE-PCART-04 | Given the 32 px icon fixture on a shelf tile at the default window size, Then the image is rendered with pixelated scaling at an integer factor or unscaled, its aspect ratio is kept (width and height ratio unchanged), and it is not wider than the tile. A reviewer comparing a screenshot against the same icon at 1:1 sees hard pixel edges, no soft edges. |
| REQ-PCART-15 | S | An icon with a padded transparent border is shown without wasted space (the border is trimmed) so it is not tiny inside the tile. | BA | Given a 256 px icon whose picture occupies the middle 50 %, Then the picture shown is at least 80 % of the icon area used for the tile. (Hypothesis that trimming is worth it: Q-03.) |
| REQ-PCART-16 | M | The icon of a **wrapper or launcher exe** (for example a small stub that starts the real game) may show the launcher's icon; this is accepted and is not a defect, because the manual cover is the override. | RULE-PCART-06 | Stated in the tile's behaviour notes; no test other than REQ-PCART-01. |

### 4.3 When it is extracted, and the cache
| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-PCART-20 | M | An icon is extracted once per game and kept (cached) as a small picture in the app's data folder; showing a tile reads the cache and never parses the exe again. | CD-018 section 3(2); performance | Given a game whose icon is cached, When the shelf shows it, Then the exe is not opened (a counter or a trace shows zero exe reads on a second display). |
| REQ-PCART-21 | M | **Aligned to CD-019.** Extraction is lazy (on first display of a tile with no cache), with one exception: for a game installed through the wizard, the icon is extracted from the main exe **before** the Dock edit (`patch_program`) runs at install time, and cached then, so the publisher's original icon is kept (CD-019 decision 2). Nothing else is extracted at install time. | user decision (CD-019, Q-06 lazy, Q-04) | Given a fresh install through the wizard, When the install finishes, Then a cache entry exists made from the exe as it was before the Dock edit (the cached picture is not the Mac-style tile), and the new tile shows it without a refresh action. Given a game added without an install step, Then no cache entry exists until its tile is first shown. |
| REQ-PCART-22 | M | **Aligned to CD-019.** Games **already in the library** (no cache) get their icon automatically and lazily: when a tile is first shown, without the person doing anything, without blocking the start of the app or the shelf, and without a visible freeze; the tile shows generated art until the icon is ready, then swaps. Nothing is extracted for tiles that are never shown. | AGENT.md ("existing library gets art without user action"); CD-019 (lazy) | Given a library of 20 existing PC games with no cache, When the shelf is opened, Then it is usable at once; each tile that is shown gets its final picture within a stated time after it first appears (Q-06 time, a proposal for the TA to confirm), with no user action; tiles not yet shown have no cache entry; the shelf's frame rate stays within REQ-PCART-50. |
| REQ-PCART-23 | M | The extraction runs in the background, one game at a time or with a small limit, and never on the UI thread; a failure of one game does not stop the rest. | performance | Given 50 fixtures of which 5 are broken, Then 45 get their icons and 5 get generated art, and the UI thread is never blocked longer than one frame budget (Q-07). |
| REQ-PCART-24 | M | The cache is refreshed when the source changes: the main exe path or modification time differs from what was recorded; this covers a game that is renamed, moved, reinstalled or updated. Known limit (TA ruling, tech-design section 10 point 3): the cache records no file size, so an exe replaced by one with an older or equal modification time and the same path goes unnoticed; the stakeholder may ask for size to be added later (cheap follow-up). Renaming a game's title alone does not require a new extraction but changes generated art (REQ-PCART-33). | CD-018 section 3(2) (keyed by exe path and size; narrowed to path and modification time by the TA) | Given a cached game, When its exe is replaced by one with another icon and a different modification time (or a different path), Then the next display or the next background pass shows the new icon; When only the title is changed, Then the exe icon stays the same without re-reading the exe. |
| REQ-PCART-25 | M | If the exe is missing or unreadable at display time (moved away, a drive not mounted, permission), the tile keeps the last cached picture; if there is none, generated art. The cache is not deleted because the exe is briefly missing. | BA | Given a game with a cached icon and an exe that is then renamed, Then the tile still shows the cached icon; Given the same with no cache, Then generated art. Neither case shows an error. |
| REQ-PCART-26 | M | Removing a game removes its cached picture; no cache file is left for a game that is not in the library. | BA (tidiness) | Given a game with a cache entry, When the game is deleted, Then no file for it remains in the cache folder. |
| REQ-PCART-27 | M | A corrupt or half-written cache file is treated as "not cached": it is regenerated, never shown broken. An interrupted write leaves no partial file. | BA | Given a cache file truncated by hand, Then the next display shows a valid picture (regenerated) and the bad file is replaced. |
| REQ-PCART-28 | S | The cache size is bounded: one small picture per game, a stated upper size per picture (Q-03) so 1000 games stay a modest amount of disk. | performance | Given 1000 cached games, Then the total cache folder size is below the limit the TA states. |

### 4.4 Generated tile art
| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-PCART-30 | M | The generated art uses the system colour (as the tile does today), a gradient or colour derived from the title, and a big typographic element made from the title (initials or the title in large type). The look is consistent for every game (same layout, same type, same corner radius), only colour and text change. The Designer chooses the exact look. | CD-018 option C; Designer | Given 20 games, Then all share one layout and one visual family in a screenshot, and no two adjacent tiles look the same. |
| REQ-PCART-31 | M | Deterministic: the same title always produces the same art, on every start and on every machine; no random number, clock or order of the library enters. | BA | Given "BlazBlue Centralfiction", When the art is made twice, in two runs and in two different library orders, Then the two results are identical (equal pixels or equal render input values). |
| REQ-PCART-32 | M | Different titles give different art: of the five example games, no two have the same colour and text combination; for any 200 distinct titles at most a stated share collides in colour (Q-02). The title itself is also on the tile, so two tiles are never confusable even if the colour matches. | BA | Given the five example titles, Then the five results differ in at least the text; Given 200 generated titles, Then the share with identical accent colour is within the Designer's limit. |
| REQ-PCART-33 | M | The art depends only on the title and the system, not on the exe, the path or the date. When a game is renamed by the person, the art changes with the new title. | BA | Given two games with the same title in different folders, Then identical art; Given a rename, Then the art is the one of the new title. |
| REQ-PCART-34 | M | Long titles, one-word titles, titles with digits only, emoji, and non-Latin scripts (Japanese, Chinese, Korean, Cyrillic, Arabic) are shown without cut-off letters, overlapping text or blank initials: when initials are used, the first letter of a script without capital letters is its first character; the title is clipped with an ellipsis, never over the edge of the tile. | BA; AGENT.md | Fixtures: "Tom Clancy's Ghost Recon Advanced Warfighter 2 Complete Edition", "NFS13", "ブレイブルー", "戰國無雙", "Ведьмак 3", "A", a 120-character title. Then each tile shows readable, uncut text inside the tile with no overlap with chips (Continue, New, Unavailable). A blank, square-box or "?" glyph is a fail (when a glyph is missing in the font, a system fallback font is used; Q-02). |
| REQ-PCART-35 | M | The generated art draws no third party's logo, art or trade dress, and uses no shipped art file. | AGENT.md (nothing shipped) | The art is produced by code from the title and system colour only; no image file for games is added to the repository. |

### 4.5 Look, accessibility and states
| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-PCART-40 | M | The title stays readable on every tile: the title text keeps a contrast ratio of at least 4.5:1 against what is behind it (the generated art and the area under the title on an icon tile), whatever the icon's colours. | accessibility (WCAG AA); BA | Given a white icon, a black icon and a bright yellow icon, Then the title text measured against its backdrop is at least 4.5:1 (computed from the rendered pixels or the colours the Designer fixes). |
| REQ-PCART-41 | M | Every tile keeps its accessible name (the title, and "unavailable: reason" when blocked); a picture is decorative (no alt text that repeats the title). | observation of Tile.svelte | The existing tile tests of aria-label still pass for the icon and the generated art. |
| REQ-PCART-42 | M | The Continue, New and Unavailable chips and the focus frame stay visible on all three kinds of tile. Continue and New keep their position. On Windows art tiles (icon and generated) the Unavailable chip moves to the top-left and the tile shows a single title line (not two), because the chip would otherwise cover the title; console tiles are unchanged. **Aligned to the Designer's spec (docs/03-design/UI-PCART/screen-spec.md, VW-PCART-5, VW-PCART-19), no stakeholder meaning change.** | Tile.svelte; Designer's spec | A screenshot of each kind shows the chip not covered and not overlapping the title; on a blocked Windows art tile the chip is at the top-left, the title is one line, and the chip does not intersect the picture slot or the title line; a blocked console tile keeps its chip and two-line title as today. |
| REQ-PCART-43 | M | An icon tile and a generated tile look like one family: same size, radius, title position and dimming. The Designer decides whether the title is shown on the icon tile as well (Q-01); the title is always available to a screen reader. | CD-018 ("A and C look different side by side unless the Designer unifies them") | Side by side, five example games in the two kinds: same footprint, same corner radius, same title baseline (a measured value in the Designer's spec). |

| REQ-PCART-44 | M | **Other places (Q-09, decided 2026-12-14).** The same PC game picture (manual cover, else exe icon, else generated art, the order of REQ-PCART-01) is shown in the Library grid, the Library list, the game detail view and the "Continue" card. The Home hero is unchanged. | user decision (Q-09, "theo khuyến nghị B") | Given a PC game, Then the Library grid, the Library list row, the detail view and the Continue card each show the same picture as its shelf tile; Given the Home hero, Then it is exactly as before this item. |

### 4.6 Performance and privacy
| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-PCART-50 | M | The shelf stays smooth with 1000 PC games: scrolling a shelf of 1000 tiles keeps the frame rate the shelf has today (no more than a stated drop, Q-07), memory does not grow by more than a stated amount per tile, and app start-up is not slowed by more than the stated time. Tile pictures are the cached small ones, never the full exe. | user concern (shelf fast with many games); BA | Given a test library of 1000 generated PC games, with cache filled and with cache empty, When scrolling the shelf end to end, Then the frame rate is within Q-07's figure of the same run with the placeholder; the first-start background extraction does not block input. Not run by the BA. |
| REQ-PCART-51 | M | Nothing leaves the machine: no network request, no telemetry, no game name or icon sent anywhere, for the extraction, the cache or the art. | CD-018 (B not chosen); AGENT.md | Given the feature running with the network blocked, Then everything works the same; a check of the code path finds no network call; the existing network tests are unchanged. |
| REQ-PCART-52 | M | The extracted icon is a copy of the picture in the user's own file, kept only on the user's machine, not added to the repository and not exported. | CD-018 ("no licence issue, your own file") | No test file in the repository holds a commercial game's real icon; the fixtures are small exes made for the test. |

## 5. Why the architecture does not change (BA's view, for the TA to confirm)
The picture of a tile is already a path or data address passed to `Tile.svelte` through `get_covers`/`generate_covers`; this item adds two more sources behind the same answer (the exe icon and generated art) and a small per-game cache in the app's data folder. No new layer, port or stored game format is needed by the requirements as written. Points the TA must check, because they could change that statement:
1. `pe_icon.rs` has no read-only call; a public "read the biggest icon" function is needed without a new crate (CD-018 asks this). Whether to add it in `library` is a design matter.
2. Where generated art is drawn: in the UI (no cache, deterministic from title and system) or in the library (pictures cached with the rest); the criteria hold either way.
3. A new data folder for the cache, and how a background pass for existing games reports to the UI (an event). If this needs a new IPC contract, it is an ADR matter (decision: stakeholder, on the TA's proposal).
4. The Dock feature (RULE-PCART-03, Q-04).

## 6. Interactions with existing items
- The manual cover (`chooseCover`) stays the top priority (REQ-PCART-02).
- The libretro thumbnails fetch (`art.rs`) is not changed; "pc" still has no entry.
- The Dock icon feature (`mac_style_icon`): see Q-04.
- WIZ-ARCHIVE: a game added by an archive gets its icon at add time like any other (REQ-PCART-21); its main exe is chosen by that item.
- Library grid, list, detail and the Continue card show the same picture; the Home hero is unchanged (REQ-PCART-44, Q-09).

## 7. Acceptance tests in plain language (example games on this machine)
The five games are on the stakeholder's Mac; the BA did not open them and did not measure their exes. Each test is run by the Tester by hand on a real shelf and, where it can be, on small fixtures of the same shape.
| ID | Test | Expected |
|---|---|---|
| AT-PCART-01 | **BlazBlue Centralfiction** (`BBCF.exe`, about 8 MB, an acronym exe name that does not match the title). Open the shelf. | A tile that is not the blue monitor: the exe's icon if usable, else generated art that carries "BlazBlue Centralfiction" readably; REQ-PCART-01, 03, 34. |
| AT-PCART-02 | **To be confirmed** (KC Ultimate Masters and YUGI POC YUGI were added by copying the game folder in, a pre-installed app; their storage record is being checked by the Domain-expert, so which exe is used and whether the pre-patch step applied is unknown). **KC Ultimate Masters** and **YUGI POC YUGI** (an old-style exe is possible; whether either has a small icon is not known). | If the best icon is 32 px or smaller it is sharp, centred, not stretched or blurred (REQ-PCART-14); if there is no icon, generated art; in either case a title is readable. |
| AT-PCART-03 | **GUILTY GEAR STRIVE** (an Unreal game whose root exe is often a small stub: whether it has a usable icon is a hypothesis, Q-10). | An icon tile or a generated tile, never blank or the monitor; REQ-PCART-12/13 if the icon is empty. |
| AT-PCART-04 | **NFS13** (a short, digit-ending title; exe is "NFS13" style or unknown). | A readable tile with the whole title "NFS13", art distinct from the other four (REQ-PCART-32, 34). |
| AT-PCART-05 | The five tiles side by side. | No two look the same; all five share one family (REQ-PCART-30, 43); chips (Continue, New) not covered (REQ-PCART-42). |
| AT-PCART-06 | Restart the app, twice. | The five tiles look identical each time (REQ-PCART-31); the second start reads from the cache (REQ-PCART-20). |
| AT-PCART-07 | Set a cover by hand on NFS13, restart, then remove it. | The manual cover shows and persists; after removal the automatic picture returns (REQ-PCART-01, 02). |
| AT-PCART-08 | Existing library: open the app after the update with no user action, and show the five tiles. | Aligned to CD-019 (lazy): each tile that is shown gets its picture without a user action and without freezing the shelf; generated art shows first, then the swap (REQ-PCART-22). |
| AT-PCART-09 | Rename the folder of one game's exe temporarily, then open the shelf. | The tile keeps its cached picture, with no error (REQ-PCART-25); restore the folder afterwards. (Only with the stakeholder's word; the BA touched nothing.) |
| AT-PCART-10 | A SNES or other console tile with and without cover. | Unchanged (REQ-PCART-04). |
| AT-PCART-11 | Fixtures (small, made for the test): exe with no icon, with a truncated icon, with a 32 px only, with a fully transparent icon, with a flat-grey icon, with a 256 px icon; titles in Japanese, Cyrillic, 120 characters. | As in REQ-PCART-12, 13, 14, 34. |
| AT-PCART-12 | A test library of 1000 generated PC games. | REQ-PCART-50, 28. |
| AT-PCART-13 | Network blocked. | No change in behaviour (REQ-PCART-51). |
| AT-PCART-14 | Other places: open one PC game with an exe icon and one with generated art in the Library grid, the Library list, the game detail view and the Continue card; also open the Home hero. | Each of the four shows the same picture as the shelf tile; the Home hero is unchanged from before this item (REQ-PCART-44). |
| AT-PCART-15 | A blocked (Unavailable) Windows game with an icon and one with generated art; a blocked console game. | Windows tiles: chip top-left, one title line, no overlap; console tile unchanged (REQ-PCART-42). |

## 8. Questions (open; each has a recommendation; none is decided)
Owners: S = stakeholder (through the PM), D = Designer, T = TA, DE = Domain-expert.

**Q-01 (D): How is an icon tile laid out?** Options: (a) icon only on the backdrop, title as a caption below; (b) icon plus title over it, the same title block as generated art; (c) icon only (title only in the accessible name). Recommendation (hypothesis, an opinion): (b), so that an icon tile and a generated tile look like one family and the title stays visible (REQ-PCART-43); the Designer decides.

**Q-02 (D, T): The thresholds.** What share of transparent pixels, and what spread of colour, count as "unusable" (REQ-PCART-13); what share of colour collisions is acceptable (REQ-PCART-32); how a missing glyph is handled (REQ-PCART-34). Recommendation: unusable = fewer than 5 % non-transparent pixels, or colour spread under a small stated value; measured by the TA's spike on the five example games, not guessed.

**Q-03 (D, T): Size and look of a small icon.** Is a 32 px icon shown at an integer scale (for example 3x or 4x) with pixelated rendering on a backdrop, as the shelf already does for pixel art (RULE-PCART-04), or unscaled? Is the transparent border trimmed (REQ-PCART-15)? What is the stored picture size (REQ-PCART-28)? Recommendation: integer scale, pixelated, over a backdrop made from the icon; stored size 256 px at most, the original size when smaller, never upscaled in the cache.

**[ANSWERED by CD-019 decision 2: extract the icon before `patch_program` at install time and cache it]** **Q-04 (T, S?): The Dock feature and the exe.** `mac_style_icon` and `set_icon` rewrite an exe's icon. If the app has rewritten the exe of a game, the "own" icon may now be the Mac-style tile. Is the Dock edit applied to the original exe or a copy? Can the extraction keep reading the publisher's original icon? Recommendation: the extraction reads the original icon (before the edit), the TA says how; if it cannot, a Mac-style icon is accepted as a good result and the stakeholder is told.

**Q-05 (T): The main exe.** Where is a game's main exe recorded, and what about a game with no recorded exe (disc games, console entries)? Recommendation: use the recorded program; with none, generated art.

**[CLOSED 2026-12-14, CD-019: extract lazily, as the TA proposed; no install hook except the pre-patch extraction of decision 2]** **Q-06 (decided, CD-019): When is the icon extracted?** Lazy, on first display of a tile with no cache; the only install-time step is the extraction before the Dock edit (REQ-PCART-21). The change check of REQ-PCART-24 runs when a tile is shown. The "stated time" after a tile first appears (REQ-PCART-22) is a proposal of 2 seconds per tile on the stakeholder's Mac, to be confirmed by the TA's spike (hypothesis, not measured).

**Q-07 (T): Budgets.** Frame rate and memory limits for REQ-PCART-50. Recommendation: scrolling 1000 tiles within 5 % of today's frame rate; no more than one small picture decoded per visible tile; start-up not slower than 100 ms. These are opinions, not measurements.

**[CLOSED 2026-12-14, CD-019: A, PC games only]** **Q-08 (S): Do console tiles without a cover also get generated art?** Today they keep the placeholder. Recommendation: not in this item (scope: PC); log a separate item if the stakeholder wants it, after the PC look is seen.

**[CLOSED 2026-12-14, stakeholder: "theo khuyến nghị B"]** **Q-09 (decided): Does any other screen use a game's picture?** Decision: B. The PC game icon (exe icon, else generated art) is shown in the Library grid, list, detail and the Continue card; the Home hero stays unchanged (REQ-PCART-44, AT-PCART-14).

**Q-10 (DE): Wine, macOS and game rules.** Which of the five example exes carry a usable icon; whether Unreal and Unity games usually carry one in the root stub; whether a launcher exe's icon is misleading often enough to prefer another; whether a protected or packed exe (some anti-cheat wrappers) can be read at all. Recommendation: ask the Domain-expert (through the PM) for a one-page note and a count from the stakeholder's library, without modifying any file. Until then RULE-PCART-02 and -06 are hypotheses. The AT-PCART tests that name games must be re-read against the answer.

**[CLOSED 2026-12-14, CD-019: A, no refresh button]** **Q-11 (S): Does the stakeholder want a "refresh" action** to redo a picture by hand (for example after updating a game)? Recommendation: no; the automatic change check of REQ-PCART-24 is enough, and the manual cover is the override.

### 8a. Criteria that still wait on an open number (listed 2026-12-23, DOCREF-SPECFIX-1)
No number is set or invented here; each row says who must answer. The UI-PCART build may already use figures (the BA did not read the code for this list).

| Requirement | Number that is open | Question | Who answers |
|---|---|---|---|
| REQ-PCART-13 | share of transparent pixels and colour spread that make an icon "unusable" | Q-02 | TA (spike measurement), Designer |
| REQ-PCART-22 | the time after a tile first appears (proposal: 2 s per tile, not measured) | Q-06 (closed for "when"; the number stays a hypothesis) | TA (spike measurement) |
| REQ-PCART-23 | the budget the background extraction must respect | Q-07 | TA |
| REQ-PCART-28 | the stored picture size and cache bound | Q-03 | TA, Designer |
| REQ-PCART-32 | the acceptable share of colour collisions | Q-02 | TA, Designer |
| REQ-PCART-50 | frame-rate, memory and start-up budgets for 1000 tiles | Q-07 | TA; stakeholder only if a budget trades against a visible default |

## 9. Decision log
| Date | Decision | By | Source |
|---|---|---|---|
| 2026-12-14 | Option D: the exe icon when available, otherwise generated tile art; offline; B (online) not chosen | the stakeholder | "theo khuyến nghị D, chọn UI-PCART"; CD-018 |
| 2026-12-14 | UI-PCART is Selected; flow BA spec, Designer, TA design, Engineer, Tester, PM merge | the stakeholder | backlog |
| 2026-12-14 | This spec written in draft and put in review; Q-01..Q-11 open | the BA | this document |
| 2026-12-14 | CD-019 ("theo khuyến nghị, duyệt hết"): `png` crate accepted; extract the icon before `patch_program` at install time and cache it (Q-04); generated art for PC games only (Q-08); no manual refresh button (Q-11); Q-06 = lazy extraction | the stakeholder | CD-019 (relayed by the PM; the PM sets `approved`) |
| 2026-12-14 | REQ-PCART-21 reworded: aligned to CD-019, no stakeholder meaning change | the BA | PM review |
| 2026-12-14 | REQ-PCART-22 reworded (lazy, per tile shown; no start-up pass): aligned to CD-019, no stakeholder meaning change | the BA | PM review |
| 2026-12-14 | Q-06 rewritten as decided; the "10 seconds for 20 games" figure replaced by "2 seconds per tile after first display" (proposal): aligned to CD-019, no stakeholder meaning change | the BA | PM review |
| 2026-12-14 | AT-PCART-08 reworded (per tile shown): aligned to CD-019, no stakeholder meaning change | the BA | PM review |
| 2026-12-14 | AT-PCART-02 marked "to be confirmed" (KC Ultimate Masters, YUGI POC YUGI added by copying a folder; Domain-expert checking their storage record) | the BA | PM message |
| 2026-12-14 | Spec approved; `png` crate added to `crates/library` (A) | the stakeholder | "theo khuyến nghị, duyệt hết"; CD-019 decision 1 |
| 2026-12-14 | Q-04: extract the icon before `patch_program` at install time and cache it; Dock icon behaviour unchanged (A) | the stakeholder | CD-019 decision 2 |
| 2026-12-14 | Q-06 closed: lazy extraction (TA proposal); no install hook except the pre-patch extraction of decision 2 | the stakeholder | CD-019 |
| 2026-12-14 | Q-08 closed: generated art for PC games only (A) | the stakeholder | CD-019 decision 3 |
| 2026-12-14 | Q-11 closed: no manual refresh button; the cache refreshes itself when the exe changes (A) | the stakeholder | CD-019 decision 4 |
| 2026-12-14 | Q-09 closed, option B: the PC game icon (exe icon, else generated art) also in the Library grid, list, detail and the Continue card; Home hero unchanged. Added REQ-PCART-44, AT-PCART-14 | the stakeholder | "theo khuyến nghị B" (Designer's Q-09) |
| 2026-12-14 | REQ-PCART-42 reworded: on Windows art tiles the Unavailable chip moves to the top-left and the tile shows one title line; aligned to the Designer's spec, no stakeholder meaning change. Added AT-PCART-15 | the BA | docs/03-design/UI-PCART/screen-spec.md |

## 10. What was not verified
- Nothing was run: no extraction, no tile rendered, no build.
- The icons of the five example games (size, presence, transparency) were not read; every statement about them is a hypothesis (Q-10).
- The `pe_icon.rs` claims come from reading the function headers and `replace_icon`; the full file was not read, so a hidden read-only helper may exist (the TA checks, section 5 point 1).
- How the Dock edit is applied (Q-04) and where the main exe is stored (Q-05) were not traced.
- No performance measurement exists; every number in Q-02, Q-06 and Q-07 is a proposal, not a measurement.
- The Domain-expert was not consulted in this session; no domain rule here is confirmed.
