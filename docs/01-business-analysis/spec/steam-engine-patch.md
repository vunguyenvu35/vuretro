---
id: SPEC-STEAM-ENGINE-PATCH
status: draft
date: 2026-12-23
author-role: ba
sources: >
  CD-035 (the stakeholder, 2026-12-23: "theo khuyến nghị, làm K1 và thử nghiệm winemac.so đã vá", option A; constraints: LGPL source
  published, no change to the user's system, nothing ships before the stakeholder approves);
  CD-037 (the stakeholder, 2026-12-23: "theo khuyến nghị, ẩn icon Steam, giữ Steam chạy nền": Q1 = A hide Steam's menu-bar icon,
  D1 + P-a2, T1/T2 dropped; Q2 = A Steam keeps running until vuretro quits, D-Q05 / REQ-STEAM-26 unchanged; Q3 = A by the
  recommendation, rule C-1);
  the stakeholder, 2026-12-23, relayed by the main session: "theo khuyến nghị, vừa thử vừa làm song song" (build in parallel with the
  trial; nothing merged before the stakeholder has seen the trial result);
  the stakeholder, 2026-12-23, relayed by the coordinator: "theo khuyến nghị, duyệt hết 4 câu spec" (Q-01..Q-04 = A);
  the stakeholder, 2026-12-23, relayed by the coordinator: "theo khuyến nghị, đóng gói sẵn winemac.so trong app" (Q-A = R2);
  docs/03-design/STEAM-TRAY-1/tech-design.md (TA, draft; sections 2, 3.1, 3.5, 11 alignment A-1..A-5, 12 Q-A, 14);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-winemac-trial.md (trial, no-click part; RULE-WINE-64..67);
  docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md (Proposed, with "Revision 2026-12-23");
  docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md;
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-tray-icon-lifecycle.md (RULE-WINE-59..63, P-a2);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md (RULE-WINE-53..58);
  docs/08-implementation/reports/engineer/2026-12-23-spike-winemac.md (r1 and r2; G-D, G-E, G-F);
  docs/01-business-analysis/spec/steam.md (approved; REQ-STEAM-04, -05, -14, -19, -21, -22, -23, -24, -25, -26);
  docs/03-design/STEAM-1/tech-design.md (sections 2.3, 3.1, 3.2, 3.3, 4.3, 4.5);
  docs/09-user-guide/PC-INSTALL.md section "Steam"; docs/04-wbs/backlog.md row STEAM-TRAY-1; ADR-006 (release precedent).
  Nothing was run by the BA. No reference source with a restricted licence was read (nothing to log in CLEANROOM-LOG.md).
links: STEAM-TRAY-1; STEAM-1; CD-035; CD-037; ADR-012; ADR-006; ADR-011; docs/01-business-analysis/spec/steam.md;
  docs/03-design/STEAM-1/tech-design.md; docs/09-user-guide/PC-INSTALL.md
---
Role: ba

# Steam on its own engine copy: one Dock icon, no menu-bar item (STEAM-TRAY-1, adopting ADR-012)

Status: **draft**. The stakeholder approves it; the BA does not. Backlog item: [STEAM-TRAY-1](../../04-wbs/backlog.md), level 2. This spec adds to the approved [steam.md](steam.md) and does not change it. Where a requirement here touches a REQ-STEAM-NN, it says so.

Sourcing labels:
- **decision**: the stakeholder's choice, quoted.
- **observation**: read in the code, the docs or the spike's build records. The BA ran nothing.
- **documentation**: Wine, Apple or LGPL knowledge reported by the Domain expert, the TA or the Engineer, not re-read by the BA.
- **hypothesis**: not confirmed. It always has a question ID (Q-NN) that settles it.

## 1. Problem and what changes

Two things the stakeholder reported on vuretro's Steam (backlog STEAM-TRAY-1; CD-035; CD-037):
1. **Two Steam icons in the Dock**, one for `steam.exe` and one for `steamwebhelper.exe` (observation, verified 2026-12-23).
2. **Steam's menu-bar item.** Its menu does not close on an outside click or on Esc (observation, the stakeholder, 2026-12-22). The item also stays from Play until vuretro quits, which the stakeholder does not want ("Tôi mong muốn icon chỉ hiện thì steam ui thực sự hiện và tắt khi steam tắt theo", 2026-12-23).

Both come from Wine's macOS driver, and no setting changes either (RULE-WINE-53, -55, -61).

What the stakeholder chose (decision, CD-037):
- Steam runs on a vuretro-made **copy** of the Sikarugir 10.0 engine. In the copy only one file differs: the macOS driver `winemac.so`, rebuilt from Wine 10.0 plus a small vuretro patch.
- The patch does two things, both switched on per program by values vuretro writes into **its own Steam prefix only**:
  - **D1**: `steam.exe` gets no Dock icon, so only Steam's window process keeps one;
  - **P-a2**: Steam's tray icon gets no menu-bar item.
- Steam keeps running in the background until vuretro quits (D-Q05, REQ-STEAM-26 unchanged).
- Constraint C-1: no Metal renderer (DXMT, D3DMetal) runs on the Steam engine copy.

## 2. Decisions already taken

| ID | Decision | Source |
|---|---|---|
| D-01 | Try a patched `winemac.so` with the stakeholder judging the result; adopt only after the stakeholder approves it. LGPL: publish the patch and the exact base source with any shipped binary. No change to the user's system. | CD-035 = A, "theo khuyến nghị, làm K1 và thử nghiệm winemac.so đã vá" |
| D-02 | Hide Steam's menu-bar icon in vuretro's Steam (D1 + P-a2). T1 and T2 are dropped. | CD-037 Q1 = A, "theo khuyến nghị, ẩn icon Steam, giữ Steam chạy nền" |
| D-03 | Steam keeps running until vuretro quits. D-Q05 and REQ-STEAM-26 are unchanged. | CD-037 Q2 = A |
| D-04 | Rule C-1: no DXMT or D3DMetal on the Steam engine copy. The missing Metal table (d1) is written only when REQ-STEAM-21 needs a Metal renderer. | CD-037 Q3 = A, taken by the recommendation and not named explicitly; the user can change it |
| D-05 | The build runs in parallel with the trial. Nothing is merged before the stakeholder has seen the trial result. | the stakeholder, 2026-12-23, "theo khuyến nghị, vừa thử vừa làm song song" (relayed by the main session) |
| D-Q01 | Q-01 = A: no automatic retry on the stock engine. A Steam that fails to start on the copy gets the existing failure message (REQ-STEAM-24). | the stakeholder, 2026-12-23, "theo khuyến nghị, duyệt hết 4 câu spec" (relayed by the coordinator) |
| D-Q02 | Q-02 = A: no "Quit Steam" action in this item. Steam quits with vuretro, or from Steam's own window menu. | same message |
| D-Q03 | Q-03 = A: accepted that the helper's Dock icon stays after Steam's window is closed, until Steam quits with vuretro. | same message |
| D-Q04 | Q-04 = A: the PM may publish a tools release (patched `winemac.so`, the patch, `SOURCE.md`, the mirrored wine-10.0 tarball, with the ADR-006 source-offer wording), after the trial go and before the merge. **Note (2026-12-23):** the TA's design then raised Q-A, how the binary reaches the app (R2 embedded, recommended; R1 tools release; R2 with a written offer only). The answer to Q-04 stays recorded as given, and is **superseded by D-QA** (R2): no tools release is used. | same message |
| D-QA | Q-A = R2: the trialled `winemac.so` is built into the macOS app (no download). The wine-10.0 source tarball is attached to the first app release that ships it. Supersedes D-Q04. | the stakeholder, 2026-12-23, "theo khuyến nghị, đóng gói sẵn winemac.so trong app" (relayed by the coordinator) |

## 3. Words

- **Stock engine**: the pinned Sikarugir 10.0 engine as vuretro downloads it (`sikarugir-10.0`). Regular PC games use it.
- **Steam engine copy** (or "the copy"): a vuretro-made copy of the stock engine in which only `winemac.so` is replaced by the patched build. Only vuretro's Steam uses it.
- **Patched build**: the `winemac.so` built by the project from the Wine 10.0 source plus the vuretro patch, paired with one stock-engine pin and verified by SHA-256. How it reaches the app is Q-A: built into the macOS app (R2, the TA's recommendation) or downloaded from a tools release (R1).
- **Steam prefix**: vuretro's Wine prefix for Steam (`<data>/native/steam/prefix`, tech design 2.1).
- **Dock values**: the two per-program Wine settings vuretro writes into the Steam prefix (REQ-STEAMPATCH-06).
- **Trial**: the functional run of ADR-012's exit criteria 3-7 (as amended on 2026-12-23) on the stakeholder's Mac. The stakeholder does the clicks.

## 4. Domain rules used

The RULE-WINE IDs are those of the named Domain-expert reports; `spec/domain-wine.md` does not exist yet (RULE-WINE-RENUM-1). The RULE-STP rules are local to this spec. I took them from the TA's and the Engineer's reports, and the Domain expert should confirm them and number them as RULE-WINE (Q-10).

| ID | Rule | Status and source |
|---|---|---|
| RULE-WINE-53 | Every Wine process starts with no Dock icon. It becomes a regular Dock app the first time it shows a window, and never goes back. So Steam gets one Dock icon per process that has shown a window. | confirmed in Wine 10.0 source; not run (DE fix paths) |
| RULE-WINE-54 | winemac's Mac Driver options can be set per program under `HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver`. | confirmed in source (DE fix paths) |
| RULE-WINE-59 | A Windows tray icon becomes a menu-bar item made inside `explorer.exe`, not inside the program that owns the icon. | confirmed in source (DE icon lifecycle) |
| RULE-WINE-60 | The menu-bar item goes when the program deletes or hides its tray icon, when the owner window is destroyed, or when `explorer.exe` ends. So Steam's item lasts as long as Steam runs. | confirmed in source; the Steam side is documentation (DE icon lifecycle) |
| RULE-WINE-61 | No Wine 10.0 setting hides winemac's menu-bar items, and the person cannot drag them away. | confirmed in source (DE icon lifecycle) |
| RULE-WINE-63 | A winemac patch can hide a tray icon by keeping its record with no menu-bar item (the existing hidden path) and reporting it as handled. | confirmed in source; built in r2, not run (DE icon lifecycle; Engineer r2) |
| RULE-WINE-58 (corrected) | The DE report said the shipped Sikarugir `winemac.so` matches upstream 10.0. **That is wrong for `sikarugir-10.0`.** The shipped file also exports a 25-entry Metal function table (`macdrv_functions`) that DXMT's `winemetal.so` looks up by name. Our build does not export it. | observation by the Engineer (spike r1, `nm`) and the TA (ruling); supersedes the DE's reading. See Q-10 |
| RULE-STP-01 | The values D1 and P-a2 read are ignored by the stock `winemac.so`, so writing them into a prefix that runs on the stock engine has no effect. | documentation (ADR-012, "unknown values are ignored"); to be shown by trial step 2 (AC-07). Hypothesis until then, Q-07 |
| RULE-STP-02 | P-a2 reads its value only when the tray icon is added (`NIM_ADD`). A value written while Steam runs takes effect at Steam's next start. | observation (Engineer r2, G-F; read in the patch) |
| RULE-STP-03 | Steam games inherit `steam.exe`'s engine and environment. On the copy they therefore run on the copy, with the engine's default renderer (wined3d). | observation (tech design section 8; TA ruling section 1) |
| RULE-STP-04 = RULE-WINE-64 | The window that owns Steam's tray icon belongs to `steam.exe`, not `steamwebhelper.exe`. Steam adds the icon twice with the same window and id; both were hidden. | **confirmed by run** (DE trial, `trace+systray`, 2 of 2, Steam build 1797451042, one Mac); Q-05 answered |
| RULE-WINE-65 | With `ShowInDock=n` for `steam.exe`, only the main `steamwebhelper.exe` is a Foreground (Dock) app; `steam.exe` is UIElement. | **confirmed by run** (DE trial, `lsappinfo`, 3 of 3 starts on the copy; one Steam icon in the Dock capture of one run) |
| RULE-WINE-66 | A `winemac.so` built from clean wine-10.0 loads under Sikarugir 10.0 with no driver-version mismatch, and its tray code reads a process image name across WoW64. | **confirmed by run** (DE trial, 2 traced runs plus 1 plain), for this pin only |
| RULE-STP-05 | A new Sikarugir pin may change its own `winemac.so`. Each new pin therefore needs check A5 (compare the exports of the shipped and our `winemac.so`, and rule on each difference) together with A1-A3. | observation (ADR-012 revision; the fact for 10.0 is RULE-WINE-58 corrected) |

## 5. Requirements

### 5.1 What the person sees

- **REQ-STEAMPATCH-01** (decision; source: CD-035, CD-037 Q1): While vuretro's Steam runs, the Dock shows **at most one** Steam icon.
  - The icon that stays belongs to Steam's window process (`steamwebhelper.exe`). Clicking it brings Steam's window forward (ADR-012 D1, observation).
  - Games started by Steam keep their own Dock icon, as today. That icon is the game's, not Steam's.
  - Before Steam shows any window (for example a Play with `-silent` and a saved login), there may be no Steam Dock icon at all. That is accepted (CD-037: Steam is reached through Open Steam).
  - The helper's Dock icon stays after the person closes Steam's window, until Steam quits (RULE-WINE-53). Accepted (D-Q03). What a click on it does then is **hypothesis**, Q-06.
- **REQ-STEAMPATCH-02** (decision; source: CD-037 Q1): vuretro's Steam never puts an item in the macOS menu bar: not at start, not while Steam's window is open, not while a game runs, and not while Steam sits in the background.
  - The stuck Steam tray menu (STEAM-TRAY-1's first defect) can no longer happen, because there is no Steam menu-bar item to open.
  - Tray icons of other programs in the Steam prefix (for example a game's launcher) still show, with stock behaviour (P-a2 is per owner program; P-a1 not chosen, TA ruling).
- **REQ-STEAMPATCH-03** (decision; source: CD-037 Q1; REQ-STEAM-14): The person reaches Steam through vuretro's **Open Steam**, or through Steam's Dock icon when it is there. Open Steam must bring Steam's window up whether Steam is stopped, running in the background with no window, or running a game.
  - What is lost: the tray menu shortcuts (Library, Store, Friends, Exit Steam) and Steam's tray status. Accepted by CD-037. A separate "Quit Steam" in vuretro is not part of this item (D-Q02).
- **REQ-STEAMPATCH-04** (decision; source: CD-037 Q2; REQ-STEAM-19, -26): Steam's lifecycle is unchanged.
  - Steam is started only when needed, keeps running after Stop and after a game ends, and is closed when vuretro quits: Steam's own shutdown first, the prefix's wineserver after.
  - No Steam or Wine process of the Steam setup is left after vuretro has quit.
  - Hiding `steam.exe` from the Dock removes its Dock "Quit". vuretro does not use it.
- **REQ-STEAMPATCH-05** (decision; source: CD-035, ADR-012 criteria 5-6): Steam and its games behave as before. The patch changes only the Dock icon of `steam.exe` and whether Steam's tray icon becomes a menu-bar item.
  - Unchanged: Steam's first start and self-update, sign-in in Steam's window, library, store page, game install and uninstall in Steam, Play from vuretro with the wait card, the lock, play time, Stop, the process tie of ADR-011, and the keyboard-focus behaviour of STEAM-KEYFOCUS-1.
  - A Steam game keeps keyboard input, draws, and toggles fullscreen as on the stock engine.

### 5.2 Automatic, and only for vuretro's Steam

- **REQ-STEAMPATCH-06** (decision; source: AGENT.md "no manual configuration", ADR-012, Engineer r2 G-D): vuretro writes these two values into the **Steam prefix** and nowhere else:

  | Key | Value name | Data |
  |---|---|---|
  | `HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver` | `ShowInDock` | `n` (REG_SZ) |
  | `HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver` | `ShowTrayIcon` | `n` (REG_SZ) |

  - The names are fixed by this spec. They match the r2 build and are vuretro's own, not upstream (Engineer r2, G-D; the DE's list form `HideTrayFor` is not used: a per-program value needs no parsing and matches D1).
  - They are written before every start of `steam.exe` while Steam is not running (a cold start by Open Steam, Play, Uninstall in Steam, or the end of setup). They are not written on a hand-off to a Steam that already runs: P-a2 reads its value only when the icon is added (RULE-STP-02), so a write then would do nothing (TA design, alignment A-3). Writing them again when they are already set changes nothing.
  - They go through the one command builder of the Steam path, with the Steam environment (tech design 3.2).
  - The trial confirmed that `steam.exe` owns Steam's tray icon (RULE-WINE-64, Q-05 answered), so no value is written for `steamwebhelper.exe`. If a later Steam build moves the icon, REQ-STEAMPATCH-14 applies.
  - A failure to write them is logged in `steam.log` and does not stop Steam from starting (the defects come back for that run; nothing breaks).
- **REQ-STEAMPATCH-07** (decision; source: CD-035 "no change to the user's system", ADR-012): The patched part reaches vuretro's Steam only.
  - The stock engine folder is never written.
  - No other engine, no other Wine prefix (each imported game's own prefix), no game's files and no Wine registry of another prefix are changed.
  - Regular PC games, including those on `sikarugir-10.0`, keep running on the stock engine.
  - Nothing is written outside vuretro's data folder: no system setting, no login item, no macOS preference, no file under `~/Library` outside the data folder, and no Steam for Mac file (REQ-STEAM-11).
- **REQ-STEAMPATCH-08** (decision; source: ADR-012 "The copy", "Who uses it"): vuretro makes the Steam engine copy by itself.
  - The copy holds the stock engine's files with only `winemac.so` replaced by the patched build. It is checked by SHA-256 after copying and marked usable only when complete (a half-made copy is never used).
  - **Clone or nothing** (TA design, alignment A-1). The copy shares the stock engine's data, so only a few MB are new (observation, spike step 4; TA budget ≤ 10 MB). Where the disk cannot share the files (a volume that is not APFS), no copy is made and Steam runs on the stock engine (REQ-STEAMPATCH-10). A full 1 GB copy is never made, so the Steam setup's space check (REQ-STEAM-05) does not change.
  - The copy lives in its own folder of vuretro's data folder, `native/steam-engine/<pin>-<sha12>/`. It is never listed as an engine, and it is outside `engine-copies/`, whose DXMT cleanup must never remove it (TA design 3.1, alignment A-2).
  - When it is made (Q-08, answered by the TA design 3.5): at the engine step of Steam setup, and at every cold Steam start before the values and `steam.exe`, synchronously. When the copy is already there this costs ≤ 15 ms. The first time per pin it costs the clone, budget ≤ 3 s, once per Mac. A start never waits longer: any failure means the stock engine for that run.
  - Making the copy never makes a Steam start fail (REQ-STEAMPATCH-10).
  - The person sees no extra step, prompt, progress or setting for it.
- **REQ-STEAMPATCH-09** (decision; source: ADR-012 "Who uses it"; tech design 3.3): The stored engine name of the Steam setup stays `sikarugir-10.0`. `state.json` and every other stored format are unchanged, and nothing needs a version bump or a migration step. The copy is an implementation detail of how that engine is run for Steam.

### 5.3 Fallback, verification and the existing Steam

- **REQ-STEAMPATCH-10** (decision; source: ADR-012 "Fallback at run time"; the caller's brief): Steam starts on the **stock engine**, with no error shown to the person, when any of these holds:
  - the patched build for the current pin is not in the app (no pairing, REQ-STEAMPATCH-13);
  - the patched file's SHA-256 does not match the pinned value (an unknown file is never installed), or the stock engine's own `winemac.so` is not the expected one;
  - the copy is missing, half-made, or its mark does not match the pinned SHA;
  - the copy cannot be made (the disk cannot share the files, or a write fails);
  - the support override `VURETRO_STEAM_ENGINE=stock` is set (TA design 14; diagnosis only, not in the UI);
  - only if Q-A = R1 (download): the download failed or the network is off.

  In each case:
  - the two defects come back for that run (two Dock icons, the menu-bar item) and nothing else changes;
  - one line in `steam.log` names the reason (no hash or raw output in any message to the person, REQ-STEAM-24);
  - a later cold Steam start tries again. Only if Q-A = R1: a failed download is tried at most once per vuretro session, so the network is not hit at every start (Q-09: the TA agrees under R1; moot under R2).
  - A Steam that does not start or ends within seconds **on the copy** follows the existing failure path (REQ-STEAM-24), with no automatic retry on the stock engine (D-Q01). The log says Steam ran on the copy.
- **REQ-STEAMPATCH-11** (decision; source: ADR-012 "Rollback"): The engine is never switched under a running Steam.
  - The switch (stock to copy, or copy to stock) takes effect at the next Steam start.
  - With Steam running, preparing or removing the copy does not touch the running processes.
- **REQ-STEAMPATCH-12** (decision; source: the caller's brief "existing Steam installs move over automatically"; REQ-STEAM-07, -10): A Steam setup made before this change moves over by itself.
  - Given a Steam setup made by an earlier vuretro, with a saved login, When the person uses Open Steam or Play after updating vuretro, Then Steam starts on the copy (once it is ready) with the values written, and the person does not set up Steam again, does not sign in again, and loses no game.
  - The first cold start after the update makes the copy (≤ 3 s, REQ-STEAMPATCH-08) and runs on it. It runs on the stock engine only on a fallback of REQ-STEAMPATCH-10. The clone keeps the engine's file dates, so Wine does not show its "configuration is being updated" window on the switch (TA design; to be seen at AC-A1).
  - A vuretro downgraded to a build without this change runs the same Steam setup on the stock engine. The values left in the prefix are ignored there (RULE-STP-01).

### 5.4 Engine updates, Steam updates, and the Metal rule

- **REQ-STEAMPATCH-13** (decision; source: ADR-012 "Update", revision A5): Each stock-engine pin is paired with at most one patched build, and with that build's SHA-256.
  - A new Sikarugir pin ships with the Steam engine copy only after the team has a patched build for it that passed A1 (symbols), A2 (driver version), A3 (unix-call table), A5 (exports compared, every difference ruled by the TA) and the trial criteria on that pin.
  - Until then, the pin ships with no pairing and Steam runs on the stock engine (REQ-STEAMPATCH-10). The defects come back; nothing breaks.
  - A pin that has no matching patched build is caught before release by an automated check.
  - When the pin or the patched SHA changes, the old copy is removed by the Steam copy's own cleanup (only marked copies and unfinished work folders in `native/steam-engine/`), and a new one is made.
- **REQ-STEAMPATCH-14** (decision; source: REQ-STEAM-22; RULE-STP-04; ADR-012): Steam's own client updates are not pinned or blocked (REQ-STEAM-22).
  - Steam's updates do not remove the values (they live in Wine's part of the prefix registry, not in Steam's files: documentation, Q-07).
  - If a Steam update renames `steam.exe` or moves the tray icon to another program, the menu-bar item or the second Dock icon comes back. The patch fails open and shows them, and Steam keeps working. This is detected by the person or a later trial, not by vuretro, and is fixed by revising REQ-STEAMPATCH-06.
- **REQ-STEAMPATCH-15** (decision; source: CD-037 Q3 = A, rule C-1; TA ruling): No Metal renderer (DXMT, D3DMetal) is installed into the Steam prefix or combined with the Steam engine copy.
  - Steam and its games run with the engine's own `d3d11.dll` and `dxgi.dll` (wined3d), as they do today.
  - Any design that brings a Metal renderer to Steam games (REQ-STEAM-21, slice S2) must first add the Metal table to the patch (TA route d1, or c), and must add the check "a DXMT game draws on the copy". Until then, REQ-STEAM-21 stays on the engine default.

### 5.5 Removal

- **REQ-STEAMPATCH-16** (decision; source: REQ-STEAM-25; ADR-012 "Rollback"): Remove Steam also removes the Steam engine copy (`native/steam-engine/`), and, only if Q-A = R1, any downloaded patched build kept for it. Nothing else changes:
  - the stock engine stays, because other games may use it;
  - play-time records stay (REQ-STEAM-25).
  - The deletion uses guarded paths only (never an empty or root path; the folder must be the copy vuretro made, identified by its mark).
  - The space vuretro shows for Steam (REQ-STEAM-23) and the freed space in Remove Steam's confirmation count the copy only for the space it really takes on disk (a few MB on APFS). How this is measured is the TA's (Q-08).
- **REQ-STEAMPATCH-17** (decision; source: CD-035 "no change to the user's system"): Deleting vuretro's data folder (uninstalling vuretro) leaves nothing of this change behind. The copy, the downloaded build and the values all live in that folder.

### 5.6 Licence and provenance

- **REQ-STEAMPATCH-18** (decision; source: CD-035 constraint, ADR-012 "Build and provenance", LGPL-2.1 sections 2, 4, 6 as read by the TA): Every shipped patched build comes with its source, as the LGPL asks:
  - `vendor/wine-winemac/` in the repository holds:
    - `SOURCE.md`: the base `wine-10.0` tag, the upstream tarball URL and its SHA-256, the licence (LGPL-2.1-or-later), the exact configure and build commands including the `ac_cv_mabi_ms=yes` override (Engineer G-B), toolchain versions, and the SHA-256 of the built `winemac.so`;
    - the whole patch, with its own LGPL header;
    - the build script.
  - No other Wine source file is copied into the repository.
  - How the binary and its source reach people: **R2, decided** (D-QA). The options offered were:
    - **R2** (TA's recommendation): the trialled `winemac.so` is kept in `vendor/wine-winemac/` and built into the macOS app only. A mirror of the base source tarball is attached to the first app release that ships it, so the offer does not depend on WineHQ staying up.
    - **R1**: a tools release carries the built `winemac.so`, the patch, `SOURCE.md` and the mirrored tarball side by side, and the app downloads and checks it. The stakeholder already allowed the PM to publish such a release after the trial go and before the merge (D-Q04).
    - **R2 without the mirror**: as R2, with a written offer of the source only.
  - `THIRD-PARTY-NOTICES.md` gets a Wine entry (modified `winemac.so`): the licence, where the source is, which files were changed, and the date.
  - The build is reproducible: two clean runs of the build script give the same SHA-256, or a recorded reason for any difference.
  - The patch is original work for vuretro. No code is ported from CrossOver or any other tree (TA route a, not chosen).
- **REQ-STEAMPATCH-19** (decision; source: CD-035, ADR-012 E3): Offering the patch upstream (to Wine, and to Sikarugir) is done in parallel and is not a condition of this item. When a Sikarugir engine carries an equivalent fix, this item's copy is retired (ADR-012 "Conditions for revisiting"). Asking Sikarugir for their `winemac` source (TA route c) is also done in parallel.

### 5.7 Gate

- **REQ-STEAMPATCH-20** (decision; source: D-05, CD-035, CD-037; AGENT.md hard rules): Nothing of this item is merged into `main` before **all** of these hold:
  1. the trial has run, and its result has been shown to the stakeholder;
  2. the stakeholder has said go (which also accepts ADR-012);
  3. the stakeholder has approved this spec;
  4. the Tester has declared PASS.

  The build may go on in parallel before 1-3 (D-05). If the trial fails a criterion of section 6.2, the item goes back to the stakeholder with the result, and ADR-012's no-go path applies (E5 guide text, E3 upstream).

## 6. Acceptance criteria

### 6.1 Automated (no Wine, no Steam, no network; the Tester derives the cases, the Engineer writes them first)

| ID | Covers | Check |
|---|---|---|
| AC-01 | REQ-STEAMPATCH-06 | Every cold start of `steam.exe` (Open Steam, Play, Uninstall in Steam, end of setup, with Steam not running) writes `ShowInDock=n` and `ShowTrayIcon=n` under `AppDefaults\steam.exe\Mac Driver` **before** it starts `steam.exe`, through the Steam command builder with the Steam `WINEPREFIX`. A hand-off to a running Steam writes nothing. A write failure is logged and the start goes on. |
| AC-02 | REQ-STEAMPATCH-07 | No command built for an imported game's prefix, and no other code path, writes either value. A fixture stock-engine folder is byte-identical (SHA of every file and link) after making, using and removing the copy. |
| AC-03 | REQ-STEAMPATCH-07, -08 | Only the Steam path's engine lookup can return the copy. The engine chosen for every regular PC game, including one set to `sikarugir-10.0`, is the stock engine. |
| AC-04 | REQ-STEAMPATCH-08, -10 | With a fixture engine and a fixture patched build: a copy is marked usable only after the replaced file's SHA matches. A copy with no mark, a wrong mark or a half-made copy is not used, and the Steam start resolves to the stock engine with one log line. |
| AC-05 | REQ-STEAMPATCH-10 | A SHA mismatch, no pairing for the pin, a volume that cannot clone, a write failure, and the override `VURETRO_STEAM_ENGINE=stock` each give: Steam starts on the stock engine, no message to the person, one `steam.log` line with the reason, and no full copy is ever made. Only if Q-A = R1: a failed download gives the same, with at most one download attempt per session. |
| AC-06 | REQ-STEAMPATCH-11 | With Steam reported running, no copy is made, replaced or removed under it, and the engine choice changes only at the next start. |
| AC-07 | REQ-STEAMPATCH-09, -12 | A `state.json` written by the previous version is read unchanged, the setup is not redone, and its `engine` stays `sikarugir-10.0`. |
| AC-08 | REQ-STEAMPATCH-13 | A unit test fails if the stock-engine pin has a patched-build constant from another pin, or a pairing without a SHA. A pin change or a patched-SHA change leads the Steam copy's cleanup to remove the old copy. The DXMT copy cleanup and the storage cleanup never touch `native/steam-engine/`. |
| AC-09 | REQ-STEAMPATCH-15 | No Steam setup or start step installs DXMT or D3DMetal files into the Steam prefix, or sets a DXMT/D3DMetal override or environment in it. |
| AC-10 | REQ-STEAMPATCH-16 | Remove Steam deletes the copy (and, if Q-A = R1, the cached patched build) with a guarded path, leaves the stock engine and play time, and refuses to delete a folder that is not the marked copy. |
| AC-11 | REQ-STEAMPATCH-18 | (reading review, no test) `vendor/wine-winemac/` and `THIRD-PARTY-NOTICES.md` hold every item of REQ-STEAMPATCH-18 for the route Q-A chooses; the SHA in `SOURCE.md` equals the SHA constant in the app (and, under R2, the SHA of the file built into the app). |

### 6.2 Trial (on the stakeholder's Mac; the team runs the commands, the stakeholder only clicks and looks)

Source: ADR-012 exit criteria as amended on 2026-12-23; Engineer r2 trial steps. The spike trial runs on the scratch copy and the **G-1 test prefix**, never the person's Steam prefix.

| ID | ADR criterion | Given / When / Then | Pass |
|---|---|---|---|
| AC-T1 | 1 | Given the build script, When it runs twice from a clean tree, Then both `winemac.so` files have the same SHA-256 | done in r2 (`09d30282…a404`); re-run for any later patch |
| AC-T2 | 2, A1-A3, A5 | Given our build and the shipped engine, When the symbol, driver-version, call-table and export checks run, Then every import resolves, version 102 / 0x4b8 match, the call table matches, and the only export difference is `macdrv_functions` (ruled under C-1). At run time: no "version mismatch" in the Wine log, and `err:` lines on the copy are no more than on the stock engine | static half done in r2. Runtime half: **no version mismatch, confirmed** (DE trial: 2 traced runs plus 1 plain; no mac-driver `err:` line). The `err:` comparison with the stock engine is **open** (no stock DS run yet) |
| AC-T3 | 3 | Given Steam started on the copy, signed in, library open, When the stakeholder looks at the Dock, Then exactly **one** Steam-related Wine icon shows, and clicking it brings the library window forward | **5 of 5** starts. So far (DE trial, no clicks): one Foreground Steam app (`steamwebhelper.exe`) and `steam.exe` UIElement, 3 of 3 starts by `lsappinfo`; one Steam icon in one Dock capture. Open: signed in with the library open, the click, and 5 starts seen by the stakeholder |
| AC-T4 | 4 (amended) | Given Steam on the copy, When it runs from start to `-shutdown`, without a game (5 starts) and with Spacewar running (1 run), Then **no Steam item** is in the menu bar at any time, and Open Steam while the game runs brings Steam's window up | 5 of 5 plus the game run; another program's tray icon in the prefix, if one is at hand, still shows. So far: hidden in 2 of 2 traced runs with no game, and no Steam item in one menu-bar capture. Open: the stakeholder's looks, the game run, Open Steam during a game |
| AC-T5 | 5 | Given Steam on the copy, When the stakeholder uses sign-in, library, store page, and uninstalls and reinstalls Spacewar, Then each works as on the stock engine; `-shutdown` ends `steam.exe` within 35 s; every Steam and game process holds the prefix's server directory (ADR-011) | all pass |
| AC-T6 | 6 (amended) | Given Spacewar started with `-applaunch 480` on the copy, When the stakeholder plays 5 minutes and toggles fullscreen, Then keys work, the window draws, and fullscreen toggles; the game's `d3d11.dll` and `dxgi.dll` are the engine's builtins and no `winemetal` is loaded; one regular PC game on the stock engine is unaffected | all pass |
| AC-T7 | 7 | Given the same prefix with both values present, When Steam runs on the **stock** engine, Then it looks as before the change (two Dock icons and the menu-bar item): the values are inert there (RULE-STP-01) | pass |
| AC-T8 | A4 | Across all runs, no new crash report for `wine*` or `steam*` in `~/Library/Logs/DiagnosticReports` | none |
| AC-T9 | (observations; recorded, not pass/fail) | Record: who owns the tray icon (the `owner … exe …` trace line, Q-05: **recorded, `steam.exe`**, RULE-WINE-64); what a click on the helper's Dock icon does after Steam's window is closed (Q-06); Cmd-Tab order with `steam.exe` as an accessory; whether Steam's splash and updater windows still show and can be clicked | recorded in the trial report |

### 6.3 Acceptance on the app build (after the stakeholder's go and the Tester's PASS; the stakeholder on their Mac, their own Steam setup)

| ID | Covers | Given / When / Then |
|---|---|---|
| AC-A1 | REQ-STEAMPATCH-12 | Given the stakeholder's existing Steam setup and saved login, When they update vuretro and use Open Steam, Then Steam opens with no new setup and no sign-in and no "Wine configuration is being updated" window, all installed games are still in the library, and the Dock shows one Steam icon and the menu bar no Steam item; the log shows the copy was made in ≤ 3 s |
| AC-A2 | REQ-STEAMPATCH-01..05 | Given Steam on the copy, When the stakeholder plays one Steam game from vuretro and presses Stop, Then the game takes keys without a click (STEAM-KEYFOCUS-1), Stop ends it, Steam stays running with no menu-bar item, and Open Steam brings Steam's window up |
| AC-A3 | REQ-STEAMPATCH-04 | Given Steam running in the background, When vuretro quits, Then no Steam or Wine process of the Steam setup remains (Activity Monitor), as in R-4 |
| AC-A4 | REQ-STEAMPATCH-07 | Given one imported Windows game, When it is played after the change, Then it runs as before on its own engine (a log line or `ps` shows the stock engine path, never the copy) |

## 7. Edge cases

| Case | Expected | Requirement |
|---|---|---|
| Steam updates itself | the values stay; the copy stays; Steam keeps working. If Steam moves its tray icon or renames `steam.exe`, the icon or second Dock icon comes back (fail open) | REQ-STEAMPATCH-14 |
| vuretro updates the Sikarugir pin | old copy removed; new copy only if a patched build for the new pin passed A1-A3, A5 and the trial; otherwise Steam on stock | REQ-STEAMPATCH-13 |
| No usable patched build (no pairing, SHA mismatch; under R1 also offline or release missing) | Steam on stock, one log line, tried again at a later cold start (under R1, a download at most once per session) | REQ-STEAMPATCH-10 |
| Copy half-made (app quit or crashed while copying) | never used; made again at a later start | REQ-STEAMPATCH-08, -10 |
| Data folder on a volume that cannot clone (not APFS) | no copy is made; Steam always on stock; no space-check change | REQ-STEAMPATCH-08, -10 |
| Support override `VURETRO_STEAM_ENGINE=stock` | Steam on stock with the reason `override` in the log; without it, the next cold start is on the copy | REQ-STEAMPATCH-10 |
| Steam running when the copy becomes ready | used at the next Steam start, never under the running Steam | REQ-STEAMPATCH-11 |
| A game started by Steam shows its own tray icon | the icon shows (P-a2 hides only icons owned by listed programs) | REQ-STEAMPATCH-02 |
| A Steam game needs DXMT or D3DMetal | not offered (C-1); the game runs on wined3d as today, or fails as it would today | REQ-STEAMPATCH-15 |
| Remove Steam | the copy (and under R1 the cached build) goes with the Steam setup; the stock engine stays | REQ-STEAMPATCH-16 |
| vuretro uninstalled (data folder deleted) | nothing left elsewhere | REQ-STEAMPATCH-17 |
| vuretro downgraded | the same Steam setup runs on stock; the values are ignored | REQ-STEAMPATCH-12 |
| vuretro killed by force | as today: Steam keeps running until the next vuretro start and quit (tech design 4.5); the copy is unaffected | REQ-STEAMPATCH-04 |

## 8. Non-goals

- Showing Steam's menu-bar item only while a Steam window is visible (P-b, not chosen, CD-037).
- Fixing tray menus of other programs in the Steam prefix (T1/T2 dropped, CD-037; kept as a recorded variant, brought back only if a run shows a stuck menu there).
- Quitting Steam after a game (CD-037 Q2 = B, not chosen).
- A setting in the UI to choose the Steam engine or to turn the patch off. The TA's environment variable `VURETRO_STEAM_ENGINE=stock` is a support switch for diagnosis only (TA design 14). It is not shown to the person and is not a setting. A visible override is a later item.
- The Metal table, DXMT or D3DMetal for Steam games (C-1, until REQ-STEAM-21 needs it).
- Changing the stock engine, regular PC games, other engines, or the Wine Staging Metal defect (WINE-STAGING-METAL-1, its own item).
- A "Quit Steam" action in vuretro (D-Q02).

## 9. Architecture

The architecture **changes**. The change is the one ADR-012 describes, as detailed by the TA's design (`docs/03-design/STEAM-TRAY-1/tech-design.md`), and this spec adds no other:
- vuretro builds a native binary derived from Wine (`vendor/wine-winemac/`, LGPL duties). It reaches the app either built into the macOS app (R2) or as a SHA-pinned download from a tools release (R1); this is Q-A;
- the binary is paired with the engine pin and checked by SHA-256 in either route;
- Steam runs on an APFS clone of the stock engine in `native/steam-engine/<pin>-<sha12>/`, outside `engine-copies/` (clone or nothing);
- a support environment variable (`VURETRO_STEAM_ENGINE=stock`) for diagnosis.

No stored format, IPC command, event, `GameView` field or setting is added (ADR-012 "IPC and API"; REQ-STEAMPATCH-09). ADR-012 is **Proposed**. It becomes Accepted with the stakeholder's go after the trial (REQ-STEAMPATCH-20). Follow-ups for the TA, from ADR-012: SAD section 5 (Steam runs on an engine copy), SECURITY-PRIVACY (an embedded or downloaded, SHA-checked Wine part; values written into the Steam prefix only), and the SAD's data-directory entry for `native/steam-engine/`. All are listed in slice S3 of the TA's design.

## 10. Open questions

### 10.0 For the stakeholder: Q-A closed 2026-12-23

**Q-A. How the patched `winemac.so` reaches the app** (raised by the TA, tech design section 12). **Closed: R2** (D-QA), "theo khuyến nghị, đóng gói sẵn winemac.so trong app" (the stakeholder, 2026-12-23, relayed by the coordinator). Q-04 / D-Q04 (tools release) is superseded and not used. Every "only if Q-A = R1" clause in sections 5-7 therefore does not apply. The table is kept as the record of what was offered.

| Option | What | Pros | Cons |
|---|---|---|---|
| **R2** (TA's recommendation) | The trialled file is kept in the repository with its patch and build script, and built into the macOS app. A copy of the Wine 10.0 source is attached to the first app release that ships it | People get exactly the file that was tried; works offline; no extra release to publish before the merge; fewer failure cases | A 0.5 MB binary in the repository per revision; the macOS app is 0.5 MB larger; the Wine source offer goes with app releases |
| R1 | A separate tools release carries the file, the patch and the Wine source (as for cabextract); the app downloads and checks it. Already allowed by D-Q04 | The precedent already accepted; no binary in the repository | A release to publish before each merge that changes it; a download that can fail (Steam then shows the old icons until a retry) |
| R2 without the source mirror | As R2, with a written offer of the source (on request through the repository's issues) | Nothing to attach | The offer depends on WineHQ keeping the tarball, or on a request being answered |

Recommendation (TA; the BA agrees): **R2**. It ships the tested bytes, removes a failure path, and needs no publication to merge. The requirements in sections 5-7 already hold for either route: the download-only parts are marked "only if Q-A = R1".

### 10.1 For the stakeholder: closed 2026-12-23
All four were answered on 2026-12-23 with "theo khuyến nghị, duyệt hết 4 câu spec" (relayed by the coordinator). Each took option A, the recommendation (D-Q01..D-Q04 in section 2). The tables below are kept as the record of what was offered.

| Question | Closed with | Decision |
|---|---|---|
| Q-01 | A | No auto-retry on stock; existing failure message (D-Q01) |
| Q-02 | A | No Quit Steam action in this item (D-Q02) |
| Q-03 | A | The helper's Dock icon stays until Steam quits (D-Q03) |
| Q-04 | A | The PM publishes the tools release after the go, before the merge (D-Q04). **Superseded** by Q-A = R2 (D-QA): no tools release |

**Q-01. If Steam fails to start on the copy, should vuretro retry on the stock engine by itself?**

| Option | What happens | Pros | Cons |
|---|---|---|---|
| A | No automatic retry. The existing failure message shows (REQ-STEAM-24), and the log says Steam ran on the copy | Simple; the failure is visible and can be diagnosed; matches REQ-STEAM-22 ("no fallback engine") | If a future Steam update breaks only the copy, Steam stays broken until the team ships a fix |
| B | On a start failure on the copy, the same start is retried once on the stock engine. The log records it, and the next start tries the copy again | Steam keeps working whatever happens to the copy | Every start waits twice as long while the copy is broken; the defects come back silently; more logic to test |

Recommendation: **A**. The patch only changes the Dock and the menu bar, so a failure only on the copy is unlikely, and the trial checks Steam's start 5 of 5. B can be a later item if it is ever seen.

**Q-02. Without the menu-bar item, should vuretro get its own "Quit Steam"?**

| Option | What happens | Pros | Cons |
|---|---|---|---|
| A | No. Steam quits when vuretro quits (D-Q05), or from Steam's own window menu (Steam > Exit; documentation, not tried) | No new UI; matches D-Q05 | No one-click way in vuretro to stop Steam alone |
| B | Yes, as a separate backlog item (Designer screen spec, small code) | One click to stop Steam and free memory | New UI to design; outside ADR-012 |

Recommendation: **A** for this item. Log B as New only if the stakeholder wants it.

**Q-03. The helper's Dock icon stays after Steam's window is closed, until vuretro quits (RULE-WINE-53). Accept?**

| Option | What happens | Pros | Cons |
|---|---|---|---|
| A | Accept. One Steam icon in the Dock while Steam runs, even with no window | No extra patch; the icon is a way back to Steam | A Dock icon while Steam sits in the background |
| B | Also hide it when no Steam window is visible (a new patch part) | The Dock matches what is on screen | Needs a window heuristic and polling, like P-b, which CD-037 did not choose; not estimated |

Recommendation: **A**. The trial records what clicking the icon does when no window is open (Q-06).

**Q-04. Publishing the patched build: may the PM publish a project release with the binary and its source?** This is a publishing act, which the stakeholder decides (AGENT.md).

| Option | What | Pros | Cons |
|---|---|---|---|
| A | A tools release in the vuretro repository (as ADR-006 did for cabextract, `tools-cabextract-1.12`). It carries `winemac.so`, the patch, `SOURCE.md` and the mirrored Wine 10.0 tarball, with the same source-offer wording as ADR-006. Published by the PM after the go, before the merge | Follows a precedent the stakeholder already accepted; a URL vuretro controls; the LGPL offer sits next to the binary | Needs the repository's release assets to be downloadable by users (not checked, as in ADR-006); one upload per pin |
| B | Put `winemac.so` inside the app bundle; the source in `vendor/` and in the release only | No download; the "missing build" case becomes rare | The app then distributes a Wine binary in every bundle, Windows and Linux builds included unless excluded; differs from ADR-012 (needs the TA) |

Recommendation: **A**, as ADR-012 proposes.

### 10.2 For the trial (Domain expert and Tester; settled by observation)

- Q-05: **Answered 2026-12-23** (DE trial, `trace+systray`, 2 of 2): `steam.exe` owns Steam's tray icon (RULE-WINE-64). REQ-STEAMPATCH-06 stands as written.
- Q-06: With `steam.exe` an accessory and Steam's window closed, what does a click on the helper's Dock icon do (nothing, reopen the window, or something else)? What does the Dock "Quit" on the helper icon do? Recorded in AC-T9; it only changes the user-guide text.
- Q-07: Confirm RULE-STP-01 (the values are inert on the stock engine; AC-T7) and that Steam's updates never remove values under `HKCU\Software\Wine\AppDefaults` (REQ-STEAMPATCH-14).

### 10.3 For the TA

- Q-08: **Answered** (TA design 3.5, 8): the copy is made at setup's engine step and at every cold Steam start, synchronously: ≤ 15 ms when it is there, ≤ 3 s for the first clone, once per pin. Real disk use is ≤ 10 MB per copy. Under R2 no build is downloaded or cached. Written into REQ-STEAMPATCH-08. How the space line counts the clone (REQ-STEAMPATCH-16) follows the TA's design.
- Q-09: **Answered** (TA design 11): moot under R2. Under R1, one download attempt per session is right.

### 10.4 For the Domain expert

- Q-10: Number RULE-STP-01, -02, -03 and -05 as RULE-WINE rules (RULE-STP-04 is now RULE-WINE-64) when `spec/domain-wine.md` is created (RULE-WINE-RENUM-1), and record RULE-WINE-58 as corrected. Note for the PM: the approved [keyfocus.md](keyfocus.md) section 2 still cites the old RULE-WINE-58 ("matches upstream 10.0"). Its requirements do not depend on the Metal table, but the line is now wrong. It should be corrected through the PM, not silently.

## 11. Documentation

- `docs/09-user-guide/PC-INSTALL.md`, section "Steam": after the merge, the known issue "Steam's menu-bar menu does not close" is replaced by a short note: vuretro's Steam shows one Dock icon and no menu-bar item; Steam is reached through Open Steam; Steam quits with vuretro. The fallback is stated plainly: if the patched part cannot be used, Steam shows two Dock icons and a menu-bar item, and the old ways out apply. The note's wording about downloads depends on Q-A (under R2 nothing is downloaded). A draft of that note is in the guide as a hidden comment marked "after merge"; it is not visible to readers until the PM publishes it with the merge.
- `THIRD-PARTY-NOTICES.md` and `vendor/wine-winemac/` (REQ-STEAMPATCH-18).
- Checked by reading only. Documentation needs no automated test (the stakeholder, 2026-12-21; CD-006).

## 12. Licences

- Wine is LGPL-2.1-or-later. The patch is original work for vuretro under the same licence (REQ-STEAMPATCH-18).
- DXMT's source (zlib) is named by the TA as the layout reference for the future Metal table (d1). It is not used by this item, and I did not read it.
- No reference source with a restricted licence was read for this spec. Nothing to log in `CLEANROOM-LOG.md`.

## 13. Not verified

- The BA ran nothing. The r2 build and static ABI checks are the Engineer's records. The trial facts are the Domain expert's no-click part (2026-12-23): no version mismatch, `steam.exe` owns the tray icon and it was hidden, one Foreground Steam app, no crash reports. None of it was re-checked by the BA.
- Not yet run: sign-in, the library, the Dock click, the 5 starts seen by the stakeholder, a game on the copy (criterion 6), the stock baseline and the rollback run (criterion 7, Q-07), and the `err:` comparison with stock.
- One Mac (macOS 27.2.1, SDK 26.5), one engine pin (`sikarugir-10.0`), one Steam build.
- The TA's design is a draft. Clone-or-nothing, the 3 s and 10 MB figures, and keeping the file dates are the TA's budgets and knowledge, not measurements.
- The Dock-icon click behaviour (Q-06) and the inert values on stock (Q-07) are open until the clicked part of the trial.
- I could not ask the Domain expert directly in this task. The rules in section 4 come from the DE's, TA's and Engineer's reports of 2026-12-23. RULE-STP-01..05 need the DE's confirmation (Q-10).
- The stakeholder's words for CD-037 and D-05 are as relayed by the PM and the main session. I did not see the messages myself.
