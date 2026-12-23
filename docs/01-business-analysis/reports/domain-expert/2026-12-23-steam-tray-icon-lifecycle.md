Role: domain-expert

---
id: DE-STEAM-TRAY-ICON-LIFECYCLE-2026-12-23
status: draft
date: 2026-12-23
author-role: domain-expert
sources: >
  Stakeholder report 2026-12-23 with a menu bar screenshot, relayed by the coordinator: with a Steam game
  started from vuretro, Steam's menu-bar icon shows and cannot be removed while the game runs.
  Verified wine-10.0 source, read only (scratchpad wine-spike/src/wine-10.0): dlls/winemac.drv/systray.c,
  cocoa_status_item.m; dlls/win32u/systray.c; programs/explorer/systray.c and desktop.c; dlls/shell32/systray.c;
  server/window.c, thread.c, winstation.c. Earlier DE reports of 2026-12-22 (tray menu, G-1) and 2026-12-23
  (dock and tray fix paths); ADR-012; STEAM-1 tech design and spec steam.md. Nothing was built or run; no Wine,
  Steam or game process was started; no Steam file, log, config or account file was opened.
links:
  - docs/04-wbs/backlog.md (STEAM-TRAY-1, STEAM-1)
  - docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md
  - docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md
  - docs/01-business-analysis/reports/domain-expert/2026-12-22-steam-tray-menu.md
  - docs/01-business-analysis/spec/steam.md (REQ-STEAM-14, REQ-STEAM-26, D-Q05)
  - docs/03-design/STEAM-1/tech-design.md (4.3, Play and Stop)
---

# Steam's menu-bar icon: who owns it, when it goes away, and how it could follow Steam's UI

## 1. Summary

- **Why the icon stays during a game.** The icon exists exactly as long as `steam.exe` keeps its Windows tray icon, and Steam keeps it for as long as it runs. Steam must run while a Steam game plays. vuretro also keeps Steam running after Stop until vuretro quits (REQ-STEAM-26, D-Q05, the stakeholder's choice). So today the icon is there from Play until vuretro quits. That is by design of Steam plus our D-Q05, not a leak.
- **Owner.** The menu-bar item is an `NSStatusItem` created by winemac **inside `explorer.exe`**, on behalf of the tray icon of a `steam.exe` window. Confirmed in source.
- **It goes away by itself** when Steam deletes its tray icon (clean exit), when the owner window is destroyed (also on a kill of `steam.exe`, through wineserver), and when `explorer.exe` ends (about 1 s after the last other process of the prefix, or on `wineserver -k`). Confirmed in source, with one edge case (section 2.3).
- **No change without code hides it.** No Wine registry value, no Explorer setting, no virtual desktop and (as far as known) no Steam option or setting. The Wine part is confirmed in source; the Steam part is knowledge, not tried.
- **It can be done in the ADR-012 winemac patch,** cheaply if "always hidden for vuretro's Steam" (option a), at medium-high cost and risk if "shown only while a Steam window is visible" (option b).
- **Recommendation (the stakeholder decides):** option **(a)**, hide Steam's tray icon in vuretro's Steam engine copy. vuretro's Open Steam is the way into Steam, plus a new "Quit Steam" if the stakeholder wants one. Optionally add **(c)** later for "Steam goes away when it is no longer needed". Option (a) also removes the stuck tray menu (STEAM-TRAY-1) at its root, so T1/T2 of ADR-012 would no longer be needed for Steam.

## 2. Question 1: who owns the item, and when does it go away

### 2.1 Path from Steam to the menu bar (confirmed in source)

1. `steam.exe` calls `Shell_NotifyIcon`. shell32 finds `Shell_TrayWnd` and sends the request as `WM_COPYDATA` to it (`dlls/shell32/systray.c:207,290`). That window belongs to `explorer.exe`, the desktop process.
2. Explorer forwards every request to the display driver **first** (`programs/explorer/systray.c:911-916`, `NtUserMessageCall(... WINE_SYSTRAY_NOTIFY_ICON ...)`). win32u dispatches that to `user_driver->pNotifyIcon` (`dlls/win32u/systray.c:38-39`), which is `macdrv_NotifyIcon` (`dlls/winemac.drv/gdi.c:272`).
3. winemac's `add_icon` records the owner HWND (Steam's window) and creates the status item with `macdrv_create_status_item` on the calling thread, which is Explorer's (`dlls/winemac.drv/systray.c:188-222,118-122`). `-[NSStatusBar statusItemWithLength:]` runs in that process (`cocoa_status_item.m:56`).
4. So the `NSStatusItem` lives in `explorer.exe`. `steam.exe` only owns the Windows-side record (owner HWND and id).

