Role: domain-expert

---
id: DE-STEAM-HELPER-DOCK-ICON-2026-12-23
status: draft
date: 2026-12-23
author-role: domain-expert
sources: >
  The stakeholder's wish 2026-12-23 on the STEAM-TRAY-1 build, relayed by the coordinator: "tôi muốn thoát luôn icon này"
  (the helper's Dock icon that stays after Steam's window is closed; its tooltip says "wine").
  Wine 10.0 source, read only (scratchpad wine-spike/src/wine-10.0): dlls/winemac.drv/cocoa_app.m, cocoa_window.m,
  window.c, macdrv_main.c; dlls/ntdll/unix/loader.c; loader/wine_info.plist.in. The embedded Info.plist of the engine
  copy's bin/wine, read with otool (scratchpad engine-copy/sikarugir-10.0). The r2 patch
  vendor/wine-winemac/patches/winemac-dock-hidetray.patch (eng-steamtray worktree). crates/library/src/adapters/steam/matching.rs
  (read only). Earlier DE reports: 2026-12-23 fix paths, tray icon lifecycle, winemac trial. Spec steam-engine-patch.md
  (D-Q03, D-Q05, Q-06). Nothing was built or run. No Wine, Steam or game process was started or touched; no Steam file,
  log, config or account file was opened.
links:
  - docs/01-business-analysis/spec/steam-engine-patch.md (D-Q03, D-Q05, Q-06)
  - docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md
  - docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md
  - docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-tray-icon-lifecycle.md
  - docs/01-business-analysis/reports/domain-expert/2026-12-23-winemac-trial.md
---

# Steam's helper Dock icon after the window is closed: can it go?

The question: on the STEAM-TRAY-1 build, Steam has one Dock icon, from the main `steamwebhelper.exe`. When the person closes Steam's window, Steam keeps running (D-Q05) and the icon stays until vuretro quits. The stakeholder wants that icon gone. This would reverse D-Q03, which accepted it. The stakeholder decides; this report gives the facts, the options and a recommendation.

Line numbers refer to wine-10.0 unless a file of vuretro is named.

## 1. Why the icon stays, and why a click on it does nothing

- Every Wine process starts as a UIElement app, because the loader's embedded plist has `LSUIElement=1` (`loader/wine_info.plist.in:27-28`). I read the same plist from the engine copy's `bin/wine` with otool.
- The first window it shows calls `transformProcessToForeground:` (`cocoa_app.m:244-322`), which sets the Regular policy (`:254`). Nothing in winemac ever sets it back (RULE-WINE-53).
- When Steam's window is closed, Steam hides it rather than quitting. winemac orders the window out (`cocoa_window.m:1864-1915`), and the process stays Regular, so the icon stays.
- A click on the icon then calls `applicationShouldHandleReopen:` (`cocoa_app.m:2265-2271`). That calls `unminimizeWindowIfNoneVisible` (`:2153-2173`), which only brings back a **minimized** window. A window the program has hidden is not shown, and nothing is sent to Windows.
  - So, from the source, a click on the helper's icon after the window is closed does nothing (Q-06).
  - The stakeholder wrote "click vào thì không có gì hiện ra" (click on it and nothing shows). That fits, but I cannot be sure it was about this icon.
- The icon is therefore both clutter and a dead control. That supports the wish.

## 2. Option (a): the helper drops its Dock icon while it has no window, and gets it back when one shows

### 2.1 Feasibility: yes, locally, with no polling

Each process can see its own windows, so the decision needs nothing from another process.

- **Local state.** `[NSApp windows]` holds every Wine window of the process. The controller already asks "is any window visible?" in `isAnyWineWindowVisible` (`cocoa_app.m:1315-1324`), which counts visible, non-minimized windows with visible content. "Visible content" means a non-empty frame and shape, or a child that has one (`cocoa_window.m:2319-2330`).
  - An off-screen window is never ordered in (comment at `cocoa_window.m:1741-1742`).
  - A zero-size window has an empty shape (`window.c:310`).
  - So hidden CEF windows and windows parked off-screen do not count. This is unlike P-b, where Explorer would have had to poll other processes (RULE-WINE-63).
