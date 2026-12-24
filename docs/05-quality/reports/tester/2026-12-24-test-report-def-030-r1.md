---
id: TEST-DEF-030-r1
status: draft
date: 2026-12-24
author-role: tester
sources: DEF-030 row of docs/04-wbs/backlog.md; docs/08-implementation/reports/engineer/2026-12-24-handoff-autorun-r1.md; diff 19eb7e0..fec7b27
links: DEF-030
---
Role: tester

# Test report — DEF-030 r1
- Build tested: `fec7b27` (code `abb2e5c`), clean `git archive` extract. Compared with `19eb7e0` (old code) and `aeeff0b` (tests without the fix).
- Date: 2026-12-24. Environment: one Mac, macOS arm64.
- Intake (PRO-34): the worktree is clean and its head is `fec7b27`. After `abb2e5c` only the changelog and the handoff changed.

## 1. Verdict: PASS
All four criteria of the backlog row are met, with 0 blocker and 0 major defects. No planned case was left unrun. What is outside this test is in section 5.

## 2. Figures
Scoped checks (CD-006). Changed: `crates/library/**/*.rs` and `*.md`. Direct dependents: `runner`, `src-tauri`.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| clippy, library and runner, all targets, `-D warnings` | run: clean |
| `cargo test --locked -p vuretro-library -p vuretro-runner` | run: 733 passed, 0 failed, 19 ignored (includes the macOS test with a real hdiutil image) |
| clippy, `src-tauri`, all targets, `-D warnings` (placeholder `ui/dist`) | run: clean |
| `cargo test`, `src-tauri` | run: 29 passed, 0 failed |
| New tests on `aeeff0b`, without the fix | run: both fail, with panics at old lines 3129 and 3602 |
| Mutation: the removal of the opening quote taken out | run: both new tests fail, so they guard the quote change |
| Trial merge with `main` `8554202` | run: conflict in `CHANGELOG.md` only, both lines to be kept |
| Merged code: library unit tests | run: 679 passed, 0 failed, 21 ignored |
| Merged code: clippy, library and runner | run: clean |
| docs-linkcheck | run: 144 problems on `19eb7e0` and on `fec7b27`, same list; 142 on `main` and on the merge, same list. None is new |
| Merged code: runner tests, `src-tauri` clippy and tests | skipped: both passed on the branch, and the merge has no code conflict. They belong to the PM's checks after the merge |
| UI tests, `npm run build` | skipped: no UI file changed |
| core, controls, settings, play | skipped: not changed, and they do not depend on library |
| Full suite | skipped: the user did not ask "test all" |

The merged code was built on `b123398`. `8554202` adds only the backlog and the DEF-029 test report to it.

## 3. Defects
**New:** none.

**DEF-030, proposed severity: major.** A valid disc stops the installer search with a panic.
- When a disc image is chosen in the PC wizard, the app probably closes. That is from reading the code (`inspect_pc_installer` is not async); it was not tried.
- It is not a blocker: no data is lost, only some discs are affected, and choosing the setup program itself does not use this search.

**Old gaps, the same before and after this change (proposed for the backlog):**

| Gap | Proposed severity |
|---|---|
| In a disc image, `open=.\Tools\setup.exe` or `./...` is not found, but in a folder it is. `Iso::find` does not skip `.`. A usual name is used if there is one; otherwise the person reads "there is no installer in this disc image" | minor |
| `autorun.inf` in UTF-16, or in an old code page with an accent in the installer's path, is not matched. The usual names are tried | trivial |
| `D:\setup.exe` (a drive letter) and `tools\..\setup.exe` are not followed. The usual names are tried | trivial |

The handoff also lists that `find_program` does not read quotes. I confirmed that by reading only.

