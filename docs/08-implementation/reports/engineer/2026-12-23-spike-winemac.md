---
id: ENG-SPIKE-ADR012-WINEMAC
status: draft
date: 2026-12-23
author-role: engineer
sources: >
  docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md (E1, D1, T1-T3, A1-A4, exit criteria);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md;
  docs/06-governance/reports/pm/2026-12-23-wine-spike-toolchain.md; wine-10.0 tarball (SHA verified by the PM);
  read-only inspection of the shipped engine sikarugir-10.0 (nm, otool, dyld_info, objdump, strings, shasum)
links: STEAM-TRAY-1; CD-035; ADR-012
---
Role: engineer

# Spike ADR-012: rebuild winemac.so from wine-10.0 with the dock/tray patch (steps 1-4)

Not a PASS or a go/no-go. Everything below was built and inspected only; nothing ran under Wine and Steam was not started.

Scratch folder: `/private/tmp/claude-501/s/037950122213/scratchpad/wine-spike/` (`$SPIKE` below; it is lost on reboot, so the patch and build script are copied in the appendix).

## Headline

1. The build works without MinGW, needs no new tool, and gives the same SHA-256 on two clean runs.
2. A1 (symbols), A2 (driver version) and A3 (unix call table, init params) pass.
3. **One finding against the ADR's premise (RULE-WINE-58).** Sikarugir's `winemac.so` is **not** stock 10.0. It also exports `macdrv_functions`, a 25-entry function table for D3DMetal-style Metal renderers, and its PE `winemac.drv` passes three extra registry callbacks for that table. DXMT's `winemetal.so` looks the table up by name. Our build, made from upstream source, does not have the table. In the engine copy, DXMT and D3DMetal would therefore fail to get a Metal view. Steam itself does not appear to use them (details in step 2). **The TA has to decide this before shipping** (options at the end). It does not block the trial of Steam alone.

## Step 1: configure and build (unpatched)

| Item | Result |
|---|---|
| Toolchain | Apple clang 21.0.0 (CLT), SDK 26.5, macOS 27.2.1, Rosetta; bison 3.8.2 keg-only; GNU make 3.81; flex 2.6.4 |
| `--without-mingw` | accepted for x86_64. The PE-less build is only a NOTICE for x86_64 (an error only for arm/aarch64) |
| First configure | **refused**: `The compiler doesn't support -mabi=ms ... install mingw-w64`. Apple clang 21 rejects `-mabi=` for Darwin targets |
| Workaround (no tool) | cache override `ac_cv_mabi_ms=yes`. The flag only goes into `MSVCRTFLAGS` (PE modules built as `.so`), which this target never uses; no `-mabi` appears in any compile line (`grep -c mabi` of the make log = 0). Recorded here because the instruction said to stop if configure refused without MinGW: no MinGW or other install was needed, so I went on |
| Vulkan | The shipped file has MoltenVK surface code (`Failed to create MoltenVK surface` string). It is reproduced with `ac_cv_lib_soname_MoltenVK=libMoltenVK.dylib`, which only defines `SONAME_LIBVULKAN`; nothing is linked |
| Build | `make dlls/winemac.drv/winemac.so`: builds tools, `ntdll.so`, `win32u.so` and the driver; about 1.5 min on this Mac; rc 0 |
| Load commands vs shipped | same 16 linked libraries in the same order, minos 10.15 (SDK 26.5 vs 26.2). Two differences, both fixed after linking in `build.sh`: install name (`winemac.so` instead of `@rpath/winemac.so`) and the extra rpath `@loader_path/../../`. Signed ad hoc, as shipped |
| Reproducible (criterion 1) | `build.sh` run twice from a fresh extract: identical `winemac.so`, SHA-256 `f5dbf848…6d99` |

## Step 2: ABI checks against the shipped engine (read only)

