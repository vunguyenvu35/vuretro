---
id: TD-UI-PCART
status: draft
date: 2026-12-14
author-role: ta
sources: crates/library/src/pe_icon.rs, crates/library/src/adapters/wine_installer.rs (patch_program, mac_icon_for, Ready, prepare_with), crates/library/src/adapters/pe_info.rs, crates/core/src/service.rs (covers, plan_covers), crates/core/src/paths.rs (cover_file, art_file), crates/library/src/adapters/store.rs (read_cover, remove_all_previews), src-tauri/src/commands/covers.rs, src-tauri/src/main.rs (pc_icon), ui/src/components/home/Tile.svelte, ui/src/lib/imageKind.js, ui/src/lib/store.svelte.js, docs/06-governance/decisions/CD-018.md
links: docs/04-wbs/backlog.md (UI-PCART), docs/06-governance/decisions/CD-018.md
---
Role: ta

# Tech design: the tile art of a PC (Windows) game (UI-PCART, option D of CD-018)

Stakeholder choice (2026-12-14): the game's own exe icon when there is one, else generated tile art. Nothing was run or measured for this note; every number below is an estimate from the code, marked as such. The look is the Designer's; the requirements are the BA's.

## 1. Can `pe_icon` give a usable tile image?

Evidence in `crates/library/src/pe_icon.rs`:

