---
id: SPEC-SET-13
status: approved
date: 2026-12-07
author-role: ba
sources: the user's request (2026-12-07, "settings quá dài, cần design lại, ngoài tôi vẫn chưa thấy chỗ quản lý data của vuretro đâu"); PM design input for SET-13; ui/src/components/Settings.svelte, Backup.svelte, Storage.svelte, ScopeBar.svelte, ScopedSettingsEditor.svelte, Sidebar.svelte, Welcome.svelte, App.svelte; ui/src/lib/store.svelte.js, gamepadNav.js, scope.js, layout.js; src-tauri/src/menu.rs; docs/09-user-guide/USAGE.md (sections 8, "Settings and controls per system", "Backup, restore and export"); docs/02-architecture/ARCHITECTURE.md; AGENT.md ("no redundant or cluttered UI", "no manual configuration")
links: SET-13 (docs/04-wbs/backlog.md)
---
# Settings layout: tabs, and a findable place for the data

## 1. Problem

The user says Settings is too long, and that they still cannot find where vuretro's data is managed.

What the code shows today (`Settings.svelte`):

- One scroll holds: Display (a 320 px preview plus 5 rows plus a size table), Gameplay (10 rows), Sound (2 rows), Backup and export (3 rows), Disk space (a list that grows with the data), three shortcut lists (about 30 rows), Help and support (2 rows).
- The data blocks (Backup, Disk space) sit below roughly four screens of game settings.
- **They disappear completely when the "Applies to" box is on a system or a game.** The page then shows only the per-system or per-game editor. So a user who last looked at one system's settings opens Settings and finds no data at all. This is probably a large part of "I cannot find it".
- The Disk space block starts measuring the disk (`Storage.svelte` calls `load()` when it is created) every time Settings opens, even if the user never scrolls to it.
- The "Applies to" box (ScopeBar) applies only to game settings, but it is shown above everything and looks as if it applied to the whole page.

Goal: each kind of thing has one obvious place; data management is named "Data" and is one click from the Settings page and, per open question Q1, reachable from outside it; the game settings keep working as they do, including per-system and per-game overrides.

## 2. Design (BA refinement of the PM's input)

Tabs inside the Settings view. Order and labels:

| Tab | Kind | Contents |
|---|---|---|
| Display | game settings (scope bar, reset) | the preview, window size, smooth motion, full screen, whole-number scaling, smooth when enlarged, and the picture looks (CRT scanlines, LCD grid, Scale2x; see Q3) |
| Gameplay | game settings (scope bar, reset) | pause when the window loses focus, rewind, fast-forward speed, sound while fast-forwarding, carry on where I left off, insert a coin on Start, gamepad vibration |
| Sound | game settings (scope bar, reset) | game sound, volume |
| Data | app | Backup and export; Disk space |
| Shortcuts | app | the three shortcut lists |
| Help | app | About Vuretro, Support Vuretro |

Where the BA differs from the PM's input:

1. The last tab is called **Help**, not "About": its rows are "About Vuretro" with an "About…" button and "Support Vuretro". A tab "About" holding a row "About" reads twice. "Help" matches today's heading "Help and support" and the native Help menu.
2. CRT scanlines, LCD pixel grid and Scale2x move from Gameplay to Display (they are picture looks, they are already listed together with window size in `ScopedSettingsEditor`, and it leaves Display with 8 rows and Gameplay with 7 instead of 5 and 10). This is a product choice about where users look for things, so it is Q3, not decided here.
3. The PM wrote "each tab fits roughly one screen". Display (the 320 px preview) and Shortcuts (three lists) cannot honestly do that without cutting content. REQ-SET-04 states what is realistic and checkable.
4. Arrow keys on the tab strip move the focus but do not open the tab (manual activation). Opening Data starts a disk measurement; passing over it with the arrows must not.

Mockup (default window, Display tab chosen):

```
 Settings                                                    [v Saved]
 Choose how games look. Applies the next time you start a game.

 ( Display )  Gameplay   Sound   |   Data   Shortcuts   Help
 ----------------------------------------------------------------
 APPLIES TO  [ All games            v ]   Window size, picture look ...

 +-- panel -----------------------------------------------------+
 |  [ preview monitor ]                                         |
 |  Window size ........................ [1x][2x][3x][4x][5x][6x]|
 |  Smooth motion ...................................... (o  )  |
 |  ...                                                         |
 +--------------------------------------------------------------+
                                           Reset Display to defaults
```

The gap in the strip separates game settings (left, with the scope bar) from app-level tabs (right, no scope bar). The Data tab:

