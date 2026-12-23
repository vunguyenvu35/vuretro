Role: domain-expert

---
id: DE-STEAM-TRAY-MENU-2026-12-22
status: draft
date: 2026-12-22
author-role: domain-expert
sources: >
  Stakeholder tests on his Mac, 2026-12-22 (relayed by the coordinator): Esc does not close Steam's tray menu;
  clicking the "Library" item closes it (and opens the Steam window).
  Read-only inspection of the Sikarugir 10.0 engine ("wine sikarugir 10.0 (revision 3)") in the app's data folder:
  UTF-16 and ASCII strings of lib/wine/x86_64-unix/winemac.so and lib/wine/x86_64-windows/explorer.exe;
  disassembly (llvm-objdump) of a scratch copy of explorer.exe. Wine-only registry keys (Software\Wine\...,
  read in memory) of the test prefix ~/Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir.
  Process list (ps -axo pid,comm) of the running Steam. Wine's documented Mac Driver options and Explorer
  systray code (knowledge, not re-read online). No Steam config, userdata, logs or account files were opened.
links:
  - docs/04-wbs/backlog.md (STEAM-TRAY-1)
  - docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md (B5)
  - docs/01-business-analysis/spec/steam.md
---

# STEAM-TRAY-1: Steam's menu-bar menu does not close

## 1. Summary

- **Cause (hypothesis, consistent with every observation):** the menu belongs to a different macOS app than the one that is active.
  - Steam's icon in the macOS menu bar is an `NSStatusItem` of the `steam.exe` process.
  - The menu it opens is a pop-up window drawn by `steamwebhelper.exe` (CEF), which is another process.
  - Under Wine's macOS driver, every Wine process is its own macOS app.
  - Clicking a menu-bar item does not make that pop-up's app the active macOS app.
  - Steam closes the pop-up when Windows says it lost focus (deactivation). Wine's macOS driver only reports that when its app was active and then loses activation.
  - So a click elsewhere never turns into "lost focus" in Windows, and the menu stays.
  - Esc goes to whatever macOS app is active, not to the pop-up. That matches the stakeholder's result.
  - A mouse click on the pop-up itself is delivered, which is why "Library" works.
- **No automatic setting removes the icon or makes the menu close normally.**
  - Wine 10's macOS driver has no option to turn tray icons off (confirmed by reading the engine binary).
  - Wine's Explorer settings `ShowSystray` and `NoTrayItemsDisplay` do not affect the macOS menu-bar items (confirmed by reading the disassembly; not run).
  - Steam has no known launch option or setting that removes its tray icon on Windows (knowledge).
- **Recommendation:**
  - Ship no prefix change as the fix.
  - Document the way out: click an item, or quit Steam from vuretro.
  - Put a single, reversible test of `WindowsFloatWhenInactive=none` to the stakeholder. It is a partial mitigation only: the menu would stop floating above other apps, but it would still be open.
  - A real fix belongs in the Wine engine. The choice of path goes to the stakeholder (section 5).

## 2. What was verified and what is inference

| Statement | Status |
|---|---|
| Esc does not close the menu | **verified by the stakeholder** (2026-12-22) |
| Clicking "Library" closes the menu and opens the Steam window | **verified by the stakeholder** |
| `steam.exe -shutdown` closes all of Steam in 7 s, with no `wineserver -k` | verified (G-1 B5, run) |
| `steam.exe` and five `steamwebhelper.exe` are separate processes while Steam runs | verified (ps, 2026-12-22) |
| The test prefix has no `Software\Wine\Mac Driver` or `Software\Wine\Explorer` keys, so every default applies | verified (registry read) |
| The engine's winemac options are only those listed in RULE-WINE-47, and none of them is about tray or status items | confirmed by reading the binary's strings |
| `WindowsFloatWhenInactive` exists in this engine | confirmed by reading the binary's strings |
| Explorer sends every new tray icon to the display driver (winemac) first, and only draws its own icon when the driver refuses (-1) | confirmed by reading the disassembly (not run) |
| Explorer reads `NoTrayItemsDisplay` and `ShowSystray`, but only in its own icon drawing, after the driver has taken the icon | confirmed by reading the disassembly (not run) |
| Each Wine process is its own macOS app (one `NSApplication` per process). Wine apps of one prefix pass activation to each other through `WineAppWillActivateNotification`, `ActivatingAppPID` and `ActivatingAppPrefix` | the strings are present in the binary (verified); the behaviour is knowledge of Wine's source |
| The menu is a `steamwebhelper` pop-up that closes when Windows deactivates it | hypothesis (knowledge of how the current Steam client works; not observed in a window list) |
| Clicking a menu-bar item does not activate the pop-up's app, so no deactivation follows | hypothesis (it fits Esc failing and a click working; Wine's source was not re-read) |
| Every effect of the settings proposed below | **not run** |

## 3. Ways to close the menu now (for the user guide), in order

1. Click an item of the menu, for example "Library". **Verified.** It closes the menu, but it also does what the item says.
2. Click a visible Steam window, then click elsewhere. Not tried; likely. Clicking a Wine window of the same prefix activates Wine, so the Windows focus moves away from the pop-up.
3. Click the Steam icon in the menu bar again. Not tried; uncertain. It may reopen the menu or toggle it.
4. Quit Steam from vuretro (`steam.exe -shutdown`), or click "Exit Steam" in the menu. **`-shutdown` verified** (7 s).
- Esc: **does not work** (verified).

## 4. Durable options, ranked

