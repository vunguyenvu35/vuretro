---
id: TD-REN-04
status: draft, revision 8 (after the test r1: section 2c, and what it changes in 2, 2a, 3, 5 to 7; answers Q-01 to Q-05 of docs/01-business-analysis/spec/renderer-change.md)
date: 2026-12-28
author-role: ta
sources: >
  docs/04-wbs/backlog.md (REN-04); docs/06-governance/decisions/CD-046.md; code of main at 23e969a, read only:
  crates/library/src/adapters/{wine_installer,gptk,launcher}.rs, crates/core/src/pcprofile.rs, crates/library/data/pc_games.json;
  branch design/PC-HANDOFF-1 (TD-PC-HANDOFF-1), read only. No app, engine or Wine was started, and no data folder was read
links: REN-04 (docs/04-wbs/backlog.md); docs/04-wbs/context/REN-04.md; PC-HANDOFF-1; SEC-AUDIT-1.3
---
Role: ta

# Tech design: changing the renderer puts Wine's own libraries back (REN-04)

## 1. Does the code do this? Yes, and there is a second fault

Confirmed by reading `wine_installer.rs` and `gptk.rs`. What a game then does was not seen.

| # | Fault | Where |
|---|---|---|
| F1 | A renderer's libraries are copied over Wine's in `system32` and `syswow64`. No code puts them back | `install_dxvk`, `gptk::install` |
| F2 | The mark in `ready` (`dxvk`, `dxvk9`, `dxmt`, `d3dmetal`) means "was copied once", and is never removed. Going **back** to a renderer therefore copies nothing | `apply_profile` |

What is in the game's Windows after a change:

