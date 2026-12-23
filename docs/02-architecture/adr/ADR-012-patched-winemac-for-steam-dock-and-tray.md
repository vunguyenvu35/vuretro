---
id: ADR-012
status: proposed
date: 2026-12-23
author-role: ta
sources: >
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md (sections 3-7; D1, T1-T3;
  RULE-WINE-54..58); CD-035 (stakeholder 2026-12-23, "theo khuyến nghị, làm K1 và thử nghiệm winemac.so đã vá", relayed by the PM);
  crates/library/src/adapters/engines.rs:19-35 (Sikarugir pin) and wine_installer.rs:895-990 (the DXMT engine copy:
  APFS clone, mark file, stale-copy cleanup) read on main 2026-12-23; crates/core/src/steam.rs:10-12 (STEAM_ENGINE);
  ADR-006 (project-built binary published as a release, pinned by SHA); ADR-011; THIRD-PARTY-NOTICES.md;
  LGPL-2.1 sections 2, 4, 6 (doc/knowledge)
links: STEAM-TRAY-1; STEAM-1; CD-035; ADR-006; ADR-011; TD-STEAM-KEYFOCUS-1
---
Role: ta

# ADR-012: Steam runs on a copy of the Sikarugir engine whose `winemac.so` is rebuilt from wine-10.0 plus a small vuretro patch (one Dock icon, a tray menu that closes) — spike first

- Status: Proposed. The spike is approved (CD-035). Shipping is not: the stakeholder decides go or no-go on the spike's result against section "Spike exit criteria".
- Date: 2026-12-23. Proposed by: TA. Decided by: the user (pending). Links: STEAM-TRAY-1, CD-035.

## Context

Two defects the stakeholder reported on Steam inside vuretro (DE, 2026-12-23) come from Wine's macOS driver (`winemac`). Neither can be fixed from vuretro's side:

1. **Two Steam icons in the Dock.**
   - Every Wine process starts without a Dock icon (`LSUIElement=1`).
   - It becomes a regular Dock app the first time it shows a window, and never goes back (`cocoa_app.m:244-257`).
   - `steam.exe` (splash, updater) and `steamwebhelper.exe` (every Steam window) each get an icon.
2. **The tray menu does not close on an outside click or Esc.**
   - A click on the Steam status item arms "activate on following focus" only in the icon's owner, `steam.exe` (`systray.c:337`). The menu, however, is a window of `steamwebhelper.exe`.
   - The menu's process therefore never becomes the active macOS app. It never resigns, so `APP_DEACTIVATED` never arrives (`cocoa_app.m:2241-2256`).

No registry value or environment variable changes either behaviour (RULE-WINE-54..56). The shipped engine's `winemac.so` matches upstream 10.0 (RULE-WINE-58, strong inference).

Forces:
- Users must not configure anything.
- vuretro ships no Apple GPTK and no unverified binary (every download is SHA-pinned).
- Wine is LGPL-2.1-or-later.
- Steam is pinned to the Sikarugir engine (`STEAM_ENGINE = "sikarugir-10.0"`; RULE-WINE-20).
- The engine is ad-hoc signed without hardened runtime.
- Sikarugir's patched `ntdll.so` (esync/msync) and `win32u.so` have no published build source.
- Regular PC games must not change.

## Options

### Where the fix comes from

| Option | What | Pros | Cons | Cost |
|---|---|---|---|---|
| **E1 (recommended)** | Rebuild **only** `lib/wine/x86_64-unix/winemac.so` from the `wine-10.0` tag plus our patch, x86_64. Ship it as a project-built, SHA-pinned release asset (as ADR-006 did for cabextract). Install it in a vuretro-made **copy** of the pinned Sikarugir engine that only Steam uses | smallest change and review surface; the stock engine and every PC game stay as they are; the patch is ours and original; replaceable as LGPL §6 wants | ABI risk against Sikarugir's patched `win32u.so`/`ntdll.so` (proved by the spike, below); redone for each engine update; a build environment to keep (x86_64 clang, macOS SDK) | spike about 2 days; then about 1 day per engine update |
| E2 | Build the whole engine ourselves (upstream 10.x plus esync/msync and the patches Steam needs plus ours) | full control; no ABI guess | a full pipeline: MinGW for the PE side, MoltenVK, GStreamer and more; we would own Sikarugir's patch set, whose source we have not found; Steam's verified behaviour on Sikarugir (G-1) would have to be proved again | weeks; ongoing |
| E3 | Upstream only: a merge request to Wine for D1/T1/T2, wait for a Sikarugir engine that carries it | no binary of ours; no LGPL source duty | no control over timing (months, maybe never); upstream may prefer a generic rule (D2) | small now; the defects stay |
| E4 | `DYLD_INSERT_LIBRARIES` dylib that swizzles AppKit in Wine processes | no engine rebuild | **rejected**: fragile (Rosetta, dyld, AppKit internals); inherited by every child including games; stripped by any SIP-protected wrapper (RULE-WINE-52); still a native binary of ours | — |
| E5 | Status quo plus the documented way out (user guide, already ordered by the stakeholder) | nothing to build | the defects stay | done |