| # | Option | Evidence | Effect on the symptom | Side effects | Confidence |
|---|---|---|---|---|---|
| 1 | Fix in the engine: when a status item is clicked, winemac activates the Wine app whose window takes the foreground; or it reports app deactivation to every Wine process of the prefix on any click outside | Cause (hypothesis) above | Would make the menu close on a click outside and on Esc, like a macOS menu | Needs a patched Wine build. vuretro does not build its engines today (Sikarugir is downloaded), so this is an upstream report or a new build pipeline (TA/ADR and stakeholder) | Low until the cause is confirmed in Wine's source and in a run |
| 2 | `HKCU\Software\Wine\Mac Driver\WindowsFloatWhenInactive = "none"` in the Steam prefix | The option exists in this engine (strings). Documented values: `none`, `nonfullscreen` (the default), `all` | Partial: while Wine is not the active app, top-most Wine windows drop to normal level, so another app's window can cover the menu. The menu stays open in Windows. It may already sit at normal level if its app was never active; then there is no change | Steam's notification pop-ups and any top-most game window also stop floating while another app is active. Quit (`-shutdown`), Friends and the games are not affected (inference). Reversible: delete the value | Low-medium (not run) |
| 3 | Run Steam inside a Wine virtual desktop (`explorer /desktop=...`) | Wine feature; whether winemac still turns the icon into a menu-bar item inside a desktop is not known for Wine 10 | Might move the icon into the desktop's own taskbar, where the menu would close normally | Every Steam and game window would live inside one fixed-size Wine window: fullscreen, resolution and Retina behave differently. Breaks what the user expects of Play | Low; **not recommended** |
| 4 | `NoTrayItemsDisplay=1` (`HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer`) or `HKCU\Software\Wine\Explorer\ShowSystray=0` | Disassembly: winemac takes the icon before either value is checked | None expected on macOS | None expected | Medium that it does **not** help (read, not run) |
| 5 | A Steam setting or launch option (`-silent`, `-no-browser`, `-cef-*`, Settings > Interface > taskbar preferences) | Knowledge: `-silent` only hides the main window. The taskbar preferences choose which items the menu shows, not whether the icon exists | None | `-no-browser` and the `-cef-*` flags can break the Steam UI itself | Medium that none of them removes the icon |
| 6 | vuretro hides the menu-bar item from outside (macOS accessibility APIs) | Would drive another app's UI | n/a | Against the project rule of no UI automation; needs Accessibility permission | Not proposed |

**Recommendation (the stakeholder decides):**
- **A.** Add no default now. Write the way out of section 3 into PC-INSTALL.md (the Steam part).
- **B.** Optionally, with the stakeholder's go-ahead and his hand on the mouse, run one short test of option 2. Add the value to the test prefix while Steam is stopped, reproduce, then remove it.
- **C.** Log the root cause as an engine defect: an upstream Wine bug report on winemac's status item activation, with a minimal reproduction.

Option 2 becomes a default only after a run shows that it helps and does not harm games. Changing what users see by default is the stakeholder's decision.

## 5. Decision for the stakeholder (to be put by the PM as a decision request)

| Option | What happens | Recommendation |
|---|---|---|
| A | Document the way out; no prefix change | recommended now |
| B | A + a supervised test of `WindowsFloatWhenInactive=none`; it becomes a default only if it helps | recommended next |
| C | Pursue a Wine engine fix (upstream report, or our own engine build: TA/ADR) | for later; large |
| D | Run Steam in a Wine virtual desktop | not recommended |

## 6. Proposed rules (for spec/domain-wine.md, which RULE-WINE-RENUM-1 creates; numbers after the highest in use, 45)

- **RULE-WINE-46 (confirmed by reading the binary and the disassembly; not run):** on Wine 10's macOS driver (Sikarugir 10.0), a Windows tray icon becomes a macOS menu-bar item. No Wine registry setting turns it off: there is no Mac Driver option for it, and Explorer's `ShowSystray` and `NoTrayItemsDisplay` apply only to icons Explorer draws itself, after the driver has refused them.
- **RULE-WINE-47 (confirmed by reading the binary):** this engine's `HKCU\Software\Wine\Mac Driver` options:
  - `AllowVerticalSync`, `AllowSetGamma`
  - `LeftOptionIsAlt`, `RightOptionIsAlt`, `LeftCommandIsCtrl`, `RightCommandIsCtrl`
  - `AllowSoftwareRendering`, `AllowImmovableWindows`
  - `UseConfinementCursorClipping`, `CursorClippingLocksWindows`
  - `UsePreciseScrolling`
  - `OpenGLSurfaceMode`, `ForceOpenGLBackingStore`, `SkipSingleBufferFlushes`
  - `EnableAppNap`, `RetinaMode`
  - `WindowsFloatWhenInactive`, `CaptureDisplaysForFullscreen`
- **RULE-WINE-48 (hypothesis; it fits verified observations):** a Steam pop-up opened from the macOS menu-bar icon does not close on a click outside or on Esc, because its Wine process is not the active macOS app. Ways out:
  - a click on the pop-up (verified);
  - quitting Steam (verified).
- **RULE-WINE-49 (confirmed, from the stakeholder's test):** Esc does not close Steam's menu-bar menu on Sikarugir 10.0; clicking a menu item does.

## 7. Data files

Nothing for `pc_games.json` or `game_fixes.json`. Steam is not a game recipe, and no fix was run, so none is claimed.

## 8. Not verified

- None of the options of section 4 was run. The prefix was not changed.
- I took no screenshot and did not reproduce the menu myself (no UI automation).
- The hypothesis about the pop-up's process and its activation is not confirmed in Wine's source code or a window list.
- One Mac, one engine, one Steam build.