| Change | Files left |
|---|---|
| DXMT, then Wine's own | DXMT's `d3d10core`, `d3d11`, `dxgi`, `winemetal` (the row's case) |
| DXVK, DXMT, then DXVK (F2) | DXMT's files, while the start says "DXVK" |
| D3DMetal, then any other | Apple's `d3d10`, `d3d10_1`, `d3d12`, `atidxx64`, `nvapi64`, `nvofapi64`, as far as the import had them |
| DXVK for Direct3D 9, then Wine's own | DXVK's `d3d9` |

No recipe we ship names a renderer, so only a renderer in a game's profile leads here (chosen by the person, or suggested at the install).

## 2. The rule

**Limit (given with the item):** a library that vuretro did not put there is never removed, nor overwritten without being kept. **A mark starts the work; only the bytes prove whose a file is.**

1. **Settled** means: the renderer marks in `ready` are exactly the wanted one (none for Wine's own) and there is no `renderer:changing`. Then nothing is done.
2. If not settled, at Play: add `renderer:changing` to `ready`, then **put back**: go through the names of every marked renderer, each only in the folders that renderer uses (D3DMetal: `system32` only), by the table in 2a.
3. **An old mark goes only when each of its libraries is done** (Q-03): put back, removed, not there, or left on purpose by the table. If one failed, that mark and its record lines stay, so the next Play finishes it, also when the person changes nothing. The wanted renderer is still tried.
   Then fetch the wanted renderer. **Only then** write its mark and the record (2a), and copy it. So a renderer that was never had leaves no mark, **except DXMT**: its mark is written before the fetch (2c).
4. Whole: remove `renderer:changing`. Anything failed: it stays, the person is told (section 3), the log says it, and the next Play goes on from there. The game still starts, except where DXMT or D3DMetal cannot be had at all.

**Games that are wrong today are cured at their next Play:** several marks, or one that is not wanted, is "not settled". No migration.

**Why the engine and not a backup copy:** games set up before this change have no backup, and DXMT also changes the engine.

### 2a. Whose file is it? (answer to Q-01)

A file is **known** when its bytes are the same as one of these, for that name and that folder:
- **the record**: the SHA-256 of each library vuretro is about to copy, a line each in `ready` (`lib:system32/dxgi.dll=<sha256>`), written before the copy. A name may have two lines while a change is not finished;
- **a release** vuretro has on this disk: `native/wine/<release>` of the pinned releases, `native/gptk`;
- **the engine** the game is about to use: `lib/wine/x86_64-windows` for `system32`, `i386-windows` for `syswow64`. For DXMT, "the engine" is the one its copy was made from, here and in the table; the files of the copy are only known, never put back (2c).

A 64-bit file is only compared with 64-bit ones, a 32-bit file with 32-bit ones.

| The file there now | Put back, the engine has the name | Put back, the engine does not | Copy the wanted renderer |
|---|---|---|---|
| none | the engine's is copied | nothing | copied |
| known | replaced by the engine's | **removed** | replaced |
| anything else | **kept beside**, then the engine's | **left there**, logged | **kept beside**, then replaced |
| a link, or a folder | left, logged | left, logged | left, logged |

**Done or failed?** A link or a folder that was left counts as **done**, and so does a foreign library that was left: it is on purpose, and trying again at every Play would change nothing. It is logged once. If the person takes the link away later, the app sees that only at the next change of renderer. **Failed** is: the engine's folder is missing, a file cannot be read, a copy beside cannot be made, or a copy fails.


- **Kept beside** = a copy `<name>.vuretro-kept` in the same folder, then `-2`, `-3`: an earlier one is never written over. If it cannot be made, the file is not changed and the step has failed.
- vuretro does not put a kept file back or delete it. It goes only when the person removes the game.
- If the engine's folder of libraries is missing, no file is put back or removed, the old mark stays and the log says so. The wanted renderer is still copied (rule 3); what it replaces is kept beside, because without the engine it is not known.

| Watched case | What happens |
|---|---|
| The release is no longer on the disk, or the toolkit was imported again in another version | the record still knows the file |
| A game made by an older vuretro (no record), release still there | compared with the release |
| The same, release gone or changed | not known: Wine's own names are kept beside and replaced, so the game is cured. A name the engine lacks (`winemetal.dll`, `nvapi64.dll`) stays, logged. Nothing is fetched just to compare |
| Wine updated the game's Windows and replaced a file by itself | the same: kept or known, never lost |

### 2b. Rulings after run 1

| # | Question | Rule |
|---|---|---|
| 1 | Sikarugir's `atidxx64.dll` and `nvapi64.dll`, "Wine placeholder DLL", which its engine folder does not have | **No special rule.** Unknown: kept beside at the first D3DMetal, and not put back. A placeholder holds no code of its own, so a game should not miss it (knowledge of Wine, not tried). The copy stays, so nothing is lost |
| 2 | The engine that DXMT's copy was made from | It is the engine; the copy is known (2c, after the test) |
| 3 | A kept copy with the same bytes is there already | Used again, as built. Else every failed Play would add one |
| 4 | A file that is called `<name>.vuretro-new` already | **Nothing is removed or written over by its name.** The unfinished copy is made with "only if not there" (`create_new`); a taken name means the next one, `-2`, `-3`. The app deletes only the one it made itself in this very step. What a crash leaves stays: at most one library for each crash, gone with the game |
| 5 | P5 | whole in run 2a |

**The Unix library of DXMT (found while reading).** At an install, the engine is the plain one, not DXMT's copy, and `install_unix_lib` writes `winemetal.so` over whatever that engine has, also an engine the person added. That breaks the limit. It is not needed: `dxmt_engine` puts all of DXMT's Unix libraries in its copy, and Play uses the copy whenever a profile names DXMT. **So `install_unix_lib` goes**, with its part of the test `dxmt_overrides_dxgi_too...`. A recipe that names DXMT with no profile would run without the copy; none exists, and `resolve_wine` must look at the recipe before one is added. An engine that was already written over is not repaired.

### 2c. Rulings after the test r1

**The rule behind D1:** at every moment, a file under one of the names is Wine's own, or someone else's, or a mark in `ready` says whose it may be.

| # | Defect | Rule |
|---|---|---|
| D1 a | Wine's own was taken from DXMT's engine copy, which holds DXMT's | `library_folders`: when `wine` is in a copy, `Folder.engine` is the engine it was made from (`copied_engine`), and the folder of the copy goes to `known`. If that engine is not found, `engine` is a folder that does not exist: putting back fails and the old mark stays. It never falls back to the copy |
| D1 b | Between the second and the third write of `ready` no mark was there | With (a) only Wine's own is in the folder then, so for DXVK and D3DMetal the order was right already: their mark is on the disk before the first copy. **DXMT is different:** if its fetch fails, the game still runs in the engine copy, and Wine itself may put that engine's libraries in the game's Windows. So `settle_renderer` adds the mark `dxmt` in the second write, before the fetch. The third write adds the record |
| D2 | T1 and "Wine's own" while a link is in the place of `d3d11.dll` | **T2 is the true sentence**, and the start line is `DXVK, not all parts changed`. In the second and in the last write, `renderer:part-left` is set new from the disk: is there a link or a folder under a name of the marks before or of the wanted renderer? `Parts::of` gives `NoDxvk` only without that mark |
| D3 | An empty `.vuretro-kept` after a kill | The same rule as for `.vuretro-new`: `keep` writes the copy under a free `.vuretro-new` name, then gives it a free `.vuretro-kept` name. Not by `rename`, which would write over a file that came there meanwhile, but by `hard_link`, which refuses a taken name (then the next one), and the first name is removed. If it fails for another reason, the step has failed and the library is not changed |
| D4 | The comment above `const DXMT` | "`winemetal.so` is only in the copy of the engine that `dxmt_engine` makes, never in the engine itself." |

**Games with no mark at all are not cured by this** (an older vuretro that was stopped between the copy and `ready`, then another renderer was chosen). (a) and (b) work only in a change, and such a game counts as settled, so no file is read. Finding it would need a look at the bytes once for every game, and a mark that it was done. Rare, nothing is lost, and there is a way out: choose the renderer that is left behind, press Play, then choose the wanted one again. Named as a limit; a row in the backlog is the PM's choice.

## 3. What the person sees
No new screen and no new setting. While it works, the set-up card says that Wine's own parts are put back (T4).

**A renderer that cannot be had is never silent**, at a Play and at the first set-up of a disc game alike:

| Renderer | What happens | What the person sees |
|---|---|---|
| DXVK, DXVK for Direct3D 9 | the game starts with Wine's own libraries; the next Play tries again | T1 |
| DXMT | Play stops (`resolve_wine`, `dxmt_engine`), as today; nothing was changed | T3. Today it is only "download failed: ...", which does not name DXMT |
| D3DMetal | Play stops (`with_d3dmetal`), as today | the messages of `gptk::check`, unchanged: they say what to do |
| any, when a library could not be put back or copied | the game starts; the next Play goes on | T2 |
| D3DMetal at an install, chosen by hand, no toolkit | the game is installed; Play then stops with the reason | the sentence of `gptk::check`, in the notes, in place of T2 (section 3a) |

**The words and the place are the Designer's** ([screen spec](./screen-spec.md), sections 1 and 2): T1 and T2 on the message card once the game has ended, not a toast, because the game's window would hide it; T3 the error toast of Play; T4 the set-up card. At an install, the whole text is in the notes of the result.

| # | Said when |
|---|---|
| T1 | DXVK is wanted, and `ready` has no mark of it, no old mark and no `renderer:part-left` |
| T2 | any other change that is not finished (`renderer:changing` is there) |
| T2b | a change that is finished, but a link or a folder was left in the place of a library. **Once**, at that change: `Some graphics parts could not be changed. The game may not run as it should.` This is T2 without the part that would not be true: nothing is tried again. The Designer confirms it |

T1, T2 and T2b are constants in Rust only. They come out of the preparation as lines, but the page gets them with the end of the game (section 3a).

**A part that was left (Q-04 a).** It counts as done, so nothing is tried again, but `ready` gets the mark `renderer:part-left`. It is set new from the disk in the second and the last write of a change (2c). It is only for a link or a folder: a foreign library that Wine does not have, left under its own name, takes no part's place. It is not a renderer mark, so rule 1 does not look at it.

**The start line** names what the marks prove:

| `ready` | Line |
|---|---|
| the change is whole | the renderer |
| DXVK wanted, no mark of it, no old mark, no `renderer:part-left` | `Wine's own (DXVK could not be added)` |
| any other `renderer:changing`, or `renderer:part-left` | the renderer, then `, not all parts changed` |

The same for every renderer, **DXMT included (Q-04 b)**. DXMT may well work without its files in the game's Windows: a comment on `dxmt_engine` says that Wine loads it from the engine copy. That is not shown by a run, and a foreign library left there would come first, so it gets the same words. `Launch` and `WINEDLLOVERRIDES` stay as they are: with `n,b` and Wine's files there, Wine uses its own, as today.

**One case stays untrue (Q-05, a row of its own).** For a 32-bit game with D3DMetal the line says D3DMetal, and nothing of it is in the folder such a game uses.

**A library of someone else.** With a name Wine has, the game gets the library of the renderer the person chose; the old file is beside it. With a name Wine lacks, the game goes on with it, exactly as before the change. There is no message on the page for either: nothing is lost and there is nothing to decide.

**The log has to be made.** The lines at Play go only to the card and are gone after it (`launch.rs`, `pc-preparing`); the app writes them nowhere. So every "the log says so" here is a line in a new `logs/renderer.log`: time, game folder name, renderer before and after, and each file put back, removed, kept or left. Emptied when over 256 KiB.

### 3a. How T1, T2 and T2b reach the page
**With the end of the game, not during Play.** `pc-preparing` has no path, and one Play prepares twice (`prepare_pc`, then `launch_pc`). The card is shown at `game-exited`, so that event carries the sentence (ADR-017, proposed):

`{ "quickExit": null | {...}, "graphics": null | { "game": path, "text": sentence } }`. Both keys are always there.

| Step | Where |
|---|---|
| `launch_pc` keeps the lines of its preparation in `Running` (`setup_lines()`); every other start has none. `core` does not know what they mean | `crates/core/src/service.rs` |
| `prepare_step` holds T1, T2 and T2b back: they are not sent as `pc-preparing`. It gives back which one came. T4, the start line and all others go on as today | `launch.rs` |
| Which sentence is true: the one of the last preparation; when it has none, T2b if the first had it; else none | `launch.rs`, a pure function |
| The sentence goes to `watch` as an argument, and into `Exited` at the end. The other three callers give none | `launch.rs`, `steam_play.rs` |

- T2b is the exception because it is said once, at the change: the second preparation has nothing to do. T1 and T2 come again as long as they are true.
- A start that fails sends no `game-exited`, so the text is dropped. A refused press on another game changes nothing. Both rows of the screen spec hold without code in the page.
- This takes the place of the proposal "How" in section 2 of the screen spec. The words, the place and the order of the cards stay the Designer's.
- `showQuickExit`: a failed Steam message in the place stays when there is only `graphics`. With a quick exit too: one card, one sentence more. Else a card of its own; the rest as for a quick exit.

**Two entries in `renderer.log` are accepted.** The second comes only when the first did not finish, and both tries took place.

**D3DMetal at an install.** T2 promises another try, but the person has to do something first. So in `install_into`: when the sentence is T2, the renderer is D3DMetal and `gptk::check` gives an error, that error is the note. A copy that failed with the toolkit there stays T2. DXMT stays T2 too: the next Play does fetch it again.

**Limit: a link that was left can be forgotten.** When that change was not finished and another renderer is then chosen, `renderer:part-left` is not written. No single line cures it: the mark would have to be written before the end, and taken back when the person has removed the link meanwhile. Nothing is lost; only the sentence and the words in the start line are missing.

## 4. Where it goes

| Place | Change |
|---|---|
| `wine_installer.rs`, new `settle_renderer(folders, wanted, ready, done, fetch)` | the rule. `fetch` gives, for each folder, where the renderer's libraries are and their names, or an error; the real one is `renderer_source(paths, renderer, log)`. Returns every `Outcome`, and the error of the fetch. A mark is done when none of its own outcomes is `Failed`, so putting back is asked per mark |
| `prepare_with`, game already set up | calls it for **every** game, after `with_d3dmetal` (a Play that is refused changes no library) and before `refresh`; today `apply_profile` runs only with a profile, so a game whose profile was reset would be missed |
| `prepare_with`, first set-up, and `install_into` | call it **only after `ready` was written for the first time**. It writes `ready` itself, and one written earlier would make a half-made game look ready after a crash. So DXVK that cannot be had no longer stops the first set-up of a disc: the game starts and T1 is shown. D3DMetal still stops that Play, but the set-up is kept |
| `apply_profile`, `apply_recipe` | their two renderer blocks each go: one place copies libraries |
| new file `adapters/renderer_files.rs` | the table of 2a and the copying, with no knowledge of games: names per folder, record, releases and engine come in as arguments. A copy goes to an unfinished name (2b), then a rename, so a cut copy never carries the real name. `install_dxvk` and `gptk::install` use it |
| `adapters/renderer_log.rs` (new, small) | one function: the lines for some outcomes, added to `logs/renderer.log` |
| `Ready::write` | through `safe_file::replace`, which is on main since SEC-AUDIT-1.3. This item adds writes at a moment when a crash would cost the whole record |

- `launcher.rs`, `spec()`, the ports and `Launch` do not change. One payload grows, `game-exited` (section 3a, ADR-017). The page changes in the files of run 2d.
- Stored format: new lines in `ready` (`renderer:changing`, `renderer:part-left`, `lib:...`). Older versions ignore marks they do not know, and keep them; no ADR for this. The payload has one: ADR-017.
- **Level: 2**, as the row says: revision 7 changes a contract with the page.
- Performance: settled costs a comparison of strings; no file is read. A change reads and copies at most about 13 names in two folders; budget 2 s without the download, measured from the log times.
- Other systems: Linux uses the same paths. On Windows `prepare_with` returns before this code.

## 5. Tests
All with a made-up engine, releases and prefix in a temporary folder; each file holds a text that says whose it is. No network, no Wine.

**Must fail first (R1):** `going_back_to_dxvk_after_dxmt_puts_dxvk_in_again`: DXVK, DXMT, DXVK; `system32/d3d11.dll` and `dxgi.dll` hold DXVK's text and `winemetal.dll` is gone. **And R2:** DXMT, then Wine's own: all names hold the engine's text in both folders.

| ID | Case |
|---|---|
| R3 | D3DMetal, then DXVK: `nvapi64`, `atidxx64` gone when the engine has none; `d3d12` is the engine's |
| R4 | An old `ready` with marks `dxvk` and `dxmt`, wanted DXVK: cured, one mark left |
| R5 | Same renderer twice: the second time no file is written (file times) and `ready` is unchanged |
| R6 | The fetch fails after a change: Wine's own files are there, no mark of the wanted one, `renderer:changing` is kept, the next call finishes |
| R7 | `ready` with `renderer:changing`, with and without the wanted mark (a crash before and after rule 3): done to the end |
| R8 | The engine has no `x86_64-windows`: no file changes, the log says so |
| R9 | A profile that was reset (none), mark `dxmt`: put back |
| R10 | A file of another name in `system32`, and a game's own `d3d9.dll` in its folder, are not touched |
| R11 | No `syswow64`: only `system32` |
| R12 | The release folder is deleted after DXMT was put in, then Wine's own: the record proves the files, `winemetal.dll` is gone, nothing is kept beside |
| R13 | An old `ready` with no record, no release on the disk: `d3d11.dll` is the engine's and the old one is beside it; `winemetal.dll` stays; the log names both |
| R14 | A second unknown file under the same name: `-kept` and `-kept-2` both hold their own text. The kept copy cannot be made: the file is unchanged, `renderer:changing` stays |
| R15 | The 32-bit release file found in `system32` is not "known" there |
| R16 | Writing `ready` fails: the old `ready` is whole |
| R18 | A foreign file called `d3d11.dll.vuretro-new` (and a link, and a folder of that name): the change works and all three are as before (`renderer_files.rs`, run 2a) |
| R19 | An install with DXMT: `winemetal.so` of the plain engine has the same bytes as before |
| R20 | First set-up of a made-up disc game, DXVK cannot be had: it is set up, `ready` is there with `renderer:changing` and no mark, a start is given. With D3DMetal: an error, `ready` is there, no library changed |
| R21 | A game set up already, D3DMetal chosen and not to be had: Play gives the error, and the libraries and marks are as before. DXMT: the error is T3 |
| R22 | Which sentence: DXVK without a mark gives T1; an old mark left, or a copy that failed, gives T2, also with DXMT; a whole change gives none |
| R23 | The start line in every row of its table in section 3, with DXVK, DXMT and Wine's own |
| R24 | Page: T4 for the raw line `Putting back Wine's own Direct3D libraries (before: DXMT)`; its beginning is the same in `wine_installer.rs` and `launchcard.js` (the test reads both) |
| R28 | Rust, `launch.rs`: T1, T2 and T2b are not sent as `pc-preparing`, all other lines are, in order. Which sentence: T1 then none gives none; T1 then T1 gives T1; T2 then T2b gives T2b; T2b then none gives T2b. `core`: the lines of the last preparation are in `Running`, and a console game has none |
| R29 | **The contract:** a test in `launch.rs` makes the payloads with the real `Exited` and the real constants: nothing, T1, T2, T2b, and T1 with a quick exit. They must be the same as `ui/src/lib/gameExited.contract.json` (`VURETRO_WRITE_CONTRACT=1` writes it, as for ADR-013). `gameExited.contract.test.js` gives each to `showQuickExit` and `cardText` and compares title and body with the screen spec's words. In 2e: the mock's payloads must be among them. The test is added to `test` in `package.json` |
| R30 | An install with D3DMetal chosen and not to be had: the note is the sentence of `gptk::check`, and T2 is not there |
| R25 | An install with DXVK that cannot be had: T1 is in the notes of the result |
| R26 | The engine's folder is gone, DXMT was in, DXVK is wanted (04c): DXVK's libraries are in, `winemetal.dll` is still there, the marks are `dxmt`, `dxvk` and `renderer:changing`; the folder back, the next call: only DXVK |
| R27 | `d3d11.dll` is a link, DXVK is put in: `renderer:part-left` is there, T2b comes once, the second start says nothing and writes nothing, and its line still says "not all parts changed". The next change without the link: the mark is gone |
| R17 | `a_log_over_256_kib_is_emptied_before_the_next_line`: `renderer.log` of 256 KiB and one byte, then one line: only that line is there. At exactly 256 KiB the line is added |

**After the test r1** (all in `wine_installer.rs`, but R35). R31, R33 and R35 are committed failing first.

| ID | Case |
|---|---|
| R31 | The Tester's test of D1, for each next renderer: Wine's own, DXVK not to be had, DXVK for Direct3D 9, D3DMetal. After it no file has DXMT's text, also in `syswow64`, and what is said is true |
| R32 | `settle_renderer` to DXMT with a made-up engine copy, from Wine's own, DXVK, D3DMetal and DXMT unfinished. In `fetch` the test looks at the disk: under every name is Wine's own, and `ready` has `dxmt` and `renderer:changing`. Then `fetch` fails; DXMT's files are written in by hand (as Wine may); the next change to Wine's own takes them all out |
| R33 | D2: a link for `d3d11.dll`, DXMT, then DXVK that cannot be had: T2 and `DXVK, not all parts changed`, at two Plays. The link gone: T1 and `Wine's own (DXVK could not be added)` |
| R34 | The engine that the copy was made from is not found: nothing is put back, the old mark stays, no file has DXMT's text through putting back |
| R35 | `renderer_files.rs`: a kill while the copy beside is made (the process of P2's kill test) leaves no `.vuretro-kept` name, and the library is whole. A `.vuretro-kept` that is a foreign file, a link or a folder is as before, and the next name is used |

R6 and R22 stay; where they or others compare all marks after a DXMT that failed, `dxmt` is now among them.

**The BA's tests P1 to P8 are accepted**, with these precisions:

| ID | Precision |
|---|---|
| P1 | as written |
| P2 | the copy fails because the folder may not be written (Unix, mode 0555, as in R14). A kill in the middle is not tested; the rename is what covers it |
| P3 | (a) and (b) are unchanged under their own names; (c) is in `d3d11.dll.vuretro-kept` and `d3d11.dll` is the engine's. Add (d): the same `d3d11.dll` before a first DXVK: kept too |
| P4, P5 | as written |
| P7 | as written; add: `ready` is settled after it, and the next call writes nothing |
| P8 | as written, both causes; add: after the failed call the mark `dxmt` and `renderer:changing` are there, after the good one neither |
| P6 | calls `settle_renderer` alone, with no Wine step; besides `ready`, only `logs/renderer.log` differs |

Checks: `cargo fmt --all --check`; clippy and tests of `vuretro-library` and its direct dependents.

**The way around `gptk::ensure`:** it searches Downloads, the Desktop and `/Volumes` of the person, so no test may reach it. `settle_renderer` gets the fetch as an argument (section 4); tests give their own: made-up folders, or an error (P5, R6). Only the real `renderer_source`, `with_d3dmetal` and `resolve_wine` go to `gptk::ensure` and `dxvk_dir`. The tests of the whole way (R20, R21, R25) need an answer in place of both, without network: a `#[cfg(test)]` thread-local, as `FAKE_WINETRICKS` is, with the reason it cannot be had.

**Q-02 is answered** (run 1): in fresh prefixes of Sikarugir 10.0 and Staging 11.21, every library that is also in the engine's folder has the same bytes.

## 6. Order and runs

| Run | Who | Minutes | Content |
|---|---|---|---|
| 0 | BA | done | `renderer-change.md` |
| 1 | Engineer | 45 | the comparison of section 5; R1, R2 and P3 committed failing; `renderer_files.rs` (table 2a, record): P1 to P5, P7 (the files), R3, R10, R11, R13 to R15 |
| 2a | Engineer | 45 | `renderer_files.rs`: the unfinished copy (2b), P2, R18 (in place of the two tests about `.vuretro-new`). `wine_installer.rs`: `settle_renderer` with the fetch as an argument, called by the tests only. R1, R2 (no longer ignored), R4 to R9, R12, P5, P7 (settled), P8 |
| 2b | Engineer | 45 | Play uses the rule. `wine_installer.rs`: `renderer_source`; the calls in `prepare_with` (two) and `install_into`; the renderer blocks of `apply_profile` and `apply_recipe` go, and `install_unix_lib` with them; `with_d3dmetal` before the change; T3; `Ready::write` through `safe_file::replace`, **first of all**. R16, R19, R20, R21, P6 |
| 2c | Engineer | 40 | Rust: what is true is known. New `renderer_log.rs` (a line in `mod.rs`); `wine_installer.rs`: `renderer:part-left` in `settle_renderer`, the start line, T1, T2 and T2b as lines and in the install's notes; `renderer_files.rs`: one constant for "a link or a folder". R17, R22, R23, R25 to R27, 06b |
| 2d | Engineer | 45 | Rust first: `service.rs` (`setup_lines`), `launch.rs` (hold back, which sentence, payload), `steam_play.rs` (one argument), `wine_installer.rs` (the D3DMetal note): R28 to R30. Then the page: `launchcard.js` (T4), `quickExit.js` (the card's words, the added sentence), the comment in `api.js`, `gameExited.contract.json` and its test: R24, V8, V11. Commit |
| 2e | Engineer | 25 | `mock.js` and three `ui-shots` scenarios (V1 to V7); `CHANGELOG.md`, handoff |
| 3 | Tester | done | r1, FAIL: `docs/05-quality/reports/tester/2026-12-29-test-REN-04-r1.md` |
| 4 | Engineer | 40 | section 2c. `wine_installer.rs`: `library_folders`, `settle_renderer` (second and last write), `Parts::of`, the comment on `DXMT`; `renderer_files.rs`: `keep`, and whether a name is a link or a folder. R31 to R35. `launch.rs` and the page do not change |
| 5 | Tester | 30 | r2: a real kill between the writes with DXMT's engine copy, the random Plays again, the tests of `library`. Not the page |

Runs 1, 2a to 2e and 4 share one merge; none is merged alone. 1 to 2e are built (aad998e).

**Cut:** the scenario `library:quick-exit:dxvk-closed` is not made; V8 is a unit test. V9 and V10 hold because of the payload: V9 is `launch_after_prepare` as tested today (a failed start watches nothing), V10 is the `game` in R29. No change in `store.svelte.js` or `App.svelte`.

**Shared files:** `wine_installer.rs`, `gptk.rs`, and in 2d `service.rs`, `launch.rs`, `steam_play.rs`, `quickExit.js`, in 2e `mock.js`. PLAY-LOCK-01 and SEC-AUDIT-1.3 step 2 are not started: they begin after this merge, or the later one merges `main` first.
- TD-PC-HANDOFF-1 changes `launcher.rs` and `adapters/steam/`, not the functions above. DATA-SAFE-SAVES-1 changes `ProcessLauncher::spawn`. **So REN-04 does not need to wait for either.** The plan's "same file" does not hold for this design.
- Never beside WIN-41 or WIZ-ARCHIVE step 2 (`wine_installer.rs`). WIZ-ARCHIVE-CRASH comes later, in `install_game_logged`.

## 7. Not verified, and choices
- Wine updates a game's Windows when the engine changes, and DXMT changes it. Libraries of the other engine are then unknown: kept beside for nothing, never lost. Not seen.
- At a change to DXMT, `prepare_with` may run small Windows programs in the engine copy (gamepad, Windows version, runtimes) before `settle_renderer`. If Wine updates the game's Windows there and vuretro is stopped right then, no mark says DXMT. Going back to another engine should make Wine update it again. By reading only.
- Games with no mark at all from an older version: section 2c.
- What each wrong mix does to a real game. DXMT's files may be read by Wine as its own kind and replaced by the engine's when loaded (a code comment on `dxmt_engine` says so); then the row's case may do no harm while F2 still starts DXVK without DXVK. D3DMetal was never tried with a real toolkit.
- Q-05, by reading only: D3DMetal's libraries go into `system32` alone, the import has no 32-bit ones, and nothing looks at the kind of the program: not `with_d3dmetal`, not `pe_info::suggest`, which proposes D3DMetal for any Direct3D 12 program. No 32-bit game was started with it.
- A real game after the change: for the user's last try, optional (a Direct3D 11 game: DXMT, Wine's own, DXMT).
- A library that a `winetricks` verb or an installer put under one of these names is kept beside, but the game then runs without it. No such game is known.

Choices taken on recommendation, for the final review:

| # | Choice | Other way |
|---|---|---|
| 1 | Libraries come back from the engine, not from a backup | keep a backup from now on; does not cure today's games |
| 2 | If DXVK cannot be had, the game starts with Wine's own and a message says so. DXMT and D3DMetal stop Play with the reason, as today | the same for all: always start, or always stop |
| 3 | A library of someone else under one of Wine's names is kept beside and replaced by the chosen renderer's | leave it in place; the game may then not use the renderer the person chose |
| 4 | A kept or left file is told only in `logs/renderer.log` | a message on the page |