E3 runs **in parallel** with E1 in every case: the patch is offered upstream once the spike proves it, and E1 ends when a Sikarugir engine carries an equivalent.

### What the patch does (one patch, three parts; original code, about 150-250 lines, estimate)

- **D1, the Dock.**
  - A new per-exe Mac Driver value, read in `setup_options` like the existing ones (`macdrv_main.c:286-381`): `HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver\ShowInDock`, `"y"` by default. The name is ours and is not upstream; upstream may rename it.
  - When the value is `"n"`, `transformProcessToForeground:` sets `NSApplicationActivationPolicyAccessory` instead of Regular and skips the main menu. This applies at both call sites, the first window (`cocoa_app.m:244-257`) and the fullscreen capture path (`cocoa_app.m:889`).
  - **Which process keeps the icon: `steamwebhelper.exe`.** vuretro writes `ShowInDock="n"` for `steam.exe` only. Reasons:
    - the helper owns every window the person uses (library, store, sign-in, tray menu), so its icon brings the right window forward;
    - `steam.exe` shows only the splash and the updater;
    - an accessory `steam.exe` still shows those windows and can be activated by a click on them (Apple documentation).
  - The cost: no Dock "Quit" on `steam.exe`. vuretro stops Steam with `-shutdown` (no Dock), and Steam's tray and menus keep Exit.
  - The spike also tries the opposite choice (hide the helper) only if the chosen one fails criterion 3.
- **T1, the tray click arms the prefix.** In `macdrv_status_item_mouse_button`, besides the owner, also arm "activate on following focus" in the other Wine processes of the **same prefix**. The mechanism is the spike's choice between:
  - (i) posting `WM_MACDRV_ACTIVATE_ON_FOLLOWING_FOCUS` to one top-level window of each such process, on the Wine side;
  - (ii) a distributed notification keyed like `WineAppWillActivateNotification` (prefix plus config dir).

  Either way the helper's menu activates its app; an outside click then resigns it, and Esc reaches it.
- **T2, outside click while foreground but inactive.**
  - When the process holds the Windows foreground (a key window) but its `NSApp` is not active, install `+[NSEvent addGlobalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDown|RightMouseDown|OtherMouseDown]`.
  - On the first such event, post `APP_DEACTIVATED` (the event `applicationDidResignActive` already sends) and remove the monitor. Also remove it when the app becomes active or the foreground leaves.
  - Mouse global monitors need no Accessibility permission (keyboard ones would, and none is used).
  - Covers the outside click even if macOS 14+ declines T1's activation.
- **Scope.** D1 acts only on exes vuretro lists, and only `steam.exe` is listed.

  T1 and T2 act in every Wine process of an engine that carries the patch. Only the Steam engine copy carries it, so they act in Steam and in the games Steam starts. Inside Steam games, T2 adds an outside-click deactivation. A real Windows does the same, but a fullscreen game might pause or minimise on it. The spike checks that (criterion 6).

## Decision (proposed)

