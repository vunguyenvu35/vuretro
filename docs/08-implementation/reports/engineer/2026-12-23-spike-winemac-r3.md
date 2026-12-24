---
id: ENG-SPIKE-WINEMAC-R3
status: draft
date: 2026-12-23
author-role: engineer
sources: >
  CD-041; ADR-012 revision 2026-12-23 (c) and TD-STEAM-TRAY-1 section 16 with 16.2a and 16.6a (rules S1-S8), uncommitted in the main checkout when read;
  docs/01-business-analysis/spec/steam-engine-patch.md section 14 (uncommitted in the eng-steamtray worktree);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-helper-dock-icon.md;
  docs/08-implementation/reports/engineer/2026-12-23-spike-winemac.md (r1, r2); wine-10.0 source
links: STEAM-DOCK-2; STEAM-TRAY-1; CD-041; ADR-012
---
Role: engineer

# Spike: winemac.so patch r3 and r3.1, Steam's Dock icon follows its windows (STEAM-DOCK-2)

Not a PASS and not a go.

- **r3 failed its trial**: the second close left the icon in the Dock (section 3).
- **r3.1 replaces it.** It is built and statically checked, its join and leave code passes a test outside Wine, and the soak without the user went 32 of 32 (section 7). **The stakeholder has not tried r3.1.**

Scratch folder, lost on reboot: `/private/tmp/claude-501/s/037950122213/scratchpad/wine-spike` (`$SPIKE`). Copy: `.claude/cargo-target/wine-spike-r31-20261223-backup` in the main checkout (ignored by git). Nothing was vendored or committed.

## 1. Result

| Item | r3.1 |
|---|---|
| `winemac.so` SHA-256 | `84012d6271213eb48478732e34de73732e67bc92141b77c18741ea1749263983` |
| Size | 545,344 bytes (r2: 535,008) |
| Patch | `$SPIKE/patches/winemac-dock-dynamic.patch`, SHA-256 `dcb9d6dca61c432fb264bc561cff5ab0d26ff9e8eee25a8cb94aaae2350d2784`, 427 lines added, applied after the unchanged r2 patch |
| Value it reads | exactly `DockWhileWindow`, per exe only, on when it starts with y, t or 1, ignored when `ShowInDock` is "n", read once at process start |
| Quiet period | 1.5 s |

Superseded builds are in `$SPIKE/r3/`: `2a2b83ca…` (`first/`), `3ce39781…` (`second/`) and `c1ea0e81…` (`third/`, the r3 that was tried).

## 2. Checks on r3.1

| Check | Result |
|---|---|
| Reproducible | two clean `build.sh` runs, identical |
| The patch gives the built source tree | yes |
| Compiler warnings | same list as r2 |
| A1 symbols | 536 imports, 0 unresolved against the engine copy; the same 5 new system imports as r3 (`CGWindowListCopyWindowInfo`, `kCGWindowLayer`, `kCGWindowOwnerPID`, `gettimeofday`, `localtime_r`) |
| A2 driver version | `0x66`, as r2; at runtime no "version mismatch" in two starts |
| A3 unix-call table | same functions, same order as r2 |
| A5 exports | only `macdrv_functions` missing (C-1, as r2) |
| Engine copy | only `winemac.so` differs from the stock engine; signature valid |
| `SHA256SUMS.txt` | rewritten, every line verifies |
| A4 functional | only the soak, the idle check and the start without the value (section 7) |

All were run on the final r3.1 build. The r2 warning list and the shipped export list come from saved logs.

## 3. The r3 trial (S1, G-1 test prefix, 22:29 to 22:39)

| Step | Result |
|---|---|
| Window open | one Steam icon, no menu-bar item, Steam in Cmd-Tab (stakeholder); only the main helper Foreground; no version mismatch, no mac driver error |
| Close 1 | trace: left 1.501 s after the window let go; the macOS log shows the tile removed about 0.5 s later. Stakeholder: icon gone, another app's menu bar, gone from Cmd-Tab |
| Reopen 1 | icon and window back about 1 s after the request; the window came up **behind** the active app (recorded, not a failure by 16.6a) |
| Close 2 | **failed.** Order-out at 22:34:53.047, quiet period started at .050, then no trace line. The helper stayed Foreground and the icon stayed. The stakeholder confirmed it by eye; a click on the icon opened nothing |

- Steam was then stopped cleanly in 3 s, the three values were removed, and there was no crash report.
- One click on the X of the background window only activated Steam; a second click closed it. The patch does not touch mouse handling. It was not compared with a stock run.
- Not answered: whether Steam was signed in, whether the icon blinked at start, whether a permission prompt appeared.

## 4. Cause: macOS misreports the activation policy

`$SPIKE/policy-check/policyread.m` is a small Cocoa program, no Wine. It sets itself Regular, then reads `[NSApp activationPolicy]` in a loop.

| Run | Reads | Wrong | Episodes | Longest |
|---|---|---|---|---|
| no processes of its own, 5 s | 63,865 | 143 | 6 | 1.0 ms |
| 400 short-lived processes, x86_64, 20 s | 259,153 | 560 | 27 | 2.6 ms |
| 400 short-lived processes, arm64, 20 s | 275,041 | 968 | 51 | 1.9 ms |

**The misread reproduces.** The wrong value is always "Prohibited". It also happens without the program's own load, probably because other processes on the Mac were starting and ending.

r3's delayed check left silently when the policy did not read Regular. That a misread hit it at 22:34:54.55 is still inferred, because r3 did not log that exit. The test in section 5 shows that such a misread gives exactly this result.