```
 Settings
 Back up, restore and export your library, and see what takes room on disk.

  Display   Gameplay   Sound   |  ( Data )  Shortcuts   Help
 ----------------------------------------------------------------
 BACKUP AND EXPORT
 +--------------------------------------------------------------+
 | Back up           [x] Game saves   [ ] Covers   [ Back up... ]|
 | Restore                                         [ Restore... ]|
 | Export the game list   123 games                [ Export...  ]|
 +--------------------------------------------------------------+
 DISK SPACE
 +--------------------------------------------------------------+
 | 4.2 GB in the Vuretro data folder            [Measure again] |
 | WINDOWS GAMES                                        3.1 GB  |
 |  Road Rash  ======================              3.0 GB      |
 | CAN BE CLEANED                                       0.6 GB  |
 |  Wine engine ====                  0.6 GB            [Clean] |
 +--------------------------------------------------------------+
```

No scope bar, no "Saved" pill, no "Reset to defaults" on this tab.

## 3. Requirements

Priority: M = must, S = should. "Unit" = a `node:test` test of a pure function in `ui/src/lib` (REQ-SET-24). "Read" = a reviewer reads the code or diff. "Look" = a person looks at the running page (Tester).

### Structure

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-SET-01 | M | The Settings page shows a tab strip under its heading with the tabs Display, Gameplay, Sound, Data, Shortcuts, Help, in that order. | user request; PM input | Unit: the list of tabs has exactly these ids and labels in this order. Look: the strip is there. |
| REQ-SET-02 | M | Only the chosen tab's content exists on the page; the others are not rendered (not just hidden). | PM input; gamepad (REQ-SET-19) | Read: tab content is under `{#if}`/`{#key}` on the chosen tab, not hidden with CSS. Look: the page's DOM holds no rows of other tabs. |
| REQ-SET-03 | M | Every game setting appears in exactly one of Display, Gameplay, Sound, and every row of today's page still exists, in the tab named in section 2 (or as the answer to Q3). Nothing is added, dropped or renamed. | user request | Unit: the list of fields per game tab covers every key of the settings defaults exactly once, and every field the per-system/per-game editor can override. Look: compare against the list in section 2 and today's page. |
| REQ-SET-04 | M | No tab is longer than needed. At a window of 1280 x 800: Gameplay, Sound, Help and the Backup block of Data fit without scrolling; Display and Shortcuts need at most two screens; the only content that may grow past that is the list under Disk space (it grows with the user's data). | user request ("too long"); PM input ("roughly one screen") | Look: at 1280 x 800, check each tab. |
| REQ-SET-05 | M | The tab strip stays visible while the content of a tab scrolls. | usability | Look: scroll a long tab; the strip is still on screen. |
| REQ-SET-06 | S | At a window width of 720 px no tab is clipped or unreachable: all labels show, or the strip scrolls sideways and the focused tab is scrolled into view. | the app's window can be narrowed | Look: narrow the window to 720 px and reach each tab with the mouse and with Tab. |

### The scope bar ("Applies to"), reset and the header

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-SET-07 | M | The scope bar shows only on Display, Gameplay and Sound. It is not rendered on Data, Shortcuts and Help. | PM input; today it looks like it covers the whole page | Unit: a function says per tab whether it shows the scope bar (true for the three game tabs, false for the rest). Look: the bar is absent on the three app tabs. |
| REQ-SET-08 | M | The chosen scope (`app.scope`) is shared by the three game tabs and is not changed by visiting Data, Shortcuts or Help. Controls and Macros keep using the same `app.scope` unchanged. | today's behaviour (`app.scope`) | Look: choose a system on Gameplay, go to Data and back, then to Display: the same system is chosen. Read: no write to `app.scope` from the tab code. |
| REQ-SET-09 | M | When the scope is a system or a game, each of Display, Gameplay and Sound shows only the overridable rows that belong to that tab (same groups as REQ-SET-03): Display gets window size, whole-number scaling, smooth when enlarged and the picture looks (and the "Recommended look" card); Gameplay gets fast-forward speed, rewind, carry on and (arcade systems only) the coin switch; Sound gets the sound switch. A tab with nothing overridable for that scope says so in one line instead of being empty. The "customised" tags, the "Use general" links and the "Choices here apply to ... only" note keep working. | today's `ScopedSettingsEditor`; PM input | Look: pick a system and a game and check each of the three tabs against the groups; set and clear an override on each tab. Unit: the same field lists as REQ-SET-03 give each tab's overridable fields. |
| REQ-SET-10 | M | "Reset to defaults" shows only on Display, Gameplay and Sound, and only when the scope is All games (a system or game has its own "Follow ... again" button, as today). | PM input; today's behaviour | Unit: a function says per tab whether it shows reset. Look: absent on Data, Shortcuts, Help and when a system is chosen. |
| REQ-SET-11 | M | What "Reset to defaults" resets follows the answer to Q4. Recommended (Q4 option A): it resets only the settings of the tab it is on, its label names the tab ("Reset Display to defaults"), and the toast says what was reset. | user's Q4 | Unit: a function gives the fields of a tab; the defaults for exactly those fields are restored and others are kept. Look: change a Display and a Sound setting, reset on Sound: Display keeps its change. |
| REQ-SET-12 | M | Each tab has its own one-line subtitle under "Settings". Game tabs keep "Applies the next time you start a game." App tabs do not say it. The "Saved" pill shows only on the game tabs. The Data subtitle says what the tab is for, e.g. "Back up, restore and export your library, and see what takes room on disk." | the subtitle today is wrong for app tabs | Unit: every tab has a non-empty subtitle and a flag for the "Saved" pill. Look: read the subtitle on each tab. |

### Remembering the tab, and entry points

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-SET-13 | M | The last chosen tab is remembered, also after the app restarts (the same way as the sidebar width and the layout: `localStorage`, key `vuretro.settingsTab`). A missing, unknown or unreadable value (and storage being unavailable) gives Display. Remembering is a convenience only: a failure to store is silent. | PM input; pattern of `store.svelte.js` | Unit: a parser takes the stored text and returns a valid tab id (valid id kept; `null`, `""`, `"nope"`, a number, `"__proto__"` give `display`). Look: choose Sound, restart, Settings opens on Sound. |
| REQ-SET-14 | M | Opening Settings from the sidebar tile or the Settings menu item (Cmd/Ctrl+,) shows the remembered tab. | PM input | Look: both entry points. |
| REQ-SET-15 | M | The data is reachable as the answer to Q1 says. In every case: the Data tab is one click from the Settings page, it is visible in the tab strip without scrolling, and it can be opened from code with one call that sets the view to Settings and the tab to Data (so any later entry point costs one line). Recommended (Q1 option B): a menu item "Data and backup..." in the native menu, and the Settings tile's tooltip says "Settings, data and backup". | user request ("cannot find where to manage data") | Look: from the library, the data is reached with the entry points of the chosen option; the Data tab opens directly. Read: one function opens Settings on a given tab. |
| REQ-SET-16 | M | The Data tab does not depend on the game settings having loaded and does not depend on the scope: with `app.scope` set to a system or a game, Data shows Backup and export and Disk space in full. (Today they vanish.) | the finding in section 1 | Look: choose a game scope on Gameplay, open Data: both blocks are there. Read: no `{#if s}` or scope condition around the Data and app tabs. |
| REQ-SET-17 | M | Disk space is measured only when the Data tab is opened, not when Settings opens on another tab. | the finding in section 1 | Read: `Storage` is created only inside the Data tab. Look: with the developer tools (or the mock), opening Settings on Display makes no storage report call; opening Data makes one. |
| REQ-SET-18 | M | Backup, restore, export, "Measure again" and "Clean" behave exactly as today: same buttons, same dialogs, same texts, same files. Their section headings stay "Backup and export" and "Disk space". Only where they are shown changes. | no behaviour change asked | Read: `Backup.svelte` and `Storage.svelte` are not changed except possibly their top spacing. Look: make a backup, restore it, export, clean an item. |

### Keyboard, gamepad, accessibility

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-SET-19 | M | The gamepad keeps working with `gamepadNav.js` unchanged: tab buttons are real buttons (so they match its focus selector), the chosen tab's controls are real controls, other tabs' controls are not in the page. D-pad left/right moves along the strip, down goes to the first control of the tab, A presses (a press, not a focus, chooses the tab). | PM input; `gamepadNav.js` finds controls with `button:not([disabled]) ... [role="switch"]` and moves by geometry | Unit: `pickNext` with rectangles laid out like the page (a row of six tabs over a column of rows): right moves to the next tab, left to the previous, down from a tab to the first row's control, up from there back to the tab. Look: with a gamepad (or the keyboard-driven simulator), reach every tab and every switch on each tab. `git diff` shows `gamepadNav.js` untouched. |
| REQ-SET-20 | M | The strip is a proper tab list: `role="tablist"` with an accessible name, each tab `role="tab"` with `aria-selected` and `aria-controls`, the content `role="tabpanel"` labelled by its tab. Only the chosen tab is in the Tab order (roving tabindex); Left/Right move the focus along the strip with wrap-around, Home/End go to the first/last; Enter or Space chooses the focused tab (manual activation, section 2). | keyboard users; PM input | Unit: a function takes a tab id and a key (`ArrowLeft`, `ArrowRight`, `Home`, `End`, any other) and gives the id to focus (wraps; other keys give no move). Read: the roles and attributes. Look: use the strip with the keyboard only. |
| REQ-SET-21 | M | Choosing a tab leaves the focus on that tab and puts the content back at its top. | keeps keyboard and pad users oriented | Look: choose Gameplay, scroll down, choose Sound: the page is at the top, the focus ring is on the Sound tab. |
| REQ-SET-22 | S | The strip uses the app's existing colours and type (the accent for the chosen tab, like the other segmented controls) and no new dependency. Motion respects "reduce motion". | AGENT.md ("no new dependency" from the PM; design rule) | Read: `package.json` has no new entry under dependencies or devDependencies; CSS under `prefers-reduced-motion`. Look: the strip looks like part of the app. |

### Documents and tests

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| REQ-SET-23 | M | In the same change: `docs/03-design/UI.md` gets a short Settings section (the tabs, which show the scope bar, where the last tab is stored); `docs/09-user-guide/USAGE.md` is updated where it says "On Settings (All games), the Backup and export section" (now Settings, Data tab), "Settings > Help and support" (now Help tab), the "Applies to box at the top" text (shown on Display, Gameplay and Sound) and section 8 (names the tabs). | process: docs updated with the change | Read: the diff of these two files; no sentence still describes the old long page. |
| REQ-SET-24 | M | The pure logic lives in one module, `ui/src/lib/settingsTabs.js`, with `ui/src/lib/settingsTabs.test.js` added to the `test` script in `package.json`, and a case added to `gamepadNav.test.js` (REQ-SET-19). The module holds: the list of tabs (id, label, kind game/app, scope bar yes/no, reset yes/no, "Saved" pill yes/no, subtitle), the fields of each game tab, the parser of the stored tab (REQ-SET-13), and the key-to-tab function (REQ-SET-20). The settings defaults move to a place the test can import (today `DEFAULTS` lives inside `Settings.svelte`). | repo convention: UI tests are `node:test` files in `ui/src/lib` | `npm test` runs and passes the new file; the file is named in `package.json`. |

## 4. Pure functions for `node:test`

| Function (suggested name) | Checks |
|---|---|
| `SETTINGS_TABS` | REQ-SET-01, -07, -10, -12 (ids, order, flags, non-empty subtitles; the three game tabs are the only ones with scope bar, reset and "Saved") |
| `tabFields(id)` and the defaults | REQ-SET-03, -09, -11 (every defaults key in exactly one game tab, no key in two; the editor's overridable fields all belong to a tab; fields of app tabs are empty) |
| `parseTab(saved)` | REQ-SET-13 (valid, empty, unknown, wrong type, `"__proto__"`, `"constructor"`) |
| `moveTab(id, key)` | REQ-SET-20 (wrap at both ends, Home/End, other keys) |
| `pickNext` with the page's geometry | REQ-SET-19 |

Not testable by `node:test` (Look/Read by the Tester): the rendered strip, sticky behaviour, narrow window, the roles in the DOM, the native menu item, the storage call count, focus after choosing a tab.

## 5. Domain rules

No Wine, macOS or game-compatibility rule is involved: this changes where existing controls are shown, not what they do. The domain expert was not consulted and no DR-ids are recorded. The only platform fact used is already in the app: the native menu sends events by name (`view-settings` in `src-tauri/src/menu.rs`, handled in `store.svelte.js`).

## 6. Why the architecture does not change

- UI only: Svelte components and one pure module in `ui/src/lib`. No Rust crate, no Tauri command, no API of `api.js` and no stored data format changes.
- The new remembered value is one more `localStorage` preference (`vuretro.settingsTab`), the same kind as `vuretro.layout`, `vuretro.sidebar` and `vuretro.sections`. It is not part of the backup and not a profile format.
- `app.view = 'settings'` stays the way a view is chosen; one new field in `app` (the chosen tab) is the same pattern as `app.scope`. Scope behaviour and the settings the backend stores are unchanged.
- If Q1 is answered with a native menu item, that adds one menu entry that sends an event string, the pattern the other menu items already use (`menu.rs` and `store.svelte.js`); it is not an API change.
- If Q5 is answered "yes", a backend command is needed (the storage report does not hold the data folder's path); that would no longer be UI only and needs an ADR from the Engineer first.
- Hence no ADR is requested for this item (process step 2: the BA records why).

## 7. Out of scope

- Any change to what a setting does, its default, its stored value, or the backend (`gameSettings`, overrides, backup, storage report).
- New settings, a settings search box, a "recently changed" list, import/export of settings apart from the backup.
- The Controls, Macros, Cores and Native games screens, the ScopeBar's content and the per-system/per-game override logic (only its placement in tabs, REQ-SET-09).
- Redesigning the sidebar or the Welcome screen (a single entry point is only considered in Q1).
- An "Open the data folder" button, a data-folder path display, or "delete all my data" (see Q5).
- Making the Display preview smaller, or editing shortcuts (the lists stay read-only, in one tab).
- Changing the keyboard hotkeys or the gamepad shortcut mapping.
- The Wine/Windows-game engine settings (they live in the Windows game wizard).
- A deep link in the URL hash for tabs (the existing dev hash `#settings,about|support` opens a dialog and must not clash).

## 8. Open questions for the user

Only product choices. Each has a recommendation; the PM raises them as a decision request.

**Q1. Where is the data reachable from, outside the Settings page?** (the user's complaint is discoverability; the sidebar already holds many things and the rule is "no cluttered UI")

| Option | What | Cost |
|---|---|---|
| A | Only the Data tab (Settings, then Data: two clicks) | no new item; relies on people opening Settings |
| B (recommended) | A: plus a native menu item "Data and backup..." and a tooltip on the Settings tile ("Settings, data and backup") | nothing new on screen; one menu line (small change in `menu.rs`); discoverable in the menu bar |
| C | B: plus a "Data" tile or link in the sidebar footer | one click from anywhere, but the footer's 2 x 2 block becomes 5 items, and it gives data the same weight as Cores and Controls |

The Welcome screen is not recommended: a first-run user has no data to manage, and returning users never see it.

**Q2. Tab count: six tabs, or merge the thin ones?** Sound has 2 rows and Help has 2 rows.

| Option | Tabs |
|---|---|
| A (recommended) | Display, Gameplay, Sound, Data, Shortcuts, Help (six; a tab always means one thing, the user finds Sound where they look for it) |
| B | Display, Gameplay and sound, Data, Shortcuts, Help (five; Gameplay would have 9 rows) |
| C | B with Help folded into Shortcuts as "Help" (four) |

**Q3. Where do CRT scanlines, LCD pixel grid and Scale2x live?**

| Option | Result |
|---|---|
| A (recommended) | Display (the picture looks go with window size and scaling; Display 8 rows, Gameplay 7) |
| B | Gameplay, as today (Display 5 rows plus preview, Gameplay 10) |

**Q4. What does "Reset to defaults" reset?**

| Option | Result |
|---|---|
| A (recommended) | Only the tab it is on, labelled "Reset Display to defaults" (no surprise on the other tabs) |
| B | All game settings, from any of the three tabs, labelled "Reset all game settings to defaults" (as today) |

**Q5. Should the Data tab also show where the data folder is, with an "Open folder" button?** Today the page never says where the files are (only the restore dialog mentions the "backups" folder). It needs a small backend addition (the storage report has no path), so it leaves "UI only" (section 6).

| Option | Result |
|---|---|
| A (recommended) | Not in this item; a separate backlog item if wanted (the layout can take a row later) |
| B | In this item; the Engineer first writes an ADR and a backend command |

## 9. Assumptions and gaps

- The tab ids must not be `about` or `support` in any dev hash form; the tab is called Help partly for that reason.
- "Fits one screen" is checked at 1280 x 800 only; other sizes and the real Tauri window on macOS, Windows and Linux are for the Tester to say what was not tried.
- The spec does not say how the scoped editor is split by tab inside (a prop, or a filter); that is the Engineer's choice as long as REQ-SET-09 holds.
- Not verified: no code was run; this spec is read from the source and the docs only.

## Decisions of the user (2026-12-07)
- Q1 = **B**: the Data tab, plus a native menu item "Data and backup…", plus a tooltip on the Settings tile. No new tile in the sidebar.
- Q2 = **A**: six tabs: Display, Gameplay, Sound, Data, Shortcuts, Help.
- Q3 = **A**: CRT, LCD and Scale2x are on Display.
- Q4 = **A**: "Reset to defaults" resets only the open tab, labelled "Reset <tab> to defaults".
- Q5 = **A** (the PM's default, not asked): no data-folder path or "Open folder" button in this item; it is a separate backlog item (SET-14).
