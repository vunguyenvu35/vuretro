---
id: TD-DEF-024
status: draft (TA ruling, by reading; nothing run)
date: 2026-12-24
author-role: ta
sources: >
  docs/04-wbs/backlog.md DEF-024, DEF-025 (main, f21c91a); code read at e519838: crates/controls/src/macros.rs,
  crates/runner/src/main.rs, crates/core/src/service.rs, crates/library/src/adapters/store.rs,
  ui/src/lib/macros.js, ui/src/components/Macros.svelte, ui/src/components/MacroProfile.svelte
links: DEF-024; DEF-025; docs/01-business-analysis/spec/macro-keys.md (BA, in writing)
---
Role: ta

# DEF-024: macro keys of games with a dot in their name

## Ruling
The proposed fix is right. No file version, no migration, no extra backup copy, no ADR: the shape of `macros.json` and the documented key ("file name without extension, lower case") stay the same; the code now follows it.

## Rules for the code
| ID | Rule |
|---|---|
| K1 | **Cut once, from a path.** `game_key` gets a path or a file name with its extension, never a key or a stem. Callers: `set_active_macro_profile` (the page sends `game.path`) and the runner (the path of `--rom`, not `rom_name`). Its comment and the "path or name" comment in `service.rs` say so. |
| K2 | **Stored keys are never cut.** `sanitized()` only lower-cases the keys of `games`, `profiles` and `active`. Running it again changes nothing. |
| K3 | **Same key as the page.** A name that starts with its only dot (`.hidden`) keeps it, as `gameKey` in `macros.js` does; Rust gives an empty key today. One table of names is tested on both sides. |
| K4 | **Old entries stay.** A key that matches no game is neither removed, moved nor renamed, by a load or by a save. |
| K5 | If DEF-025 is done with it: `game_key` and `sanitized()` use `to_lowercase()`, not `to_ascii_lowercase()`. System ids are left alone. |

## 1. Is a stored key always already cut?
Yes, for every writer in the app. It cannot be told from the text of a key ("dr. mario" could be a file name), so it holds by contract (K1, K2), not by a check.

| Writer | Key |
|---|---|
| Macros page (`set_macros`) | made by `gameKey(path)`, cut once |
| Profile choice (`set_active_macro_profile`) | made by `game_key(path)`, cut once |
| Older versions, and backups made by them | cut once or more; never an uncut name |
| Backup restore | copies the file; the next load reads it like any other |
| `macros.json` edited by hand with a full file name (`garou.zip`) | was repaired before, is now not found. Not a documented use; accepted |

Two games with the same file name on two systems, or a console and a Windows game, share one key. That is so today and does not change.

## 2. Can an old cut key be another game's right key?
**Yes, and it is likely:** "Super Mario Bros. 3.nes" was saved under `super mario bros`, the right key of "Super Mario Bros.nes"; "Dr. Mario.nes" under `dr`.
- **In that other game** the mixed entries play today and go on playing. Nothing gets worse, and the user can see and delete them on the Macros page under that game. Acceptable, because the entry does not say whose it is.
- **In the game they were made for there is a visible change.** With exactly one such dot, the runner cuts its name the same way today, so the macros **do play** although the page does not show them. After the fix they stop playing there until they are made again. With two or more dots they mostly do not play today.
- If no game has the cut key, the entries stay in the file, unseen.

**A line for the user is needed**, in the changelog: *"Macros of games with a dot in their name (such as Dr. Mario) are now kept and shown. Macros made for such a game before this version have to be made again; some may show up under another game with a shorter name, where you can delete them."*

## 3. Downgrade
An older version cuts the keys again when it loads the file. Only a save writes that back (any edit on the Macros page, or choosing a profile):
- reading only: the file is intact, and the new version finds everything again;
- after a save: the entries are back under cut keys. If both games have entries, the longer name replaces the shorter one's ("super mario bros. 3" over "super mario bros"), and those are lost.

This is the old defect itself, on every version since v0.1.0. Accepted; going back is not something the app offers.

## 4. File version or backup copy
**Needless.**
- Version: older versions ignore an unknown field and drop it on their next save, so it protects nothing; the new version has nothing to migrate.
- Backup copy: the first new save removes no entry (K4). Two keys could only merge if they differ in case alone, and older versions already wrote lower case.

## 5. DEF-025 (accented capitals)
**Fix it in the same change**, if the stakeholder selects it: same function, same table of names, and K2 has to choose a lower-case rule anyway. Doing it later would touch stored keys twice.
- Confirmed by reading: the page stores `pokémon`, the runner looks for `pokÉmon`, and choosing a profile for that game fails.
- It needs no migration: the entries are already stored under the page's key, so they are **found again**.
- Page and Rust use the same Unicode rule for lower case; the table gets `POKÉMON.gb`. No other text normalisation: both sides start from the same path.
- If it is not selected, keep `to_ascii_lowercase()` in both places; accented names then behave as today.

## Tests (no real machine needed)
- The shared name table on both sides: one dot, several dots, a dotted folder, a Windows path, no extension, `.hidden`; with DEF-025 also `POKÉMON.gb`.
- Three saves and loads through the file keep `games`, `profiles` and `active` under the same key.
- "Super Mario Bros" and "Super Mario Bros. 3" keep separate entries, and each plays only its own.
- A file with old entries under `dr`: still there after a load, an edit of another game and a save; not played in "Dr. Mario".
- The active profile of a dotted game survives a save and a load, and the runner plays it.

Cost: no measurable effect on speed; the same on macOS, Ubuntu and Windows.

## Not verified
By reading only. That one-dot names play today follows from the code (saved, loaded and looked up under the same cut key); it was not tried in a game.