## 5. r3.1: rules S1-S8, and the test outside Wine

r3.1 follows S1 to S8 of TD 16.6a. In short: the process keeps its own record of whether it is in the Dock, checks and retries policy calls a limited number of times, notices a lost timer, looks again when the app is activated, deactivated or clicked, and logs every exit.

`$SPIKE/policy-check/harness/` copies the join and leave code unchanged from the patched `cocoa_app.m` and runs it with a fake `NSApp` and a fake window.

| Case | r3 | r3.1 |
|---|---|---|
| Every policy read wrong when the check is due (the S1 failure) | **icon stays** | leaves |
| Misread while a window is shown (S3) | rebuilds the menu or activates | sets the policy again only |
| Leave refused twice; refused always (S5) | stays | leaves on try 3; stops after 3 tries, the next event starts afresh |
| Leave reported done but not done (S5) | stays | left again by the confirm check |
| Join refused (S2, S5) | no icon | joined by the retry |
| Timer lost (S6) | stays | the next event notices, leaves |
| Normal close, repeated events, hidden, hide then show, minimized, fullscreen transition, app switches, idle | ok | ok |
| Total | 7 failures | 0 failures |

The fake window stands in for the counting code in `cocoa_window.m`, and the calls from Wine's own events are not covered. Both need the soak and the trial.

Two details for the TA's re-read:
- A refused leave counts as a running quiet period until its retry, so events in between do not reset the three tries.
- The confirm check itself reads the policy. A misread there can only end the confirmation early; the leave has already been reported as done.

## 6. Closing and reopening Steam by command

- **Reopen: yes.** `steam.exe` with no option brought the window back in S1.
- **Close by a steam:// URL: none found.** I searched `steamui.dll`, `steam.exe`, `steamclient.dll`, `steamclient64.dll` and the `steamui` scripts. The only "close" URLs are for Big Picture and two for dialogs.
- **Close by Wine's `taskkill`: yes, it works** (section 7). `taskkill /im steamwebhelper.exe` without `/f` posts `WM_CLOSE` to that program's top-level windows and kills nothing (`programs/taskkill/taskkill.c:120-134`). It uses no UI automation.

## 7. Soak without the user (run 2026-12-23, 22:55 to 23:12, G-1 test prefix)

Steam was signed in (its connection log says "Logged On"; no sign-in window). All window closes below were `taskkill /im steamwebhelper.exe` without `/f`.

| Run | Result |
|---|---|
| Probe, 2 rounds | the close behaves like the X in S1: the same main window is ordered out and shown again later, Steam and its helper keep running. One difference: Steam was in the background |
| Soak, 32 rounds, the last 16 under load | **32 of 32.** The helper left 1.501 to 1.505 s after the window let go. Every leave has a Dock tile removal 0.10 to 0.54 s later, every reopen a tile insertion |
| Misreads met | 2, both healed: 22:55:56 (traced, nothing needed) and 23:00:10.789, 4 ms before a close (repaired, then left normally). Neither came at the delayed check itself |
| Retries, lost timers | none |
| Idle, 2 min open and 2 min closed | no trace line in either |
| Start without `DockWhileWindow` | after a close the helper stays Foreground, no trace line: as r2 |
| Crash reports, "version mismatch", mac driver `err:` lines | none |

- The script's own summary says 4 leaves in the macOS log. That count is not usable: the log kept the helper's app-type lines only for 23:02, probably dropped under volume. The Dock's tile lines are complete, and the table uses them.
- Every close was made with Steam in the background, so the hand-off of activation did not run. It ran once, on r3 (close 1).
- **Toasts: not verified.** I found no command that shows one without a sign-in, a controller, a download or an action on the account. In these runs the helper showed only its main window by itself. In S1 its three pop-up menus were out of the window cycle and were ignored.
- Afterwards Steam was stopped, the three values were removed, and nothing of the trial was left running.

Commands: `./00-precheck.sh && ./01-reg.sh write`, `ENGINE=copy ./10-start.sh K0`, `./50-soak.sh K0 32`, `ENGINE=copy ./90-stop.sh K0`, `./01-reg.sh delete`. Logs: `$SPIKE/trial-r3/logs/`, also in the backup.

## 8. Trial with the stakeholder on r3.1 (prepared, not run)

Same scripts and the pass/fail table of TD 16.6a. 5 starts, 16 closes and reopens, pass 16 of 16. `10-start.sh` now shows `err:` lines by default.

**Before:** quit vuretro; `./00-precheck.sh && ./01-reg.sh write`. **After:** `./01-reg.sh delete`.

**Every start** (`ENGINE=copy ./10-start.sh S1`, then S2 to S5): one Steam icon, no menu-bar item, Steam in Cmd-Tab (D2-1, D2-5). **Every close:** click Steam first, then its X; the icon goes within about 2 s, another app's menu bar shows, Steam is gone from Cmd-Tab (D2-2). **Every reopen:** the stakeholder clicks another app; the team runs `ENGINE=copy ./10-start.sh S1h1` with a new tag each time (D2-3). **End of a start:** `ENGINE=copy ./90-stop.sh S1`, then `./30-trace.py logs/steam-copy-S1.log`.