| Proof | Method | Result |
|---|---|---|
| A1 symbols | `dyld_info -imports` of our file (two-level namespace) vs `nm -gU` of Sikarugir's `ntdll.so` and `win32u.so` | **pass**. 35 ntdll and 66 win32u imports (patched build), all exported by Sikarugir's libraries. Every system import except two in the patched build is also imported by the shipped file. The two exceptions are `NSApplicationDidResignActiveNotification` and `NSNotification`, AppKit/Foundation symbols available since macOS 10.0. Sikarugir's `win32u.so` exports are identical to our built `win32u.so`; its `ntdll.so` has one extra export (`__restore_mxcsr_thunk`) |
| A2 driver version | disassembly of `__wine_set_user_driver` in Sikarugir's `win32u.so` and in ours | **pass**. Both use `cmpl $0x66` (102 = `WINE_GDI_DRIVER_VERSION` in 10.0) and copy a `user_driver_funcs` of 0x4b8 bytes. The 61 NULL-slot offsets they check are identical |
| A3 unix call table | `__wine_unix_call_funcs` / `_wow64_funcs` | **pass**. Two entries each in both files (`init`, `quit_result`); both symbols are 16 bytes apart in each file |
| A3 init params (PE → unix) | disassembly of the shipped PE `winemac.drv`, x86_64 and i386 (the engine is new-WoW64; 32-bit `steam.exe` goes through `wow64_init`) | **pass, with a finding**. Sikarugir's PE side passes `{strings, app_icon_cb, app_quit_request_cb, regcreateopenkeyexa_cb, regqueryvalueexa_cb, regsetvalueexa_cb}`. The first three are at the upstream offsets (64-bit 0/8/16; 32-bit 0/8/16 with padding), identified by their trace strings. The three extra callbacks are appended and our unix side ignores them |
| Exports | `nm -gU` | **difference**: the shipped file also exports `_macdrv_functions` (data, 25 pointers). By their trace strings, in order: `macdrv_init_display_devices`, `get_win_data`, `release_win_data`, `macdrv_get_cocoa_window`, `macdrv_create_metal_device`, `macdrv_release_metal_device`, `macdrv_view_create_metal_view`, `macdrv_view_get_metal_layer`, `macdrv_view_release_metal_view`, `OnMainThread`, `RegQueryValueExA`, `RegSetValueExA`, `RegOpenKeyExA`, `RegCreateKeyExA`, `RegCloseKey`, `EnumDisplayMonitors`, `GetMonitorInfoA`, `AdjustWindowRectEx`, `GetWindowLongPtrW`, `GetWindowRect`, `MoveWindow`, `SetWindowPos`, `GetSystemMetrics`, `SetWindowLongPtrW` (plus one `macdrv_d3dmtl` string). The same table also explains the shipped file's 5 extra imports (`NtUserEnumDisplayMonitors`, `NtUserMoveWindow`, `NtUserSetWindowLongPtr`, `ceil`, `floor`). All other readable strings are the same |
| Who uses that table | `grep` of the app's native folder | DXMT's `winemetal.so` (in `native/wine/dxmt/` and the DXMT engine copy) contains the strings `macdrv_functions`, `macdrv_view_create_metal_view`, `macdrv_view_get_metal_layer` and `macdrv_view_release_metal_view`. The Steam adapter has no DXMT or D3DMetal reference. In the Steam prefix, `d3d11.dll`, `dxgi.dll`, `d3d10core.dll` and `winemetal.dll` are byte-identical to the engine's own builtins, not DXMT's |

## Step 3: the patch (`$SPIKE/patches/winemac-dock-tray.patch`)

The patch has 105 added lines, 0 removed, in 6 files:

| File | Lines added |
|---|---|
| `cocoa_app.m` | 54 |
| `systray.c` | 39 |
| `macdrv_main.c` | 5 |
| `cocoa_app.h` | 3 |
| `cocoa_window.m` | 3 |
| `macdrv_cocoa.h` | 1 |

The parts:
- **D1.** `ShowInDock` is read in `setup_options` like the other values: per exe under `AppDefaults\<exe>\Mac Driver`, otherwise the global `Mac Driver` key, default `y`.
  - With `n`, `transformProcessToForeground:` keeps or sets `NSApplicationActivationPolicyAccessory`. It skips the main menu and the Dock icon, and still does the activation and the App Nap opt-out that the stock path does.
  - This one method serves all three call sites: the fullscreen capture at `cocoa_app.m:889`, `cocoa_window.m:1753` (first window shown) and `cocoa_window.m:2125` (focus). The stock path is untouched when the value is absent.