- **Promotion already exists.** Every path that shows or focuses a window calls `transformProcessToForeground:`:
  - `orderBelow:orAbove:activate:` (`cocoa_window.m:1753`), on every show;
  - `makeFocused:` (`cocoa_window.m:2125`);
  - `setMode:forDisplay:` (`cocoa_app.m:889`).

  The function rebuilds the main menu and the Dock image whenever the policy is not Regular (`:246-321`). A process that was demoted therefore gets its Dock icon and menu back through the stock path on its next window. The r2 patch's one-shot `static BOOL transformedAsAccessory` would have to become state that can be reset.
- **Demotion hooks.** The process would call one coalesced "update Dock presence" check from these places:

| Event | Place |
|---|---|
| Window hidden or destroyed | end of `doOrderOut` (`cocoa_window.m:1864-1915`). Destroying a window goes through `doOrderOut` too (`cocoa_window.m:3367`, `:3477`) |
| Minimized / restored | `windowDidMiniaturize:` (`cocoa_window.m:2997-3008`) / `windowDidDeminiaturize:` (`:2925-2950`) |
| Fullscreen transition ended | `windowDidExitFullScreen:` and `windowDidFailTo{Enter,Exit}FullScreen:` (`:2960-2995`). An order-out during a transition is deferred through `pendingOrderOut` (`:1873-1884`) |
| Window style changed (cycle membership) | `setMacDrvState:` where `excluded_by_cycle` is applied (`cocoa_window.m:1402-1419`) |

- **The check.** Set the Accessory policy when no window "counts" and none is minimized. Schedule it with a delay and cancel any pending call (for example `performSelector:afterDelay:`), so a hide followed by a show leaves no trace.

**Scope.** Apply this only to a per-exe value written for `steamwebhelper.exe` alone, as D1 is.
- **Do not reuse `ShowInDock="auto"`.** The r2 driver parses `ShowInDock` with `IS_OPTION_TRUE` (`macdrv_main.c:40-41`; patch hunk at `:377-383`), so any value whose first letter is not y/t/1 means "never in the Dock". On the r2 driver, "auto" would silently give option (c).
- Use a new value name, for example `DockIconOnlyWithWindows="y"`. The r2 driver and the stock driver both ignore an unknown value, so a downgrade or a rollback falls back to today's behaviour (RULE-WINE-70 pattern).

### 2.2 Risks, one by one

| Risk | What the source says | What a design must do | Status |
|---|---|---|---|
| Steam's toasts and hidden CEF windows | Hidden and zero-size windows do not count (above). A window that is owned, or has `WS_EX_TOOLWINDOW` / `WS_EX_NOACTIVATE` without `WS_EX_APPWINDOW`, is excluded from the window cycle (`window.c:130-134`, applied at `cocoa_window.m:1402-1419`). `WS_EX_NOACTIVATE` also sets `preventsAppActivation` (`window.c:63`, `cocoa_window.m:1198`) | Count only windows that take part in the cycle (`NSWindowCollectionBehaviorParticipatesInCycle`). In this mode, `orderBelow:` must **not** promote for a window that does not count. Otherwise every toast shown while the main window is closed (friend online, download done) makes the icon pop in and out | Filter confirmed in source. **That Steam's toasts carry those styles is a hypothesis**; the trial must check it |
| A minimized window | Getting a minimized Wine window back relies on the Dock: a click on the app icon (`:2265-2271`), or activation (`:2207-2208`) | A minimized window **counts as presence**: stay Regular while any window `isMiniaturized`. Whether an Accessory app's minimized window still gets a Dock tile is not something to rely on (hypothesis) | Rule confirmed in source |
| Flicker | Steam starts with windows of `steam.exe` (already Accessory under D1). In the helper, the sign-in window, the main window and Big Picture are swapped by hiding one and showing another | Promote at once; demote only after a quiet period (about 1-2 s, to be set by the trial). The Dock animates each add and remove, so one toggle per close is what the person should see | Hypothesis until the trial |
| Cmd-Tab | Accessory apps are not in the Cmd-Tab switcher (AppKit documentation). Wine only switches apps by hand when it has captured the displays (`cocoa_app.m:1866-1880`, `:1115-1165`) | Nothing extra: while a window is shown or minimized the helper is Regular, so it is in Cmd-Tab; when closed, it is absent. That is the wish | Documentation, not run |
| Activation and keys when it comes back (K1) | Promotion goes through `transformProcessToForeground:YES` and then `tryToActivateIgnoringOtherApps:` (`cocoa_app.m:2028-2063`). On macOS 14+ this is cooperative: it asks only Wine apps of the same prefix to yield (RULE-WINE-57) | Keep the stock path unchanged. When vuretro's Open Steam brings the window back, vuretro is the active app, which is the **same situation as Steam's first window today**. The stakeholder saw Steam open from Open Steam on this build, but did not report on keys. The trial must type into Steam after a re-open | Mechanism confirmed in source; that keys work after a demote-and-promote cycle is **not run** |
| Demoting while active | Not in Wine. AppKit allows `setActivationPolicy:` at any time (documented). App developers report that a Regular→Accessory switch while active can leave the app active with a bare menu bar | When demoting while `[NSApp isActive]`, hand activation to another app with the existing pattern in `cocoa_app.m:1137-1163` (activate the next visible Regular app, else Finder). No window is visible at that moment, so hiding nothing is lost | Hypothesis (documentation and developer reports) |
| Fullscreen | A window in a macOS fullscreen Space has `NSWindowStyleMaskFullScreen`. Ordering it out closes it through `fakingClose` (`cocoa_window.m:1896-1904`) | Never demote while any window is in fullscreen or in a transition (`enteringFullScreen` / `exitingFullScreen`). Re-check after `windowDidExitFullScreen:`. Steam games are other processes and are not affected; `setMode` (display capture) is not used by the helper | Rule confirmed in source; not run |
| Apple menu and "Quit Wine" | The menu is rebuilt on each promotion (`:267-321`), which is harmless | None | Source |