| Start | Closes | Also |
|---|---|---|
| S1 | 2 | **D2-11:** with the window open, click the icon and switch to another app and back, 3 times: the icon stays |
| S2 | 5, each with a fresh `./45-load.sh 30` running | first `ENGINE=copy ./25-watch.sh S2-start 60`, started before Steam. **D2-4** minimize, then restore by the icon and by the tile. **D2-9** hide with Cmd+H, or Hide in the app menu if the keys do nothing; wait 5 s, click the icon; repeat once with the team's reopen. Record what hid Steam |
| S3 | 2 | **D2-7** Window menu, Enter Full Screen, 30 s, close from fullscreen. **D2-6** a toast while closed, `ENGINE=copy ./25-watch.sh S3-toast 120` |
| S4 | 5, each with a fresh `./45-load.sh 30` running | **D2-8** Spacewar with the window closed (`ENGINE=copy ./10-start.sh S4g -applaunch 480`), then open and close Steam while the game is in a window |
| Stock | - | `ENGINE=stock ./10-start.sh K1`, look with the window open and closed, `ENGINE=stock ./90-stop.sh K1`: two icons and the menu-bar item, the icons stay |
| S5 | 2 | idle 2 minutes open and 2 minutes closed. **D2-10** last: enter and leave Big Picture; the stakeholder signs out and in |

After each start and close the team saves the Dock's log with `./40-syslog.sh <step> <from> <to>`. Stop and report on any permission prompt. The scripts never sign in or out and read no credentials.

## 9. Where the documents and the patch differ

The TA ruled on the earlier list in 16.6a. Still open for the documents: the patch is 427 added lines, against the 260 of r3.

## 10. Not verified

- Every check of section 8 on r3.1: minimize, hide, fullscreen, toasts, games, window swaps, the X itself, and closing while Steam is the active app.
- r3.1 with a misread exactly at the delayed check, a refused call or a lost timer under Wine: only the test outside Wine covers these.
- That a misread caused the failure in S1 (inferred, now reproduced in kind).
- Steam's toasts, fullscreen, Cmd+H, the game checks and the window swaps: not reached in the r3 trial.
- Keys and front after a reopen. The one reopen so far came up behind. vuretro's own Open Steam needs a packaged build.
- CPU use while a game runs.
- One Mac, one engine pin.

## Appendix: the full r3.1 patch

Apply after `winemac-dock-hidetray.patch` (r2), with `patch -p1` in the `wine-10.0` folder. `build.sh` does both, in that order.

~~~~diff
vuretro: winemac.drv: Dock icon only while a window is shown or minimized (ADR-012 spike, r3.1, CD-041, STEAM-DOCK-2)

Base: wine-10.0 release tarball (SHA-256 c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601)
with winemac-dock-hidetray.patch (r2) applied first.
Licence: LGPL-2.1-or-later, like the files it modifies. Original work for vuretro, 2026-12-23.
Files changed: dlls/winemac.drv/{cocoa_app.h,cocoa_app.m,cocoa_window.h,cocoa_window.m,macdrv_cocoa.h,macdrv_main.c}

DockWhileWindow  New per-exe Mac Driver value, read only under
      HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver (no global fallback),
      default off; "y"/"t"/"1" turns it on.  Ignored when ShowInDock is "n".
      - The process joins the Dock (Regular policy, stock main menu and
        activation) when a window that earns a Dock icon is shown: one in the
        window cycle (not owned, not a tool or no-activate window without
        WS_EX_APPWINDOW) with visible content.  Toasts and tool windows do not.
      - It leaves the Dock (accessory policy) 1.5 s after the last window let go
        of the icon; later changes of hidden windows do not push that back.  A
        window holds the icon while Wine shows it and it is minimized, or while
        it is in the window cycle and on screen with visible content.  Any
        window in a macOS fullscreen Space or in a fullscreen transition, or
        the app owning a fullscreen Space, holds it too.  A hide followed by a show within 1.5 s leaves no trace.
      - It never leaves the Dock while the app is hidden (Hide, Hide Others): a
        click on the icon is the way back.  It looks again on unhide.
      - When it leaves while active, it hands activation to the app whose
        window is in front (window list: owner pid and layer only), else the
        Finder.
      - r3.1: the process keeps its own record of whether it is in the Dock.
        macOS can report a wrong activation policy for some milliseconds while
        other processes register or end, so leaving never depends on reading
        it.  A refused policy call is tried 3 times in all, 1.5 s apart; a leave
        is confirmed 0.5 s later; a lost timer is noticed at the next event.
      - Hooks: window shown, hidden or destroyed, minimized, restored,
        fullscreen exit or failure, app unhidden, activated,
        deactivated or reopened (so a missed removal heals itself), window-cycle
        flag change, shape change.
      - App Nap's activity is begun once per process, not on every rejoin.
      - WINEDEBUG=trace+dockpresence logs each decision with the local time and
        the macOS pid.  No timer runs while nothing changes, except a re-check
        every 1.5 s while only a fullscreen transition or Space holds the icon.

With the value absent the driver behaves as r2.  Drivers without this patch
ignore the value, so the icon then stays as before (fails safe).

--- a/dlls/winemac.drv/cocoa_app.h
+++ b/dlls/winemac.drv/cocoa_app.h
@@ -60,6 +60,8 @@
 #endif
 
 #define ERR(...) do { if (macdrv_err_on) LogError(__func__, __VA_ARGS__); } while (false)