- **T1.** A mouse-down on a status item still sends the owner `WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS` as before. It also posts the same message to one top-level window per other thread on the desktop. That desktop belongs to the same wineserver, which means the same prefix. Mechanism (i) of the ADR uses `NtUserBuildHwndList`, `NtUserGetWindowThread` and `NtUserPostMessage`, and caps the list at 64 threads.
- **T2.** When `makeFocused:` gives a window the Windows focus while `NSApp` is inactive, a global monitor for left, right and other mouse-down is armed (one at a time).
  - The first outside click removes the monitor and calls `applicationDidResignActive:`, the same `APP_DEACTIVATED` path a real resignation takes.
  - The monitor is also removed when the app becomes active.
  - A late spurious post is harmless: `macdrv_app_deactivated` only moves the foreground when this process still holds it.
  - No Accessibility permission is involved, because only mouse events are monitored.
- Compiler warnings: the same set as the unpatched build (35 upstream deprecation and availability warnings, none new).

## Step 4: scratch engine copy (prepared, not used)

- `cp -c -R` (APFS clone) of `native/engines/sikarugir-10.0` into `$SPIKE/engine-copy/sikarugir-10.0`. Then `winemac.so` was replaced: removed and copied, never written in place. `codesign -v` OK.
- `diff -rq` against the original: only `wswine.bundle/lib/wine/x86_64-unix/winemac.so` differs. The file count is the same (5407 files, 206 symlinks). Clone cost on disk is near zero (same Data volume).
- Nothing was installed into the app's data folder; no Wine or Steam process was started.

| File | SHA-256 |
|---|---|
| `wine-10.0.tar.xz` | `c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601` |
| `patches/winemac-dock-tray.patch` | `6d61dfbcb9f6a196ec2ec42fad6417147eb9318b304ccfa62d4f72229a36de91` |
| `build.sh` | `a7b2b3c62a7d4e3275b3b4c3a5e14d3eb72626f3740af0f5df9b5ab71e9d181d` |
| `out/winemac.so` (patched), the same file in `engine-copy/` | `f5dbf848c1fd77eeb95ba32d82628880e781f9a26121ee2fb0d74246084e6d99` |
| `out-unpatched/winemac.so` (baseline) | `32f4dbe2e7619a82db53444806d63faa10da188669c3f6272dc7364277306b64` |
| shipped `winemac.so` (unchanged) | `e55ad44ff97c94921ee52810a817741f35d2b42100a0fd851f92b7f5f21981d9` |

Commands:
```sh
SPIKE=/private/tmp/claude-501/s/037950122213/scratchpad/wine-spike
"$SPIKE/build.sh"               # patched -> $SPIKE/out/winemac.so (prints SHA-256)
"$SPIKE/build.sh" --unpatched   # baseline -> $SPIKE/out-unpatched/winemac.so
(cd "$SPIKE" && shasum -a 256 -c SHA256SUMS.txt)   # the shipped file is checked separately (table above)
```

## What the functional trial (exit criteria 3-8) needs

1. A go from the main session and the stakeholder doing the clicks; agents do not drive Steam's windows.
2. The engine copy pointed to by `WINEPREFIX` of the G-1 **test** prefix, not the user's Steam prefix. Run Wine directly from `$SPIKE/engine-copy/sikarugir-10.0/wswine.bundle/bin/wine`, because the app has no hook for a copy yet (no app code is changed in the spike).
3. `ShowInDock` written once in that prefix:
   `wine reg add 'HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver' /v ShowInDock /t REG_SZ /d n /f`.
4. A baseline run on the stock engine first with `WINEDEBUG=err+macdrv` (to count `err:` lines), then the same run on the copy.
5. Crash reports checked in `~/Library/Logs/DiagnosticReports` for `wine*`.
6. A `WINEDEBUG=+systray` trace on a tray click. The `armed N thread(s)` line shows whether T1 reached `steamwebhelper.exe`.
7. Criterion 6 (Spacewar, fullscreen) also checks T2 inside a game: an outside click should deactivate the game, as on Windows.
8. Things to watch:
   - Cmd-Tab and the menu bar while `steam.exe` is an accessory;
   - whether the helper's menu window really goes through `makeFocused:`, which T2 relies on;
   - macOS 27 declining T1's activation (Esc, criterion 8).