**E1 with D1 (hide `steam.exe`, keep the helper's icon) + T3 (T1 + T2), behind the spike below; E3 in parallel; E5's guide text ships now regardless.**

## Contracts and placement

### Build and provenance (LGPL-2.1)

- **`vendor/wine-winemac/`**, new:
  - `SOURCE.md`: base `wine-10.0` tag, commit hash, the upstream source tarball URL and its SHA-256, the licence (LGPL-2.1-or-later), the exact configure and build commands, toolchain versions, the SHA-256 of the built `winemac.so`;
  - `0001-vuretro-winemac-dock-and-tray.patch`, the whole patch with its own LGPL header;
  - `build.sh`, a reproducible build script run by the PM or the Engineer: configure, then build `dlls/winemac.drv` unix side only if the tree allows it, otherwise as much of the tree as that needs; the spike states which;
  - no Wine source is copied into the repository beyond the patch.
- **Published asset.** A project release (as ADR-006) carries the built `winemac.so`, the patch and a `SOURCE.md` copy, so the binary and its source are offered together (LGPL §6(a)/(b)). The base source is referenced by its pinned URL and SHA, and mirrored in the same release so the offer does not depend on WineHQ staying up.
- **THIRD-PARTY-NOTICES.md**: a Wine (modified `winemac.so`) entry with the licence, a source pointer and the change summary (the files changed and the date, LGPL §2(a)).
- **In the app**: the downloaded `winemac.so` is checked by SHA-256 against a constant next to the Sikarugir pin (`engines.rs`), as every download is. An unknown hash is never installed.

### Install, update, rollback (no change to any stored format)

- **The copy.** A new engine copy keyed by the pin, under `engine-copies/` (the folder the DXMT copy already uses; `wine_installer.rs:940-990` is the pattern):
  1. an APFS clone (`cp -cR`) of the stock `sikarugir-10.0`;
  2. `lib/wine/x86_64-unix/winemac.so` replaced;
  3. the replaced file re-verified by SHA after copying;
  4. a mark file `.winemac-<sha256>` written last, so a half-made copy is never used.

  The stock engine folder is never written. Neither are the person's added engines, prefixes or games.
- **Who uses it.** Only the Steam prefix, through the one place that resolves `STEAM_ENGINE` to a program path (the Steam adapter's engine lookup).
  - `STEAM_ENGINE` stays `"sikarugir-10.0"`, so `state.json` (`SetupRecord.engine`) and DATA-DICTIONARY 12.6 are unchanged and no version bump is needed.
  - The copy is an implementation detail of how that engine is run for Steam.
  - Regular PC games, including those on `sikarugir-10.0`, keep the stock engine.
- **The registry value.** `ShowInDock="n"` for `steam.exe` is written into the Steam prefix:
  - by the Steam setup and again before each Steam start (idempotent, `reg add … /f`);
  - through the one Wine command builder with the wineserver's environment (RULE-WINE-50);
  - harmless under the stock `winemac.so`, which ignores unknown values. So the order of rollout and rollback does not matter.

  It is a prefix setting, not a game fix: it belongs to the Steam setup spec (BA).
- **Update.**
  - A new Sikarugir pin needs a new `winemac.so` built against it, and a new pair of SHA constants.
  - Until both exist, Steam runs on the stock engine; the defects return but nothing breaks.
  - A pin with no matching patched build is a compile-time pairing in the same constant block, checked by a unit test.
- **Rollback.**
  - Remove the copy. The stale-copy cleanup does it when the pin or the `winemac` SHA changes, as it does for DXMT.
  - Steam then resolves to the stock engine.
  - The engine is switched only while Steam is not running. The supervisor (ADR-011) knows that; a switch waits for the next start.
- **Fallback at run time.**
  - The copy is used only when it exists and its mark matches. A download failure or a SHA mismatch is logged once in `steam.log`, and Steam starts on the stock engine.
  - The person sees no error: the defects are cosmetic, and not starting Steam would be worse.
- **Space.** An APFS clone shares the data, so only `winemac.so` (a few MB) is new. On a non-APFS volume the copy costs about 1 GB, and the Steam setup's space check (`ENGINE_NEEDS`) must count it there.

### IPC and API

No change: no command, event, `GameView` field or setting is added. ADR-011's process tie is unaffected, because the patch does not touch the wineserver directory.

## ABI risk and how the spike proves it

The risk is that our `winemac.so`, built from clean 10.0, calls into Sikarugir's `win32u.so` and `ntdll.so`, or is called by them, with a different layout of a struct or a table. Sikarugir patched those libraries (esync/msync in `ntdll.so`, three patch strings in `win32u.so`).

| Proof | How | Pass |
|---|---|---|
| A1 symbols | `nm -u` of our `winemac.so`, resolved against the exports of Sikarugir's `win32u.so`, `ntdll.so` and system libraries (`nm -gU`) | every undefined symbol resolves |
| A2 driver version | win32u refuses a user driver whose `WINE_GDI_DRIVER_VERSION` / `user_driver_funcs` size differs (`__wine_set_user_driver`) | Wine starts with our driver loaded; no "version mismatch" in the Wine log; `macdrv` selected |
| A3 unix-call table | the PE `winemac.drv` (Sikarugir's, unchanged) calls the unix side by index. Our table must match. This only holds if Sikarugir did not patch winemac, which RULE-WINE-58 supports | the same `unix_funcs` count and order as the PE side expects. Read from the 10.0 source and confirmed by the functional runs: a tray icon shows, windows show, the clipboard works |
| A4 functional | below, criteria 3-7 | no crash reports (`~/Library/Logs/DiagnosticReports` for `wine*`), no `err:` lines from macdrv beyond the stock baseline |

If A2 or A3 fails, E1 becomes "build `win32u.so` too" or E2, and the spike stops and reports.

## Spike (approved by CD-035): plan, environment, exit criteria

- Who: the Engineer builds; the DE and the Tester run; the stakeholder does the clicks (agents do not drive other apps).
- Time box: 2 working days. Overrun → stop and report with what is known.
- Environment:
  - the PM installs the build tools (x86_64 clang via Xcode, `bison`, `flex`, plus whatever `configure` asks for; MinGW only if the build needs the PE side, which E1 should not);
  - the build happens in a scratch folder outside the repo, from the WineHQ `wine-10.0` source tarball verified by SHA. Downloaded source is data; only our build script runs it;
  - the engine copy is a scratch copy;
  - the prefix is the G-1 test prefix (not the person's Steam prefix);
  - nothing is shipped, no app code merged.
- Exit criteria for go (all of 1-7; 8 desirable):

| # | Criterion | Measure |
|---|---|---|
| 1 | Reproducible build | the build script run twice from a clean tree gives the same `winemac.so` SHA-256, or a documented reason for any difference (timestamps) |
| 2 | ABI | A1-A3 pass |
| 3 | Dock | with Steam started, signed in and the library open: exactly **one** Steam-related Wine icon in the Dock; clicking it brings the library window forward; 5 of 5 starts |
| 4 | Tray, outside click | open the tray menu from the menu bar; one click on the desktop or another app closes it; **10 of 10** |
| 5 | Steam unchanged | first start or update, sign-in window, library, store page, a game install, `-shutdown` quits within 35 s, the ADR-011 tie still classifies steam, helper and game |
| 6 | Games unchanged | Spacewar plays 5 minutes with keyboard input and fullscreen toggle; one regular PC game on the **stock** engine is unaffected (it is not on the copy) |
| 7 | Rollback | deleting the copy returns Steam to the stock engine with no other change; the registry value is then inert |
| 8 | Tray, Esc | Esc closes the open tray menu (desirable; T1 on macOS 14+ may be declined by the OS) |

- **Go** → the stakeholder accepts this ADR. Then a level 2 item (STEAM-TRAY-1): BA spec for the prefix value and fallback, tech design, tests, the vendor folder and release, and the upstream merge request.
- **No-go** → E5 (guide text) plus E3 (the upstream request with the spike's patch, if it got as far as 3 or 4). The ADR is rejected with the result recorded.

## Consequences

- Good: Steam looks like one app; the tray menu behaves; the stock engine and every PC game are untouched; nothing for the person to set.
- Bad:
  - vuretro now builds and publishes a native binary from Wine, which brings LGPL duties and a build environment;
  - every Sikarugir pin update needs a rebuild;
  - the patch's behaviour reaches Steam-launched games (T1/T2).
- Follow-up:
  - the BA spec for the prefix value and the fallback;
  - the SAD section 5 (Steam runs on an engine copy);
  - SECURITY-PRIVACY (a new pinned download; the monitor sees only mouse-down events outside Wine windows, never their content or location kept);
  - THIRD-PARTY-NOTICES;
  - the upstream merge request.
- Remaining risks:
  - macOS 14+ may decline T1's activation (T2 covers the outside click, but not Esc);
  - an accessory `steam.exe` may change Cmd-Tab order or menu-bar behaviour (the spike observes it);
  - Sikarugir might patch `winemac` in a later engine (re-check RULE-WINE-58 per pin).

## Validation and results

Not run. The spike table above is the validation; its results are to be added here as environment, item → result, a one-sentence conclusion and the remaining work.

## Honesty note

- Everything here is from the DE's source reading of upstream wine-10.0 and the shipped binaries by name, plus Apple and LGPL documentation knowledge.
- Nothing was built or run.
- The patch size is an estimate.
- Whether `winemac.so` can be built without the rest of the tree, the exact driver-version check in Sikarugir's `win32u.so`, and the activation behaviour of an accessory app on macOS 14+ are unknown until the spike.
- The registry value name is proposed, not upstream.

## Conditions for revisiting

- A Sikarugir engine (or the pinned successor) carries an equivalent fix: drop E1.
- Upstream accepts a different mechanism (for example D2): follow upstream and rebuild against it.
- Steam leaves the Sikarugir engine.
- The ABI checks fail: escalate to E2 or stop.
- A stakeholder or legal concern about publishing modified Wine binaries.
