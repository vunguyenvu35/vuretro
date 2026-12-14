Role: tester

# Test report: WIZ-ARCHIVE steps 0 and 1 (ZIP-SPACE, ZIP-PROGRESS), round r1

- Branch `wiz-archive-step1`, worktree `.claude/worktrees/eng-wizarchive`, **head verified: 3d97bc4** (the Engineer's fix for the unknown-size figure; first looked at a8ecaf3, everything re-run on 3d97bc4).
- Judged against the BA spec as clarified 2026-12-14 (REQ-WIZA-20, 21, 30, 32), tech-design step 1, screen spec T70/T71/T72.
- Scope (CD-006): from `git diff --name-only main`: Rust in `crates/library` (Cargo.toml, wine_installer.rs, archive/{mod,plan,staging}.rs, lib.rs, unpack.rs), UI (PcWizard.svelte, pcwizard.js, pcwizard.test.js), docs. Dependents of vuretro-library: vuretro-runner and src-tauri.

## Verdict: PASS for what was verified (0 blocker, 0 major, 0 open defects). See "Not verified".
One defect was found on a8ecaf3 (DEF-1, below) and was already fixed in 3d97bc4; verified fixed.

## Checks (on 3d97bc4, CXXFLAGS set, --offline)
- run: `cargo fmt --all --check`: ok
- run: `cargo clippy -p vuretro-library -p vuretro-runner --all-targets --offline -- -D warnings`: ok
- run: `cargo test -p vuretro-library -p vuretro-runner --offline`: library 222 passed, 11 ignored; runner 72 passed, 1 ignored; 0 failed
- run: `cargo check --manifest-path src-tauri/Cargo.toml --offline`: ok
- run: `node --test ui/src/lib/pcwizard.test.js ui/src/lib/pcwizard.render.test.js`: 19 passed, 0 failed
- run: `npm run build`: ok
- run: Cargo.lock and src-tauri/Cargo.lock diff against main: empty (the sysinfo `disk` feature added no package)
- run: grep "minute or two" in crates, src-tauri/src, ui/src: no hit except the Engineer's guard test that builds the phrase with `concat!`
- skipped: vuretro-core tests (not touched; a dependency, not a dependent); full workspace and full UI suite (not asked, "test all" not requested)
- skipped: `node scripts/ui-shots.mjs` design gate comparison: the only visible change is one sentence on the Install step, reachable only by running an installer; `longWait` is never set yet (step 4/5), so only T71 can show. Recorded as a gap of the Look case, not a screenshot comparison.
- run (read): UI strings against screen spec: `installWaitText(true)` equals T70, `installWaitText(false)` equals T71 exactly; neither contains "minute"; the old "This takes a few minutes" is gone from PcWizard.svelte.

## Independent checks (my own scratch tests in a scratch copy under the scratchpad, branch untouched)
Own numbers, all pass on 3d97bc4:
- BlazBlue: 18773 entries summing 17.6 GB, archive 17.4 GB: needed = 18 480 000 000 (17.6 + max(0.88, 0.5)); text "Not enough free space: about 18.5 GB are needed, 10.0 GB are free on V"; does not contain "17.6". Matches the clarified spec.
- 2 GB of entries: needed 2.5 GB ("2.5"). Matches.
- Boundary: free = 18 480 000 000 passes, one byte less fails. margin(10 GB + 20) = 500 000 001 (5 % wins just above 10 GB).
- Unknown size (one None among entries, archive 17.4 GB): needed_size = 52.2 GB, assumed flag set; verdict figure 52.2 + 2.61 = 54.81; the log line (`assumed_text(with_margin(..))`) reads "about 54.8 GB is assumed". Matches the clarified REQ-WIZA-32 (with margin).
- All-zero entries on a 0-byte disk, an empty zip: pass, no margin.
- unpack_text: 2 GB-1 byte no size; 2 GB "about 2 GB"; 2.5 "2.5"; 9 949 999 999 "9.9"; 9 950 000 000 "10"; 17.6 "18"; u64::MAX no overflow; "10.0" kept in the space message, size text drops ".0": the two rules are separate, as clarified.
- Order and leftovers: with a disk too small (zip and 7z): `Err` starts "Not enough free space", the directory `root` and its parent `pc/` were not created (the fake disk is asked while the folder does not exist), files already in `root` (an existing prefix) survive. Failure mid-extract (zip with an escaping name), failure of the marker write, bad archive: no `game.unpacking`, no `game`, no `unpacked` left. A stale `game.unpacking` is cleared.
- The real `SysinfoFreeSpace` returns a value for a folder whose parents do not exist yet.

Mutation checks (scratch copy, one at a time; "killed" = a test failed):
- margin +1: killed (branch tests). Verdict `>=` to `>`: killed (branch tests). Archive x3 to x2: killed. Long-wait threshold 2 GB to 3 GB: killed. Unknown sum without the guess: killed. Check moved after the folder is made: killed (branch test and mine). Remove cleanup of `game.unpacking`: killed (branch tests).
- **Survived the branch's own tests**: removing the `if done.is_err() { remove game; remove marker }` block. Only my scratch test caught it. See gap G-1.

## Defects
- DEF-1 (major, FIXED in 3d97bc4, verified): on a8ecaf3 the "size could not be read; about N GB is assumed" line showed archive x 3 without the margin, against clarified REQ-WIZA-32 (N with the margin). Verified fixed: 54.8 for a 17.4 GB archive, test added by the Engineer. No separate defect file written because it was fixed before the verdict; this paragraph is the record.
- No open defects.

## Gaps and open points (not defects)
- G-1 (minor, coverage): no branch test fails if the cleanup of `game` and the `unpacked` marker after a failure is removed (the `game.unpacking` part is covered). In practice the failing cases leave `game` absent anyway (rename is last). Suggest one test, for the Engineer, not blocking.
- G-2: the unknown-size path (`None` sizes) is covered only by the pure function; the readers used (zip, 7z, rar) always return `Some`, so no real archive reaches it today. REQ-WIZA-32's "fixture where the reader returns no sizes" is met at function level only.
- G-3: REQ-WIZA-21's page-level test with a 17.6 GB size is open until the step that sends sizes to the page (BA noted this in the spec). Met here only by `installWaitText(true)` and a flag.
- G-4: E0d finding (storage report lists `.arc-*`/`.del-*` hidden folders as games) is for the PM, step 3; not part of this verdict.
- Out of scope text with "can take several minutes" / "can take a minute" (destination step, Sidebar) remain; the spec names only the two sentences.

## NOT verified (needs a real machine or was not tried)
- The real 17.4 GB BlazBlue archive (18773 entries) and a real unpack; a really full or nearly full disk; the real free-space reading with a separate Data volume, a network mount or a stuck mount.
- Windows and Ubuntu (the `\\?\` prefix strip, `Disks` there); CI is off.
- The real app and the wizard on screen (no screenshot; design-gate Look case unrun, reason above); a real rar (no fixture, only an error case on a bad rar) and a 7-Zip-made archive.
- Step 0 spike claims (PE ProductName, 32/64-bit, symlink behaviour of rar, try_lock on Linux/Windows) were only read from the handoff, not re-run.
- I did not touch the Downloads archive and unpacked nothing real; only synthetic zips and one 7z.