+/* vuretro: DockWhileWindow decisions, WINEDEBUG=trace+dockpresence */
+#define DOCK_TRACE(...) do { if (dock_trace_on) LogDockTrace(__func__, __VA_ARGS__); } while (false)
 
 
 enum {
@@ -142,6 +144,7 @@
 
     - (void) transformProcessToForeground:(BOOL)activateIfTransformed;
     - (void) tryToActivateIgnoringOtherApps:(BOOL)ignore;
+    - (void) dockPresenceMayHaveChanged;
 
     - (BOOL) registerEventQueue:(WineEventQueue*)queue;
     - (void) unregisterEventQueue:(WineEventQueue*)queue;
@@ -185,3 +188,4 @@
 
 void LogError(const char* func, NSString* format, ...);
 void LogErrorv(const char* func, NSString* format, va_list args);
+void LogDockTrace(const char* func, NSString* format, ...);
--- a/dlls/winemac.drv/cocoa_app.m
+++ b/dlls/winemac.drv/cocoa_app.m
@@ -44,8 +44,46 @@
 
 
 int macdrv_err_on;
+int dock_trace_on;  /* vuretro: WINEDEBUG=trace+dockpresence */
+
+/* vuretro: DockWhileWindow.  How long the process waits, once no window holds
+   the Dock icon, before it leaves the Dock.  A window that is hidden and another
+   that is shown within this time (sign-in to main window) leave no trace. */
+static const NSTimeInterval DockQuietPeriod = 1.5;
+
+/* vuretro: DockWhileWindow state, main thread only.  -[NSApplication activationPolicy]
+   can read wrong for some milliseconds while other processes register with or
+   leave the system, so whether we are in the Dock is our own record, and no
+   decision to leave depends on reading the policy. */
+static const int DockMaxTries = 3;
+static const NSTimeInterval DockConfirmDelay = 0.5;
+static BOOL dockJoined;
+static BOOL dockLeavePending;             /* a quiet period or a leave retry is running */
+static NSTimeInterval dockLeaveDeadline;  /* its end, in system uptime */
+static BOOL dockFullScreenWait;           /* only fullscreen holds the icon */
+static int dockJoinTries, dockLeaveTries, dockConfirms;
+
+void LogDockTrace(const char* func, NSString* format, ...)
+{
+@autoreleasepool
+{
+    va_list args;
+    NSString* message;
+    struct timeval now;
+    struct tm tm;
 
+    gettimeofday(&now, NULL);
+    localtime_r(&now.tv_sec, &tm);
+    va_start(args, format);
+    message = [[NSString alloc] initWithFormat:format arguments:args];
+    va_end(args);
+    fprintf(stderr, "%02d:%02d:%02d.%03d pid %d trace:dockpresence:%s %s", tm.tm_hour, tm.tm_min, tm.tm_sec,
+            (int)(now.tv_usec / 1000), (int)getpid(), func, [message UTF8String]);
+    [message release];
+}
+}
 
+
 #if !defined(MAC_OS_X_VERSION_10_12) || MAC_OS_X_VERSION_MAX_ALLOWED < MAC_OS_X_VERSION_10_12
 @interface NSWindow (WineAutoTabbingExtensions)
 
@@ -244,6 +282,7 @@
     - (void) transformProcessToForeground:(BOOL)activateIfTransformed
     {
         static BOOL transformedAsAccessory;
+        static BOOL beganActivity;  /* vuretro: once, even if the process leaves and rejoins the Dock */
 
         /* vuretro: with ShowInDock="n" the process stays an accessory app: no Dock
            icon and no main menu, but its windows still show and can be activated. */
@@ -267,7 +306,9 @@
             return;
         }
 
-        if ([NSApp activationPolicy] != NSApplicationActivationPolicyRegular)
+        /* vuretro: with DockWhileWindow our own record decides, see dockJoined. */
+        if ([self dockPresenceFollowsWindows] ? !dockJoined :
+            [NSApp activationPolicy] != NSApplicationActivationPolicyRegular)
         {
             NSMenu* mainMenu;
             NSMenu* submenu;
@@ -275,14 +316,23 @@
             NSString* title;
             NSMenuItem* item;
 
-            [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
+            if ([self dockPresenceFollowsWindows])
+            {
+                [self cancelDockPresenceChecks];
+                DOCK_TRACE(@"joining the Dock, activate %d\n", activateIfTransformed);
+                dockJoined = [self setDockPolicy:NSApplicationActivationPolicyRegular];
+                [self dockJoinReturned:dockJoined];
+            }
+            else
+                [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
 
             if (activateIfTransformed)
                 [self tryToActivateIgnoringOtherApps:YES];
 
 #if defined(MAC_OS_X_VERSION_10_9) && MAC_OS_X_VERSION_MAX_ALLOWED >= MAC_OS_X_VERSION_10_9
-            if (!enable_app_nap && [NSProcessInfo instancesRespondToSelector:@selector(beginActivityWithOptions:reason:)])
+            if (!beganActivity && !enable_app_nap && [NSProcessInfo instancesRespondToSelector:@selector(beginActivityWithOptions:reason:)])
             {
+                beganActivity = TRUE;
                 [[[NSProcessInfo processInfo] beginActivityWithOptions:NSActivityUserInitiatedAllowingIdleSystemSleep
                                                                 reason:@"Running Windows program"] retain]; // intentional leak
             }
@@ -349,9 +399,296 @@
             [NSApp setWindowsMenu:submenu];
 
             [NSApp setApplicationIconImage:self.applicationIcon];
+        }
+    }
+
+    /*
+     * vuretro: DockWhileWindow="y".  The process keeps its Dock icon (Regular
+     * policy) only while one of its windows holds it, and goes back to an
+     * accessory app after DockQuietPeriod once none does.  It rejoins the Dock
+     * through -transformProcessToForeground: on the next window that holds it,
+     * with the stock activation.  See -[WineWindow holdsDockPresence].
+     */
+    - (BOOL) dockPresenceFollowsWindows
+    {
+        return show_in_dock && dock_while_window;
+    }
+
+    - (BOOL) isDockPresenceHeldShown:(int*)shown minimized:(int*)minimized fullScreen:(int*)fullScreen
+    {
+        *shown = *minimized = *fullScreen = 0;
+
+        for (WineWindow* window in [NSApp windows])
+        {
+            if (![window isKindOfClass:[WineWindow class]])
+                continue;
+            /* A shown window in a fullscreen Space counts in both. */
+            if ([window holdsDockPresenceForFullScreen])
+                (*fullScreen)++;
+            if ([window holdsDockPresence])
+            {
+                if ([window isMiniaturized])
+                    (*minimized)++;
+                else
+                    (*shown)++;
+            }
+        }
+
+        /* Never leave the Dock while the app owns a fullscreen Space. */
+        if ([NSApp presentationOptions] & NSApplicationPresentationFullScreen)
+            (*fullScreen)++;
+
+        return (*shown || *minimized || *fullScreen);
+    }
+
+    - (BOOL) setDockPolicy:(NSApplicationActivationPolicy)policy
+    {
+        BOOL ok = [NSApp setActivationPolicy:policy];
+        DOCK_TRACE(@"set policy %ld: returned %d, reads %ld\n", (long)policy, ok, (long)[NSApp activationPolicy]);
+        return ok;
+    }
+
+    - (void) traceDockPolicyMismatch
+    {
+        NSApplicationActivationPolicy policy = [NSApp activationPolicy];
+        if ((policy == NSApplicationActivationPolicyRegular) != dockJoined)
+            DOCK_TRACE(@"policy reads %ld but joined is %d\n", (long)policy, dockJoined);
+    }
+
+    - (void) scheduleDockCheck:(SEL)check afterDelay:(NSTimeInterval)delay
+    {
+        [NSObject cancelPreviousPerformRequestsWithTarget:self selector:check object:nil];
+        [self performSelector:check withObject:nil afterDelay:delay];
+    }
+
+    - (void) cancelDockPresenceChecks
+    {
+        dockLeavePending = dockFullScreenWait = FALSE;
+        dockLeaveTries = dockConfirms = 0;
+        [NSObject cancelPreviousPerformRequestsWithTarget:self selector:@selector(checkDockPresence) object:nil];
+        [NSObject cancelPreviousPerformRequestsWithTarget:self selector:@selector(confirmDockLeave) object:nil];
+        [NSObject cancelPreviousPerformRequestsWithTarget:self selector:@selector(retryDockJoin) object:nil];
+    }
+
+    - (void) startDockLeavePeriod
+    {
+        dockLeavePending = TRUE;
+        dockLeaveDeadline = [[NSProcessInfo processInfo] systemUptime] + DockQuietPeriod;
+        [self scheduleDockCheck:@selector(checkDockPresence) afterDelay:DockQuietPeriod];
+    }
+
+    /* Called on every event that may change which windows hold the icon, and
+       when the app is activated, deactivated, reopened or unhidden, so that a
+       missed removal heals itself. */
+    - (void) dockPresenceMayHaveChanged
+    {
+        int shown, minimized, fullScreen;
+
+        if (![self dockPresenceFollowsWindows]) return;
+
+        [self isDockPresenceHeldShown:&shown minimized:&minimized fullScreen:&fullScreen];
+        [self traceDockPolicyMismatch];
+
+        if (shown || minimized)
+        {
+            if (dockLeavePending)
+                DOCK_TRACE(@"shown %d minimized %d fullscreen %d: staying in the Dock\n", shown, minimized, fullScreen);
+            [self cancelDockPresenceChecks];
+            dockJoinTries = 0;
+            if (!dockJoined)
+            {
+                DOCK_TRACE(@"shown %d minimized %d fullscreen %d: not in the Dock yet\n", shown, minimized, fullScreen);
+                [self transformProcessToForeground:NO];
+            }
+            else if ([NSApp activationPolicy] != NSApplicationActivationPolicyRegular)
+                [self repairDockPolicy];
+        }
+        else if (!dockJoined)
+        {
+            /* Leave a running -confirmDockLeave alone. */
+            dockJoinTries = 0;
+            [NSObject cancelPreviousPerformRequestsWithTarget:self selector:@selector(retryDockJoin) object:nil];
+        }
+        else if (fullScreen)
+        {
+            /* Held only by a fullscreen transition or Space: look again once it is over. */
+            BOOL waiting = dockFullScreenWait;
+            [self cancelDockPresenceChecks];
+            dockFullScreenWait = TRUE;
+            if (!waiting)
+                DOCK_TRACE(@"only fullscreen holds the Dock icon: checking again in %.1f s\n", DockQuietPeriod);
+            [self scheduleDockCheck:@selector(checkDockPresence) afterDelay:DockQuietPeriod];
         }
+        else
+        {
+            /* The quiet period runs from the moment the last window let go.  Later
+               changes of hidden windows do not push it back. */
+            if (dockLeavePending)
+            {
+                if ([[NSProcessInfo processInfo] systemUptime] <= dockLeaveDeadline + 1.0) return;
+                DOCK_TRACE(@"the check is overdue, its timer was lost: starting again\n");
+            }
+            [self cancelDockPresenceChecks];
+            DOCK_TRACE(@"no window holds the Dock icon: leaving in %.1f s unless one shows\n", DockQuietPeriod);
+            [self startDockLeavePeriod];
+        }
     }
 
+    /* In the Dock by our record, but the policy reads otherwise.  The read may be
+       wrong, so only set it again: no new menu, no activation. */
+    - (void) repairDockPolicy
+    {
+        DOCK_TRACE(@"repair: setting the Dock policy again\n");
+        [self dockJoinReturned:[self setDockPolicy:NSApplicationActivationPolicyRegular]];
+    }
+
+    - (void) dockJoinReturned:(BOOL)ok
+    {
+        if (ok)
+            dockJoinTries = 0;
+        else if (++dockJoinTries < DockMaxTries)
+        {
+            DOCK_TRACE(@"refused, try %d of %d: again in %.1f s\n", dockJoinTries, DockMaxTries, DockQuietPeriod);
+            [self scheduleDockCheck:@selector(retryDockJoin) afterDelay:DockQuietPeriod];
+        }
+        else
+        {
+            DOCK_TRACE(@"refused %d times: giving up joining\n", dockJoinTries);
+            dockJoinTries = 0;
+        }
+    }
+
+    - (void) retryDockJoin
+    {
+        int shown, minimized, fullScreen;
+
+        [self isDockPresenceHeldShown:&shown minimized:&minimized fullScreen:&fullScreen];
+        if (!shown && !minimized)
+        {
+            DOCK_TRACE(@"no window holds the Dock icon any more: not joining\n");
+            dockJoinTries = 0;
+        }
+        else if (!dockJoined)
+            [self transformProcessToForeground:NO];
+        else
+            [self repairDockPolicy];
+    }
+
+    - (void) checkDockPresence
+    {
+        int shown, minimized, fullScreen;
+        BOOL held;
+
+        dockLeavePending = FALSE;
+        [self traceDockPolicyMismatch];
+
+        if (!dockJoined)
+        {
+            DOCK_TRACE(@"not in the Dock: nothing to do\n");
+            return;
+        }
+
+        /* A hidden app keeps its icon: a click on it is the way back.
+           -applicationDidUnhide: looks again. */
+        if ([NSApp isHidden])
+        {
+            DOCK_TRACE(@"hidden: keeping the Dock icon\n");
+            dockLeaveTries = 0;
+            dockFullScreenWait = FALSE;
+            return;
+        }
+
+        held = [self isDockPresenceHeldShown:&shown minimized:&minimized fullScreen:&fullScreen];
+        dockFullScreenWait = held && !shown && !minimized;
+        if (held)
+        {
+            DOCK_TRACE(@"shown %d minimized %d fullscreen %d: keeping the Dock icon\n", shown, minimized, fullScreen);
+            dockLeaveTries = 0;
+            if (dockFullScreenWait)
+                [self scheduleDockCheck:@selector(checkDockPresence) afterDelay:DockQuietPeriod];
+            return;
+        }
+
+        DOCK_TRACE(@"shown 0 minimized 0 fullscreen 0 active %d: leaving the Dock\n", [NSApp isActive]);
+        if ([NSApp isActive])
+            [self yieldActivationBeforeLeavingDock];
+        if ([self setDockPolicy:NSApplicationActivationPolicyAccessory])
+        {
+            dockJoined = FALSE;
+            dockLeaveTries = dockConfirms = 0;
+            [self scheduleDockCheck:@selector(confirmDockLeave) afterDelay:DockConfirmDelay];
+        }
+        else if (++dockLeaveTries < DockMaxTries)
+        {
+            DOCK_TRACE(@"refused, try %d of %d: again in %.1f s\n", dockLeaveTries, DockMaxTries, DockQuietPeriod);
+            [self startDockLeavePeriod];
+        }
+        else
+        {
+            DOCK_TRACE(@"refused %d times: giving up leaving until the next event\n", dockLeaveTries);
+            dockLeaveTries = 0;
+        }
+    }
+
+    /* Shortly after leaving: make sure that it took.  A window that holds the
+       icon again cancels this. */
+    - (void) confirmDockLeave
+    {
+        int shown, minimized, fullScreen;
+
+        if (dockJoined || [NSApp isHidden] ||
+            [self isDockPresenceHeldShown:&shown minimized:&minimized fullScreen:&fullScreen])
+        {
+            DOCK_TRACE(@"joined %d hidden %d or a window is back: not confirming\n", dockJoined, [NSApp isHidden]);
+            return;
+        }
+        if ([NSApp activationPolicy] != NSApplicationActivationPolicyRegular)
+        {
+            DOCK_TRACE(@"confirmed: out of the Dock\n");
+            return;
+        }
+
+        DOCK_TRACE(@"the policy still reads Regular: leaving again\n");
+        [self setDockPolicy:NSApplicationActivationPolicyAccessory];
+        if (++dockConfirms < DockMaxTries)
+            [self scheduleDockCheck:@selector(confirmDockLeave) afterDelay:DockConfirmDelay];
+        else
+            DOCK_TRACE(@"left again %d times: giving up\n", dockConfirms);
+    }
+
+    /* An app that leaves the Dock while active would keep the menu bar with no
+       window to show.  Hand activation to the app whose window is now in front
+       (window list: owner and layer only, no titles), else to the Finder. */
+    - (void) yieldActivationBeforeLeavingDock
+    {
+        pid_t ourPID = [[NSProcessInfo processInfo] processIdentifier];
+        NSRunningApplication* target = nil;
+        CFArrayRef windows = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
+                                                        kCGNullWindowID);
+
+        for (NSDictionary* info in (NSArray*)windows)
+        {
+            NSRunningApplication* app;
+            pid_t pid = [info[(NSString*)kCGWindowOwnerPID] intValue];
+
+            if ([info[(NSString*)kCGWindowLayer] integerValue] != 0 || pid == ourPID)
+                continue;
+            app = [NSRunningApplication runningApplicationWithProcessIdentifier:pid];
+            if (app && !app.terminated && !app.hidden &&
+                app.activationPolicy == NSApplicationActivationPolicyRegular)
+            {
+                target = app;
+                break;
+            }
+        }
+        if (windows) CFRelease(windows);
+
+        if (!target)
+            target = [[NSRunningApplication runningApplicationsWithBundleIdentifier:@"com.apple.finder"] lastObject];
+        DOCK_TRACE(@"handing activation to pid %d\n", target ? (int)target.processIdentifier : -1);
+        [target activateWithOptions:0];
+    }
+
     - (BOOL) waitUntilQueryDone:(int*)done timeout:(NSDate*)timeout processEvents:(BOOL)processEvents
     {
         PerformRequest(NULL);
@@ -2248,6 +2585,8 @@
         // movement deltas are invalidated.  Make sure the next mouse move event
         // starts over from an absolute baseline.
         forceNextMouseMoveAbsolute = TRUE;
+
+        [self dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (void)applicationDidChangeScreenParameters:(NSNotification *)notification
@@ -2279,11 +2618,13 @@
         macdrv_release_event(event);
 
         [self releaseMouseCapture];
+        [self dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (void) applicationDidUnhide:(NSNotification*)aNotification
     {
         [self adjustWindowLevels];
+        [self dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (BOOL) applicationShouldHandleReopen:(NSApplication*)theApplication hasVisibleWindows:(BOOL)flag
@@ -2291,6 +2632,7 @@
         // Note that "flag" is often wrong.  WineWindows are NSPanels and NSPanels
         // don't count as "visible windows" for this purpose.
         [self unminimizeWindowIfNoneVisible];
+        [self dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
         return YES;
     }
 
--- a/dlls/winemac.drv/cocoa_window.h
+++ b/dlls/winemac.drv/cocoa_window.h
@@ -109,4 +109,8 @@
 
     - (void) setRetinaMode:(int)mode;
 
+    /* vuretro: DockWhileWindow. */
+    - (BOOL) holdsDockPresence;
+    - (BOOL) holdsDockPresenceForFullScreen;
+
 @end
--- a/dlls/winemac.drv/cocoa_window.m
+++ b/dlls/winemac.drv/cocoa_window.m
@@ -418,6 +418,10 @@
 @property (nonatomic) BOOL usePerPixelAlpha;
 
 @property (assign, nonatomic) void* himc;
+
+/* vuretro: DockWhileWindow.  Set when Wine shows the window, cleared when it
+   hides it, so a window closed while minimized never counts. */
+@property (nonatomic) BOOL dockShown;
 @property (nonatomic) BOOL commandDone;
 
 @property (readonly, copy, nonatomic) NSArray* childWineWindows;
@@ -1417,6 +1421,9 @@
                 [NSApp addWindowsItem:self title:[self title] filename:NO];
         }
         [self adjustFullScreenBehavior:behavior];
+
+        /* vuretro: DockWhileWindow; the window may have joined or left the cycle. */
+        [[WineApplicationController sharedController] dockPresenceMayHaveChanged];
     }
 
     - (BOOL) addChildWineWindow:(WineWindow*)child assumeVisible:(BOOL)assumeVisible
@@ -1750,7 +1757,16 @@
             WineWindow* parent;
             WineWindow* child;
 
-            [controller transformProcessToForeground:!self.preventsAppActivation];
+            /* vuretro: with DockWhileWindow, only a window that earns a Dock icon
+               (in the window cycle, with visible content) brings the process
+               into the Dock; a toast or a tool window does not. */
+            self.dockShown = TRUE;
+            if (show_in_dock && dock_while_window)
+                DOCK_TRACE(@"window %p in cycle %d content %d no-activate %d size %gx%g\n", self,
+                           ![self isExcludedFromWindowsMenu], [self presentsVisibleContent],
+                           self.preventsAppActivation, NSWidth(self.frame), NSHeight(self.frame));
+            if (!(show_in_dock && dock_while_window) || [self earnsDockIcon])
+                [controller transformProcessToForeground:!self.preventsAppActivation];
             if ([NSApp isHidden])
                 [NSApp unhide:nil];
             wasVisible = [self isVisible];
@@ -1858,6 +1874,8 @@
 
             if (![self isExcludedFromWindowsMenu])
                 [NSApp addWindowsItem:self title:[self title] filename:NO];
+
+            [controller dockPresenceMayHaveChanged];
         }
     }
 
@@ -1884,6 +1902,9 @@
         }
 
         pendingOrderOut = FALSE;
+        if (self.dockShown && show_in_dock && dock_while_window)
+            DOCK_TRACE(@"window %p hidden\n", self);
+        self.dockShown = FALSE;
 
         if ([self isMiniaturized])
             pendingMinimize = TRUE;
@@ -1918,6 +1939,8 @@
                                          event_mask_for_type(WINDOW_MINIMIZE_REQUESTED) |
                                          event_mask_for_type(WINDOW_RESTORE_REQUESTED)
                                forWindow:self];
