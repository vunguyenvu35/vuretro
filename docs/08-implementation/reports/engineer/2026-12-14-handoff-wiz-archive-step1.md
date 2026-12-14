---
id: HO-WIZ-ARCHIVE-S1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (steps 0 and 1); docs/01-business-analysis/spec/wiz-archive.md rev 3
links: docs/08-implementation/reports/engineer/2026-12-14-plan-wiz-archive-step1.md
---
Role: engineer

# Handoff: WIZ-ARCHIVE steps 0 and 1 (r1)
Branch `wiz-archive-step1`, worktree `.claude/worktrees/eng-wizarchive`. Commits: plan, red tests, code. Not pushed, not merged, not declared done.

## Step 0: spike results (evidence, no download, no foreign program run, no product code kept)
- **E0a ProductName: cheap and reliable on a generated PE; build it.** A throw-away reader (about 70 lines: resource directory type 16, first id, first language, then the `ProductName` and `FileDescription` strings of the VS_VERSIONINFO) read both strings from a PE made by the test helper style (`build_pe` plus a hand-made `.rsrc` section). 100 MB file: parse 57 us; with seek reads of the header and the resource slice only 94 us (reading the whole file, which `pe_info::read` does, was 18 ms). Budget of 50 ms met by a wide margin. Not tried on a real exe (BBCF.exe is only inside the stakeholder's zip; I did not open it): real resource trees (many types, several languages, a large `.rsrc`) are the remaining risk; the reader must cap what it reads of `.rsrc` and must pick the language with care. Spike removed (file restored).
- **E0b 32/64-bit: not decided, stays PrefixCaps off.** Evidence read: the engine template on this Mac (`native/templates/<hash>`) is `#arch=win64` with `drive_c/windows/syswow64` (858 files) beside `system32` (788), so the layout is WoW64. That says nothing about whether a 32-bit or 64-bit program runs; running Wine was out of scope. Must be tested on a real machine with `succeed_exe()` (32-bit) and a 64-bit program.
- **E0c library facts.**
  - 7z symlink: `sevenz_rust2` 0.25 has no symlink handling; its default extract writes every non-directory entry as a regular file (a link entry would become a file holding the target text, verified by a test: `is_symlink=false`). The attribute word is exposed (`ArchiveEntry::windows_attributes()`, `has_windows_attributes`) and survives a write/read round trip (an entry written with `0x8000 | 0o120777<<16` read back as unix mode `120777`). So a symlink entry can be recognised and skipped (`attr & 0x8000 != 0 && (attr >> 16) & 0o170000 == 0o120000`). The fixture was made by our own writer: there is no 7z tool on this Mac, so what a real 7-Zip writes for a symlink is **not verified** (hand).
  - rar: `unrar_sys` vendored C++ has `ExtractSymlink`, so the crate's `extract_with_base` can create links (`extract.cpp` ~815; `Cmd->SkipSymLinks` exists but the Rust crate does not set it, read only). `FileHeader::file_attr` is public. Whether a link is really created is **not verified** (no rar tool, no fixture). The design's "remove any link after extraction" sweep is therefore needed for rar.
  - 7z dictionary: `Archive.blocks[i].coders[j].properties()` and `encoder_method_id()` are public, so the LZMA/LZMA2 dictionary size can be read before decoding (LZMA2: byte 0 gives `(2 | (b & 1)) << (b/2 + 11)`; LZMA: bytes 1..5). The decoder's own memory limit is hard-wired to `usize::MAX`, so without our check nothing stops a huge dictionary. The "refuse over half the RAM" mitigation is implementable. Observed on our own 7z: coder id `0x21` (LZMA2), props `0x16` = 8 MiB.
  - `File::try_lock` on macOS: works as designed (first lock Ok; a second handle to the same file in the same process gets "would block"; after dropping the first, Ok). Linux and Windows: **by source reading not possible**: rust-src is not installed here, so std's source is not available; behaviour on those two is from the documentation/knowledge only, and CI is off. Toolchain is 1.100.
  - `Disks` call on this Mac (debug build, warm): 18 to 40 ms (one run under parallel test load: 92 ms), so the 100 ms budget is met but not by a huge margin. Mounts: `/` and `/System/Volumes/Data`, both named "Macintosh HD", the data folder maps to `/` (longest prefix of `/Users/...`), both report the same free space (about 597 GB).
- **E0d hidden folders: not ignored by one scanner, the others are safe.** Read only (no test written: the correct result needs a decision, see below).
  - `storage::report` (`adapters/storage.rs` `children(native/pc)`) lists every directory child of `native/pc`, so `.arc-*`, `.del-*` and the existing `.iso-*` appear as items in group `games` named like the folder (they are not "leftover" because `is_game_id` rejects a leading dot, so they cannot be cleaned there either), and their bytes are counted. **Needs a change** (step 3): skip them in that list or give them their own label; PM/TA to decide what the storage screen should say.
  - `Service::found_native_games` reads the direct children of `native/` only (not `native/pc`): unaffected. `scan.rs` reads `roms/pc/*.pcgame`: unaffected. `clean_leftover` takes only names that pass `is_game_id`: cannot hit a hidden folder.

## Step 1 delivered (REQ-WIZA-20, 21, 30, 31, 32 figures, 42 `game.unpacking` part)
- `crates/library/src/archive/{mod,plan,staging}.rs` (new). `plan.rs` pure: `margin` (max of 5 % and 500 MB), `space_verdict`, `needed_size` / `assumed_size` (archive x 3, flagged), `unpack_text`, `not_enough_text`, `assumed_text`, `is_long_wait` (2 GB). `staging.rs`: `FreeSpace` trait, pure `volume_of` (longest mount prefix), `SysinfoFreeSpace` (nearest existing parent, canonical path).
- `unpack::list()` returns files with `Option<u64>` sizes for zip, 7z and rar; `names()` is a wrapper (it no longer returns zip directory entries).
- `unpack_into_game` now lists, sums, checks room and fails with "Not enough free space: about N GB are needed, M GB are free on <volume>" before any folder is made; an unreadable disk logs "The free space of the disk could not be read, so it was not checked" and goes on; any later failure removes `game.unpacking`, `game` and the marker. Log line is `unpack_text` (T72). Doc comment near the old line 1602 reworded; the phrase is gone from `crates/`, `src-tauri/src/`, `ui/src/` (a test pins it).
- UI (the tech design puts it in step 1): `installWaitText(longWait)` in `pcwizard.js` (T71 / T70 exact strings) used by `PcWizard.svelte` where "This takes a few minutes" was. `w.longWait` is never set yet (it comes from the backend plan in step 4/5), so today only the T71 text shows.
- `sysinfo` got the `disk` feature; `Cargo.lock` and `src-tauri/Cargo.lock` unchanged (no new package).

## Decisions I made where the spec is ambiguous (please confirm; each is one line to change)
1. **Needed figure includes the margin.** REQ-WIZA-30 defines needed = sum + margin and the message says "about N GB are needed", but its example says 17.6 GB needed gives "17.6". I show sum + margin (17.6 GB of files gives "18.5"). The test pins this.
2. **"about 2 GB" vs "one decimal below 10 GB".** REQ-WIZA-20 asks for both; I write one decimal below 10 GB and drop a trailing `.0` ("about 2 GB", "about 2.5 GB", "about 18 GB").
3. **Empty size sum needs no room** (no margin), so an empty or all-zero list is not a space failure.
4. **Any entry with an unknown size makes the whole figure a guess:** max(known sum, archive x 3).
5. **GB is 10^9** (the app's convention).
6. The REQ-WIZA-21 "17.6 GB fixture size finds long time" criterion is met by the pure function with a flag, not by a rendered 17.6 GB fixture: no size reaches the page until step 4.

## r1a: after the BA clarification (2026-12-14)
Checked against the final REQ-WIZA-20, 21, 30, 32. Already matching: needed figure with margin; space message always one decimal ("10.0") by its own formatter, separate from the unpack text ("2", "2.5", "18"); GB = 10^9; zero sum needs no margin. Fixed (tests first, red commit then code): (a) one unknown size makes the whole figure `archive x 3`, no partial sum (before: max of the two); (b) the guess carries the margin: new `plan::with_margin`, the "size could not be read" line shows the figure with the margin and the verdict adds it to the x3 figure. Test numbers now the BA's: 17.6 GB -> 18.48 -> "18.5" vs "10.0", and not "17.6"; 2 GB -> 2.5 GB. Same checks re-run: fmt, clippy -D warnings, library 222 and runner 72 tests, src-tauri check, pcwizard node tests 19, npm run build: all ok.

## Self-check (not a PASS confirmation). All in the worktree, `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"`
- run, ok: `cargo fmt --all --check`
- run, ok: `cargo clippy -p vuretro-library -p vuretro-runner --all-targets --offline -- -D warnings`
- run, ok: `cargo test -p vuretro-library -p vuretro-runner --offline` (library 222 passed, 11 ignored; runner 72 passed, 1 ignored)
- run, ok: `cargo check --manifest-path src-tauri/Cargo.toml --offline`
- run, ok: `node --test ui/src/lib/pcwizard.test.js ui/src/lib/pcwizard.render.test.js` (19 passed); `npm run build`
- skipped: `vuretro-core` tests (not touched; it is a dependency of the library, not a dependent), the full UI suite, `node scripts/ui-shots.mjs` (the only visible change is one sentence on a step that cannot be reached without running an installer), full workspace.
- Red-then-green: the red commit failed 17 Rust tests and 2 JS tests; the code commit turns them green; no expected value was changed (two test expressions were reshaped for clippy: `1 * GB` to `GB`).

## Not verified
The real 17.4 GB archive; any real unpack with a real full or nearly full disk; Windows and Ubuntu builds and `try_lock`/`Disks` behaviour there (the Windows `\\?\` prefix strip is untested); the real app and the wizard on screen; a real rar or a real 7-Zip-made symlink entry; a PE with a real version resource; Wine and 32/64-bit; the `Disks` time under a stuck network mount; APFS volume names on a Mac with a separate Data volume name. `node_modules` in the worktree is a symlink to the main checkout's (not committed).

## For the PM
- E0d item: the storage report lists the hidden staging folders as games (needs a decision and a change in step 3).
- Out-of-scope, not touched: the Destination step text "it can take several minutes" (`PcWizard.svelte`, destination step) and Sidebar "can take a minute" have no replacement string in the screen spec.
- Commands to repeat: `cd <worktree> && cargo test -p vuretro-library --offline archive:: unpack:: wine_installer::tests::zip` and `node --test ui/src/lib/pcwizard.test.js`.
