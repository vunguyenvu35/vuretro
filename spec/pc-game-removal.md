---
id: SPEC-PC-REMOVE
status: draft
date: 2026-12-07
author-role: engineer
sources: the user's report (2026-12-07: "megaman-x8" removed but Settings > Data still lists it); docs/guide/PC-INSTALL.md (line 45); crates/core/src/service.rs `remove_one`; crates/library/src/adapters/wine_installer.rs `remove_installed`
links: DEF-012 (docs/work/backlog.md)
---
# Removing a Windows game removes everything it keeps

Status draft: written by the Engineer for a level 1 defect; the PM or BA confirms it.

- REQ-RM-01: Removing a game of the system "PC (Windows)" from the library (a `.pcgame` entry, a disc image, or an archive) also deletes its folder `native/pc/<id>` (its game files, its Windows (prefix) and its marks), however the game was added. Before, only a game installed by vuretro had its folder deleted.
- REQ-RM-02: Nothing under `native/pc` is deleted unless the library file itself was removed, and a game of another system never touches `native/pc`.
- REQ-RM-03: If the folder cannot be deleted, the removal reports the error for that game (it is not silent); the entry is already out of the library, and removing again is not needed: the folder is the orphan case below.
- REQ-RM-04: A game that never ran (no folder) is removed without error.

## Open questions for the user (not decided here)
- Q1: The Windows of a game also holds that game's own saves. REQ-RM-01 deletes them with the game, as removing an installed game already did. Should Remove ask first, or keep the saves?
- Q2: Folders already left behind (for example `megaman-x8`). Proposal: Disk space lists a `pc/<id>` folder that no game of the library uses as "Left behind by a removed game" with a Clean button. Needs the user's decision (it changes what the page shows and the Clean list).