### 2.3 Size and risk

- **Patch.** About 100-150 lines over `macdrv_main.c` (one value), `macdrv_cocoa.h`, `cocoa_app.m` (the check, the delay, the hand-off, the resettable transform) and `cocoa_window.m` (5-6 call sites).
  - It replaces D1's one-shot static for this mode and leaves `ShowInDock="n"` for `steam.exe` as it is.
  - It needs a rebuild, the ABI checks A1-A3 and A5 again, and a new trial.
- **vuretro.** One more value, written into the Steam prefix only, for `steamwebhelper.exe` (REQ-STEAMPATCH-06 extended). That means a spec change, tests and a small code change.
- **Risk: medium.** It is the only option that changes the activation policy *while the app runs* more than once. The stock path does that change once per process, and it works (trial: the helper became Foreground in 4 of 4 starts).
  - The unknowns are Steam's toast styles, the quiet period, and K1 after re-promotion. All three can be measured in one trial session.
  - If the check is wrong, the worst case is a Dock icon that goes away while a Steam window is still on screen. That window can still be clicked, and Open Steam still works, so nothing is lost for good.

## 3. The alternatives

### (b) vuretro shuts Steam down when its window closes and no Steam game runs

- **How vuretro would know the window closed.** Wine tells no outside process. The Dock type does not change on close (the helper stays Foreground: RULE-WINE-53), so `lsappinfo` cannot tell. The only outside signal is the window list: poll `CGWindowListCopyWindowInfo` and count the on-screen windows whose owner PID is the main helper.
  - This is public API. Window titles need Screen Recording permission since macOS 10.15, but owner PID, bounds, layer and on-screen state do not (documentation; not tried here).
  - That makes it cross-process polling, the same kind P-b was rejected for, done in Rust (FFI to CoreGraphics).
- **False positives.** Steam hides one window before it shows the next (sign-in to main, Big Picture). A grace period is needed, or Steam is shut down in the middle of a sign-in.
- **Costs.**
  - It reverses D-Q05. Every later Open Steam or Play pays a cold start: 15-30 s before Steam had settled in the trial (6-7 processes at 15-30 s, DC1/DC2).
  - Downloads and updates still running in the background stop, and vuretro cannot see them without reading Steam's files, which we do not open.
  - `-shutdown` itself is quick (2-3 s, trial).
- **Size and risk.** Medium code (polling, grace period, game check, `-shutdown`, spec and tests). The UX risk is **high** (lost downloads, a slow next start). Not recommended.

### (c) The helper is always Accessory (`ShowInDock=n` for `steamwebhelper.exe` too)