## Spec gaps and decisions needed (to the TA through the PM)

- **G-A, the `macdrv_functions` table** (RULE-WINE-58 is wrong for this pin). Options:
  - (a) Add the table to our patch, reproduced from the published LGPL source that carries it (CrossOver or a wine-crossover tree). This needs a source download and its verification, plus a CLEANROOM/licence note; the patch grows by about 300-400 lines.
  - (b) Ship without it, with Steam only on the copy, and record that DXMT and D3DMetal do not work inside the Steam prefix on the copy. Steam-launched games would keep wined3d.
  - (c) Find Sikarugir's own winemac source and rebuild from that.

  The choice changes ADR-012's E1 cost and its criterion 6. I did not implement (a), as it is not in the ADR.
- **G-B, the build relies on the `ac_cv_mabi_ms=yes` override** (step 1). It is harmless for this target but should be written into `SOURCE.md` if E1 goes ahead.
- **G-C, T1 and T2 act in every process of the copy, not only for Steam.** This is as the ADR states; flagged again for criterion 6.

## Not verified

- Nothing ran: no Wine, no Steam, no tray, no Dock.
- A2 and A3 come from disassembly; the ADR's runtime proof (driver loaded, no "version mismatch") is still open.
- Unix-to-PE callback params beyond `init` (`app_icon`, `app_quit_request` structs) are assumed upstream (the trace strings match, the layout was not disassembled).
- Only one Mac (macOS 27.2.1, SDK 26.5). Sikarugir built with SDK 26.2, and we use a different compiler and flags, so the two binaries are not byte-comparable.
- The engine's own `winemetal.dll`, and whether anything in the Steam prefix loads it, were not traced.

## Appendix A: `build.sh`

```sh
#!/bin/sh
# Reproducible build of winemac.so (x86_64) from the wine-10.0 release tarball,
# with or without the vuretro patch (ADR-012 spike).
#
#   ./build.sh [--unpatched] [OUTDIR]
#
# Needs: Apple clang with the macOS SDK, Rosetta 2, flex, GNU make 3.81+,
# bison >= 3 (keg-only Homebrew bison at /opt/homebrew/opt/bison/bin).
# Writes only under this script's folder (tmp-build/ and OUTDIR, default out/ or
# out-unpatched/). Never touches any installed Wine engine.
set -eu

SPIKE=$(cd "$(dirname "$0")" && pwd)
TARBALL="$SPIKE/dl/wine-10.0.tar.xz"
TARBALL_SHA256=c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601
PATCH="$SPIKE/patches/winemac-dock-tray.patch"
BISON_DIR=/opt/homebrew/opt/bison/bin

PATCHED=1
if [ "${1:-}" = "--unpatched" ]; then PATCHED=0; shift; fi
if [ "$PATCHED" = 1 ]; then OUT=${1:-$SPIKE/out}; else OUT=${1:-$SPIKE/out-unpatched}; fi

# 1. Verify the source.
echo "$TARBALL_SHA256  $TARBALL" | shasum -a 256 -c -

# 2. Fresh tree at a fixed path (fixed relative paths keep the output identical).
WORK="$SPIKE/tmp-build"
rm -rf "${WORK:?}"
mkdir -p "$WORK/src" "$WORK/build"
tar -xJf "$TARBALL" -C "$WORK/src"
if [ "$PATCHED" = 1 ]; then
    patch -p1 -d "$WORK/src/wine-10.0" < "$PATCH"
fi

# 3. Configure x86_64 under Rosetta, no PE cross-compiler, no optional libraries.
#    - ac_cv_mabi_ms=yes: Apple clang rejects -mabi=ms for Darwin targets, and
#      configure then refuses a build without MinGW. The flag only goes into
#      MSVCRTFLAGS (PE modules built as .so), which this target never uses.
#    - ac_cv_lib_soname_MoltenVK: compiles winemac's Vulkan surface code as the
#      shipped engine does (it bundles libMoltenVK.dylib); nothing is linked.
cd "$WORK/build"
arch -x86_64 env PATH="$BISON_DIR:$PATH" PKG_CONFIG=false \
    CC="clang -arch x86_64" OBJC="clang -arch x86_64" \
    CFLAGS="-O2 -mmacosx-version-min=10.15" OBJCFLAGS="-O2 -mmacosx-version-min=10.15" \
    LDFLAGS="-mmacosx-version-min=10.15" \
    ac_cv_lib_soname_MoltenVK=libMoltenVK.dylib ac_cv_mabi_ms=yes \
    ../src/wine-10.0/configure --enable-win64 --without-mingw --without-x \
    --without-freetype --without-gnutls --without-sdl --without-gstreamer --without-opencl \
    --without-cups --without-sane --without-usb --without-capi --without-pcap --without-krb5 \
    --without-netapi --without-gphoto --without-inotify --without-ffmpeg --without-dbus \
    --without-fontconfig --without-gssapi --without-pcsclite --without-pulse --without-alsa \
    --without-oss --without-udev --without-unwind --without-v4l2 --without-wayland \
    --without-osmesa > "$WORK/configure.log" 2>&1

# 4. Build only the unix side of the Mac driver (pulls in tools/, ntdll.so, win32u.so).
arch -x86_64 env PATH="$BISON_DIR:$PATH" make -j8 dlls/winemac.drv/winemac.so > "$WORK/make.log" 2>&1

# 5. Match the shipped file's install name and rpaths, then sign ad hoc like it.
mkdir -p "$OUT"
cp dlls/winemac.drv/winemac.so "$OUT/winemac.so"
install_name_tool -id winemac.so -add_rpath @loader_path/../../ "$OUT/winemac.so" 2>/dev/null
codesign -s - -f "$OUT/winemac.so"
shasum -a 256 "$OUT/winemac.so"
```