+
+        [controller dockPresenceMayHaveChanged];
     }
 
     - (void) updateFullscreen
@@ -2115,6 +2138,9 @@
 
         [self checkTransparency];
         [self checkEmptyShaped];
+
+        /* vuretro: DockWhileWindow; an empty shape hides the window's content. */
+        [[WineApplicationController sharedController] dockPresenceMayHaveChanged];
     }
 
     - (void) makeFocused:(BOOL)activate
@@ -2122,7 +2148,8 @@
         if (activate)
         {
             WineApplicationController *controller = [WineApplicationController sharedController];
-            [controller transformProcessToForeground:YES];
+            if (!(show_in_dock && dock_while_window) || (self.dockShown && [self earnsDockIcon]))
+                [controller transformProcessToForeground:YES];
             [controller tryToActivateIgnoringOtherApps:YES];
         }
 
@@ -2330,6 +2357,33 @@
         return NO;
     }
 
+    /* vuretro: DockWhileWindow.  A window earns a Dock icon when it takes part in
+       the window cycle (not owned, not a tool or no-activate window without
+       WS_EX_APPWINDOW, window.c) and has visible content. */
+    - (BOOL) earnsDockIcon
+    {
+        return ![self isExcludedFromWindowsMenu] && [self presentsVisibleContent];
+    }
+
+    /* It holds the icon while Wine shows it and it is minimized (any window: only
+       the Dock or an activation restores it), or it is in the window cycle and on
+       screen (on any Space, or with the app hidden) with visible content. */
+    - (BOOL) holdsDockPresence
+    {
+        if (!self.dockShown)
+            return NO;
+        if ([self isMiniaturized])
+            return YES;
+        return [self wouldBeVisible] && [self earnsDockIcon];
+    }
+
+    /* Any window in a macOS fullscreen Space or in a transition holds it too. */
+    - (BOOL) holdsDockPresenceForFullScreen
+    {
+        return enteringFullScreen || exitingFullScreen || pendingOrderOut ||
+               (([self styleMask] & NSWindowStyleMaskFullScreen) && [self isVisible]);
+    }
+
     - (BOOL) canProvideSnapshot
     {
         return (self.windowNumber > 0 && ![self isEmptyShaped]);
@@ -2949,6 +3003,8 @@
 
         [self windowDidResize:notification];
         [self checkWineDisplayLink];
+
+        [controller dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (void) windowDidEndLiveResize:(NSNotification *)notification
@@ -2976,6 +3032,7 @@
         [self windowDidResize:nil];
         if (pendingOrderOut)
             [self doOrderOut];
+        [[WineApplicationController sharedController] dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (void) windowDidFailToEnterFullScreen:(NSWindow*)window
@@ -2984,6 +3041,7 @@
         enteredFullScreenTime = 0;
         if (pendingOrderOut)
             [self doOrderOut];
+        [[WineApplicationController sharedController] dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (void) windowDidFailToExitFullScreen:(NSWindow*)window
@@ -2992,6 +3050,7 @@
         [self windowDidResize:nil];
         if (pendingOrderOut)
             [self doOrderOut];
+        [[WineApplicationController sharedController] dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (void)windowDidMiniaturize:(NSNotification *)notification
@@ -3006,6 +3065,8 @@
         event = macdrv_create_event(WINDOW_DID_MINIMIZE, self);
         [queue postEvent:event];
         macdrv_release_event(event);
+
+        [[WineApplicationController sharedController] dockPresenceMayHaveChanged];  /* vuretro: DockWhileWindow */
     }
 
     - (void)windowDidMove:(NSNotification *)notification
--- a/dlls/winemac.drv/macdrv_cocoa.h
+++ b/dlls/winemac.drv/macdrv_cocoa.h
@@ -159,6 +159,8 @@
 extern int retina_on;       /* Whether Retina mode is currently active (enabled and display is in default mode). */
 extern int enable_app_nap;
 extern int show_in_dock;
+extern int dock_while_window;
+extern int dock_trace_on;
 
 static inline CGRect cgrect_mac_from_win(CGRect rect)
 {
--- a/dlls/winemac.drv/macdrv_main.c
+++ b/dlls/winemac.drv/macdrv_main.c
@@ -36,6 +36,7 @@
 #include "wine/server.h"
 
 WINE_DEFAULT_DEBUG_CHANNEL(macdrv);
+WINE_DECLARE_DEBUG_CHANNEL(dockpresence);
 
 #define IS_OPTION_TRUE(ch) \
     ((ch) == 'y' || (ch) == 'Y' || (ch) == 't' || (ch) == 'T' || (ch) == '1')
@@ -60,6 +61,7 @@
 int retina_enabled = FALSE;
 int enable_app_nap = FALSE;
 int show_in_dock = TRUE;
+int dock_while_window = FALSE;
 
 UINT64 app_icon_callback = 0;
 UINT64 app_quit_request_callback = 0;
@@ -381,6 +383,12 @@
     if (!get_config_key(hkey, appkey, "ShowInDock", buffer, sizeof(buffer)))
         show_in_dock = IS_OPTION_TRUE(buffer[0]);
 
+    /* vuretro: DockWhileWindow="y" (per exe only) keeps the Dock icon only while
+       one of the process's windows is shown or minimized.  Ignored when
+       ShowInDock is "n".  Older drivers ignore the value: the icon then stays. */
+    if (appkey && !get_config_key(NULL, appkey, "DockWhileWindow", buffer, sizeof(buffer)))
+        dock_while_window = IS_OPTION_TRUE(buffer[0]);
+
     /* Don't use appkey.  The DPI and monitor sizes should be consistent for all
        processes in the prefix. */
     if (!get_config_key(hkey, NULL, "RetinaMode", buffer, sizeof(buffer)))
@@ -450,6 +458,7 @@
     load_strings(params->strings);
 
     macdrv_err_on = ERR_ON(macdrv);
+    dock_trace_on = TRACE_ON(dockpresence);
     if (macdrv_start_cocoa_app(NtGetTickCount()))
     {
         ERR("Failed to start Cocoa app main loop\n");
~~~~
