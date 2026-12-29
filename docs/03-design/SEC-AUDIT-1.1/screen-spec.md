---
id: SCREEN-SEC-AUDIT-1.1
status: draft; decided on recommendation, for the user's final review; not built
date: 2026-12-29
author-role: designer
sources: >
  TD-SEC-AUDIT-1.1, revision 3, section 4 (TA: proposed words), and SPEC-SCREENSCRAPER-LOGIN (REQ-SS-01 to 04, 09), both read on the local branch
  design/SEC-AUDIT-1.1 at 7cda1d1; for the time after a restore, revision 4, section 13, at e471811; CD-048; code read at 8640b5d: Cores.svelte, Backup.svelte, Toasts.svelte, ui.svelte.js. No reference product was used.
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

Only when the app says that the file may hold an old password, one more line. After a backup it is last in the toast; after a restore it is a toast of its own, once the page has reloaded:

`This backup may hold an old ScreenScraper password. Keep it to yourself, or change the password at ScreenScraper.`

- The same line after a restore: there it means the backup that was restored.
- It is an information toast, not an error: the backup worked.
- **Time after a backup:** the line needs about 8 s to read, so with it the toast stays 12 s.
- **Time after a restore** (the TA's ruling, section 13): the page reloads after 0.9 s, as today, and "Restored N files. Reloading…" stays as it is. The line comes after the reload, once, and stays 12 s. The reload does not wait for reading: until then the page holds the old state, and one click could write old values over the restored ones.
- Without the line both stay as they are.

## 3. Changelog

`Vuretro no longer saves your ScreenScraper password. If you ever saved one, backups you made before this version can still hold it: delete those backups, or change the password at ScreenScraper.`

## 4. Checks

| ID | Check |
|---|---|
| VSC-1 | Hint, placeholder and the three toasts exact; the placeholder is `Password` also with a saved user name |
| VSC-2 | No text of the page says that the password is saved or stored as plain text |
| VSC-3 | Backup, summary without the flag: the toast has the two lines of today and stays 4.2 s. With it: the extra line is last, not cut at 1000 x 640, and the toast stays 12 s (+/- 0.3) |
| VSC-4 | Restore with the flag: "Restored N files. Reloading…" without the extra line, and the page reloads after 0.9 s (+/- 0.3). After the reload the extra line shows, not cut at 1000 x 640, and stays 12 s (+/- 0.3); a second reload does not show it again. Without the flag: the same reload, and no line after it |

## 5. For the user's final review
These words; and that nothing asks for the password at start: it is typed on Cores & BIOS (the spec, Q-03).