## 4. Beyond the suite
**Own list of forms, old and new code.** I tried 95 forms of `autorun.inf`, and a disc without one. Each went through `find_installer` on a folder, and through `installer_in_iso` and `inspect_installer` on an image made with `hdiutil makehybrid`. One disc had `SETUP.EXE`; one had no usual name. That gives 189 rows for each version.

| Result, old to new | Rows |
|---|---|
| Same answer | 118 |
| Panic, now an answer | 46 |
| Usual name or nothing, now the file that `autorun.inf` names | 25 |
| A file that `autorun.inf` named before, now another | 0 |
| Panic in the new code | 0 |

- **Now read correctly:** spaces, tabs and no-break spaces around the value; arguments; upper case; `\` and `/`; a leading backslash; quotes, also unclosed or doubled; LF or no line end; a UTF-8 BOM; 1 MB of spaces or arguments.
- **Fall back safely:** no `.exe`, an empty value, an empty file, binary data, a 1 MB name, UTF-16, a code-page accent in the name, `openfoo=`, `shellexecute=`, `;open=`, and a disc without `autorun.inf`.
- **`..\` paths:** six forms pointed at a real file beside the disc folder. None was chosen, in a folder or in an image.
- **`.exe` twice in a line:** the first one is used, as before.
- **Quoted paths with spaces or long names:** `"My Tools\my setup.exe" /s` and similar are found in real hdiutil images, with and without Joliet. The old code found none of the quoted ones.
- **An accented name** (`mysetupé.exe`) is found in the folder. It is not found in my hdiutil image, whose basic file list, the only one vuretro reads, does not hold that name as written. The Engineer's hand-made image covers that case.

**Random lines.** 60,000 generated lines were compared with a copy of the old expression.
- Old code: 833 panics.
- 58,574 lines gave the same answer, 593 were newly found, and none gave a different file.
- 3,000 of them also went through both real functions, with no panic and nothing outside the disc.

**Can the quoted path pick a worse file than before?** Only in one rare form. `open="game.exe" setup` now gives `game.exe`, where the old code fell back to `SETUP.EXE`. The word "setup" is looked for in the whole line, arguments included. The same line without quotes already gave `game.exe`, and it is the program the line names. I accept it; it is not a defect.

**Changelog line:** true, including its statement of what was not tried.

**Corrected during the test.** My first comparison runs shared one build folder, and cargo reused the wrong binary. My first list also had a file name without the word "install". I discarded both and repeated them with separate build folders and correct names. Only the repeated results are given here.

## 5. Not run, and why
- The real app, before or after the fix: starting vuretro was not allowed. That the app closed on the old panic is therefore not confirmed.
- A real install, `run_installer` and `install_game_logged` from end to end: they need Wine. Only their search step was tested.
- A real game disc or a published disc image: none was used. Images made by other tools may hold shortened names, and vuretro does not read the Joliet names.
- Ubuntu and Windows: no such machine, and CI is off.

## 6. Traceability
| Criterion | Covered by | Result |
|---|---|---|
| 1. With and without spaces, and with text after the name: the same installer, in a folder and in an image | new tests, own list | met |
| 2. No `autorun.inf` text makes the search panic | own list, random lines, code read | met for everything tried. By reading: the cut is now made in the same text that was searched |
| 3. Lines that worked give the same installer | own list, random lines | met |
| 4. The tests fail before the fix and pass with it | `aeeff0b` and `fec7b27` | met |

## 7. Residual risks and recommendations
- Merge, and keep both changelog lines.
- After the merge, run the runner tests and the `src-tauri` clippy and tests on `main`.
- In the local app build, choose one disc image whose `autorun.inf` has `open = setup.exe` in the PC wizard. This is the one step that shows the fix in the real app.
- Log the old gaps of section 3.

---

**Clean-up:** I attached no disk image. One attached image (`bl814-tm/i.dmg`) belongs to another session, and I left it alone. My builds and test discs are deleted. The logs and probe sources are in `/private/tmp/claude-501/s/837890841234/scratchpad/def030`.