- **Cost: no patch change.** D1 already reads the value per exe. Only vuretro writes one more value. It can be **trialled today with the existing r2 build** on the G-1 test prefix (a `reg add`, as in step 01-reg of the trial).
- **Can an Accessory app's window come to the front and take keys?** In AppKit, yes. A UIElement app can become active and own the key window: that is how menu-bar utilities show their settings windows (documentation and common practice).
  - In the r2 patch, the Accessory path keeps the activation call, but only on the **first** transform (patch hunk in `transformProcessToForeground:`). Later shows rely on `orderBelow:… activate:` (`cocoa_window.m:1758-1759`) and `makeFocused:YES` (`:2121-2126`), which still call `tryToActivateIgnoringOtherApps:`.
  - **Not run for a Wine window.** `steam.exe` was Accessory in the trial, but its own windows were not checked for keys.
- **Cmd-Tab.** Steam would never be in Cmd-Tab and never in the Dock, even with its window open.
  - Once Steam's window is behind another app, the ways back are vuretro's Open Steam, Mission Control (hypothesis: windows of Accessory apps still show there), or a click on a visible part of the window.
  - While Steam is active, the menu bar has no app menu: the Accessory path builds none.
  - Steam's Dock badges or bounce, if Steam asks for them through Wine, would have nowhere to show.
- **A minimized window.** Wine's way back (a click on the Dock icon) is gone. Whether macOS still gives an Accessory app's minimized window a Dock tile is a hypothesis.
  - If it does not, the window stays lost until Open Steam: Steam's `steam://open/main` restores it, which is knowledge, not tried with a minimized window.
- **Risk.** Low technical risk. A UX regression while Steam is open: no Dock or Cmd-Tab presence at all.

### (d) Keep the icon, but name it "Steam" instead of "wine"