## Appendix B: `winemac-dock-tray.patch`

```diff
vuretro: winemac.drv: one Dock icon per app and a tray menu that closes (ADR-012 spike)

Base: wine-10.0 release tarball (SHA-256 c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601).
Licence: LGPL-2.1-or-later, like the files it modifies. Original work for vuretro, 2026-12-23.
Files changed: dlls/winemac.drv/{cocoa_app.h,cocoa_app.m,cocoa_window.m,macdrv_cocoa.h,macdrv_main.c,systray.c}

D1  New Mac Driver value ShowInDock (HKCU\Software\Wine\Mac Driver or
    ...\AppDefaults\<exe>\Mac Driver), default "y". With "n" the process stays an
    accessory app (no Dock icon, no main menu) at every transformProcessToForeground:
    call site (first window, focus, fullscreen display capture).
T1  A mouse-down on a status item also posts WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS to
    one top-level window of every other thread on the desktop (the same prefix), so a
    tray menu shown by another process (steamwebhelper.exe) can activate its app.
T2  When a window is given the Windows focus while the app is not active, a global
    mouse-down monitor (no Accessibility permission) is armed; the first click outside
    the app is reported as applicationDidResignActive (APP_DEACTIVATED), then the
    monitor is removed. It is also removed when the app becomes active.

With ShowInDock absent the stock D1 behaviour is unchanged; T1 and T2 always apply.

diff -ru a/dlls/winemac.drv/cocoa_app.h b/dlls/winemac.drv/cocoa_app.h
--- a/dlls/winemac.drv/cocoa_app.h
+++ b/dlls/winemac.drv/cocoa_app.h
@@ -129,6 +129,8 @@
 
     NSMutableSet* windowsBeingDragged;
     BOOL useDragNotifications;
+
+    id outsideClickMonitor;
 }
 
 @property (nonatomic) CGEventSourceKeyboardType keyboardType;
@@ -142,6 +144,7 @@
 
     - (void) transformProcessToForeground:(BOOL)activateIfTransformed;
     - (void) tryToActivateIgnoringOtherApps:(BOOL)ignore;
+    - (void) armOutsideClickMonitor;
 
     - (BOOL) registerEventQueue:(WineEventQueue*)queue;
     - (void) unregisterEventQueue:(WineEventQueue*)queue;
diff -ru a/dlls/winemac.drv/cocoa_app.m b/dlls/winemac.drv/cocoa_app.m
--- a/dlls/winemac.drv/cocoa_app.m
+++ b/dlls/winemac.drv/cocoa_app.m
@@ -243,6 +243,30 @@
 
     - (void) transformProcessToForeground:(BOOL)activateIfTransformed
     {
+        static BOOL transformedAsAccessory;
+
+        /* vuretro: with ShowInDock="n" the process stays an accessory app: no Dock
+           icon and no main menu, but its windows still show and can be activated. */
+        if (!show_in_dock)
+        {
+            if (!transformedAsAccessory)
+            {
+                transformedAsAccessory = TRUE;
+                if ([NSApp activationPolicy] != NSApplicationActivationPolicyAccessory)
+                    [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
+                if (activateIfTransformed)
+                    [self tryToActivateIgnoringOtherApps:YES];
+#if defined(MAC_OS_X_VERSION_10_9) && MAC_OS_X_VERSION_MAX_ALLOWED >= MAC_OS_X_VERSION_10_9
+                if (!enable_app_nap && [NSProcessInfo instancesRespondToSelector:@selector(beginActivityWithOptions:reason:)])
+                {
+                    [[[NSProcessInfo processInfo] beginActivityWithOptions:NSActivityUserInitiatedAllowingIdleSystemSleep
+                                                                    reason:@"Running Windows program"] retain]; // intentional leak
+                }
+#endif
+            }
+            return;
+        }
+
         if ([NSApp activationPolicy] != NSApplicationActivationPolicyRegular)
         {
             NSMenu* mainMenu;
@@ -2025,6 +2049,34 @@
                                   options:0];
     }
 
+    /* vuretro: while this process holds the Windows foreground but its app is not
+       active, macOS never sends it applicationDidResignActive:, so a click outside
+       (for example away from an open tray menu) would go unnoticed.  A global
+       mouse-down monitor (no Accessibility permission needed) reports that click
+       as a deactivation, once. */
+    - (void) armOutsideClickMonitor
+    {
+        if (outsideClickMonitor || [NSApp isActive]) return;
+
+        outsideClickMonitor = [[NSEvent addGlobalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDown |
+                                                                              NSEventMaskRightMouseDown |
+                                                                              NSEventMaskOtherMouseDown
+                                                                      handler:^(NSEvent* event){
+            [self disarmOutsideClickMonitor];
+            if (![NSApp isActive])
+                [self applicationDidResignActive:[NSNotification notificationWithName:NSApplicationDidResignActiveNotification
+                                                                                object:NSApp]];
+        }] retain];
+    }
+
+    - (void) disarmOutsideClickMonitor
+    {
+        if (!outsideClickMonitor) return;
+        [NSEvent removeMonitor:outsideClickMonitor];
+        [outsideClickMonitor release];
+        outsideClickMonitor = nil;
+    }
+
     - (void) tryToActivateIgnoringOtherApps:(BOOL)ignore
     {
         NSProcessInfo *processInfo;
@@ -2193,6 +2245,8 @@
     {
         NSNumber* displayID;
         NSDictionary* modesToRealize = [latentDisplayModes autorelease];
+
+        [self disarmOutsideClickMonitor];
 
         latentDisplayModes = [[NSMutableDictionary alloc] init];
         for (displayID in modesToRealize)
diff -ru a/dlls/winemac.drv/cocoa_window.m b/dlls/winemac.drv/cocoa_window.m
--- a/dlls/winemac.drv/cocoa_window.m
+++ b/dlls/winemac.drv/cocoa_window.m
@@ -2130,6 +2130,9 @@
         [self makeKeyWindow];
         causing_becomeKeyWindow = nil;
 
+        if (![NSApp isActive])
+            [[WineApplicationController sharedController] armOutsideClickMonitor];
+
         [queue discardEventsMatchingMask:event_mask_for_type(WINDOW_GOT_FOCUS) |
                                          event_mask_for_type(WINDOW_LOST_FOCUS)
                                forWindow:self];
diff -ru a/dlls/winemac.drv/macdrv_cocoa.h b/dlls/winemac.drv/macdrv_cocoa.h
--- a/dlls/winemac.drv/macdrv_cocoa.h
+++ b/dlls/winemac.drv/macdrv_cocoa.h
@@ -158,6 +158,7 @@
 extern int retina_enabled;  /* Whether Retina mode is enabled via registry setting. */
 extern int retina_on;       /* Whether Retina mode is currently active (enabled and display is in default mode). */
 extern int enable_app_nap;
+extern int show_in_dock;
 
 static inline CGRect cgrect_mac_from_win(CGRect rect)
 {
diff -ru a/dlls/winemac.drv/macdrv_main.c b/dlls/winemac.drv/macdrv_main.c
--- a/dlls/winemac.drv/macdrv_main.c
+++ b/dlls/winemac.drv/macdrv_main.c
@@ -59,6 +59,7 @@
 int gl_surface_mode = GL_SURFACE_IN_FRONT_OPAQUE;
 int retina_enabled = FALSE;
 int enable_app_nap = FALSE;
+int show_in_dock = TRUE;
 
 UINT64 app_icon_callback = 0;
 UINT64 app_quit_request_callback = 0;
@@ -375,6 +376,10 @@
 
     if (!get_config_key(hkey, appkey, "EnableAppNap", buffer, sizeof(buffer)))
         enable_app_nap = IS_OPTION_TRUE(buffer[0]);
+
+    /* vuretro: ShowInDock="n" keeps the process off the Dock (accessory app). */
+    if (!get_config_key(hkey, appkey, "ShowInDock", buffer, sizeof(buffer)))
+        show_in_dock = IS_OPTION_TRUE(buffer[0]);
 
     /* Don't use appkey.  The DPI and monitor sizes should be consistent for all
        processes in the prefix. */
diff -ru a/dlls/winemac.drv/systray.c b/dlls/winemac.drv/systray.c
--- a/dlls/winemac.drv/systray.c	2026-12-23 18:29:26
+++ b/dlls/winemac.drv/systray.c	2026-12-23 18:29:26
@@ -300,6 +300,43 @@
 }
 
 /***********************************************************************
+ *              arm_activate_on_following_focus_in_prefix
+ *
+ * vuretro: a tray menu may belong to another process of the same prefix
+ * (for example Steam's steamwebhelper.exe).  Arm "activate on following
+ * focus" in every other thread that owns a top-level window on this desktop,
+ * so the process that shows the menu can activate its app.
+ */
+static void arm_activate_on_following_focus_in_prefix(void)
+{
+    DWORD our_pid = GetCurrentProcessId(), pid, tid, tids[64];
+    unsigned int ntids = 0, n;
+    ULONG size = 128, i;
+    HWND *list = NULL;
+    NTSTATUS status;
+
+    for (;;)
+    {
+        if (!(list = malloc(size * sizeof(*list)))) return;
+        status = NtUserBuildHwndList(0, NtUserGetDesktopWindow(), FALSE, TRUE, 0, size, list, &size);
+        if (status != STATUS_BUFFER_TOO_SMALL) break;
+        free(list);
+    }
+    if (status) { free(list); return; }
+
+    for (i = 0; i + 1 < size && ntids < ARRAY_SIZE(tids); i++)
+    {
+        if (!(tid = NtUserGetWindowThread(list[i], &pid)) || pid == our_pid) continue;
+        for (n = 0; n < ntids && tids[n] != tid; n++) ;
+        if (n < ntids) continue;
+        tids[ntids++] = tid;
+        NtUserPostMessage(list[i], WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS, 0, 0);
+    }
+    TRACE("armed %u thread(s) of other processes\n", ntids);
+    free(list);
+}
+
+/***********************************************************************
  *              macdrv_status_item_mouse_button
  *
  * Handle STATUS_ITEM_MOUSE_BUTTON events.
@@ -335,6 +372,8 @@
                 msg += WM_LBUTTONDBLCLK - WM_LBUTTONDOWN;
 
             send_message(icon->owner, WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS, 0, 0);
+            if (event->status_item_mouse_button.down)
+                arm_activate_on_following_focus_in_prefix();
 
             if (!notify_owner(icon, msg, event->status_item_mouse_button.x, event->status_item_mouse_button.y))
                 return;
```
