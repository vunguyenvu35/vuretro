---
id: SPEC-STEAM-ENGINE-PATCH
status: approved (sections 1-14 on 2026-12-23; section 15 and every line marked "DEF-034" on 2026-12-28; REQ-STEAMPATCH-39 and AC-26..28 by a second approval the same day)
date: 2026-12-23
revised: 2026-12-28, DEF-034 (BA): section 15 added; lines marked "DEF-034" added to REQ-STEAMPATCH-04, -08, -10, -11, AC-06 and section 7. Same day (TA): the lines marked "TA ruling" in section 15 (Q-22, Q-23, Q-24), checked by the BA. Same day (BA): approval recorded, notice = option B, lines marked "with slice B" added to REQ-STEAMPATCH-10 and AC-05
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
  Addendum STEAM-DOCK-2 (section 14): CD-041 (the stakeholder, 2026-12-23: "tôi muốn thoát luôn icon này", then "theo khuyến nghị"
  after the trial of option B; Q1 = A, D-Q03 reversed); the stakeholder, 2026-12-23, relayed by the coordinator: "ưu tiên sửa con
  bug này trước" (priority only, not the merge order); the stakeholder in chat, 2026-12-23, relayed by the coordinator, for CD-041:
  "giữ icon khi Cmd+H" (closes Q-17) and "Gộp chung một lần" (one merge, one acceptance round; amends CD-041 Q2, closes Q-11);
  CD-041 section 7 and CD-038 section 5 (the stakeholder, 2026-12-23, relayed by the main session: "Làm xong hãy merge vào main rồi
  mai tôi thử. Nếu có bug thì sẽ tiếp tục fix và cải tién"; their checks move to after the merge);
  docs/03-design/STEAM-TRAY-1/tech-design.md section 16 (16.2a; 16.6a, r3.1 rules S1-S8);
  docs/08-implementation/reports/engineer/2026-12-23-spike-winemac-r3.md (r3 failure, r3.1, soak plan, close by command);
  docs/04-wbs/backlog.md row STEAM-DOCK-2 (draft criteria 1-7 and 2b);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-helper-dock-icon.md (option (a), sections 2, 5, 6, 9;
  RULE-WINE-72..80).
  Nothing was run by the BA. No reference source with a restricted licence was read (nothing to log in CLEANROOM-LOG.md).
links: STEAM-TRAY-1; STEAM-DOCK-2; STEAM-TOOLTIP-1; STEAM-1; CD-035; CD-037; CD-038; CD-041; ADR-012; ADR-006; ADR-011;
  docs/01-business-analysis/spec/steam.md; docs/03-design/STEAM-1/tech-design.md; docs/09-user-guide/PC-INSTALL.md
---
Role: ba

# Steam on its own engine copy: one Dock icon, no menu-bar item (STEAM-TRAY-1, adopting ADR-012)

Status: **approved** by the stakeholder, 2026-12-23, "Duyệt" (in chat, relayed by the coordinator), with the addendum of section 14. They approved on a summary and a link to this file while the merge order and r3.1 were still being written in; what the final text adds to that summary is reported to them through the PM. Backlog item: [STEAM-TRAY-1](../../04-wbs/backlog.md), level 2. This spec adds to the approved [steam.md](steam.md) and does not change it. Where a requirement here touches a REQ-STEAM-NN, it says so.

**Addendum 2026-12-23 (STEAM-DOCK-2, CD-041):** section 14 adds REQ-STEAMPATCH-21..31. It reverses D-Q03: Steam's Dock icon shows only while a Steam window is shown or minimized, or Steam is hidden. STEAM-TRAY-1 and STEAM-DOCK-2 merge together (D-07). The binary to ship is patch **r3.1**; r3 failed its trial and is not used. The stakeholder's own checks come after the merge (D-05, D-07). Where sections 1-13 still describe the D-Q03 behaviour, section 14 wins.

**Change 2026-12-28 (DEF-034), approved** by the stakeholder, 2026-12-28, "Duyệt, có báo" (in chat, relayed by the coordinator; section 15 says to which question). Section 15 adds REQ-STEAMPATCH-32..37 (leftover processes of Steam's Windows; slice A) and REQ-STEAMPATCH-38 (a notice; slice B). It also changes REQ-STEAM-26 of [steam.md](steam.md). Slice B is a second change: a line marked "with slice B" holds from that change on, and until then the line it replaces holds.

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
| D-05 | The build runs in parallel with the trial. ~~Nothing is merged before the stakeholder has seen the trial result.~~ **Changed the same day:** the stakeholder's go on the trial and their acceptance round come **after** the merge, on a build of `main`, planned 2026-12-24; bugs found are fixed afterwards. The checks are moved, not waived, and the item is not Done before them. | the stakeholder, 2026-12-23, "theo khuyến nghị, vừa thử vừa làm song song"; changed by CD-041 section 7 and CD-038 section 5, "Làm xong hãy merge vào main rồi mai tôi thử. Nếu có bug thì sẽ tiếp tục fix và cải tién" (both relayed by the main session). That these words cover both checks is the main session's and the PM's reading (CD-041 section 7) |
| D-Q01 | Q-01 = A: no automatic retry on the stock engine. A Steam that fails to start on the copy gets the existing failure message (REQ-STEAM-24). | the stakeholder, 2026-12-23, "theo khuyến nghị, duyệt hết 4 câu spec" (relayed by the coordinator) |
| D-Q02 | Q-02 = A: no "Quit Steam" action in this item. Steam quits with vuretro, or from Steam's own window menu. | same message |
| D-Q03 | Q-03 = A: accepted that the helper's Dock icon stays after Steam's window is closed, until Steam quits with vuretro. **Reversed by CD-041 (2026-12-23)**: the icon must go when Steam's window is closed; see D-06 and section 14. | same message; reversal: CD-041 Q1 = A |
| D-06 | Steam's Dock icon (main `steamwebhelper.exe`) shows only while a Steam window is shown or minimized, and goes within about 2 s after the window is closed, while Steam keeps running (D-03 unchanged). **Steam hidden** (the stakeholder named Cmd+H; any way of hiding the app counts): the icon stays, as when minimized, and a click on it shows Steam again. Built as option (a) of the DE study: patch r3.1 of `winemac.so` (r3 failed its trial), decided per process, no polling. The tooltip rename (option D) is deferred to STEAM-TOOLTIP-1. Option B (never an icon) was a trial only and is not kept. | CD-041 Q1 = A, "theo khuyến nghị" (after the trial of B); Cmd+H: CD-041, the stakeholder, 2026-12-23, "giữ icon khi Cmd+H" |
| D-07 | STEAM-TRAY-1 and STEAM-DOCK-2 **merge together**, with **one acceptance round** on real Steam (REQ-STEAMPATCH-31). This amends CD-041 Q2, which had STEAM-TRAY-1 merge first. If r3.1 fails the checks before the merge, STEAM-TRAY-1 can still merge with r2. The stakeholder's go on the trial and the acceptance round come after the merge (D-05), so the binary is swapped before that go. | CD-041 section 6: the stakeholder, 2026-12-23, "Gộp chung một lần" (relayed by the coordinator); timing: CD-041 section 7 |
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
  - ~~The helper's Dock icon stays after the person closes Steam's window, until Steam quits (RULE-WINE-53). Accepted (D-Q03).~~ **Superseded by REQ-STEAMPATCH-21..24** (CD-041, D-Q03 reversed): the icon shows only while a Steam window is shown or minimized, or Steam is hidden. On the r2 build, and on any fallback of REQ-STEAMPATCH-10, the old behaviour applies. What a click on a left-over icon does is answered from source by RULE-WINE-72 (nothing; Q-06).
- **REQ-STEAMPATCH-02** (decision; source: CD-037 Q1): vuretro's Steam never puts an item in the macOS menu bar: not at start, not while Steam's window is open, not while a game runs, and not while Steam sits in the background.
  - The stuck Steam tray menu (STEAM-TRAY-1's first defect) can no longer happen, because there is no Steam menu-bar item to open.
  - Tray icons of other programs in the Steam prefix (for example a game's launcher) still show, with stock behaviour (P-a2 is per owner program; P-a1 not chosen, TA ruling).
- **REQ-STEAMPATCH-03** (decision; source: CD-037 Q1; REQ-STEAM-14): The person reaches Steam through vuretro's **Open Steam**, or through Steam's Dock icon when it is there. Open Steam must bring Steam's window up whether Steam is stopped, running in the background with no window, or running a game.
  - What is lost: the tray menu shortcuts (Library, Store, Friends, Exit Steam) and Steam's tray status. Accepted by CD-037. A separate "Quit Steam" in vuretro is not part of this item (D-Q02).
- **REQ-STEAMPATCH-04** (decision; source: CD-037 Q2; REQ-STEAM-19, -26): Steam's lifecycle is unchanged.
  - Steam is started only when needed, keeps running after Stop and after a game ends, and is closed when vuretro quits: Steam's own shutdown first, the prefix's wineserver after.
  - No Steam or Wine process of the Steam setup is left after vuretro has quit.
    - **DEF-034 (approved 2026-12-28):** this includes a process that ignores a normal request to end. How, and the exceptions: REQ-STEAMPATCH-36.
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
  - The trial confirmed that `steam.exe` owns Steam's tray icon (RULE-WINE-64, Q-05 answered), so neither of these two values is written for `steamwebhelper.exe`. If a later Steam build moves the icon, REQ-STEAMPATCH-14 applies. **Addendum (STEAM-DOCK-2):** one third value is written for `steamwebhelper.exe`, by the same rules; see REQ-STEAMPATCH-29.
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
    - **DEF-034 (approved 2026-12-28):** these figures are for making the copy only. Clearing leftovers, or waiting for the Wine server to end, comes on top, within the limits of REQ-STEAMPATCH-37.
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
  - only if Q-A = R1 (download): the download failed or the network is off;
  - **DEF-034 (approved 2026-12-28):** there is no usable copy yet, and Steam's Windows is still in use (REQ-STEAMPATCH-35), so the copy cannot be made now. A leftover (REQ-STEAMPATCH-32), or a dead program other than `steam.exe` whose Wine server is certainly gone, is **not** such a reason.

  **DEF-034, with slice B (approved 2026-12-28):** "with no error shown to the person" becomes "with no error, and with the notice of REQ-STEAMPATCH-38". The support override shows nothing.

  In each case:
  - the two defects come back for that run (two Dock icons, the menu-bar item) and nothing else changes;
  - one line in `steam.log` names the reason (no hash or raw output in any message to the person, REQ-STEAM-24);
  - a later cold Steam start tries again. Only if Q-A = R1: a failed download is tried at most once per vuretro session, so the network is not hit at every start (Q-09: the TA agrees under R1; moot under R2).
  - A Steam that does not start or ends within seconds **on the copy** follows the existing failure path (REQ-STEAM-24), with no automatic retry on the stock engine (D-Q01). The log says Steam ran on the copy.
- **REQ-STEAMPATCH-11** (decision; source: ADR-012 "Rollback"): The engine is never switched under a running Steam.
  - The switch (stock to copy, or copy to stock) takes effect at the next Steam start.
  - With Steam running, preparing or removing the copy does not touch the running processes.
  - **DEF-034 (approved 2026-12-28):** a leftover process (REQ-STEAMPATCH-32) is not a running Steam. It does not delay the switch to the next start, or to any later one.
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

- **REQ-STEAMPATCH-20** (decision; source: D-05, CD-035, CD-037, CD-038 section 5, CD-041 section 7; AGENT.md hard rules): Nothing of this item is merged into `main` before **all** of these hold:
  1. the TA has re-read the patch that ships;
  2. the team's own checks have passed: the reproducible build, the ABI checks, the automated tests, and the trial checks that need no user (section 14.4.4);
  3. the stakeholder has approved this spec (given 2026-12-23);
  4. the Tester has declared PASS on everything that needs no user, and has listed what only the user can check as **not run**.

  **After the merge**, on a build of `main` (planned 2026-12-24), the stakeholder gives their go on the trial and runs the acceptance round: the five CD-038 checks and sections 6.3 and 14.4.3. Each check is reported as run (result) or not run. The item is not Done before that. ADR-012 is already accepted (CD-038).

  If a check fails after the merge, the bug is fixed, or the PM takes a way back of CD-041 section 7: the r2 binary (the icon stays after close) or the stock engine (two icons and the menu-bar item).

## 6. Acceptance criteria

### 6.1 Automated (no Wine, no Steam, no network; the Tester derives the cases, the Engineer writes them first)

| ID | Covers | Check |
|---|---|---|
| AC-01 | REQ-STEAMPATCH-06 | Every cold start of `steam.exe` (Open Steam, Play, Uninstall in Steam, end of setup, with Steam not running) writes `ShowInDock=n` and `ShowTrayIcon=n` under `AppDefaults\steam.exe\Mac Driver` **before** it starts `steam.exe`, through the Steam command builder with the Steam `WINEPREFIX`. A hand-off to a running Steam writes nothing. A write failure is logged and the start goes on. |
| AC-02 | REQ-STEAMPATCH-07 | No command built for an imported game's prefix, and no other code path, writes either value. A fixture stock-engine folder is byte-identical (SHA of every file and link) after making, using and removing the copy. |
| AC-03 | REQ-STEAMPATCH-07, -08 | Only the Steam path's engine lookup can return the copy. The engine chosen for every regular PC game, including one set to `sikarugir-10.0`, is the stock engine. |
| AC-04 | REQ-STEAMPATCH-08, -10 | With a fixture engine and a fixture patched build: a copy is marked usable only after the replaced file's SHA matches. A copy with no mark, a wrong mark or a half-made copy is not used, and the Steam start resolves to the stock engine with one log line. |
| AC-05 | REQ-STEAMPATCH-10 | A SHA mismatch, no pairing for the pin, a volume that cannot clone, a write failure, and the override `VURETRO_STEAM_ENGINE=stock` each give: Steam starts on the stock engine, no message to the person, one `steam.log` line with the reason, and no full copy is ever made. Only if Q-A = R1: a failed download gives the same, with at most one download attempt per session. **DEF-034, with slice B (approved 2026-12-28):** "no message to the person" becomes "the notice of REQ-STEAMPATCH-38 (AC-25), and no message for the override". |
| AC-06 | REQ-STEAMPATCH-11 | With Steam reported running, no copy is made, replaced or removed under it, and the engine choice changes only at the next start. **DEF-034 (approved 2026-12-28):** a leftover process alone does not count as Steam running (AC-17). |
| AC-07 | REQ-STEAMPATCH-09, -12 | A `state.json` written by the previous version is read unchanged, the setup is not redone, and its `engine` stays `sikarugir-10.0`. |
| AC-08 | REQ-STEAMPATCH-13 | A unit test fails if the stock-engine pin has a patched-build constant from another pin, or a pairing without a SHA. A pin change or a patched-SHA change leads the Steam copy's cleanup to remove the old copy. The DXMT copy cleanup and the storage cleanup never touch `native/steam-engine/`. |
| AC-09 | REQ-STEAMPATCH-15 | No Steam setup or start step installs DXMT or D3DMetal files into the Steam prefix, or sets a DXMT/D3DMetal override or environment in it. |
| AC-10 | REQ-STEAMPATCH-16 | Remove Steam deletes the copy (and, if Q-A = R1, the cached patched build) with a guarded path, leaves the stock engine and play time, and refuses to delete a folder that is not the marked copy. |
| AC-11 | REQ-STEAMPATCH-18 | (reading review, no test) `vendor/wine-winemac/` and `THIRD-PARTY-NOTICES.md` hold every item of REQ-STEAMPATCH-18 for the route Q-A chooses; the SHA in `SOURCE.md` equals the SHA constant in the app (and, under R2, the SHA of the file built into the app). |

### 6.2 Trial (on the stakeholder's Mac; the team runs the commands, the stakeholder only clicks and looks)

Source: ADR-012 exit criteria as amended on 2026-12-23; Engineer r2 trial steps. The spike trial runs on the scratch copy and the **G-1 test prefix**, never the person's Steam prefix. The parts marked open that need the stakeholder are done after the merge, on a build of `main` with their own Steam (D-05).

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

### 6.3 Acceptance on the app build (after the Tester's PASS and the merge, on a build of `main`; the stakeholder on their Mac, their own Steam setup)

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
| DEF-034 (approved 2026-12-28): a background process of Steam's Windows is left from an earlier session | cleared at the next cold start; Steam runs on the copy, also if the process cannot be ended | REQ-STEAMPATCH-32..35 |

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

No stored format, IPC command, event, `GameView` field or setting is added (ADR-012 "IPC and API"; REQ-STEAMPATCH-09). ADR-012 is **Accepted** (CD-038, 2026-12-23). Follow-ups for the TA, from ADR-012: SAD section 5 (Steam runs on an engine copy), SECURITY-PRIVACY (an embedded or downloaded, SHA-checked Wine part; values written into the Steam prefix only), and the SAD's data-directory entry for `native/steam-engine/`. All are listed in slice S3 of the TA's design.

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
| Q-03 | A, **reversed by CD-041** | The helper's Dock icon stays until Steam quits (D-Q03). Reversed 2026-12-23: the icon shows only while a Steam window is shown or minimized, or Steam is hidden (D-06, section 14). Option B of the table below ("hide it when no window is visible") is what CD-041 chose, built per process with no polling (DE study, option (a)), not with the polling the table assumed |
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
- Q-06: With `steam.exe` an accessory and Steam's window closed, what does a click on the helper's Dock icon do (nothing, reopen the window, or something else)? What does the Dock "Quit" on the helper icon do? Recorded in AC-T9; it only changes the user-guide text. **Update 2026-12-23:** the first half is answered from source (RULE-WINE-72: nothing; only a minimized window is restored), not by run. Under STEAM-DOCK-2 the icon is gone in that state, so it matters only on a fallback. The Dock "Quit" half is still open.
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

## 14. Addendum: Steam's Dock icon follows its window (STEAM-DOCK-2, CD-041)

Status: **approved** with the rest of this spec, 2026-12-23 ("Duyệt"). Backlog item: [STEAM-DOCK-2](../../04-wbs/backlog.md), level 2, Selected by CD-041. Top priority from the stakeholder on 2026-12-23 ("ưu tiên sửa con bug này trước", with a screenshot of the remaining Steam Dock icon whose tooltip says "wine").

### 14.1 Problem and decision

- On the STEAM-TRAY-1 build (r2), Steam has one Dock icon, from the main `steamwebhelper.exe`. When the person closes Steam's window, Steam keeps running (D-03) and the icon stays until vuretro quits. A click on it does nothing, and its tooltip says "wine" (RULE-WINE-72, -78, -80). D-Q03 had accepted this.
- The stakeholder does not want it: "tôi muốn thoát luôn icon này" (CD-041). After trying option B (never a Steam icon) on the G-1 test prefix, they chose **option A** ("theo khuyến nghị"): **the icon shows only while a Steam window is shown or minimized, and goes within about 2 s after the window is closed.** D-Q03 is reversed (D-06).
- Added the same day (CD-041, "giữ icon khi Cmd+H"): when Steam is hidden with Cmd+H, its icon stays, as when minimized, and a click on it shows Steam again (REQ-STEAMPATCH-22).
- Merge order, decided the same day (CD-041 Q2 amended, "Gộp chung một lần"): this item and STEAM-TRAY-1 merge together, with one acceptance round on real Steam (D-07, REQ-STEAMPATCH-31).
- How (DE study, option (a); ADR-012 revision by the TA): patch **r3.1** of the same `winemac.so`. Each process decides from its own windows, with no polling of other processes (RULE-WINE-73, -74). Switched on per program by one new value that vuretro writes for `steamwebhelper.exe` only.
- **r3 failed, r3.1 replaces it.** In the trial of 2026-12-23, at the second close of the first start, the window was gone and the icon stayed; clicks on it did nothing (AC-T13 failed). macOS can report a wrong Dock state for some milliseconds while other programs start or end, and r3 trusted that report (the misread was reproduced by the Engineer; that it caused this failure is inferred). r3.1 keeps its own record, retries, and repairs a missed removal (tech design 16.6a, S1-S8). r3.1 has not run with Steam yet.
- Not in this addendum: the tooltip rename "wine" to "Steam" (STEAM-TOOLTIP-1, deferred by CD-041); quitting Steam when its window closes (option C, not chosen; D-03 stands).

### 14.2 Domain rules used (from the DE study, section 6; IDs follow RULE-WINE-71)

| ID | Rule | Status and source |
|---|---|---|
| RULE-WINE-72 | A click on the Dock icon of a Wine process with no visible window only restores a **minimized** window. A window the program hid is not shown, and Windows is not told. So the r2 helper icon does nothing after Steam's window is closed. | confirmed in source; not run (DE study) |
| RULE-WINE-73 | A hidden Wine window is ordered out, and an off-screen or zero-size window never counts as visible content. So a process can tell from its own windows whether it has a visible or minimized window. | confirmed in source (DE study) |
| RULE-WINE-74 | Every Wine path that shows or focuses a window promotes the process to a regular Dock app and rebuilds its menu and Dock image. A process that was demoted gets its icon back on its next window through the stock path. | confirmed in source (DE study) |
| RULE-WINE-75 | Wine keeps a window out of the window cycle when it is owned, or has `WS_EX_TOOLWINDOW` / `WS_EX_NOACTIVATE` without `WS_EX_APPWINDOW`. That is the filter for "windows that earn a Dock icon". | confirmed in source. **That Steam's toasts carry these styles is hypothesis**, Q-14 |
| RULE-WINE-76 | The r2 `ShowInDock` value counts as "yes" only when its first letter is y, t or 1; any other value, "auto" included, means "no Dock icon". A new Dock mode needs a new value name, which older drivers ignore. | confirmed in source and in the r2 patch (DE study) |
| RULE-WINE-77 | A Wine loader started under another file name passes that name to its whole process tree, games started by Steam included. | confirmed in source; effect on the Dock name is hypothesis (DE study). Used only by STEAM-TOOLTIP-1 |
| RULE-WINE-78 | The Dock tooltip of a Wine app reads "wine" (lowercase), most likely the executable's file name, not `CFBundleName`. | observation (the stakeholder) plus source; mechanism is hypothesis. Used only by STEAM-TOOLTIP-1 |
| RULE-WINE-79 | An Accessory (UIElement) app has no Dock icon, is not in Cmd-Tab, and shows no menu of its own. It can still become active and own the key window. | documentation; **confirmed by run** in the B trial for "no Dock icon, no menu-bar item, not in Cmd-Tab, a click on the window gives keys" (one Mac, one start) |
| RULE-WINE-80 | Closing Steam's window on Wine hides it and leaves Steam, its helper and the helper's Dock icon running until vuretro quits. | observation (the stakeholder on the r2 build; `ps` in the B trial) |
| RULE-STP-06 | A reopen handed to a running Steam from the background (not from the active app) brings Steam's window back **behind** the active app, not activated. | observation (DE B trial, agent capture, one run, scripts' hand-off with an Accessory helper). Whether vuretro's own Open Steam does better is open (Q-13) |

### 14.3 Requirements

Words used below:
- **Steam window**: a window of the main `steamwebhelper.exe` that takes part in the window cycle (RULE-WINE-75): the sign-in window, the main window (library, store), Big Picture, and Steam's other ordinary windows (for example friends or settings). Toasts, pop-up menus, tooltips, and windows that Steam itself keeps hidden or off-screen are not Steam windows (Q-14).
- **Shown**: on screen, not minimized, with visible content (RULE-WINE-73). **Minimized**: in the Dock as a window tile. Any window of the main helper that Steam shows and that is minimized counts, also one outside the window cycle, because only the Dock or an activation restores it.
- **Hidden**: macOS has hidden the whole Steam app, by whatever means, while a Steam window was shown or minimized. The stakeholder named Cmd+H; every other way to the same macOS state (Hide in the app menu or the Dock menu, Hide Others from another app) is treated the same (tech design 16.2a). This is not "closed". Whether the Cmd+H keys themselves hide Steam is open (Q-18).
- **Closed**: no Steam window is shown, no window of the main helper is minimized, and Steam is not hidden, while Steam still runs (the person pressed the window's close button, or Steam itself hid its last window).

- **REQ-STEAMPATCH-21** (decision; source: CD-041 Q1 = A; backlog STEAM-DOCK-2 criterion 1): **Window shown.** While at least one Steam window is shown, the Dock shows exactly one Steam icon (the helper's) and Steam is in the Cmd-Tab switcher. `steam.exe` still has no icon (REQ-STEAMPATCH-06), and there is still no Steam menu-bar item (REQ-STEAMPATCH-02).
- **REQ-STEAMPATCH-22** (decision; source: CD-041 Q1 = A and "giữ icon khi Cmd+H"; backlog criteria 2 and 2b; RULE-WINE-72): **Window minimized, or Steam hidden.**
  - **Minimized.** While a window of the main helper is minimized (as defined above) and no Steam window is shown, the Steam icon stays and Steam stays in Cmd-Tab. A click on the Steam icon, or on the window's tile, brings the window back (restored, shown, in front).
  - **Hidden.** While Steam is hidden, by whatever means (Cmd+H, Hide in the app menu, or another macOS way), the Steam icon stays for as long as Steam is hidden (the removal of REQ-STEAMPATCH-23 does not apply) and Steam stays in Cmd-Tab. A click on the Steam icon shows Steam again: the windows that were shown before come back, in front.
  - If Steam's last window is closed while Steam is hidden, the icon stays until Steam is shown again, then goes after the quiet period (REQ-STEAMPATCH-23). Decided by the stakeholder with the approval of this spec, 2026-12-23 ("Duyệt"); design: tech design 16.2a, H4.
  - That r3.1 does all this is **hypothesis** until AC-T22: the TA designed it from the Wine 10.0 source (tech design 16.2a; ADR-012 (c)), and it was not run with Steam.
- **REQ-STEAMPATCH-23** (decision; source: CD-041 Q1 = A; backlog criterion 3): **Window closed.** When Steam's windows become closed, the Steam icon leaves the Dock within about 2 s, and Steam leaves Cmd-Tab.
  - Steam keeps running in the background (D-03, REQ-STEAMPATCH-04); downloads and games go on.
  - Pass mark: the patch's own trace shows the change no later than **2.0 s** after the last Steam window was ordered out, and the stakeholder sees the icon go (the Dock's own animation not counted). The exact quiet period, between 1 s and 2 s, is set from the trial (Q-12; a technical choice, not the stakeholder's, as long as it stays within about 2 s). This is the normal case.
  - **When a retry is needed** (tech design 16.6a, S5). If macOS refuses the removal, Steam tries again 1.5 s later, at most 3 tries in all, so the icon can go as late as about 4.5 s after the close. After a removal that macOS accepted, it is checked 0.5 s later and repeated if it did not take, at most 3 times. No timer runs on after that. In the trial, a close later than 2.0 s still fails AC-T13, also when a retry caused it (the TA's pass mark, 16.6a).
  - **A missed removal repairs itself** (tech design 16.6a, S7). If the icon is ever left behind with Steam's windows closed, it goes within about 2 s after Steam next becomes active or inactive, or after a click on the icon. That click opens no window: the way back to Steam is Open Steam. The repair never removes the icon while a Steam window is shown or minimized, or while Steam is hidden (AC-T23). It is a safety net: an icon left behind after a close is still a fail of AC-T13 and AC-A6.
  - If Steam was the active app at that moment, another app becomes active (the next visible app, else Finder). The menu bar is never left empty or showing Wine's menu with nothing on screen (DE study, 2.2 "Demoting while active"; the hand-off is hypothesis until AC-T19).
- **REQ-STEAMPATCH-24** (decision; source: CD-041 Q1 = A; backlog criterion 7; REQ-STEAMPATCH-03; REQ-STEAM-14): **Reopen.** With Steam running and its windows closed, the person uses vuretro's **Open Steam**. Then:
  - Steam's window comes back, and the Steam icon returns to the Dock (and to Cmd-Tab);
  - the window is **in front of every other app**, and it **takes typing without a click** (for example, letters typed right away reach Steam's focused field or search).
  - This is stated as the expectation on purpose. The B trial showed a reopen handed over from the background comes up **behind** the active app (RULE-STP-06). That was with an Accessory helper and a script, not with vuretro's Open Steam, where vuretro is the active app (RULE-WINE-57). Whether r3.1 meets this is **hypothesis**, Q-13. If vuretro's own Open Steam (AC-A6, or AC-T14 when the trial can use it) leaves the window behind, or keys do not arrive without a click, the criterion **fails**, and the result goes to the PM and the stakeholder. With the trial scripts' hand-off, front and keys are an observation, reported to the PM and shown to the stakeholder with the trial result. Neither is accepted silently, and no workaround is chosen by the team.
  - The same holds when Open Steam starts Steam cold (no Steam running): one icon, window in front, typing works (REQ-STEAMPATCH-21).
- **REQ-STEAMPATCH-25** (decision; source: backlog criterion 4; DE study 2.2 "Steam's toasts", "Flicker"): **No flicker.**
  - A toast, notification, pop-up menu or hidden helper window that Steam shows while its windows are closed does not bring the Steam icon into the Dock, not even briefly.
  - When Steam swaps one window for another (sign-in to main window, entering or leaving Big Picture), the Steam icon does not leave and come back: a hide followed by a show within the quiet period leaves no change in the Dock.
  - On each close the person sees at most one removal; on each reopen at most one add.
  - That Steam's toasts are excluded by RULE-WINE-75 is **hypothesis**, Q-14.
- **REQ-STEAMPATCH-26** (decision; source: backlog criterion 5; DE study 2.2 "Fullscreen"): **Fullscreen.** The Steam icon is never removed while any Steam window is in macOS fullscreen, or entering or leaving it. The check is made again once fullscreen has ended. Closing a Steam window that is in fullscreen leaves no empty or stuck fullscreen Space, and the icon goes after fullscreen has ended (within about 2 s of that, REQ-STEAMPATCH-23). For a **game** in fullscreen, see REQ-STEAMPATCH-27.
- **REQ-STEAMPATCH-27** (decision; source: CD-041; backlog criterion 5; REQ-STEAMPATCH-05; STEAM-KEYFOCUS-1): **Games are unaffected.**
  - A game started by Steam keeps its own Dock icon, its keyboard input (without a click, STEAM-KEYFOCUS-1), its drawing and its fullscreen, exactly as on r2.
  - A game started while Steam's windows are closed shows only the game's icon, no Steam icon. While both a Steam window and a game are shown, there are two icons, Steam's and the game's.
  - The Steam icon leaving the Dock (when the person closes Steam's window while a game runs) does not move the game out of its fullscreen Space, does not take focus from the game, and does not pause or minimize it.
  - The new value is written for `steamwebhelper.exe` only; no game reads it (REQ-STEAMPATCH-29).
- **REQ-STEAMPATCH-28** (decision; source: CD-041; backlog criterion 6; RULE-WINE-76; REQ-STEAMPATCH-07, -10, -12): **Stock engine and older drivers.**
  - Only the Steam engine copy carries r3.1. The stock engine and regular PC games are unchanged (REQ-STEAMPATCH-07).
  - The new value is inert on the stock `winemac.so` and on the r2 driver: a Steam on the stock engine (any fallback of REQ-STEAMPATCH-10, or a downgraded vuretro) looks as it did before (two icons and the menu-bar item on stock; one icon that stays after close on r2). Hypothesis until AC-T20 (it extends RULE-STP-01, Q-07).
- **REQ-STEAMPATCH-29** (decision; source: CD-041; DE study 2.1 "Scope"; REQ-STEAMPATCH-06): **The value.** vuretro writes one more value into the **Steam prefix** and nowhere else:

  | Key | Value name | Data |
  |---|---|---|
  | `HKCU\Software\Wine\AppDefaults\steamwebhelper.exe\Mac Driver` | `DockWhileWindow` | `y` (REG_SZ) |

  - The name is fixed by this spec (Q-16, a technical choice). The r3.1 patch and the app must use exactly this string (ADR-012 (c), tech design 16.2). It is vuretro's own, not upstream.
  - It is written exactly as `ShowInDock` and `ShowTrayIcon` are (REQ-STEAMPATCH-06): before every cold start of `steam.exe`, through the one Steam command builder with the Steam environment, not on a hand-off to a running Steam, harmless when already set.
  - It must **not** reuse `ShowInDock` (no `ShowInDock` value of any kind is written for `steamwebhelper.exe`): on the r2 driver, "auto" or any value not starting with y/t/1 would mean "never in the Dock" (RULE-WINE-76), which is option B, not chosen.
  - A failure to write it is logged in `steam.log` and does not stop Steam from starting. For that run the icon stays after close (the D-Q03 behaviour); nothing breaks.
  - The value is read when the helper process starts (tech design 16.2; the r3.1 patch text reads it there; not run). A value written while Steam runs takes effect at the next Steam start.
  - Remove Steam and uninstalling vuretro leave nothing of it elsewhere (it lives in the Steam prefix: REQ-STEAMPATCH-16, -17).
- **REQ-STEAMPATCH-30** (decision; source: ADR-012 "Update", REQ-STEAMPATCH-13, -18; backlog STEAM-DOCK-2 "Needs"): **r3.1 replaces r2.** r3 is never shipped.
  - The r3.1 build passes A1, A2, A3 and A5 again, and is reproducible (two clean builds give the same SHA-256, AC-T1).
  - The pairing constant moves to r3.1's SHA-256. The old r2 copy in `native/steam-engine/` is pruned and a new copy is made, as for any patched-SHA change (REQ-STEAMPATCH-13). The fallback rules of REQ-STEAMPATCH-10 are unchanged.
  - `vendor/wine-winemac/` (`SOURCE.md`, the whole patch, the build script, the binary) and `THIRD-PARTY-NOTICES.md` describe r3.1 (REQ-STEAMPATCH-18).
  - D1 for `steam.exe` (`ShowInDock=n`) and P-a2 behave exactly as in r2. r3.1 changes only the helper's Dock presence, and only when the new value is set.
  - The r2 binary is swapped for r3.1 (`winemac.so` and the pairing constant) after the TA's re-read and the team's own checks (section 14.4.4), and before the stakeholder's go (CD-041 section 7). The swap is one commit, so it can be reverted to r2 if their check fails.
  - The ADR-012 revision for r3.1 is the TA's. The stakeholder's go on the trial, now after the merge, also accepts it; ADR-012 (c) asks for no separate vote.
- **REQ-STEAMPATCH-31** (decision; source: D-05, D-07, CD-041 sections 6 and 7; REQ-STEAMPATCH-20; CD-038 section 5): **One merge, then one acceptance round.** STEAM-TRAY-1 and STEAM-DOCK-2 merge into `main` together. The gate of REQ-STEAMPATCH-20 applies to the combined change, which merges only when **all** of these hold:
  1. the TA has re-read r3.1;
  2. the team's checks of section 14.4.4 have passed on r3.1, and each one that could not be run is named as not run;
  3. the stakeholder has approved this spec **including this addendum** (given 2026-12-23);
  4. the Tester has declared PASS on the combined diff, for everything that needs no user.

  **After the merge**, on a build of `main` that carries r3.1 and with the stakeholder's own Steam, one round covers their go on the trial (the stakeholder's part of section 14.4.4), the five CD-038 checks, AC-A1..A4 and AC-A5..A9. Neither item is Done before it.

  **If r3.1 fails a check before the merge:** it is not swapped in, and STEAM-TRAY-1 can still merge alone with r2, under REQ-STEAMPATCH-20; the five CD-038 checks then run on that build after the merge. **If it fails the stakeholder's round after the merge:** it is fixed, or the swap is reverted to r2 (REQ-STEAMPATCH-20). On an r2 build the icon stays after Steam's window is closed (the D-Q03 behaviour) until STEAM-DOCK-2, which stays open as its own item, is delivered, and REQ-STEAMPATCH-21..30 and AC-A5..A9 do not apply.

### 14.4 Acceptance criteria

#### 14.4.1 Automated (no Wine, no Steam, no network)

| ID | Covers | Check |
|---|---|---|
| AC-12 | REQ-STEAMPATCH-29 | Every cold start of `steam.exe` writes the new value `= y` under `AppDefaults\steamwebhelper.exe\Mac Driver` **before** it starts `steam.exe`, together with the two `steam.exe` values, through the Steam command builder with the Steam `WINEPREFIX`. A hand-off to a running Steam writes nothing. |
| AC-13 | REQ-STEAMPATCH-29 | No command writes any `ShowInDock` value under `AppDefaults\steamwebhelper.exe`. The value name in the code equals the name fixed in this spec. |
| AC-14 | REQ-STEAMPATCH-29, -07 | No command built for an imported game's prefix, and no other code path, writes the new value. |
| AC-15 | REQ-STEAMPATCH-29 | A failure to write the new value is logged in `steam.log` and the start goes on (Steam starts). |
| AC-16 | REQ-STEAMPATCH-30 | The pairing test of AC-08 passes with r3.1's SHA; the SHA in `SOURCE.md` equals the app's constant and the SHA of the embedded file; the old copy is pruned on the SHA change (reading review for `SOURCE.md` and the notices, as AC-11). |

The Dock behaviour itself lives in the native patch and is checked by the trial, not by Rust tests. If the TA's design adds native or trace-based checks, they are listed there.

#### 14.4.2 Trial of r3.1 (the team's part before the merge, the stakeholder's part after it; section 14.4.4 says which is which)

- **The team's part:** on the G-1 test prefix, never the person's own Steam prefix. The patch's trace lines record each decision: windows counted, minimized, fullscreen, result, time.
- **The stakeholder's part:** on a build of `main`, with their own Steam, signed in. They click and look.
- r3's results do not carry over. AC-T13 failed on r3 (1 of 2 closes).

| ID | Covers | Given / When / Then | Pass |
|---|---|---|---|
| AC-T10 | REQ-STEAMPATCH-30 | Given the r3.1 build script, When it runs twice from a clean tree and the A1-A3, A5 checks run, Then both SHA-256 match and every check passes as for r2 | all pass |
| AC-T11 | REQ-STEAMPATCH-21 | Given Steam started on the r3.1 copy with all three values, When the main window is shown, Then `lsappinfo` shows exactly one Foreground Steam process (the helper), the stakeholder sees one Steam icon and no Steam menu-bar item, and Cmd-Tab lists Steam | 5 of 5 starts |
| AC-T12 | REQ-STEAMPATCH-22 | Given Steam's window shown, When the stakeholder minimizes it, Then the icon stays and Cmd-Tab lists Steam; When they click the Steam icon (and, in a second run, the window tile), Then the window comes back in front | pass |
| AC-T13 | REQ-STEAMPATCH-23 | Given Steam's window shown and Steam active, When the stakeholder closes it with the close button, Then the trace shows the change ≤ 2.0 s after the window was ordered out, `lsappinfo` shows the helper UIElement, the stakeholder sees the icon go, Cmd-Tab no longer lists Steam, `steam.exe` and the helper are still running (`ps`), and another app is active with its own menu bar (AC-T19) | **16 of 16** closes, at least 10 of them while other programs start and end (the load the TA believes made r3 fail; tech design 16.6a). Closes by command count for the trace, `lsappinfo` and `ps` points if Q-19 is answered yes. The close button and what the eye sees are the stakeholder's (AC-A6) |
| AC-T14 | REQ-STEAMPATCH-24 | Given Steam running with its window closed and another app active, When Steam is reopened, Then (a) the icon returns and the window is shown; (b) the window is **in front**, and text typed right away (no click) appears in Steam | **With the scripts' hand-off:** (a) is pass/fail, at every reopen of AC-T13; (b) is recorded and reported to the PM, and is not a fail of AC-T14. **With vuretro's own Open Steam:** (a) and (b) are both pass/fail, 3 of 3 (as AC-A6). The report says which was used |
| AC-T15 | REQ-STEAMPATCH-25 | Given Steam signed out or at sign-in, When it swaps the sign-in window for the main window, and when the stakeholder enters and leaves Big Picture, Then the icon never leaves and returns (trace: no change during the swap; the stakeholder sees no Dock animation) | pass |
| AC-T16 | REQ-STEAMPATCH-25 | Given Steam's window closed, When Steam shows a toast (a finished download or a friend online, if one can be arranged), Then no Steam icon appears in the Dock, not even briefly | pass; if no toast can be arranged, recorded as **not verified** |
| AC-T17 | REQ-STEAMPATCH-26 | Given Steam's window in macOS fullscreen, When time passes (30 s), Then the icon stays; When the stakeholder closes the window from fullscreen, Then no empty or stuck Space is left and the icon goes within about 2 s after fullscreen has ended | pass |
| AC-T18 | REQ-STEAMPATCH-27 | Given Steam's window closed, When Spacewar is started with `-applaunch 480` and played 1 minute in fullscreen, Then the Dock shows only the game's icon and the game stays in fullscreen, and whether it takes keys without a click is noted; Given Steam's window open while the game runs windowed, When the stakeholder closes Steam's window, Then the game keeps focus and is not moved or minimized | **pass/fail**: only the game's icon; the game is not disturbed (fullscreen, focus, not moved or minimized). **Recorded only** when the scripts start the game: keys without a click, because vuretro's focus hand-over (STEAM-KEYFOCUS-1) is not in play; that point is pass/fail at AC-A8 |
| AC-T19 | REQ-STEAMPATCH-23 | Given Steam active with its window shown, When the window is closed, Then another app becomes active (next visible app, else Finder) and the menu bar is that app's, not an empty or Wine menu | pass (in each AC-T13 close) |
| AC-T20 | REQ-STEAMPATCH-28 | Given the same prefix with all three values, When Steam runs on the **stock** engine, Then it looks as before the change (two icons, the menu-bar item, the icon stays after close); When it runs on the **r2** copy (if still at hand), Then one icon that stays after close | pass (stock required; r2 optional, recorded) |
| AC-T21 | all | Across all r3.1 runs, no new crash report for `wine*` or `steam*` in `~/Library/Logs/DiagnosticReports` | none |
| AC-T22 | REQ-STEAMPATCH-22 | Given Steam active with its main window shown, When the stakeholder presses Cmd+H and waits at least 5 s (longer than any quiet period of Q-12), Then Steam's window is off the screen, the Steam icon is still in the Dock and never left it, `lsappinfo` still shows the helper as Foreground, and Cmd-Tab lists Steam; When they then click the Steam icon once, Then Steam's window is shown again, in front, and the icon is still there. If Cmd+H does not hide Steam, run the same steps with Hide in the app menu. The report records which of the two hid Steam (Q-18) | **pass/fail**: pass only if every point holds. Fail if the icon goes at any time while Steam is hidden, or the click does not show Steam. A pass reached only through the menu is reported as such, with Q-18, never as "Cmd+H works". Recorded only, not pass/fail: whether Cmd-Tab and Open Steam also bring Steam back |
| AC-T23 | REQ-STEAMPATCH-21, -23 | Given Steam's window shown, When the stakeholder clicks the Steam icon, switches to another app and back, 3 times, Then the icon never leaves (the repair must not remove a valid icon; tech design D2-11) | pass |
| AC-T24 | REQ-STEAMPATCH-23 | Given the join and leave code of r3.1 in the Engineer's test program (no Wine), When the Dock state is misread, a removal is refused, or its timer is lost, Then the icon goes by a retry or at the next event, and no timer runs on | all cases pass. The Engineer reports 0 failures (7 on r3); not re-run by the BA |

#### 14.4.3 Acceptance on the app build (after the Tester's PASS and the merge, on a build of `main` that carries r3.1; the stakeholder on their Mac, their own Steam setup)

| ID | Covers | Given / When / Then |
|---|---|---|
| AC-A5 | REQ-STEAMPATCH-21, -24 | Given vuretro updated and Steam not running, When the stakeholder uses Open Steam, Then Steam's window is in front and takes typing without a click, the Dock shows one Steam icon, Cmd-Tab lists Steam, and the menu bar has no Steam item |
| AC-A6 | REQ-STEAMPATCH-23, -24 | Given Steam's window shown, When the stakeholder closes it, Then the Steam icon is gone within about 2 s and Cmd-Tab has no Steam; When they then use Open Steam in vuretro, Then the icon returns and the window is in front and takes typing without a click (done 3 times) |
| AC-A7 | REQ-STEAMPATCH-22 | Given Steam's window shown, When the stakeholder minimizes it and clicks the Steam icon, Then the window comes back; When they press Cmd+H (or Hide in the app menu, if AC-T22 showed that Cmd+H does not hide Steam) and wait at least 5 s, Then the Steam icon is still in the Dock, and a click on it shows Steam again |
| AC-A8 | REQ-STEAMPATCH-27 | Given Steam's window closed, When the stakeholder plays a Steam game from vuretro and presses Stop, Then only the game's icon shows while it runs, the game takes keys without a click, and after Stop there is no Steam icon until Open Steam |
| AC-A9 | REQ-STEAMPATCH-04 | Given Steam in the background with no icon, When vuretro quits, Then no Steam or Wine process of the Steam setup remains (as AC-A3) |

AC-A1..A4 still apply, and are run in the same single round as AC-A5..A9 and the five CD-038 checks (REQ-STEAMPATCH-31). In AC-A1, "one Steam icon" is checked while Steam's window is shown.

#### 14.4.4 Who checks what, and when

| Criterion | The team, before the merge (no user) | The stakeholder, after the merge |
|---|---|---|
| AC-T10, AC-T24 | all of it | - |
| AC-T11 | which Steam process is a Dock app (`lsappinfo`), 5 starts | one icon, no menu-bar item, Cmd-Tab, by eye |
| AC-T13 | only if Q-19 is answered yes: trace time, `lsappinfo`, `ps`, 16 of 16 or more | the close button, the icon seen to go, Cmd-Tab (AC-A6). If Q-19 is answered no: all of AC-T13 |
| AC-T14 | (a) reopen by command, with the closes above (if Q-19 is answered yes) | front and keys with vuretro's own Open Steam (AC-A6) |
| AC-T19 | only if Q-19 is answered yes: which app is active after a close | the menu bar, by eye |
| AC-T20 | the process types on the stock engine | two icons and the menu-bar item, by eye (optional: it means running Steam on the stock engine once) |
| AC-T21 | after every team run | after their runs (the team reads the folder) |
| AC-T12, -T15, -T16, -T17, -T18, -T22, -T23 | none: they need clicks, keys, a sign-in, a toast or a game played. Reported as **not run** at the merge | all of it (AC-A7 and AC-A8 cover part) |
| AC-A1..A9 and the five CD-038 checks | none | all of it |

- **Close by command (Q-19).** Reopening by command worked in the r3 trial. Closing by command (Wine's `taskkill` without force, which asks the windows to close) is likely but not tried (Engineer's report, section 6). It drives no other app's interface. The Engineer's prepared run has 32 closes, 16 of them under load.
- **If Q-19 is answered no**, no close of r3.1 is checked with Steam before the merge. The Tester's report says so in plain words, because that is the check r3 failed.

### 14.5 Edge cases

| Case | Expected | Requirement |
|---|---|---|
| Steam started with `-silent` (Play with a saved login), no window ever shown | no Steam icon at all (as REQ-STEAMPATCH-01 already allows) | REQ-STEAMPATCH-21, -23 |
| Steam hides one window and shows another (sign-in to main, Big Picture) | no Dock change | REQ-STEAMPATCH-25 |
| Two Steam windows (main and friends), one closed | the icon stays while the other is shown or minimized | REQ-STEAMPATCH-21 |
| Steam's window closed while it is in fullscreen | no stuck Space; icon goes after fullscreen ends | REQ-STEAMPATCH-26 |
| Steam's window closed while a game is in fullscreen | the icon goes; the game is not disturbed | REQ-STEAMPATCH-27 |
| A toast while the window is closed | no icon flash | REQ-STEAMPATCH-25; Q-14 |
| The person hides Steam (Cmd+H, Hide in the app menu, or another macOS way) | the icon stays, as when minimized; a click on it shows Steam again | REQ-STEAMPATCH-22; AC-T22 |
| Steam's last window is closed while Steam is hidden | the icon stays until Steam is shown again (a click then shows no window), then goes after the quiet period, within about 2 s | REQ-STEAMPATCH-22, -23 |
| macOS refuses the removal of the icon | tried again every 1.5 s, at most 3 tries in all | REQ-STEAMPATCH-23 |
| An icon is left behind after a close | it goes within about 2 s after Steam becomes active or inactive, or after a click on it; the click opens no window | REQ-STEAMPATCH-23 |
| r3.1 fails a check before the merge | it is not swapped in; STEAM-TRAY-1 can merge with r2; the icon stays after close | REQ-STEAMPATCH-31 |
| r3.1 fails the stakeholder's round after the merge | fixed, or the swap is reverted to r2 | REQ-STEAMPATCH-20, -31 |
| The new value could not be written | Steam starts; the icon stays after close for that run; one log line | REQ-STEAMPATCH-29 |
| Steam on the stock engine (fallback) or a downgraded vuretro | the value is ignored; old behaviour | REQ-STEAMPATCH-28 |
| Steam update renames `steamwebhelper.exe` | the value no longer matches; the icon stays after close (fails open, as REQ-STEAMPATCH-14); fixed by revising REQ-STEAMPATCH-29 | REQ-STEAMPATCH-14, -29 |
| vuretro quits | Steam and its processes end as today | REQ-STEAMPATCH-04 |

### 14.6 Architecture

The architecture **changes only inside ADR-012's existing decision**: the same patched `winemac.so` on the same Steam engine copy, at a new revision (r3.1) and a new SHA, plus one more per-program value in the Steam prefix. No new component, stored format, IPC command, event, `GameView` field or setting; `state.json` is unchanged (REQ-STEAMPATCH-09). The TA records it as an ADR-012 revision (patch r3.1: per-process Dock presence, its own record of the Dock state, a delayed check with bounded retries and self-repair, the activation hand-off on demotion), which the stakeholder accepts (REQ-STEAMPATCH-30). The fallback, pairing, provenance and LGPL duties are those of ADR-012 as accepted under CD-038.

### 14.7 Open questions

| ID | Question | For | Recommendation |
|---|---|---|---|
| Q-11 | Do STEAM-TRAY-1 and STEAM-DOCK-2 merge together, and on which build do the CD-038 checks run? | **Closed 2026-12-23** by the stakeholder: "Gộp chung một lần" (CD-041 Q2 amended) | One merge, then one acceptance round on a build of `main` that carries r3.1 (timing: CD-041 section 7); r2 alone only if r3.1 fails (D-07, REQ-STEAMPATCH-31) |
| Q-12 | The exact quiet period before the icon goes (between 1 s and 2 s). | Engineer and TA, set from the trial | Start at 1.5 s; lower it only if the trial shows no flicker on swaps |
| Q-13 | Does vuretro's Open Steam bring the r3.1 window in front with keys, after a demote-and-promote cycle? The B trial (Accessory helper, script hand-off) brought it up behind (RULE-STP-06). | the stakeholder's round after the merge (AC-A6); TA | Check it with vuretro's own Open Steam; if it comes up behind, return to the PM with the result before any workaround |
| Q-14 | Do Steam's toasts and pop-ups carry the styles that keep them out of the window cycle (RULE-WINE-75)? | DE (trial: patch trace or a read-only window listing) | Add the trace of `excluded_by_cycle` per window to r3 so the trial answers it |
| Q-15 | Backlog criterion 5 read "not removed while a Steam window **or game** is in fullscreen", which contradicted CD-041 (the icon follows Steam's windows only). | **Closed 2026-12-23**: the PM corrected the backlog (`c1c0b36`) | It now names Steam's own window only. A game in fullscreen is not disturbed (REQ-STEAMPATCH-27) |
| Q-16 | The new value's name, and when it is read. | **Closed 2026-12-23**, technical (Engineer's r3 draft, TA's design) | `DockWhileWindow` = `y`, for `steamwebhelper.exe` only, read at the helper's start (REQ-STEAMPATCH-29) |
| Q-17 | When the person hides Steam with Cmd+H, should the icon stay, as for a minimized window? | **Closed 2026-12-23** by the stakeholder: "giữ icon khi Cmd+H" (CD-041) | Yes: the icon stays and a click on it shows Steam again (REQ-STEAMPATCH-22). Whether r3.1 does it is checked by AC-T22 (pass/fail) and AC-A7 |
| Q-18 | Do the Cmd+H keys hide Steam at all? The TA read in the Wine 10.0 source that the app menu's Hide item has no keyboard shortcut (tech design 16.2a), so Cmd+H may go to Steam as a key press. **Only if the trial shows that Cmd+H does not hide Steam:** should vuretro add the shortcut? | DE (trial, AC-T22) first; then the stakeholder, through the PM | Ask only after the trial. Adding it takes Alt+H (Cmd+H on the Mac keyboard) away from the Windows programs on the Steam engine copy, and needs a new build and trial. Without it, Hide in the app menu still works by the same rule |
| Q-19 | Can the team close Steam's window by command, with the same result as the close button (Steam hides the window and keeps running)? | Engineer, before the merge | Try it in the first round of the prepared run. If yes, run all its closes before the merge; if no, say so in the Tester's report (section 14.4.4) |

### 14.8 Not verified

- The BA ran nothing. The facts are from CD-041, the backlog row and the DE study (Wine 10.0 source read by the DE; the B trial on the G-1 test prefix, one Mac, one start, with the stakeholder's checks relayed by the coordinator).
- r3 ran with Steam for one start and two closes: one passed, one failed. r3.1 is built and passed the Engineer's test program without Wine; it has not run with Steam (Engineer's report). Every behaviour in REQ-STEAMPATCH-21..28 is expected on r3.1, not seen. At the merge, that stays so for everything in the right-hand column of section 14.4.4.
- Not known: Steam's toast styles (Q-14); the quiet period (Q-12); keys and front after a reopen (Q-13); whether a minimized window's tile restores under r3.1 (the B trial left "restore from the Dock tile" unanswered); whether r3.1 keeps the icon while Steam is hidden, and whether a click then shows Steam (decided in REQ-STEAMPATCH-22; designed by the TA from source, not run; AC-T22); whether the Cmd+H keys hide Steam at all (Q-18).
- The stakeholder's words "giữ icon khi Cmd+H" and "Gộp chung một lần" are as relayed by the coordinator.
- I could not ask the Domain expert directly in this task. RULE-WINE-72..80 are copied from the DE study as written; RULE-STP-06 is my wording of the DE's B-trial observation and needs the DE's confirmation (Q-10).
- No reference source with a restricted licence was read. Nothing to log in `CLEANROOM-LOG.md`.

## 15. Change DEF-034: leftover processes of Steam's Windows (status: approved 2026-12-28)

**Approval:** the stakeholder, 2026-12-28, "Duyệt, có báo" (in chat, relayed by the coordinator), to the question "Duyệt cách sửa DEF-034, có báo khi Steam chạy thiếu bản vá chứ?". It approves the main fix (slice A) and chooses option B for the notice (slice B). They approved on a summary: leftovers are cleared at Open Steam and at quit; a running Steam game ends at quit, as today; nothing else is touched; at worst about 10 seconds more (a design limit, not measured); a Mac that can never use the fix sees the sentence at every Steam start.

Sources: backlog row DEF-034; the stakeholder, 2026-12-28, "Sửa luôn" (relayed by the coordinator; it selected the fix); [TA design](../../03-design/DEF-034/tech-design.md) (TD-DEF-034).

### 15.1 Problem

A background process left from an earlier session (seen: `winedevice.exe`, alive from 2026-12-23 to 2026-12-28) made vuretro believe that Steam was running. So vuretro never made the Steam engine copy, and Steam ran without the Dock and menu bar fix at every start. Nothing told the person. The process ignored a normal request to end (observation, backlog DEF-034). What left it behind is not known, so the requirements do not depend on it.

Words used here:
- **Steam's Windows**: the Steam prefix of section 3 and the processes that run in it.
- **Wine server**: the one process that every Windows program of a prefix needs to work.
- **Cold start**: vuretro starts Steam while Steam is not running (Open Steam, Play, Uninstall in Steam). The start of Steam setup follows the same rules.
- **Steam is there**: `steam.exe` of Steam's Windows, or the Steam process this vuretro started, is in the process list. Steam's web helper alone does not count; it is treated as "another program".

Rules used:
- RULE-WINE-67 (Domain expert, 2026-12-23, as cited by the TA): a leftover does not stop a new Wine server from starting, and Wine's own stop command does not reach it.
- RULE-STP-07 (documentation: Wine 10.0 source read by the TA; **hypothesis** for Sikarugir's build, Q-20): a Windows process whose Wine server is gone can do no more work and has nothing left to save.

### 15.2 Requirements of the main fix

This is slice A. It does not depend on the notice of section 15.4 (slice B).

- **REQ-STEAMPATCH-32** (source: TA design 3): **What a leftover is.** A process is a leftover only when **all** of these are shown at that moment, not remembered from an earlier look:
  1. it is a Windows process of the same Mac user;
  2. it is proven to belong to Steam's Windows of this vuretro. Its name, its folder or the engine it runs from is not proof;
  3. it is one of Windows' own background services: `winedevice`, `services`, `plugplay`, `svchost`, `rpcss`, `explorer` or `conhost`, from the Windows system folder;
  4. the Wine server of Steam's Windows is certainly not running. "Cannot tell" counts as running;
  5. it is at least 5 seconds old. **(TA ruling, Q-23)** The age only decides whether the process may be ended. A younger one is not ended, and it does not hold up the copy either (REQ-STEAMPATCH-35).
- **REQ-STEAMPATCH-33** (source: TA design 3, 4, 8; backlog criterion 2): **What is never ended.**
  - At a cold start, or at any time while vuretro stays open, this fix never ends:
    - Steam or its helpers;
    - a game or any other program that is not in the list of REQ-STEAMPATCH-32, even if it looks dead;
    - anything while the Wine server runs or may be running.
  - At any time, quit included, it never ends:
    - a process of another prefix (each imported Windows game has its own);
    - a process of another app or another Mac user;
    - a process that cannot be proven to belong to Steam's Windows.
  - The proof is repeated just before a process is ended. If the process has changed or its number now belongs to another process, nothing is ended.
- **REQ-STEAMPATCH-34** (source: TA design 4): **When leftovers are cleared.** At every cold start, before the engine is chosen, and at quit (REQ-STEAMPATCH-36).
  - Nothing is cleared when vuretro itself starts, or when Open Steam or Play finds Steam already running.
  - A leftover is ended by force at once, because it ignores a normal request. There is one attempt per start.
  - `steam.log` gets one line with how many were ended or could not be ended, without paths or command lines. The person is asked nothing.
- **REQ-STEAMPATCH-35** (source: TA design 2, 4): **A leftover never keeps Steam from the fix.**
  - At a cold start with only leftovers, the copy is made if it is missing and Steam starts on it, **also when a leftover could not be ended**.
  - **(TA ruling, Q-22, Q-23)** When the Wine server is certainly not running and Steam is not there, nothing else holds up the copy: not a dead game, not another dead program such as `reg.exe`, not a background service younger than 5 s. The copy is made if it is missing, Steam starts on it, and that process is not ended.
  - **(TA ruling)** An older copy is deleted only when the check of the process list was complete and no process of Steam's Windows is left. Until a later cold start finds that, both copies stay (about 10 MB more). This sets the moment for the removal in REQ-STEAMPATCH-13 and -30.
  - If the Wine server runs or may be running, with background services only or with nothing else, a ready copy is used at once. If there is no copy, vuretro waits for the server to end by itself (REQ-STEAMPATCH-37), then goes on as above. If it does not end in time, Steam starts on the stock engine for that run.
  - **(TA ruling, Q-22)** No copy is made, and there is no wait, in two cases: Steam is there; or a game or another program is there while the Wine server runs or may be running. A ready copy is used, otherwise the stock engine for that run (REQ-STEAMPATCH-10, -11). A dead `steam.exe` falls under the first case until vuretro quits: the one leftover this fix does not get past at a start (not seen so far).
  - The other reasons of REQ-STEAMPATCH-10 are unchanged.
- **REQ-STEAMPATCH-36** (source: TA design 5; REQ-STEAM-26; backlog criterion 1): **Quit.** When vuretro quits, or Remove Steam runs:
  - Steam is first asked to close, then Wine's own stop is used, as today. Only then is every process that is still there **and** proven to belong to Steam's Windows ended by force. This includes a Steam or a Steam game that did not close; quitting vuretro already stops them today.
  - Afterwards no process of Steam's Windows is left. Two exceptions, each with a line in `steam.log`: the Wine server is not ended by force, because it saves Steam's settings; and a process that macOS does not end.
  - A crash or a forced quit of vuretro does not run these steps. The next cold start clears what is a leftover by then.
- **REQ-STEAMPATCH-37** (source: TA design 4, 5; budgets, **not measured**): **Time limits.** The time added to a cold start is at most:

  | Situation | Added time, at most |
  |---|---|
  | No Windows program is running on the Mac | 20 ms |
  | Other Windows programs are running | 0.5 s |
  | Leftovers, whether they end or not, the check of the process list included (TA ruling, Q-24) | 1 s |
  | The Wine server is still running and there is no copy yet (expected only at a first start after an update; TA ruling, Q-24) | 6 s |
  | All of the above together (TA ruling, Q-24) | 7 s |

  - Making the copy (at most 3 s, once per version of the fix) comes on top. **(TA ruling, Q-24)** The other waits share one limit of 7 s, so the longest possible addition is 10 s, copy included.
  - **(TA ruling, Q-24)** During Play, the existing "Starting Steam…" card also covers these waits, once they last longer than 1 s. Its Stop waiting ends the wait and gives up that Play with no message, as today: the game is not started and Play works again.
  - Quit takes at most 35 s in all, as today. Within that, Steam gets 13 s instead of 15 s to close by itself. Closing took 7 s when it was seen (backlog STEAM-TRAY-1).
- **REQ-STEAMPATCH-39** (decision, **approved 2026-12-28**: the stakeholder, "Duyệt" (in chat, relayed by the coordinator), to "Thêm quy tắc "mỗi lúc chỉ một lần khởi động Steam" vào DEF-034 chứ?"; added after the approval of the rest of section 15; source: TA design 4, "One start at a time"; observation: two starts 8 s apart in `steam.log` of 2026-12-28, and the stakeholder's "Có bấm lại", both as relayed): **One start at a time.** While vuretro is starting Steam, another Open Steam, Play or Uninstall in Steam does not start Steam a second time. It waits for the first start.
  - If the first start worked:
    - an Open Steam that waited for another Open Steam needs nothing more;
    - Play and Uninstall in Steam go on with the Steam that was started;
    - an Open Steam pressed during the start of a Play or an Uninstall in Steam is passed on to that Steam, so that Steam's window shows.
  - If the first start failed, the waiting one tries once itself.
  - Stop waiting ends a Play that waits here, as in REQ-STEAMPATCH-37.
  - If vuretro quits meanwhile, Steam is not started, and no message shows.
    - **Clarification (TA ruling, 2026-12-28; not part of the stakeholder's approval):** the same holds when Remove Steam runs meanwhile: the start under way is given up, and Steam is not started (TA design 5).

### 15.3 Acceptance criteria of the main fix

Automated, with stand-in processes (no Wine, no Steam). The stand-in for Wine's stop command must be able to leave a process alive; today's cannot, which hid this defect.

| ID | Covers | Given / When / Then |
|---|---|---|
| AC-17 | REQ-STEAMPATCH-32, -34, -35 | Given a leftover `winedevice.exe` that ignores a normal request, no Wine server and no copy, When Steam is started by Open Steam, by Play and by Uninstall in Steam (one run each), Then the leftover is gone, the copy is made, Steam starts on it, and the log has the line with the count. This fails on the code before the fix |
| AC-18 | REQ-STEAMPATCH-35, -37 | Given a leftover that cannot be ended, When Steam is started, Then Steam still starts on the copy, at most 1 s is added (copy not counted; TA ruling, Q-24), and the log says it could not be ended. An older copy, if there is one, is still there; it is deleted at the next cold start that finds no process of Steam's Windows |
| AC-19 | REQ-STEAMPATCH-32, -33 | Given, one at a time: a `winedevice.exe` of another prefix; one that cannot be read; one younger than 5 s; one whose check was cut short; a game; another program of Steam's Windows; a process whose number was reused, When Steam is started, Then none is ended. **(TA ruling, Q-22, Q-23)** Each run has no Wine server, no Steam there and no copy: the copy is made and Steam starts on it. An older copy is kept when the process belongs to Steam's Windows or the check was cut short |
| AC-20 | REQ-STEAMPATCH-33, -35, -37 | Given background services with the Wine server running, or not known to be gone, and no copy, When Steam is started, Then nothing is ended and vuretro waits at most 6 s (TA ruling, Q-24). If the server ends, the copy is made and used; if not, Steam starts on the stock engine. With a ready copy there is no wait and Steam starts on it. With no copy and a game or another program there, there is no wait and Steam starts on the stock engine. When the server ends late and a leftover then cannot be ended, all added time is at most 7 s, copy not counted. During Play, the "Starting Steam…" line is sent before the wait, and Stop waiting ends the wait without starting the game (TA ruling) |
| AC-21 | REQ-STEAMPATCH-11, -33, -34 | Given Steam running, When Open Steam is used, Then nothing is ended and no copy is made. When vuretro starts, nothing is ended |
| AC-22 | REQ-STEAMPATCH-36, -37 | Given a process of Steam's Windows that survives Wine's stop and ignores a normal request, When vuretro quits, Then it is gone, Steam was asked to close first, and all waits add up to at most 35 s. The same for Remove Steam |
| AC-23 | REQ-STEAMPATCH-33 | Given other processes in the list (another prefix, another app), When Steam is started and when vuretro quits, Then all of them are still there |
| AC-24 | REQ-STEAMPATCH-32, -33 | Given two real test processes named like `winedevice.exe` that ignore a normal request, one tied to a temporary prefix of the test and one to another, When the first prefix is cleared, Then only the first process ends (macOS, no Wine) |
| AC-26 | REQ-STEAMPATCH-39 (approved 2026-12-28, "Duyệt"; T12) | Given an Open Steam that is still starting Steam, When Open Steam is pressed again, Then Steam is started once, the log has one engine line and is renewed once, the three Dock values (REQ-STEAMPATCH-06, -29) are written once, and both presses end without an error. This fails on the code before the fix |
| AC-27 | REQ-STEAMPATCH-39 (approved 2026-12-28, "Duyệt"; T13) | Given a Play that is still starting Steam, When Open Steam is pressed, Then Steam is started once, and the Open Steam is then passed on to it once. Given an Open Steam that is still starting Steam, When Play is pressed, Then Steam is started once, and the game starts after that. Given a first start that fails, Then the waiting one makes one attempt of its own. Given a Play that waits for another start, When Stop waiting is pressed, Then its wait ends and the game is not started |
| AC-28 | REQ-STEAMPATCH-39, -36 (approved 2026-12-28, "Duyệt"; T14) | Given vuretro is starting Steam and `steam.exe` is not there yet, When vuretro quits, Then `steam.exe` is not started afterwards and no message shows. **Clarification (TA ruling, 2026-12-28; not part of the stakeholder's approval):** the same when Remove Steam runs instead of a quit; the start that was given up shows no message, and Remove Steam's own messages stay as today |

On the stakeholder's Mac:

| ID | Covers | Given / When / Then |
|---|---|---|
| AC-A10 | REQ-STEAMPATCH-35, -36 | Given Steam open, When vuretro quits, Then no process of Steam's Windows is left, `winedevice.exe` included; When vuretro and Steam are started again, Then `steam.log` says `the patched copy` |
| AC-A11 | REQ-STEAMPATCH-37 | Given Steam is started from cold on a real Mac, When `steam.log` is read (by the team), Then it gives the added time in milliseconds, without the copy, and that time is within the row of the time table that applied. A row that did not occur is reported as not measured, which is not a fail |

Clearing a real leftover cannot be tried on demand. It stays **not verified** on a real one until it happens again.

### 15.4 The notice when Steam runs without the fix (slice B): approved 2026-12-28, option B

The stakeholder chose **B** on 2026-12-28: "Duyệt, có báo". It is built as a second change (slice B), after the main fix. The table is kept as the record of what was offered.

| Option | When the notice shows | For | Against |
|---|---|---|---|
| A | only when something still running prevented the copy | rare; the person can always act on it | other causes stay silent |
| **B (chosen; recommended by the TA and the BA)** | every time vuretro starts Steam without the fix, except with the support override | the person always knows why the Dock looks different | a Mac that can never have the copy shows it at each Steam start |
| C | never; log only | no screen work | backlog criterion 3 of DEF-034 is not met |

Requirement and check:

- **REQ-STEAMPATCH-38** (decision, approved 2026-12-28, with slice B; source: "Duyệt, có báo"; TA design 6; backlog criterion 3): When vuretro starts Steam on the stock engine for any reason of REQ-STEAMPATCH-10 except the support override, it shows one short notice.
  - It shows once per Steam run, whichever way vuretro started Steam: Open Steam, Uninstall in Steam or Play. After Open Steam and Uninstall in Steam it comes when the card "Opening Steam…" has gone without a failure (REQ-STEAMSTART-04, -07). After Play it comes when Play's own card has gone. It is not shown again after a reload of the page. A start that failed gives no notice; if Steam's window still comes later, the notice follows then. It goes when Steam has been gone for 10 s. How long it stays and what goes before it: STEAM-STARTING-1 screen spec, sections 5 and 6.
  - It is information, not an error, and it stops nothing.
  - Text, first sentence, always: **"Steam is running without Vuretro's fix for the Dock and menu bar."**
  - Second sentence, only when something still running prevented the copy. It is chosen by whether a game is open in vuretro **now**, not by the button that was used, and it changes if that changes while the notice shows (screens approved 2026-12-28, "Duyệt, hiện suốt"):
    - no game open: **"To bring the fix back, quit and reopen Vuretro, then open Steam."**
    - a game open: **"To bring the fix back, finish your game, then quit and reopen Vuretro."** Quitting vuretro stops the running game, so the notice must not ask for it at once. A game started from Steam's own window is not known to vuretro, so the first sentence may show then.
  - No reason code, path or engine name is shown. The Designer has the last word on length and place, and keeps the meaning.
  - A Steam that already runs when vuretro starts (after a crash or a forced quit) gives no notice (TA design 6: set at a cold start only). The person is told at the next cold start that has no fix. The stakeholder was told of this limit on 2026-12-28 and has not answered (Q-25).
- **AC-25** (approved 2026-12-28, with slice B; the choice of the sentence and the reload added with STEAM-STARTING-1; covers REQ-STEAMPATCH-38, automated): Given a cold start by Open Steam, by Uninstall in Steam and by Play (one run each), When Steam runs without the fix, Then each reason gives the first sentence once per Steam run, after the opening card or Play's card has gone, and not again after a page reload. Only "something still running" gives the second sentence: the first form with no game open, the second form with a game open, also when that changes while the notice shows. The next Steam run without the fix gives it again. The override, a start on the copy, a failed start, a hand-off to a running Steam and a Steam found running when vuretro starts give nothing. VSS-17 to VSS-20 of STEAM-STARTING-1.

These lines change with slice B, not with the main fix. Until slice B is merged, the old wording holds and is what the Tester checks:

| Line | Change with slice B | Where it stands |
|---|---|---|
| REQ-STEAMPATCH-10, "with no error shown to the person" | "with no error, and with the notice of REQ-STEAMPATCH-38" | written there, marked "with slice B" |
| AC-05, "no message to the person" | "the notice of REQ-STEAMPATCH-38 (AC-25), and no message for the override" | written there, marked "with slice B" |
| Sections 9 and 14.6, no IPC field is added | the Steam status gets the field for this notice (`engineNotice`), together with those for the opening card and one command | ADR-013 |
| `PC-INSTALL.md`, "Steam in the Dock and the menu bar", "with no message" | names the notice and what to do | a hidden comment under that paragraph, marked "with slice B"; it replaces the paragraph's first sentence when slice B is merged |

### 15.5 Architecture

The main fix changes no component, stored format or screen contract, and needs no ADR (TA design 10). The notice (slice B) needs the field `engineNotice` in the Steam status and the command that reports it as shown (ADR-013).

### 15.6 Open questions

| ID | Question | For | Answer, or what holds until then |
|---|---|---|---|
| Q-20 | Does RULE-STP-07 hold for Sikarugir's build? | Domain expert | hypothesis; the limits of REQ-STEAMPATCH-33 apply whatever the answer |
| Q-21 | When is the notice shown: A, B or C? | the stakeholder, through the PM | **Closed 2026-12-28: B**, "Duyệt, có báo" |
| Q-22 | A dead game or other program without a Wine server is not a leftover as defined here. Can the copy be made in that case too, without ending the program? | TA | **Answered (TA ruling, 2026-12-28): yes.** The copy is made and nothing is ended (REQ-STEAMPATCH-35). One case stays: a dead `steam.exe` is still taken for a running Steam until vuretro quits (not seen so far) |
| Q-23 | A background service younger than 5 s with no Wine server is not ended. Is the copy made then? TA design section 4 step 3 says yes; the table of section 3 can be read as no. | TA, before the tests | **Answered (TA ruling, 2026-12-28): yes, the copy is made**; the service is not ended (REQ-STEAMPATCH-32, -35) |
| Q-24 | What does the person see during a wait of several seconds after Open Steam? | Designer, in an item of its own | **Answered for this change (TA ruling, 2026-12-28).** Play shows the existing card (REQ-STEAMPATCH-37). After Open Steam nothing shows until Steam was started, then one message for about 4 s, then nothing until Steam's window. This is so today without any leftover: about a minute on the stakeholder's Mac on 2026-12-28, taken for a failure. The sign that Steam is still starting is STEAM-STARTING-1 (steam-starting.md). |
| Q-25 | A Steam that kept running without the fix after vuretro crashed gives no notice when vuretro opens again. Is that acceptable? | the stakeholder, through the PM, before slice B is built | **Not answered.** On 2026-12-28 the stakeholder was told that we recommend accepting it, and to say so if they disagree; they have not answered this point. Until they do: as REQ-STEAMPATCH-38, no notice until the next cold start without the fix |

### 15.7 Not verified

- The BA ran nothing. The facts are from the backlog row and the TA design; the time limits are budgets, not measurements.
- What left the process behind on 2026-12-23, and whether a normal quit can do it, is not known.
- The Domain expert was not asked in this task (Q-20). No restricted source was read; nothing to log in `CLEANROOM-LOG.md`.