### 2.2 When it goes away (confirmed in source; the Steam side is knowledge)

| Event | What removes the item | Evidence |
|---|---|---|
| Steam deletes its icon (`NIM_DELETE`; what a clean `Exit Steam` or `steam.exe -shutdown` is expected to do) | `macdrv_NotifyIcon` → `delete_icon` → `macdrv_destroy_status_item` → `removeStatusItem:` | `winemac.drv/systray.c:259-260,230-243`; `cocoa_status_item.m:94-99,249-257`. That Steam sends `NIM_DELETE` on exit is knowledge. After a clean exit Explorer also quits (next rows), so the item goes either way. |
| Steam hides it (`NIS_HIDDEN`) | the item is destroyed, the record kept | `winemac.drv/systray.c:101-115` |
| The owner window is destroyed, also when `steam.exe` is killed | wineserver frees the dead thread's windows (`server/thread.c:422`, `server/window.c:726-737`). For a top-level window it posts `WM_PARENTNOTIFY(WM_DESTROY)` to the desktop (`server/window.c:2148-2151`). Explorer's desktop calls `handle_parent_notify` → `cleanup_systray_window` → `WINE_SYSTRAY_CLEANUP_ICONS` → `macdrv_CleanupIcons` | `explorer/desktop.c:827-828`; `explorer/systray.c:1188-1199,791-798`; `win32u/systray.c:40-41`; `winemac.drv/systray.c:66-72` |
| The last other process of the prefix ends | the server posts `WM_CLOSE` to the desktop 1 s after only the desktop owner is left; Explorer quits; its status items go with the process | `server/winstation.c:443-452,413-420`; `explorer/desktop.c:808-810`. That macOS removes a dead process's status items is platform knowledge. |
| `wineserver -k` (vuretro's quit path, after `-shutdown`) | Explorer is killed with the rest | knowledge plus the row above |

### 2.3 Edge case (hypothesis)

If Steam's tray owner were a **message-only** window, its parent is the message window, which is itself a "desktop window" to the server (`server/window.c:194-197`). The notify would then go to Explorer's plain `Message` window (`explorer/desktop.c:1276-1277`), which does not clean up. A killed Steam would then leave an orphan item. It would go away on the next click or hover on it (`notify_owner` deletes the icon when the window is invalid, `winemac.drv/systray.c:291-297`), or when Explorer quits about 1 s later. Which kind of window Steam uses is unknown (not observed). In practice Explorer quits soon after a kill of all Steam processes, so the orphan would be short-lived.

## 3. Question 2: hiding it with no code change

| Candidate | Works? | Status |
|---|---|---|
| A Mac Driver option (`HKCU\Software\Wine\Mac Driver`, per-exe `AppDefaults`) | **No.** None of the 18 options concerns status items (RULE-WINE-47); `modify_icon` and `add_icon` read no option | **confirmed** (source, and the shipped binary's strings, 2026-12-22) |
| Explorer `ShowSystray=0`, `EnableShell`, policy `NoTrayItemsDisplay=1` | **No.** Explorer hands the icon to the driver before any of these is consulted. `no_tray_items` is only checked in Explorer's own drawing (`explorer/systray.c:639`); `Shell_TrayWnd` is always created (`initialize_systray`, `explorer/desktop.c:1293`) | **confirmed** in source (and by disassembly of the shipped `explorer.exe`, 2026-12-22) |
| Wine virtual desktop (`explorer /desktop=...`) | **No.** The forward to the driver at `explorer/systray.c:911-916` does not depend on `using_root`, so winemac still makes a menu-bar item | **confirmed** in source; this corrects option D of the 2026-12-22 report, which was "unknown" |
| Steam `-silent` | **No.** It hides the main window at start; the tray icon is the way back into Steam | knowledge; not run under Wine (G-1 did not run `-silent`) |
| `-nofriendsui`, `-no-browser`, `-cef-*`, `-noverifyfiles`, Big Picture | **No** known effect on the tray icon. `-no-browser` and `-cef-*` can break the current client's UI | knowledge; medium-high confidence none helps; not tried |
| A Steam setting (Settings > Interface, taskbar preferences) | **No.** They choose the items of the tray menu, not whether the icon exists | knowledge; not checked in this Steam build |
| macOS: Cmd-drag the item off the menu bar | **No.** Wine sets neither `behavior` (`NSStatusItemBehaviorRemovalAllowed`) nor `autosaveName` on the item (`cocoa_status_item.m:56`; grep finds neither in the driver) | confirmed that Wine sets neither; the macOS rule is knowledge |
| macOS System Settings, Menu Bar, "Allow in the Menu Bar" per app (recent macOS) | **Maybe**, but by hand. It would act on every Wine process (they all present as `org.winehq.wine`), and it goes against "no manual configuration" | **hypothesis** (documentation/knowledge; not checked on this Mac or on Wine items) |

Conclusion: under the shipped engine, the only way to make the icon disappear is to end Steam.

## 4. Question 3: in the ADR-012 winemac patch

The decision point is in the `explorer.exe` process, in `add_icon` and `modify_icon` (`winemac.drv/systray.c:95-222`). The record can be kept with `status_item = NULL`, exactly the existing `NIS_HIDDEN` state, while `NotifyIcon` returns `TRUE` (handled). Explorer then does not fall back to its own drawing (`explorer/systray.c:913-915`), and the rest of the code already handles a NULL item. Variants:

| # | Patch | Size (estimate) | Risk | Notes |
|---|---|---|---|---|
| P-a1 | **Prefix-wide switch.** A new Mac Driver value read in `setup_options` (name ours, for example `ShowStatusItems="n"`, under `HKCU\Software\Wine\Mac Driver` or `AppDefaults\explorer.exe\Mac Driver`). When it is off, no status item is ever created | about 20-30 lines | low: the NULL-item path is the existing hidden path | Hides the tray icons of every program in the Steam prefix, Steam games included. Few games use one; third-party launchers started by Steam games sometimes do, and their tray menus would become unreachable |
| P-a2 | **Per owner exe.** The same, but only when the owner HWND's process image is listed (for example `steam.exe`). Owner pid from `NtUserGetWindowThread`, image name through `NtOpenProcess` + `NtQueryInformationProcess(ProcessImageFileName...)` | about 60-90 lines | low-medium: one cross-process query per `NIM_ADD`; must fail open (show the icon) on any error | Precise; games keep their icons. The list is written by vuretro into the Steam prefix, like D1's `ShowInDock` |
| P-b | **Show only while a Steam window is visible.** Explorer gets no show or hide events for other processes' windows (only create and destroy through `WM_PARENTNOTIFY`). It would need a timer in Explorer's winemac that lists top-level windows, keeps those of `steam.exe`/`steamwebhelper.exe` (image-name lookups as in P-a2), checks `WS_VISIBLE`, non-tool and unowned, then debounces before creating or destroying the item. Doing it with WinEvent hooks instead would mean patching `explorer.exe` (the PE side, so MinGW), which E1 avoids | about 150-250 lines | medium-high: polling cost in every Steam session; flicker when Steam's notification toasts (also `steamwebhelper.exe` windows) appear during a game; hidden CEF windows that are "visible" to Windows but off screen; which windows count as "Steam UI" needs a run to define | Matches the wish literally. Once the user closes Steam's window, the only way back is vuretro's Open Steam, the same as (a) |

ADR-012 consequences of adding P-a: same build, same ABI risk (A1-A3 unchanged), one more spike criterion. If (a) is chosen, the tray menu that does not close (STEAM-TRAY-1) cannot happen for Steam. T1 and T2 would then only matter for other programs' tray menus. T2's global mouse monitor is the part of ADR-012 that reaches games (ADR-012 criterion 6), so dropping T1/T2 would make the patch smaller and safer. That is for the TA to weigh.

## 5. Question 4: options for the stakeholder

Steam must keep running while a Steam game plays (DRM, `-applaunch` hand-off). None of the options below changes that.

| Option | Meets the wish? | Effort | Risk | Unverified |
|---|---|---|---|---|
| **(a) Hide Steam's tray icon always** in vuretro's Steam (P-a2, or P-a1). vuretro's Open Steam (REQ-STEAM-14, exists) opens the window. A new "Quit Steam" in vuretro is optional; today Steam closes with vuretro, and Steam's own window menu also has Exit (knowledge) | Partly. The icon never shows during a game or idle, which removes the complaint. It also does not show while Steam's window is open; there the window and its Dock icon (D1 keeps the helper's) give access | Small inside the ADR-012 spike (patch about 20-90 lines plus one prefix value written by the Steam setup); optional "Quit Steam" UI is a separate small item (BA, Designer) | Low. Lost: tray menu shortcuts (Library, Store, Friends, Exit) and Steam's tray status. Depends on ADR-012 going ahead (engine copy, LGPL, rebuild per pin). Until then, nothing changes | Not built or run. That Steam works normally with no visible icon (its `Shell_NotifyIcon` still succeeds, so it should not notice: inference). Whether the Steam window can be found again only through Open Steam (G-1 noted Open Steam's hand-off as knowledge) |
| **(b) Show it only while a Steam window is visible** (P-b) | Yes, literally | Medium-high (patch about 150-250 lines, a definition of "Steam UI" agreed from a run, debounce tuning) | Medium-high: flicker on Steam toasts during games, polling cost, heuristics that may break on a Steam client update; still needs T1/T2 for the tray menu when it is shown | Everything; which windows Steam keeps "visible" but off screen is unknown |
| **(c) vuretro quits Steam (`steam.exe -shutdown`) after the game ends**, if vuretro started Steam for that Play and the person did not use Open Steam during it, after a short grace period | Only the "goes away when Steam is not needed" half; the icon still shows during the game | Small-medium, vuretro code only (remember who started Steam and whether Open Steam was used; a timer) | Medium. Changes D-Q05 / REQ-STEAM-26 (Steam stays while vuretro is open), which the stakeholder chose. The next Play pays Steam's cold start (time to Ready not measured). Quitting right after a game could cut Steam Cloud's upload; a grace period of tens of seconds is a guess | `-shutdown` verified once (G-1 B5, 7 s); its behaviour right after a game exits, with Cloud sync, is not; `-silent` cold start not run |
| **(d) Keep as is**, document it (the icon is Steam running; quit Steam with vuretro, or with Exit Steam in the tray menu when no game runs) | No | Docs only | None new; STEAM-TRAY-1's stuck menu remains until ADR-012 | Whether "Exit Steam" during a game also ends the game (knowledge: Steam asks or closes the game; not tried) |

