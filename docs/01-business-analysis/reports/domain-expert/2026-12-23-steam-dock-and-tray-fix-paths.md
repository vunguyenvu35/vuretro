Role: domain-expert

---
id: DE-STEAM-DOCK-TRAY-FIX-PATHS-2026-12-23
status: draft
date: 2026-12-23
author-role: domain-expert
sources: >
  Wine source at tag wine-10.0, read as data from gitlab.winehq.org (dlls/winemac.drv/*, loader/wine_info.plist.in,
  LICENSE), and the same files on master (2026-12-23) for comparison; nothing built or run.
  Read-only inspection of the shipped engine "wine sikarugir 10.0 (revision 3)"
  (~/Library/Application Support/dev.vuvn.vuretro/native/engines/sikarugir-10.0/wswine.bundle): strings, UTF-16 strings,
  otool -L, the embedded __TEXT,__info_plist of bin/wine, codesign -dv.
  GitHub API listings of the Sikarugir-App organisation (Engines, wine, Sikarugir-foss-sources).
  Stakeholder observations relayed by the coordinator (2026-12-22/23). No Steam process was running during this work;
  no prefix, Steam file or process was touched.
links:
  - docs/04-wbs/backlog.md (STEAM-TRAY-1)
  - docs/01-business-analysis/reports/domain-expert/2026-12-22-steam-tray-menu.md (earlier hypothesis, now confirmed in source)
  - docs/01-business-analysis/spec/steam.md
---

# Steam: two Dock icons and a tray menu that does not close (fix paths)

## 1. Summary

- **Root causes are now read in Wine's source** (Wine 10.0, the same code on master).
  - **Dock.** Every Wine process starts Dock-less (the loader's embedded Info.plist has `LSUIElement=1`). The first time a process puts any window on screen, winemac switches it to a regular Dock app. It never switches back. `steam.exe` and `steamwebhelper.exe` each show a window at some point, so each gets its own Dock icon for the rest of the session.
  - **Tray menu.** The menu-bar item belongs to `explorer.exe`. A click on it tells `steam.exe` (the icon's owner) "activate on your next focus within 2 s". That flag lives in one process. Steam's menu is drawn by `steamwebhelper.exe`, which never gets the flag, so its window becomes the Windows foreground without its macOS app becoming active. An app that never became active never "resigns active", so Wine never reports focus loss and the menu stays open. Esc goes to whichever macOS app is active, not to the menu.
- **No existing option fixes either problem.** No registry value or environment variable in winemac changes the Dock policy or the status-item activation. This holds both upstream and in the shipped engine.
- **The keyboard symptom probably has a related cause (inference).** On macOS 14 and later, Wine asks only other Wine apps of the same prefix to yield activation. vuretro is not a Wine app, so a game started while vuretro is active may not be activated. This one may be fixable in vuretro without touching Wine (section 5).
- **Fix paths, ranked:**
  - Keyboard: K1, vuretro yields activation to Wine. No engine change.
  - Dock: D1, a small winemac patch with a per-exe registry value.
  - Tray: T1 and T2, small winemac patches.
- **Two findings change the shape of the design (for the TA):**
  - The Steam windows live in `steamwebhelper.exe`, not in `steam.exe`. "Keep `steam.exe`'s icon, hide the helper's" would leave a Dock icon that does not bring any Steam window forward. The icon to keep is probably the helper's.
  - A patched engine is feasible but not a drop-in: the shipped engine carries non-upstream patches (esync/msync in `ntdll.so`), and its build recipe is not published where I looked.

## 2. Verified vs inference

| Statement | Status |
|---|---|
| The Wine loader embeds an Info.plist with `CFBundleIdentifier=org.winehq.wine` and `LSUIElement=1` | **verified** (upstream `loader/wine_info.plist.in:11-12,27-28`; the same plist was read from the shipped `bin/wine`) |
| The only change of activation policy in winemac is to Regular, in `transformProcessToForeground:` | **verified** (`cocoa_app.m:244-257`; grep: no other `setActivationPolicy` in the driver) |
| That switch happens whenever a window is ordered on screen, also for windows that must not activate; it is one-way | **verified** (`cocoa_window.m:1753` calls it with `!preventsAppActivation`, which only controls activation, not the policy; also `cocoa_window.m:2125`, `cocoa_app.m:889`) |
| winemac reads only `WINEPREFIX` and `WINECONFIGDIR` from the environment | **verified** (`cocoa_app.m:1998,2006,2047-2048`; no `getenv` in the driver) |
| Mac Driver options: the 18 names of RULE-WINE-47, readable per exe under `HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver` (all except `RetinaMode`); none concerns the Dock, the policy or status items | **verified** (`macdrv_main.c:286-381`; the same set of UTF-16 names in the shipped `winemac.so`; master adds none) |
| Status items are created on the thread of the caller of `NotifyIcon` (Explorer) | **verified** in source (`systray.c:120-122`); Explorer as the caller was confirmed by disassembly in the 2026-12-22 report |
| A status-item click posts the mouse event and never activates any app | **verified** (`cocoa_status_item.m:111-165`) |
| On a status-item click, winemac sends `WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS` to the icon's owner window only | **verified** (`systray.c:337`) |
| The flag is a per-process static, valid for 2000 ms, and is used when that process shows or focuses a window | **verified** (`window.c:46,743-746,783-793,1011-1014,1669-1671`) |
| Focus loss reaches Windows only through `applicationDidResignActive:` → `APP_DEACTIVATED` → foreground set to the desktop | **verified** (`cocoa_app.m:2241-2256`, `window.c:1957-1966`) |
| On macOS 14+, Wine asks other Wine apps of the same prefix (and config dir) to yield, then calls `[NSApp activate]`; non-Wine apps are not asked | **verified** (`cocoa_app.m:1967-1976,1980-2025,2028-2062`) |
| Steam's tray menu is a `steamwebhelper.exe` window | **inference**, now strong. If `steam.exe` showed it, the existing arming at `systray.c:337` would activate it and the menu would behave. It does not. |
| `steam.exe` and `steamwebhelper.exe` each have a Dock icon | **verified by the stakeholder**; why `steam.exe` showed a window (for example the bootstrapper's update dialog) is **inference** |
| The shipped `winemac.so` behaves like upstream 10.0 | **strong inference**: every Objective-C selector and class name in the binary is in the upstream source or is compiler-generated; the options are identical. Not a byte-level comparison. |
| The shipped engine is not pure upstream | **verified**: `ntdll.so` has 54 esync/msync strings (`WINEESYNC` messages); `win32u.so` has 3 |
| The engine is ad-hoc signed without hardened runtime | **verified** (`codesign -dv`: `flags=0x2(adhoc)` on `bin/wine` and `winemac.so`) |
| Wine is LGPL-2.1-or-later | **verified** (`LICENSE`, file headers) |
| Sikarugir's Engines repository publishes prebuilt tarballs only, no build scripts; `Sikarugir-App/wine` `master` mirrors upstream (12.0-rc3, 2026-12-18) | **verified** (GitHub API listing); where the 10.0 patches live is **unknown** |
| The keyboard symptom comes from macOS refusing the game's activation because vuretro did not yield | **hypothesis** (fits the source; not observed) |
| Every effect of the fixes below | **not run** |

## 3. Problem 1: two Dock icons

### 3.1 Mechanism

1. Each Wine process is its own `NSApplication`, identified as `org.winehq.wine`. It starts as a UI element: no Dock icon, no menu bar.
2. Its first window on screen calls `transformProcessToForeground:`. That sets `NSApplicationActivationPolicyRegular` and builds a "Wine" main menu. There is no reverse path.
3. Under Steam:
   - `steamwebhelper.exe` (the CEF browser process that draws every Steam window, the menu included) gets an icon.
   - `steam.exe` gets an icon as soon as it shows anything. Hidden windows do not count; on-screen ones do.
   - Renderer and GPU helpers show no windows, so they stay Dock-less (inference).
   - `explorer.exe` draws no Cocoa window, so it stays Dock-less (inference).
4. A click on `steam.exe`'s Dock icon activates `steam.exe`. Its reopen handler un-minimizes only its own windows (`cocoa_app.m:2153,2265`), so no Steam window comes forward. This is why the icon feels wrong.

### 3.2 Answer to (a)

**No.** No existing option, registry value or environment variable makes `steamwebhelper.exe`, or any process, Dock-less.
- `LSUIElement` is already 1, and Wine overrides it on the first window.
- macOS does not let one process change another's activation policy (knowledge).

It is possible only with code that runs inside the Wine process: a winemac patch (D1/D2) or an injected library (D3).

On which icon to keep (inference, for the TA): the user's Steam windows belong to `steamwebhelper.exe`. Keeping `steam.exe` as the only icon would give a Dock icon and a Cmd-Tab entry that do not bring Steam forward. Keeping the helper's icon would make the Dock icon, Cmd-Tab and "click to bring forward" match where the windows are. The icon image comes from the exe's own icon (`set_app_icon`); the helper's is expected to be Steam's (not checked).

### 3.3 Candidates

| # | What changes | Evidence | Side effects | Confidence |
|---|---|---|---|---|
| D1 | **winemac patch with a per-exe registry value.** New Mac Driver value, for example `HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver\ShowInDock = "n"`, read in `setup_options` like the existing per-app values. `transformProcessToForeground:` then uses `NSApplicationActivationPolicyAccessory` instead of Regular when the value is off, and skips the main menu. vuretro writes the value into the Steam prefix automatically. | `macdrv_main.c:286-306` (the per-exe key mechanism exists); `cocoa_app.m:244-257` (the single place to change) | Accessory apps can still show windows, take focus and be activated by a click on their window (Apple documentation). Their menu bar is not shown and they have no Dock menu, so no Dock "Quit". `steam.exe -shutdown` does not use the Dock and is unaffected (inference). Games are unaffected unless their exe is listed. Fullscreen: accessory apps can use fullscreen windows; Wine's fullscreen capture path also calls `transformProcessToForeground:` (`cocoa_app.m:889`), so the patch must apply there too. | High that it removes the icon; medium on details (Cmd-Tab and menu-bar behaviour of an accessory Steam). Not built or run. |
| D2 | **winemac patch, Windows-like rule.** A process has a Dock icon only while it has a visible, unowned, non-tool window, mirroring the Windows taskbar. Switch back to Accessory when the last one hides. | `cocoa_app.m:244-257`; window visibility is tracked in `cocoa_window.m` | Generic, no per-exe list. Removes `steam.exe`'s icon once its splash or updater window closes. Risks: icon flicker in launchers that close one window before opening the next; changing the policy while the app is active hides its menu bar abruptly; a larger behaviour change for every game | Medium; larger review surface |
| D3 | **Injected library, no engine rebuild.** `DYLD_INSERT_LIBRARIES` with our own small x86_64 dylib that swizzles `-[NSApplication setActivationPolicy:]` for the named exes. Set in the environment vuretro uses to start Steam. | The engine is ad-hoc signed without hardened runtime, so dyld honours the variable (codesign, verified; dyld rule is knowledge) | Fragile: depends on Rosetta, dyld and AppKit behaviour. It is inherited by every child, games included, so it must filter by process name. It is stripped by any SIP-protected wrapper (RULE-WINE-52). It is still a native binary that we build and sign. | Low-medium; not recommended over D1 |
| D4 | Steam options (`-cef-single-process`, `-silent`, ...) | Knowledge: the browser process stays separate from `steam.exe` | None on the Dock | High that it does **not** help |

## 4. Problem 2: tray menu does not close (and Esc)

### 4.1 Mechanism (confirmed in source; the process of the menu is inference)

1. A click on Steam's menu-bar item reaches `WineStatusItem` in `explorer.exe` (`cocoa_status_item.m:163-165`). No app is activated.
2. Explorer's driver sends `WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS` to the owner window in `steam.exe` (`systray.c:337`), then the Windows tray callback.
3. `steam.exe` asks `steamwebhelper.exe` to show the menu. The helper's `activate_on_focus_time` is 0, so `show_window` and `set_focus` order and focus its window **without** activating its app (`window.c:743,784`). The menu is a key window of an inactive app.
4. A click elsewhere: the helper was never active, so `applicationDidResignActive:` does not fire. No `APP_DEACTIVATED` arrives and Windows still has the menu as foreground. CEF never sees focus loss, so the menu stays open.
5. Esc: key events go to the active macOS app, so the menu never sees Esc. A click on the menu works because mouse events go to the window under the pointer.

The same design was meant for apps where the icon's owner shows its own menu (classic Win32). Steam splits the two across processes, so the arming misses.

### 4.2 Answer to (b)

**No existing option closes the menu on an outside click.**
- `WindowsFloatWhenInactive=none` only lowers the window level. The menu stays open in Windows.
- The Explorer tray settings act after winemac has taken the icon (2026-12-22 report).

It takes a patch. Minimal patches:

| # | Patch | Fixes | Evidence / risk | Confidence |
|---|---|---|---|---|
| T1 | **Arm the whole prefix, not just the owner.** In `macdrv_status_item_mouse_button`, also deliver the "activate on following focus" flag to the other Wine processes of the same prefix. Either (i) post `WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS` to one top-level window of each other process (Wine-side, small), or (ii) a distributed notification keyed like `WineAppWillActivateNotification` (prefix and config dir) that sets the flag on the Cocoa side. The helper's menu then activates its app (`tryToActivateIgnoringOtherApps:YES`). Outside click resigns, `APP_DEACTIVATED` arrives, and the menu closes. Esc then reaches it. | Outside click **and** Esc | `systray.c:337`, `window.c:743-746,784`. Open risk: on macOS 14+ the helper's `[NSApp activate]` is a request. The active app at click time is not a Wine app and is not asked to yield (`cocoa_app.m:2028-2062`), so macOS may decline. Whether a menu-bar click counts as user intent for a different process is unknown. Side effect: any Wine process of the prefix that shows or focuses a window within 2 s of a tray click is activated; low impact. | Medium (the activation request may be refused on macOS 14+; must be run) |
| T2 | **Synthesize deactivation on a click outside.** When a process has the Windows foreground (a key window) but its `NSApp` is not active, install `+[NSEvent addGlobalMonitorForEventsMatchingMask:]` for mouse-down. Global monitors see only events sent to other apps, that is, clicks outside our windows. On such a click, post `APP_DEACTIVATED` to the process's queues and remove the monitor; also remove it when the app becomes active. | Outside click (not Esc) | `cocoa_app.m:2241-2256` (the event to reuse), `window.c:1957-1966` (sets the foreground to the desktop, exactly what Windows does). Global monitors for mouse events need no Accessibility permission (Apple documentation; keyboard events would). Side effect: a game that is the Windows foreground but not macOS-active (the keyboard case) also loses Windows focus on an outside click. That is the Windows behaviour, and some fullscreen games minimize or pause. | Medium-high for the outside click; does nothing for Esc |
| T3 | T1 + T2 | Both, robust to T1 being declined | Union of the above | Medium-high |

Not proposed: activating `explorer.exe` on the click. It is a UI element with no windows, and its activation would not reach the helper. A virtual desktop (2026-12-22 report, option D) also stays not recommended.

## 5. Related: keyboard not reaching a game until it is clicked

- **Hypothesis:** this is the same activation family, but the macOS 14+ cooperative case.
  - The game's first window calls `transformProcessToForeground:YES` and then `tryToActivateIgnoringOtherApps:YES` (`cocoa_app.m:257`, `cocoa_window.m:1753-1759`).
  - On macOS 14+ that asks only Wine apps of the same prefix to yield, then requests activation (`cocoa_app.m:2045-2062`).
  - vuretro, the active app when Play is clicked, is not asked and does not yield. macOS may then leave vuretro active: the game window shows, and keys go to vuretro until a click.
- **K1 (no engine change, ranked first for this symptom):** vuretro yields activation to Wine.
  - **K1a:** just before a launch, vuretro calls `[NSApp yieldActivationToApplicationWithBundleIdentifier:@"org.winehq.wine"]` (macOS 14+ API). This works because every Wine process identifies as `org.winehq.wine` (verified in the embedded plist).
  - **K1b:** once the game's process is known, vuretro calls `yieldActivationToApplication:` or `-[NSRunningApplication activateFromApplication:options:]`, the same API Wine uses between its own apps (`cocoa_app.m:2023-2024`).
  - Effects:
    - Affects only activation, which the user's own click on Play already intends.
    - No prefix change.
    - Steam-launched games: vuretro may not know the pid, so K1a fits better.
    - K1a is a no-op if the game is slower than the yield's validity. How long a yield stays valid is not documented (unknown).
  - Confidence: medium (not run).
  - Whether this counts as "driving another app" under the project's rule is for the TA and the stakeholder. It uses Apple's cooperative-activation API, not UI scripting.
- K1 does not fix the tray menu. In that case the click happens in the menu bar, not in vuretro.

## 6. Facts for (c): a patched engine

- **Licence.** Wine is LGPL-2.1-or-later (`LICENSE`; file headers, for example `cocoa_app.m:1-8`).
  - Shipping a modified `winemac.so` means offering the corresponding source of the modified library, that is, the patch plus the exact base source, to recipients.
  - That is routine for Wine forks (Sikarugir, CrossOver and Gcenx builds all do it).
  - Our patch must not copy code from incompatible sources. The fixes above are small and original.
- **Where the shipped engine comes from.**
  - A prebuilt tarball, `WS12WineSikarugir10.0_3.tar.xz`, from `Sikarugir-App/Engines` release v1.0, SHA-256 pinned (`crates/library/src/adapters/engines.rs:21-28`, THIRD-PARTY-NOTICES.md:323).
  - The Engines repository holds only `README.md`, `EngineList.txt`, `index.html` and a Pages workflow (verified); no build recipe.
  - `Sikarugir-App/wine` `master` tracks upstream.
  - `Sikarugir-App/Sikarugir-foss-sources` holds the wrapper app's sources, not the engine (top-level listing only).
  - Where the 10.0 patch set lives was **not found**.
- **The engine is patched Wine.**
  - esync/msync strings in `ntdll.so` (verified).
  - `winemac.so` shows no Sikarugir-specific selectors or options (strong inference).
- **Ways to get a patched winemac:**
  1. **Replace only `lib/wine/x86_64-unix/winemac.so`** in a copy of the Sikarugir engine, built from wine-10.0 plus the patch.
     - The PE side (`winemac.drv`) is unchanged by D1, T1(i) and T2, but T1(i) touches `systray.c`, which is unix-side too.
     - Requirements:
       - x86_64 build (Rosetta);
       - the same Wine version;
       - the same internal unix interfaces to `win32u.so`/`ntdll.so`. Sikarugir patched those libraries, so a struct mismatch is possible and must be tested.
       - ad-hoc signing.
     - Smallest effort; must be re-done for every engine update.
  2. **Build the whole engine ourselves** (upstream 10.x plus the esync/msync and other patches we need, plus ours). This is a full build pipeline: macOS SDK, clang, the MinGW cross-compiler for the PE side, MoltenVK and friends. It is large; it is the TA's and the stakeholder's call (ADR).
  3. **Upstream.**
     - Submit D1 and T1/T2 to Wine (gitlab.winehq.org merge request; the macOS driver is maintained by CodeWeavers staff per the file headers).
     - Ask Sikarugir to carry them, or wait for a later engine.
     - No control over timing. Upstream may prefer D2-style generic behaviour over a new registry value.
- **Nothing in this section was built or tried.**

## 7. Ranked recommendation (the stakeholder decides; the TA designs)

| Rank | Path | Problem | Needs |
|---|---|---|---|
| 1 | K1a: vuretro yields activation to `org.winehq.wine` at launch | keyboard focus | vuretro code only; a supervised run |
| 2 | D1 + T3 in one small winemac patch, shipped as a replaced `winemac.so` in a vuretro-made copy of the Sikarugir engine (path 6.1), with an upstream merge request in parallel | Dock, tray | TA design and ADR (engine provenance changes); a build environment (PM installs tools); LGPL source offer; tests on real Steam |
| 3 | Document the way out now (2026-12-22 report, section 3: click a menu item; click a Steam window, then elsewhere) | tray | user-guide text only |
| - | D3 (dylib injection), D4 (Steam flags), virtual desktop | - | not recommended |

## 8. Proposed rules (for spec/domain-wine.md; numbers after the highest in use, 52)

- **RULE-WINE-53 (confirmed by reading Wine 10.0 source and the shipped loader; not run):** every Wine process starts without a Dock icon (`LSUIElement=1`, bundle id `org.winehq.wine`). It becomes a regular Dock app the first time it shows a window, and never goes back. A multi-process program such as Steam (`steam.exe`, `steamwebhelper.exe`) gets one Dock icon per process that has shown a window. No registry value or environment variable changes this.
- **RULE-WINE-54 (confirmed in source):** winemac's Mac Driver options can be set per exe under `HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver` (all except `RetinaMode`). winemac reads no environment variables except `WINEPREFIX` and `WINECONFIGDIR`.
- **RULE-WINE-55 (confirmed in source; that Steam's menu is in `steamwebhelper.exe` is inference):** a click on a Wine menu-bar item arms activation, for 2 s, only in the process that owns the tray icon. A pop-up shown by another process becomes the Windows foreground without its macOS app being active. It then gets no focus-loss on an outside click and no keyboard input (Esc). This is the cause of STEAM-TRAY-1, and it replaces RULE-WINE-48's hypothesis.
- **RULE-WINE-56 (confirmed in source):** Windows learns of focus loss on macOS only when a Wine app that was active resigns active (`APP_DEACTIVATED` sets the foreground to the desktop).
- **RULE-WINE-57 (confirmed in source; effect on vuretro is hypothesis):** on macOS 14+, a Wine process asks only other Wine apps of the same `WINEPREFIX` and `WINECONFIGDIR` to yield activation. A non-Wine launcher that does not yield may keep keyboard focus after starting a game. The prefix strings must match exactly, so vuretro should pass one canonical `WINEPREFIX` string to Steam and to games of the same prefix.
- **RULE-WINE-58 (verified by reading the binaries):** the shipped Sikarugir 10.0 engine is a patched Wine (esync/msync in `ntdll.so`), but its `winemac.so` matches upstream 10.0 in options and Objective-C selectors. Upstream winemac source line references therefore apply to it.

## 9. Data files

- Nothing for `pc_games.json` or `game_fixes.json`.
  - Steam is not a game recipe.
  - None of the fixes was run.
  - The Dock and tray behaviour comes from the engine, not from a per-game setting.
- If D1 is built, the Steam prefix setup (not a game fix) would write `HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver\ShowInDock`, which is a proposed name only. That belongs in the Steam setup code and spec, after a run.

## 10. Not verified

- Nothing was built, patched or run. No Steam process was running, so the Dock state, process windows and activation policies were not observed by me.
- That the tray menu is a `steamwebhelper.exe` window is inferred (from the source plus the observed behaviour), not seen in a window list.
- Whether macOS 14+ honours the helper's activation request under T1, and whether K1a's yield reaches a game started a few seconds later, are unknown until run.
- Whether `steam.exe` keeps working well as an accessory app or as the Dock-less process (Cmd-Tab, notifications, the menu bar) is untested.
- The shipped `winemac.so` was compared with upstream by names (selectors, options), not byte by byte.
- One Mac, one engine, one Steam build.