- **Where "wine" comes from.** The embedded plist says `CFBundleName=Wine` (capital W) and `CFBundleExecutable=wine` (`wine_info.plist.in:9-16`; the same in the engine copy's `bin/wine`). The tooltip the stakeholder saw is lowercase "wine". So the Dock is most likely showing the executable's file name, not `CFBundleName`.
  - That is inferred from one observation, so it is a **hypothesis**. Changing `CFBundleName` (which would also need re-signing the binary) would probably not change it.
- **(d1) A loader named "Steam" in vuretro's engine copy. No patch change.**
  - ntdll sets `WINELOADER` to `bin_dir + basename(argv[0])` (`dlls/ntdll/unix/loader.c:462-497`), and child processes are started through that loader (`:566-568`).
  - So if vuretro starts `steam.exe` through `<copy>/bin/Steam` (a hard link to `bin/wine` inside the copy), every process of that tree runs as `Steam`. That includes `steamwebhelper.exe`, and also **the games Steam starts**: their Dock tooltip would say "Steam" too.
  - Costs:
    - vuretro's process matching treats only `wine`, `wine64` and the preloaders as "loader, read again" (`crates/library/src/adapters/steam/matching.rs:52-62`), so it would need the new name;
    - macOS privacy permissions are tied to the binary's path, so a new path may ask again (hypothesis);
    - the engine copy step must make the link.
  - Small, but it touches vuretro code and needs its own trial. That the tooltip changes is a **hypothesis**.
- **(d2) In the same patch, a per-exe value such as `DockName="Steam"`.**
  - After promotion, the process calls the private LaunchServices function `_LSSetApplicationInformationItem(…, _kLSDisplayNameKey, "Steam")`, looked up with `dlsym` so that a missing symbol does nothing.
  - Chromium has used this for years to rename its helper processes. That is from my knowledge of Chromium's source; I did not re-read it here.
  - The same value could replace `bundleName` in the "Hide/Quit Wine" menu items (`cocoa_app.m:271-291`).
  - About 25-40 lines. Risk: it is a private API, so a macOS update may silently stop it working. Each macOS release needs a look.
  - **Hypothesis**: not built, not run.
- **Answer to "can the tooltip be changed cheaply in the same patch":** yes, with (d2), at about 25-40 lines, using a private API. There is no public API in the patch for it.
  - Under option (a) the name shows only while a Steam window is open. Under (c) there is no icon, so the name does not matter.
  - (d) alone does not grant the wish: the icon still stays and still does nothing when clicked.

## 4. Options for the stakeholder

| Option | What the person sees | Effort | Risk | For | Against |
|---|---|---|---|---|---|
| **A. Dock icon only while a Steam window is shown or minimized (option a), reached in two steps (recommended)** | Steam open: one Steam icon, Steam in Cmd-Tab. Window closed: no icon (within about 1-2 s). Open Steam brings both back | Step 1: a trial of (c) on the test prefix with the existing build, no code, about 15 min of the stakeholder's looks. Step 2: patch r3 (about 100-150 lines), rebuild, A1-A5, one more value in vuretro (spec, tests, code), then a trial of about 30-45 min | Medium | Grants the wish and keeps Steam a normal app while open. Local to the process, no polling. The fallback is today's behaviour | A new native change and one more trial. Steam's toast styles and K1 after re-promotion are not yet known |
| B. No Dock icon for Steam at all (option c) | Never a Steam icon, never in Cmd-Tab. Steam comes back only through Open Steam (or Mission Control) | No patch change; one value in vuretro (spec, tests, code); trial about 15 min | Low (technical), medium (UX) | The cheapest; can be tried today | Steam is hard to get back once behind another window; a minimized Steam window may be lost until Open Steam |
| C. Shut Steam down when its window closes (option b) | No icon, because Steam has quit | Medium code (window polling, grace period, game check) | High (UX) | Nothing left running | Reverses D-Q05; 15-30 s cold start on the next Open Steam or Play; background downloads stop; polling from outside |
| D. Keep the icon, name it "Steam" (option d2, or d1) | The icon stays after close and still does nothing, but says "Steam" | About 25-40 lines in the patch (private API) or the loader link in vuretro | Low to medium | Cheap cosmetic gain | Does not grant the wish |
| E. Keep D-Q03 as it is | As today | None | None | No work | The stakeholder has said they do not want it |

**Recommendation: A.**
- Step 1 costs nothing to build. It shows the stakeholder what "no Steam icon" feels like, and it measures the facts option (a) also depends on: an Accessory helper window comes to the front and takes keys after Open Steam (K1), how a minimized window comes back, and Cmd-Tab.
- If, after step 1, the stakeholder is happy with no icon at all, B is enough and step 2 is skipped. That choice is theirs.
- (d2) can ride along in step 2 if the stakeholder wants the icon named "Steam" while the window is open. It is optional; it is not needed to grant the wish.

## 5. What a trial would need

All on the G-1 test prefix (`dev.vuvn.vuretro-steamtest/e1-sikarugir`), never on the stakeholder's running Steam or the app's prefix. It needs the stakeholder's go, then their clicks and looks. Steam must be **signed in** for the window and toast checks, which the earlier trial never was.

- **Step 1 (option c, existing r2 build).**
  1. `reg add` `HKCU\Software\Wine\AppDefaults\steamwebhelper.exe\Mac Driver` `ShowInDock=n` (with `steam.exe`'s two values as before).
  2. Start Steam. `lsappinfo`: no Steam process is Foreground. The stakeholder: no Steam icon.
  3. Click into Steam's search field and type: do the keys arrive? (K1)
  4. Switch to another app, then use vuretro's Open Steam, or the `steam://open/main` hand-off if not on the app build: does the window come to the front and take keys?
  5. Minimize Steam: is there a Dock tile? How does it come back?
  6. Cmd-Tab: Steam should be absent.
  7. Remove the value afterwards, as in the clean-up of the earlier trial.
- **Step 2 (option a, r3 build).**
  - Build checks A1-A3 and A5 as for r2.
  - With the trace lines the patch should add (each decision: number of windows counted, minimized, fullscreen, result):
    1. Window open: one Foreground.
    2. Window closed: the helper becomes UIElement within the quiet period, and the stakeholder sees the icon go.
    3. Open Steam: the icon comes back, the window comes to the front, and typing works.
    4. Minimize: the icon stays; a click on it restores the window.
    5. Cmd-Tab: present while open, absent after close.
    6. A toast while the window is closed (a finished download, or a friend coming online, if either can be arranged): no Dock flash. If none can be arranged, record that as not verified.
    7. The Steam window in macOS fullscreen, then close it: no stuck Space.
    8. A game started with the window closed: only the game's icon.
  - 5 starts for the counts, as in criterion 3.
  - A run on the stock engine with the value present: the value is inert (two icons, as in run R).
- **Optional, to learn Steam's window styles before writing the filter:**
  - a read-only window listing per PID (`CGWindowListCopyWindowInfo`: layer, bounds, on-screen; no titles, so no Screen Recording permission) taken while a toast shows;
  - or the patch's own trace of `excluded_by_cycle` / `prevents_app_activation` for each window it orders in.

## 6. Rules proposed (IDs follow RULE-WINE-71)

`spec/domain-wine.md` does not exist yet (RULE-WINE-RENUM-1), so the rules are recorded here for the BA.

- **RULE-WINE-72 (confirmed in source; not run):** in wine-10.0, a click on the Dock icon of a Wine process that has no visible window only restores a **minimized** window (`cocoa_app.m:2265-2271` → `:2153-2173`). A window the program hid is not shown, and Windows is not told. So Steam's helper icon does nothing when clicked after Steam's window is closed. This answers Q-06 from source. The stakeholder's "nothing shows" fits, but it is not certain it referred to this icon.
- **RULE-WINE-73 (confirmed in source):** a hidden Wine window is ordered out (`cocoa_window.m:1864-1915`), and an off-screen or zero-size window never counts as visible content (`cocoa_window.m:1741-1742, 2319-2330`; `window.c:310`). So a process can decide from its own `[NSApp windows]` whether it has a visible or minimized window, with no cross-process lookup.
- **RULE-WINE-74 (confirmed in source):** every Wine path that shows or focuses a window calls `transformProcessToForeground:` (`cocoa_window.m:1753, 2125`; `cocoa_app.m:889`), and that function rebuilds the main menu and Dock image whenever the policy is not Regular (`cocoa_app.m:246-321`). A process demoted to Accessory therefore regains its Dock icon on its next window through the stock path.
- **RULE-WINE-75 (confirmed in source; Steam's side is hypothesis):** Wine takes a window out of the window cycle and Exposé when it is owned, or has `WS_EX_TOOLWINDOW` / `WS_EX_NOACTIVATE` without `WS_EX_APPWINDOW` (`window.c:130-134` → `cocoa_window.m:1402-1419`). `WS_EX_NOACTIVATE` also stops it from activating the app (`window.c:63`). This is the filter for "windows that earn a Dock icon". That Steam's toasts carry these styles is not checked.
- **RULE-WINE-76 (confirmed in source and in the r2 patch):** the r2 `ShowInDock` value is parsed with `IS_OPTION_TRUE` (first letter y/t/1, `macdrv_main.c:40-41`). Every other value, "auto" included, means "no Dock icon". A new Dock mode must use a new value name so that older drivers ignore it.
- **RULE-WINE-77 (confirmed in source; effect on the Dock name is hypothesis):** ntdll sets `WINELOADER` to the loader's directory plus `basename(argv[0])` (`dlls/ntdll/unix/loader.c:462-497`), and starts child processes through it (`:566-568`). A loader started under another file name passes that name to its whole process tree, including games started by Steam.
- **RULE-WINE-78 (observation plus source; mechanism is hypothesis):** the Dock tooltip of a Wine app reads "wine" (lowercase; seen by the stakeholder on the STEAM-TRAY-1 build), while the embedded plist's `CFBundleName` is "Wine" (`loader/wine_info.plist.in:15-16`; otool on the engine copy). The name most likely comes from the executable's file name, so changing `CFBundleName` would most likely not rename it.
- **RULE-WINE-79 (documentation; not tried with Wine):** an Accessory (UIElement) app has no Dock icon, is not in Cmd-Tab and shows no menu of its own (Wine's Accessory path builds none). It can still become active and own the key window. On macOS 14+ that activation is cooperative (RULE-WINE-57).
- **RULE-WINE-80 (observation, relayed):** closing Steam's window on Wine hides it and leaves Steam, its helper and the helper's Dock icon running until vuretro quits. Seen by the stakeholder on the STEAM-TRAY-1 build (2026-12-23); one Mac.

## 7. Data files

No entry for `pc_games.json` or `game_fixes.json`: this concerns the Steam client's Dock presence, not a game recipe or a game fix.

## 8. Not verified

- Nothing in this report was built or run. Every option is unproven on a real machine.
- What I relied on:
  - for the source: wine-10.0, which the Sikarugir 10.0 `winemac.so` follows in these code paths (RULE-WINE-58 corrected concerns only the Metal export table);
  - for "seen": the stakeholder's reports (one Dock icon; it stays after close; tooltip "wine") and the earlier trial's `lsappinfo` results.
- Not known:
  - Steam's toast and popup window styles;
  - whether an Accessory Wine window takes keys after Open Steam;
  - whether an Accessory app's minimized window keeps a Dock tile;
  - what flicker the quiet period leaves;
  - whether the private LaunchServices name call works on macOS 27.
- The stakeholder's Steam was running during this study and was not touched.

## 9. Update: step 1 (option B) trial, no-click part, 2026-12-23 20:37-20:40

This step was run on the stakeholder's choice "theo khuyến nghị, thử không có icon Steam trước", relayed by the coordinator.

### Setup as run

- **Before starting**, `ps` showed none of these: `steam.exe`, `steamwebhelper.exe`, `wineserver`, the vuretro app. The only other process was another agent's `cargo clippy`. So the stakeholder's own Steam was already gone, and nothing had to wait or be stopped.
  - An older orphan, `winedevice.exe` pid 5821 (parent 1, about 17 min old), was there before this step. Like the earlier orphans (RULE-WINE-67), it was left alone.
- **Prefix**: the G-1 test prefix only (`dev.vuvn.vuretro-steamtest/e1-sikarugir`).
- **Engine**: the r2 copy, in `wine-spike/engine-copy`.
- **Environment**: the app's, from the trial's `env.sh`, with `WINEDEBUG=-all`. No osascript, no clicks.
- **Values**, written with the stock engine's `reg add` and read back at 20:37:53-20:38:01, then `wineserver -w`:
  - `AppDefaults\steam.exe\Mac Driver`: `ShowInDock=n`, `ShowTrayIcon=n`;
  - `AppDefaults\steamwebhelper.exe\Mac Driver`: `ShowInDock=n`.
- **Start**: `ENGINE=copy 10-start.sh B1` at 20:38:08 (Open Steam, no flags). Launcher pid 16504.

### What was seen (agent side)

- **lsappinfo, 45 s after the start: no Steam process is Foreground.**

| PID | Process | App type |
|---|---|---|
| 16504 | `steam.exe` | UIElement |
| 16771 | main `steamwebhelper.exe` | **UIElement** (it was Foreground in every r2 run without this value) |
| 16633 | `explorer.exe` | BackgroundOnly |
| 16899, 16906, 17072, 17369 | helper utility and renderer processes | BackgroundOnly |

- **Screen** (one capture at 20:39:13, deleted after it was described because it showed other apps):
  - Steam's window is up, showing a store page, and Steam is signed in on the test prefix. I recorded no account detail.
  - **No Steam icon in the Dock. No Steam item in the menu bar.**
  - The window came up **behind** the app that was active, and was not brought to the front. Under option B, a Steam started in the background stays behind the active app. Whether vuretro's Open Steam brings it to the front is a step-1 check below.
- **Crash reports** newer than the start: none.
- This supports RULE-WINE-79 (Accessory = no Dock icon) for a Wine window **on screen**: confirmed by run (lsappinfo plus capture), one start.

### Left running for the stakeholder

The Wine processes listed above, plus `wineserver` 16513 of the copy engine and the usual services, all on the G-1 test prefix. The trial log is `wine-spike/trial/logs/trial.log`, tag B1.

**Checks for the stakeholder** (each needs their click and look; results to be added here):
1. Is there any Steam icon in the Dock, or any Steam item in the menu bar?
2. Click on Steam's window: does it come to the front? Click into Steam's search field and type: do the letters appear? (K1)
3. Press Cmd-Tab: is Steam in the list? (Expected: no.)
4. Minimize Steam's window (the "_" button in Steam's title bar):
   - Does a window tile appear on the right of the Dock?
   - If it does, does a click on it bring the window back?
   - If it does not, is the window lost until the team runs the hand-off below?
5. Close Steam's window (the "X" in Steam's title bar), then ask the team to reopen it. The team runs the hand-off as Open Steam does, which hands the request to the running Steam (REQ-STEAM-14):

   ```sh
   ENGINE=copy /private/tmp/claude-501/s/037950122213/scratchpad/wine-spike/trial/10-start.sh B1h
   ```

   Then check: does the window come back? Does it come to the front, and does it take typing without a click? Is there still no Dock icon?

**Stop for the team afterwards.** `-shutdown`, the 35 s check and `wineserver -k` for the G-1 prefix only:

```sh
ENGINE=copy /private/tmp/claude-501/s/037950122213/scratchpad/wine-spike/trial/90-stop.sh B1
```

Then remove the three values with the stock engine's `reg delete`, as in the clean-up of the earlier trial: `steam.exe` `ShowInDock` and `ShowTrayIcon`, and `steamwebhelper.exe` `ShowInDock`.

### Not verified yet

- Everything that needs a click: keys, Cmd-Tab, minimize and restore, reopen after close.
- How vuretro's own Open Steam behaves. The test prefix uses the scripts' hand-off, not the app.
- One start only. One Mac.

### Stakeholder results so far, and the reopen (hand-off) at 20:46

- **Check 1 passes (seen by the stakeholder):** "ok, không có icon Steam trong Dock và thanh menu" (no Steam icon in the Dock or the menu bar).
- **Check 2 passes (seen by the stakeholder):** "ok, cửa sổ Steam lên trước và gõ được". A click on the window brings it to the front, and it takes typing. So an Accessory Wine window takes keys once the person clicks it: RULE-WINE-79 is **confirmed by run** for that case.
- **The stakeholder then closed Steam's window** ("vì tôi đã tắt steam…"). `ps` at 20:46 showed `steam.exe` 16504 and the main helper 16771 still alive, so it was the window "X", not a Steam quit.
- **Hand-off (check 5).** The team ran `ENGINE=copy 10-start.sh B1h` at 20:46:57 (launcher 54183, which handed the request over and exited).
  - lsappinfo at 10 s: no wine app is Foreground. `steam.exe` and the main helper are UIElement; the other processes are BackgroundOnly.
  - Capture at 20:47:18, deleted afterwards because it showed personal data of another app: **Steam's window is back, but behind the active app**. It was not brought to the front. There is still no Dock icon and no menu-bar item.
  - **Observation (agent capture, one run):** a reopen started from the background brings the window back without activating it. This is the same as the first start in B1.
  - Whether vuretro's own Open Steam does better is unknown, because vuretro is then the active app (RULE-WINE-57). Under option B, the person may need one click on the window after Open Steam before typing. The stakeholder still has to confirm this.
- **Still open, for the stakeholder:** Cmd-Tab (check 3); minimize and restore (check 4); and whether, after the reopen, typing works without a click.

### Final: stakeholder results, choice, stop and clean-up (2026-12-23 20:49)

| Check | Result | Source |
|---|---|---|
| 1. No Steam icon in the Dock or the menu bar | **pass** | the stakeholder: "ok, không có icon Steam trong Dock và thanh menu"; lsappinfo shows no Foreground Wine app at each look |
| 2. Window comes to the front on a click and takes typing | **pass** | the stakeholder: "ok, cửa sổ Steam lên trước và gõ được" |
| 3. Cmd-Tab | Steam is **not** in the list (as expected for Accessory) | the stakeholder: "cmd+tab không thấy steam" |
| 4. Minimize "_" | works | the stakeholder: "chấm nút - thì hoạt động thu nhỏ lại dúng" |
| 4. Restore from the Dock tile | **unanswered** (not verified) | none |
| 5. Reopen after "X" (hand-off `B1h`) | the window comes back **behind** the active app, not activated; still no Dock icon. Typing without a click was not tested | agent capture 20:47:18, one run |

- **Choice.** After these results, the stakeholder chose **option A** ("theo khuyến nghị", relayed by the coordinator): the Dock icon shows only while a Steam window is shown or minimized. Step 2 of section 5 is now the path.
  - Option B is not taken, but its results carry over. Under Accessory, a click on the window gives keys. A reopen from the background does not bring the window to the front: that is K1, which option A's trial must look at again with vuretro's Open Steam.
- **Stop.** `ENGINE=copy 90-stop.sh B1` at 20:49:25: `steam.exe` was gone after **3 s** (the pass mark is 35 s or less), then `wineserver -k`.
- **Clean-up.**
  - The three values and the two `Mac Driver` keys were removed with the stock engine's `reg delete`. `user.reg` of the test prefix has no `ShowInDock`/`ShowTrayIcon` line (grep count 0).
  - Wine processes of this trial: **0**.
  - The pre-existing orphan `winedevice.exe` 5821 (parent 1) is still there. It was not started by this trial and was left alone.
- **Crash reports** during the B runs: none.