| Question | Answer from the code |
|---|---|
| Which entry does it pick | `replace_icon` (l.457-490): the first RT_GROUP_ICON (type 14) in directory order, first language; the entry with the biggest width byte (0 means 256). Ties keep the first; bit depth is not compared. |
| PNG-compressed entries (Vista-style 256 px) | **Not handled.** `decode_icon` (l.175) reads a DIB header; a PNG entry starts with the PNG signature, so `w` is read as a huge number and the `1..=512` check returns "an icon in a format that is not handled". The biggest entry is chosen before decoding, so for a modern game (Strive, BBCF and most UE/Unity exes have a 256 px PNG entry) the whole extraction fails instead of falling back to the 48 px entry. |
| 32-bit with alpha | Handled (l.222-237): alpha is used when it is non-zero, the AND mask otherwise. 1, 4, 8, 24 and 32 bit DIBs are handled; 16 bit and others are refused. |
| Multiple groups | Only the first group is read (same rule as Explorer's default icon: named entries, then ids ascending). Games with a launcher icon in group 1 and the game icon in group 2 get the group-1 icon; that is what Windows shows too. |
| Output | An `Image { w, h, rgba }` (private type), plus helpers for writing a patched exe. There is **no read-only public function and no PNG encoder**; `crates/library/Cargo.toml` has no `png` (it is in `src-tauri` and `crates/runner`, so it is already in `Cargo.lock`). |

Verdict: the reader is a sound base (bounded, no panics found on reading, see section 5) but it cannot by itself give a tile image: it needs (a) a read-only `extract(exe_bytes) -> Result<Rgba image>` that lists all entries and picks by (size, bit depth) with a fallback to the next entry when one fails to decode, (b) a PNG-entry branch, (c) a PNG writer. (b) and (c) are the same dependency: add `png = "0.17"` to `crates/library/Cargo.toml` (decode and encode; pure Rust; already in the lock file, so no new crate enters the build, but it is a new dependency line of this crate: the user accepts it with this design, or the TA writes ADR-005 first; PM to decide). Without `png`, 256 px icons of modern games cannot be read and only the 48 px entry (blurry on a tile) is available, which defeats option D for the games that triggered it. A hand-written PNG writer is possible (stored deflate blocks, about 60 lines) but it makes 256 KB per game (1000 games: 256 MB) and still does not decode PNG entries: not recommended.

What each size needs on a tile of 184 design px (`TILE` in `homeLayout.js`; 368 device px on a retina screen):

| Source icon | At 1x (184 px) | At 2x (368 px) | Treatment |
|---|---|---|---|
| 256 | downscale 0.72x, smooth | upscale 1.44x, smooth, acceptable | show smooth, contained |
| 48 | 3.8x | 7.7x | integer scale only: 3x (144 px) pixelated, on the tile backdrop |
| 32 | 5.75x | 11.5x | integer scale: 4x (128 px) pixelated |
| 16 | 11.5x | 23x | integer scale: 8x (128 px) pixelated; a 16 px icon is barely worth showing: Designer may prefer the generated art below a threshold (my suggestion: source < 32 px counts as "no usable icon") |

Smooth (bilinear) upscaling of 32 and 48 px icons is blurry at any factor above about 2x; nearest-neighbour at a non-integer factor (what `Tile.svelte` does now for 'tiny' images: it stretches to the full 184 px) shimmers. So the backend stores the icon **unscaled and lossless** (no resampling in Rust) and the UI chooses the display size: if the natural size is at least 128 px, contained and smooth; otherwise `floor(128 / size)` times the natural size (capped by the tile), `image-rendering: pixelated`. The numbers 128 and the cap are the Designer's to set.

Trap found in `ui/src/lib/imageKind.js`: a 256 px square icon is classed 'screenshot' (long side 200..640, ratio at least 0.9) and `isPixelated` is true for it, so the current Tile would downscale a 256 px icon with nearest-neighbour (ugly). Icons must therefore not go through `imageKind`: the UI must know "this is an icon" (section 4).

## 2. Where, when, cache, delivery

Placement (ports and adapters):
- `crates/library/src/pe_icon.rs`: pure bytes in, RGBA out (extract function, PNG-entry branch, tests with fixed bytes). No I/O.
- New `crates/library/src/adapters/pc_art.rs`: finds the exe of a game, reads it with a size cap, calls `pe_icon`, encodes the PNG, reads and writes the cache. The exe of a game is in the `ready` file (`Ready.program`, first line: `C:\Program Files (x86)\BlazBlue Centralfiction\BBCF.exe`) under `native/pc/<id>/`, resolved into `prefix/drive_c` (a helper `windows_path` exists for the reverse direction; the forward one is a case-insensitive `resolve_ci`); for a recipe game the program is on the `D:` drive, `Recipe::program_in_game`. Both already exist in the adapter; `pc_art` reuses them, it does not guess a second time which exe is the game's.
- `crates/core`: a port `PcArt` (icon bytes of a game or none, given the entry path) next to `Store` in `ports.rs`, with a fake for tests; `App` gets `pc_icons(paths) -> HashMap<String, Vec<u8>>` and a worker like `request_covers`/`run_covers`.
- `src-tauri/src/commands/covers.rs`: two additive commands (below). No change to `get_covers`.

When it runs: **lazily, for the PC games that are on screen** (the same set the UI already collects in `onScreen`/`pinned`), on the existing one-at-a-time background worker pattern, results announced by an event. One code path then covers new installs, games added before the change, and a cleared cache; no install hook and no one-time backfill job. An eager hook at install is not worth it: it would not cover existing games, and (important, section 5) it is not safe because the installer patches the exe's icon.

Cost (estimates, not measured): per game one `ready` read (about 100 bytes), one stat, one read of the exe (typically 5-100 MB; cap at 96 MB like `pe_info::MAX_READ`, or better read only the headers and the `.rsrc` section range, about 1 MB), parse and decode under 1 ms, PNG encode of 256x256 about 3-5 ms. About 10-60 ms per game on a cold disk, dominated by the exe read. For the 10-20 tiles on screen that is under 1 s in the background; for 1000 games the full backfill would take about 10-60 s of disk work, which never runs because only visible games are asked for (a user who scrolls through all 1000 pays it spread over the scrolling). Memory: one exe buffer at a time (at most 96 MB, or about 1 MB with the partial read). To be measured in the spike on the real library before the Engineer's plan is final.

Cache: `<data>/covers/<safe-entry-name>.icon` (new `Paths::icon_file(rom)` = `cover_file(rom)` with `.icon` appended, the same pattern as `art_file`'s `.art`), content a PNG at the icon's natural size. The extension is deliberately not `.png`: `remove_all_previews` (`store.rs` l.211-226) deletes every `*.png` in `covers/`, which would wipe the icons on "Make all previews again". Invalidation: the cache is valid when its mtime is not older than the exe's mtime and the exe's size is unchanged; to keep this stateless, a 16-byte header is not needed if the rule is "cache mtime >= exe mtime" (a size change always comes with a new mtime). "No icon" is cached as a zero-byte `.icon` file, with the same rule, so an exe without an icon is not re-read on every start. The cache is regenerable, so it needs no migration and no version; `.icon` files should be left out of the backup like previews (check `backup.rs` l.28; unverified).

Delivery to the webview: `get_covers` returns `data:` URLs through IPC (`covers.rs`); there is no asset protocol and no `convertFileSrc` use in `ui/` (the CSP is `null` in `tauri.conf.json`, so `data:` works). Keep that: a 256 px PNG is 10-60 KB, base64 under 100 KB, the same order as today's covers, and avoids opening the asset protocol scope (a new security surface). New additive commands:
- `get_pc_icons(paths) -> { path: data-url }`: cached icons only, never extracts (cheap, like `get_covers`).
- `generate_pc_icons(games)`: spawns the worker for the missing ones and emits `icons-updated` per game and `icons-done`; a new request replaces the one waiting (as `request_covers` does).
Additive, so no IPC version change and no ADR for the contract; the new dependency (`png` in the library crate) is the only decision to ask the user about.

## 3. Generated art: UI or backend

Recommendation: **in the UI, pure CSS (and an inline SVG for initials), no image, no cache, no backend work.** Reason: `Tile.svelte` already draws a placeholder with a CSS gradient from `--c` (system colour), a clamped title `<em>` and a large watermark; the generated art is a deterministic function of the title: a hash of the lowercase title (FNV-1a, 32 bit) picks a hue (and a second hue offset by a fixed amount) for the gradient, plus the initials (first letters of the first two words). It costs nothing per tile (no decode, no IPC, no memory), cannot fail, works for 1000 tiles, and needs no invalidation. A rendered image in the backend would add a decode and a data-URL per tile and a cache for no visible gain. The hash function is a small pure module (`ui/src/lib/tileArt.js`) with a unit test (same title, same colours; different titles differ; empty title). Contrast: the Designer fixes lightness and saturation so the white title and the initials meet the contrast criterion for every hue.

## 4. Priority chain and the current cover logic

Today: `Store::read_cover` returns `art_file` (manual `chooseCover` via `set_custom_art` -> `import_art`, or downloaded) and then `cover_file` (screenshot preview). For the system `windows` (note: its id is `windows`, not `pc`) no preview is ever made (`plan_covers` needs a locatable libretro core; `wine` is not one) and there is no `thumbnails` entry, so the cover map holds a PC game only when the user chose a cover by hand.

Chain: manual cover > exe icon > generated art, decided **in the UI** (`Tile.svelte` already receives `cover`; it gets one more prop `icon`):
1. `cover` present (manual art, from the unchanged `get_covers`) -> today's rendering, unchanged. `chooseCover` and `resetCover` need no change: choosing writes the `.art` file (wins), resetting deletes it and the icon shows again (`resetCover` already reloads covers; it should also reload icons).
2. else `icon` present (new `icons` state in `store.svelte.js`, filled by `get_pc_icons`) -> the icon branch of Tile (not `imageKind`; section 1).
3. else generated art (CSS).
Keeping the icon out of `.art`/`cover_file` is deliberate: a manual cover can never be confused with the cache, `clearArt` cannot delete the icon, and "Make all previews again" cannot either. The menu entry "Set a cover..." (`gameMenu.js` l.77) stays; whether "Reset cover" is shown for a PC game with only an icon is the Designer's/BA's call (it is a no-op today when there is no art).

## 5. Risks

| Risk | Evidence | Mitigation |
|---|---|---|
| **The exe's icon may already be overwritten by the app.** `patch_program` (wine_installer.rs l.1061, called at l.1671 for recipe games and l.2490 after an installer run) calls `mac_icon_for`, and `src-tauri/src/main.rs` passes the app's own icon with the Windows badge (`pc_icon()`), so `set_icon` **replaces the exe's icon resource with the app icon** for games installed through those two paths. Extracting from such an exe gives the same picture on every tile, the very problem to solve. Archive/folder installs (`Start::Archived`, the BlazBlue case) appear not to call it, unverified. | code reading only | Before the build, the TA/PM decides with the user: stop replacing the icon in the exe on these paths (the Dock icon of the running game is then the exe's own, or `mac_style_icon`, which keeps the picture), or save the original icon to the cache before patching. Recommended: extract and cache **before** `patch_program` runs, and make `patch_program` use `mac_style_icon` (the game's own picture on a Mac tile) instead of the app icon. That is a behaviour change of the Dock icon: needs the BA/stakeholder. Games already patched would otherwise show the app icon on their tile. A cheap detector (the group has exactly one 256x256 32-bit entry whose hash equals the known `pc_icon` output) lets `pc_art` treat such an exe as "no icon" so the generated art shows instead. The Engineer's plan must pick one. |
| Exe without icon (installers, some Unity/launcher exes) | `find(.., 14, None)` returns `None` -> `"the program has no icon"` | cache the zero-byte negative result; UI falls to generated art |
| Tiny icon blurred | section 1 | no resampling in Rust; integer pixelated scale in the UI; below a threshold (suggest 32 px) treat as no icon |
| Parsing an untrusted exe | all reads go through `u16_at`/`u32_at` (`get`, no panic) and `leaf_data` (`get(at..at+size)`); `decode_icon` limits width to 1..=512, height to 2..=1024, so at most 1 MB RGBA; `unwrap`s are on slices of verified length; `best.unwrap()` follows a `count == 0` check. Gaps: `entries()` can allocate up to 131 070 pairs from a hostile count (harmless); no check that `used` colours fit (only slows decode, reads are bounds-checked); the `at + size` additions are on `usize` from `u32` (no overflow on 64-bit; the library is not built for 32-bit targets, unverified); no time cap. | the new extract function: read cap (96 MB), cap the number of entries tried (say 16), cap decoded pixels (512x512), the PNG branch must cap dimensions before allocating (`png::Decoder::set_limits`), run in the background worker where a failure is "no icon"; add tests with truncated, zero-section, loop-offset and oversized-dimension files, and one `catch_unwind`-free requirement: nothing may panic (a panic would kill the worker thread and leave `running` set in `CoverState`: the worker must reset it, as the 3b item does for `archive_cancel`) |
| Main exe chosen wrongly | `ready` holds the exe `find_program`/`choose_installed` chose to *launch*; `rank_installed` ranks helpers last, so a launcher can still be the pick for some games | use the launched program (what Play starts) so the icon is the one the user sees in the Dock; if the program is a known launcher the icon is still that of the game's family; no second heuristic |
| Games added before the change | none have a cache | lazy path covers them (section 2); those patched by `patch_program` see the first risk |
| Games on Windows (no Wine) | `windows_pc::prepare` has its own layout | `pc_art` must resolve the exe per platform; the cache and UI are the same. Unverified: the exe location on the Windows path |
| Network, licence, privacy | the icon is the user's own file, read locally, nothing is sent | none |

## 6. Test strategy

- Unit, fakes, CI: `pe_icon` extract with fixed bytes (the existing `program()` fixture plus a 32-bit alpha entry, a PNG entry, a corrupt PNG entry with a good 48 px fallback, no icon, truncated at every header boundary, hostile dimensions); `pc_art` with a temp dir (cache hit, mtime invalidation, negative cache, exe missing); the port fake in `crates/core` tests (`App::pc_icons`); UI: `tileArt.js` (deterministic colours), Tile render for the three states and the priority chain (manual wins, icon, generated), a 256 px icon is not routed through `imageKind`, a 32 px icon displays at 4x.
- Needs a real machine: icons of the user's real games (the five on the screenshot: BlazBlue, KC, YUGI, Strive, NFS13) extracted and looked at (PNG entries, which sizes exist, whether the exes were patched); time for the on-screen set and for a 1000-entry synthetic library; the look on a retina and a 1x screen (Designer).

## 7. Recommendation, order of work

1. Spike (TA, no code to keep): run the extraction over the real games' exes and list the sizes and formats found, the number of already-patched exes, the time per exe. This also settles the first risk.
2. CLOSED by CD-019 (stakeholder, 2026-12-14, "theo khuyen nghi, duyet het"): `png` is accepted for `crates/library`; the icon is extracted before `patch_program` at install time (best effort) and cached; the lazy path stays for everything else; generated art for PC games only; no manual refresh button. `patch_program` itself is not changed by this item (the Dock icon behaviour stays as it is).
3. Engineer: tests first, in this order: `pe_icon::extract` (+ PNG branch), `pc_art` + cache, port and `App` worker, two commands, UI (`icons` state, Tile icon branch, `tileArt.js`). Designer's spec first for the sizes, the threshold and the look of icon and generated art together.

Options table (the only real choice):

| Option | For | Against | Cost |
|---|---|---|---|
| A. Add `png` to the library (recommended) | reads the 256 px PNG entries that modern exes have, writes small PNGs, no new crate in the lock file | one dependency line in one more crate | small |
| B. No `png`: DIB entries only, hand-written stored-PNG writer | no dependency change | modern games fall back to the 48 px entry (blurry), 256 KB per cached icon | medium, worse result |

## 8. Addendum 2026-12-14 (Domain-expert facts, and rulings)

Facts from the Domain expert (read-only, on this machine): BBCF.exe has 2 groups, the biggest 128 px, 32-bit BMP with alpha, no 256; GGST-Win64-Shipping.exe has 32/48/64/92/256 all 24-bit BMP with no alpha (square); NFS13.exe has a 256 px PNG RGBA plus 48/32/16. Consequences for the reader: BMP 4/8/24/32 with the AND mask and PNG entries are all needed (the first two already work, PNG is the gap of section 1); the picker must not assume a 256 entry (BBCF: 128 is the biggest, so 128 px is the normal "good" case: the section-1 threshold of 128 px for smooth display fits it exactly; a 128 px icon with transparent corners goes contained, smooth); "several groups" is real (BBCF has 2): keep the first group (Explorer's rule), but the extractor should try the other groups when the first yields nothing usable, and prefer the group whose biggest entry is largest only as a tie-break, which the Designer/BA may overrule. 24-bit icons without alpha rely on the AND mask, which `decode_icon` already applies; a square opaque icon is shown as is.

Rulings:
1. Q-04 (the Dock edit destroys the original): **extract at install time, before `patch_program`, and cache** (the first mitigation of the first risk of section 5), in addition to the lazy path. The install hook is thus not optional after all: in `install_game_with`/`run_installer` and the recipe path (l.1671, l.2490) call `pc_art::cache_icon(exe)` immediately before `patch_program`; a failure is logged and ignored (best effort, as `patch_program` is). The lazy path stays for games that were never patched (all three existing ones, archive installs) and for a deleted cache. Rejected: counting the Mac-style tile as the icon (it is the app badge icon when `icon` is Some, the same for every game) and restoring from a backup (the exe is rewritten in place with no backup; adding one costs the size of the exe per game). Stale cache rule: after the patch the exe's mtime is newer than the cache, so "cache mtime >= exe mtime" would wrongly invalidate it: for an exe whose icon group is the single 256 px patched entry (the `.icon` section marker, or the badge hash of section 5) the cache is trusted and not re-extracted. The Engineer must pin this with a test (extract, patch, ask again: cache kept).
2. A read-only public function in pe_icon.rs: **yes, needed**: `pub fn extract_icon(exe: &[u8]) -> Result<RgbaImage, String>` (the `Image` type made public or a small public struct), pure, no write path, with the entry cap, pixel cap and the PNG branch; `replace_icon` keeps working through it for its own source picture. Without it nothing outside the module can read an icon (`Image`, `find`, `decode_icon` are private).
3. Games whose main exe is not under native/pc: I checked the code and this machine. `NativeGame` (`crates/core/src/model.rs` l.47: `id`, `name`, `exe` as a host path, `args`, `cover` an optional picture path) is the other way a game is in the library: a native program the user added, with its own exe on the host and its own optional cover. I found no trace of KC Ultimate Masters or YUGI POC YUGI in this app-data folder (no profile, no entry in `roms/pc`, no match in any file): their source is not known from here (another machine's data, a native entry, or a different ROM folder); **not verified**, the Domain expert or the PM should say where they come from. Design consequence: `pc_art` takes an `ExeSource` resolved per entry, not a path under native/pc: (a) a `.pcgame` entry -> `ready` in `native/pc/<id>` as now; (b) a `NativeGame` -> its `exe` host path, and its `cover` field, when set, is already the manual cover that wins; (c) anything else (no resolvable exe) -> no icon, generated art, never an error. The cache key stays the entry's file name (`icon_file(rom)`) for (a); for (b) key by `native:<id>`. The UI chain is unchanged because it only asks for icons by game path/key.

## 9. Update after CD-019 (2026-12-14)

Pre-patch extraction, exactly where:
- Recipe path: in `wine_installer.rs` the call `patch_program(&exe, recipe, icon, true, log)` at about l.1671 sits inside `if let Some(exe) = recipe.program_in_game(game, &program) { ... }`. Insert `pc_art::cache_icon(paths, entry, &exe, log)` as the first statement of that block, before `patch_program`.
- Installer path: in `run_installer`, after `let installed = choose_installed(...)` and `let program = windows_path(...)`, insert `pc_art::cache_icon(paths, entry, &installed, log)` immediately before `patch_program(&installed, recipe, icon, true, log)` (about l.2490).
- Both need the entry (the `.pcgame` file name) for the cache key; `run_installer` and the recipe function receive `disc`, and the entry name is `game_id`-derived, so the key is built from `paths.icon_file(entry)`: the Engineer checks that the entry path is available at both places (or passes the game id and derives the file name the same way as `cover_file`); if not, key by game id and make the lazy path use the same key. Open point, not verified.
- `cache_icon` never returns an error to the caller: it logs ("The tile keeps no icon: ...") and returns. It must not change the exe.
- The archive/folder path (`install_into`) does not patch: no hook; the lazy path serves it.

Cache rule for an exe that is already patched: valid when the cache file exists and is not older than the exe, OR when the exe is recognised as patched (its icon group holds exactly one 256x256 32-bit entry stored in a section named `.icon`, the mark `append_section` writes) and a cache file exists at all: then the cache is trusted whatever the mtimes, and the lazy path never re-extracts from a patched exe. A patched exe with no cache gives "no icon" (generated art): the original picture is gone.

Required test (Engineer, written first): build the fixture `pe_icon::tests::program()` with a known icon; `cache_icon` -> a cache file exists; run `patch_program` on the same exe (changes mtime and the icon); ask the lazy path for the icon again -> the same bytes as before the patch (cache kept, not replaced by the Mac tile); and a second case: patched exe, no cache -> no icon.

ExeSource stays open: (a) `.pcgame` entry via `ready`, (b) `NativeGame.exe`, (c) a folder copied in by hand and run (KC Ultimate Masters, YUGI POC YUGI per the stakeholder), whose storage the Domain expert is checking. `pc_art` takes an `ExeSource` enum so a new variant needs no change to the cache, the commands or the UI.

Engineer order (files each step may touch):
1. `crates/library/Cargo.toml` (+`png`), `crates/library/src/pe_icon.rs`: public `extract_icon`, PNG branch, caps, tests. Nothing else.
2. `crates/library/src/adapters/pc_art.rs` (new), `adapters/mod.rs`, `crates/core/src/paths.rs` (`icon_file`): ExeSource, cache rule, `cache_icon`, tests with temp dirs.
3. `crates/library/src/adapters/wine_installer.rs`: the two one-line hooks only, plus the pre-patch test.
4. `crates/core/src/ports.rs`, `service.rs`, `crates/library/src/adapters/store.rs` (or the new adapter's wiring): port, fake, `App::pc_icons` and worker.
5. `src-tauri/src/commands/covers.rs`, `src-tauri/src/main.rs` (register commands), `ui/src/lib/api.js`: `get_pc_icons`, `generate_pc_icons`.
6. `ui/src/lib/store.svelte.js`, `ui/src/lib/tileArt.js` (new), `ui/src/components/home/Tile.svelte`, `ui/src/components/home/*` that pass `icon`, and their tests: icons state, chain, generated art for PC games only (system `windows`), no refresh button.
Steps 1-3 can be reviewed on their own (no UI); step 6 waits for the Designer's spec.

## 10. Review rulings on backend steps 1-3 (2026-12-15)

- Group rule: the first group with a readable icon (Explorer's rule) replaces the tie-break "largest icon" of section 8. BBCF gives 128 px either way.
- `decode_icon` alpha rule (alpha if any pixel has alpha, else the AND mask) is the Windows rule and is accepted; it also corrects `mac_style_icon`.
- `apply_recipe` takes `disc` (the cache key); `game_exe` and `ExeSource::{Entry, Host}` are accepted as the realisation of section 9 "ExeSource".
- Owners of what is left: REQ-PCART-13 thresholds, the under-32 px rule and REQ-PCART-15 trim go to step 6 (UI, Designer's Q-02/Q-03 values) or a small backend step 4a if the Designer wants them in the cached PNG (the TA's recommendation: decide on the picture in the backend, once, so every screen agrees); REQ-PCART-26 (remove `.icon` with the game) and the `backup.rs` exclusion go to step 4 (core/store wiring, where the game removal and backup live); Windows without Wine (`windows_pc` layout) is a new item for `game_exe`.