Combinations: (a) + (c) gives "no icon ever, and Steam not left running after a game vuretro started". (b) + (c) is the closest literal match at the highest cost.

**Recommendation:** (a) with variant P-a2, added to the ADR-012 spike as one more criterion, with (c) as a separate stakeholder choice because it reverses D-Q05. Reasons:
- (a) removes the visible problem and STEAM-TRAY-1's root cause together, for the least code.
- (b)'s extra cost buys an icon that the window and Dock icon already cover.
- Nothing is claimed to work until the spike runs on the stakeholder's Mac.

## 6. Proposed rules (for spec/domain-wine.md; that file does not exist yet, RULE-WINE-RENUM-1 creates it; numbers after the highest in use, 58)

- **RULE-WINE-59 (confirmed in Wine 10.0 source; not run):** under winemac, a Windows tray icon becomes an `NSStatusItem` created inside `explorer.exe` (the desktop process), not in the program that owns the icon. Explorer forwards every tray request to the driver before its own settings apply (`explorer/systray.c:911-916`).
- **RULE-WINE-60 (confirmed in source; the Steam side is knowledge):** a menu-bar item is removed when the program deletes or hides its tray icon, when the owner window is destroyed (also when the program is killed, through wineserver and `WM_PARENTNOTIFY` to the desktop, for a top-level owner), or when `explorer.exe` ends, which happens about 1 s after the last other process of the prefix and on `wineserver -k`. So Steam's icon lasts exactly as long as Steam runs.
- **RULE-WINE-61 (confirmed in source):** no Wine 10.0 setting hides winemac menu-bar items: no Mac Driver option, no Explorer `ShowSystray`/`EnableShell`/`NoTrayItemsDisplay`, and not a virtual desktop. Wine sets no `behavior` or `autosaveName` on the item, so the person cannot Cmd-drag it away. This extends RULE-WINE-46.
- **RULE-WINE-62 (hypothesis, knowledge; not tried):** no Steam launch option (`-silent`, `-nofriendsui`, `-no-browser`, `-cef-*`) or Steam setting removes Steam's tray icon; `-silent` only hides the main window at start.
- **RULE-WINE-63 (confirmed in source; not built):** a winemac patch can hide a tray icon by keeping its record with no status item (the existing `NIS_HIDDEN` path) and returning "handled", so Explorer draws no fallback. Hiding per owner exe needs a cross-process image-name lookup from Explorer. Showing it only while the owner's windows are visible needs polling, because Explorer is not told when another process shows or hides a window.

## 7. Data files

Nothing for `pc_games.json` or `game_fixes.json`. Steam is not a game recipe, and nothing was run. If (a) is built, the prefix value (name proposed, for example `HKCU\Software\Wine\AppDefaults\explorer.exe\Mac Driver\HideTrayFor = "steam.exe"`) belongs in the Steam setup code and spec, next to D1's `ShowInDock`, after a run.

## 8. Not verified

- Nothing was built, patched or run. I did not start Wine, Steam or a game, and saw no window list.
- That Steam deletes its icon on a clean exit, and whether its tray owner is top-level or message-only, are unknown (section 2.3).
- All Steam option and setting statements are knowledge, not re-read online and not tried on this client.
- The macOS "Allow in the Menu Bar" setting is unchecked on this Mac.
- Patch sizes are estimates.
- One engine (Sikarugir 10.0, whose winemac matches upstream per RULE-WINE-58), one Steam build, one Mac.
