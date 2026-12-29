---
id: SCREEN-SEC-AUDIT-1.1
status: draft; decided on recommendation, for the user's final review; not built
date: 2026-12-29
author-role: designer
sources: >
  TD-SEC-AUDIT-1.1, revision 3, section 4 (TA: proposed words), and SPEC-SCREENSCRAPER-LOGIN (REQ-SS-01 to 04, 09), both read on the local branch
  design/SEC-AUDIT-1.1 at 7cda1d1; CD-048; code read at 8640b5d: Cores.svelte, Backup.svelte, Toasts.svelte, ui.svelte.js. No reference product was used.
links: SEC-AUDIT-1.1 (docs/04-wbs/backlog.md)
---
Role: designer

# Words: the ScreenScraper password is not kept

No new screen and no mockup: only words change on Cores & BIOS and in the message after a backup or a restore. In a normal build the ScreenScraper part is hidden. The texts are exact.

## 1. Cores & BIOS

| Where | Text |
|---|---|
| Hint | `Used when libretro-thumbnails has no picture. Needs your free screenscraper.fr account. Vuretro does not save your password, so type it again after you reopen the app.` |
| Password field | `Password`, always. The field is empty after Save |
| Toast, saved with a password | `ScreenScraper login in use until you close Vuretro` |
| Toast, saved with an empty password field | `User name saved` |
| Toast, saved with an empty name | `ScreenScraper login removed` (existing) |

- "Login in use", not "ScreenScraper is on": with covers switched off it searches nothing, and the text must be true then too.
- "User name saved" says no more, because the page does not know whether a password from before is still in use.

## 2. After a backup or a restore

Only when the app says that the file may hold an old password, one more line, last in the toast:

`This backup may hold an old ScreenScraper password. Keep it to yourself, or change the password at ScreenScraper.`

- The same line after a restore: there it means the backup that was restored.
- It is an information toast, not an error: the backup worked.
- **Time:** the line needs about 8 s to read. With it, the toast stays 12 s after a backup; after a restore the page reloads after 8 s. The design says 6 s; please take 8. Without the line both stay as they are.

## 3. Changelog

`Vuretro no longer saves your ScreenScraper password. If you ever saved one, backups you made before this version can still hold it: delete those backups, or change the password at ScreenScraper.`

## 4. Checks

| ID | Check |
|---|---|
| VSC-1 | Hint, placeholder and the three toasts exact; the placeholder is `Password` also with a saved user name |
| VSC-2 | No text of the page says that the password is saved or stored as plain text |
| VSC-3 | Backup, summary without the flag: the toast has the two lines of today and stays 4.2 s. With it: the extra line is last, not cut at 1000 x 640, and the toast stays 12 s (+/- 0.3) |
| VSC-4 | Restore with the flag: the extra line shows, the page reloads after 8 s (+/- 0.3). Without: as today, 0.9 s |

## 5. For the user's final review
These words; and that nothing asks for the password at start: it is typed on Cores & BIOS (the spec, Q-03).
