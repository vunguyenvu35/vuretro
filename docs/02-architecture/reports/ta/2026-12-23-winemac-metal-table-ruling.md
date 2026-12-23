---
id: TA-RULING-WINEMAC-METAL-TABLE
status: draft
date: 2026-12-23
author-role: ta
sources: >
  docs/08-implementation/reports/engineer/2026-12-23-spike-winemac.md (uncommitted) and its evidence in the scratch folder
  wine-spike/abi/ (read only); ADR-012; docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-tray-icon-lifecycle.md;
  docs/03-design/STEAM-1/tech-design.md sections 3 and 8; crates/core/src/steam.rs:12; crates/library/src/adapters/wine_installer.rs
  (dxmt_engine, 564-567), gptk.rs, pe_info.rs; spec steam.md REQ-STEAM-21; read-only nm/strings/size on the installed engine
  sikarugir-10.0, the DXMT copy and the spike's builds. No Wine, Steam or game was started; nothing was built.
links: ADR-012; STEAM-TRAY-1; STEAM-1; CD-035; D-Q05
---
Role: ta

# Ruling: the missing `macdrv_functions` table, the patch scope, and the trial

This report proposes; the stakeholder decides. ADR-012 stays Proposed and has a dated revision with the same content.

## 1. Is the Engineer's "Steam alone is not affected" right?

Yes. It is also right for the games Steam starts, as long as Steam games stay on wined3d.

| Check | Finding | Evidence |
|---|---|---|
| Which engine the Steam path runs | the stock `sikarugir-10.0` only, through `engines::locate_or_fetch(paths, Some(SIKARUGIR))`; never the DXMT copy | STEAM-1 tech design, section 3; `steam.rs:12` |
| Where `winemetal.so` exists | only in `native/wine/dxmt/`, in `engine-copies/dxmt-*` and in Wine Staging.app; **not** in the stock engine | `find`, 2026-12-23 |
| What the stock engine's `d3d11.dll` is | wined3d (its strings name wined3d); the engine's `winemetal.dll` has no unix half to load | `strings` |
| Renderer for Steam games | none chosen per game: games inherit `steam.exe`'s engine and environment, and so run on wined3d; REQ-STEAM-21 is planned for S2 | tech design, section 8 |
| D3DMetal | set up only from an imported game's recipe | `wine_installer.rs:564-567` |
| Who names `macdrv_functions` | only DXMT's `winemetal.so`, in every copy; nothing in the engine itself | `strings`, `nm` |

So for the Steam engine copy to lose a Metal view, a Steam game would have to use DXMT or D3DMetal, and no code path does that today. The gap matters only when REQ-STEAM-21 brings a Metal renderer to Steam games. Steam games that need D3D12 already cannot run on wined3d; that is true with or without the copy.

What the gap means for the future: a Steam game inherits `steam.exe`'s engine. So a DXMT Steam game would need `winemetal.so` *and* our `winemac.so` in the same engine, and DXMT would then find no table.

Remaining doubt: the shipped file's `__text` is 5,920 bytes larger than our unpatched build (`size -m`: 262,792 vs 256,872 bytes). That fits 25 thin wrappers. With different compilers it does not prove that nothing else changed where no string shows. Criterion 5 (Steam unchanged) covers what can be seen. Option (c) would close the doubt.

## 2. Metal-table options

| Option | Cost | Risk | Ruling |
|---|---|---|---|
| (a) Port the table from CrossOver / wine-crossover sources (LGPL) | 1.5-3 days, then again for each pin. A source tarball of several hundred MB with no published checksum (only our own pin on first download); about 300-400 lines; a vendor and licence note | medium: CrossOver's table revision may not be the one that DXMT v0.80 and Sikarugir expect (a silent crash in DXMT); a larger third-party patch; harder to offer upstream | not chosen; the fallback if (c) and (d1) fail |
| (b) Accept the gap: no DXMT/D3DMetal on the Steam copy | about 0.25 day of docs; constraint C-1 recorded in ADR-012 | low today, since nothing uses it. Later, REQ-STEAM-21 cannot give Steam games a Metal renderer until (d1) or (c) is done | **chosen now** |
| (c) Get Sikarugir's own `winemac` source and rebuild from it | about 0.5 day to search and ask; the wait has no bound | low if it arrives: best match, and it covers changes that leave no string. It may never arrive (the DE found no published build source) | **in parallel**, at little cost |
| (d1) Write the table as original code: an exported array of functions that already exist in upstream 10.0, plus thin wrappers. The layout comes from DXMT's published source (zlib licence; already a pinned dependency) and is checked against the order in Sikarugir's binary | about 1 day, 80-150 lines, plus a stakeholder-run DXMT check on a scratch copy; no MinGW, because Sikarugir's PE side already passes the three registry callbacks | low-medium: the registry and window helpers serve D3DMetal, which cannot be checked without the person's GPTK | **chosen when REQ-STEAM-21 needs it** |
| (d2) Binary-patch Sikarugir's `winemac.so` | — | high: our change adds Objective-C methods and state; it cannot be reviewed or offered as usable LGPL source, and it must be redone for each pin | rejected |
| (d3) Apply D1 another way, without our `winemac.so` | — | no route exists without code inside the process: E4 (DYLD) is rejected; no registry value or Info.plist key does it (RULE-WINE-54..56) | none |

Added check A5, for each pin: compare the exports of the shipped `winemac.so` and ours, and rule on every difference.

## 3. Patch scope after the DE's tray-icon report

The two scopes, D1 + P-a2 against D1 + T1/T2 + P-a2:

| | D1 + P-a2 (**proposed**) | D1 + T1/T2 + P-a2 |
|---|---|---|
| Steam's stuck tray menu (STEAM-TRAY-1) | cannot happen: no Steam item, so no menu | cannot happen either; T1 and T2 would be idle for Steam |
| What reaches games | nothing new: D1 applies only to listed exes; P-a2 only to icons owned by listed exes and fails open | T2's global mouse monitor in every process of the copy, games included (criterion 6); T1 posts a message to every thread of the prefix that owns a window |
| Patch size | about 40 (D1) + 60-90 lines | about 105 + 60-90 lines |
| Other programs' tray menus in the Steam prefix (game launchers) | stock behaviour; usually fine, because the menu belongs to the icon's own process | also fixed in the rare case where the menu belongs to another process |
| Trial | criteria 4 and 8 become "no Steam item in the menu bar"; Esc dropped | as now, plus P-a2 |

Ruling: **D1 + P-a2.** T1 and T2 stay as a recorded variant in the spike patch, to be brought back only if a run shows a stuck menu from another program. P-a2 is preferred to P-a1, because P-a1 would also hide game launchers' icons with no way to reach them. P-b (show the icon only while a Steam window is visible) is not recommended: it needs polling in `explorer.exe`, it flickers on Steam's toasts, and its window heuristic can break on a Steam update.

Technical notes for P-a2:
- The process-image lookup from the unix side adds imports, so A1 is re-run for them.
- The list of exes is a prefix value written next to `ShowInDock`. Its name and the fallback belong in the BA's Steam setup spec.
- If the stakeholder keeps the icon, the scope stays D1 + T1 + T2, as built.

The DE's option (c), quitting Steam after a game, reverses D-Q05 and REQ-STEAM-26. It is a separate stakeholder choice and outside ADR-012.

## 4. Can the trial (criteria 3-8, G-1 test prefix, Spacewar) go ahead now?

The Metal gap does **not** block it. Spacewar and the Steam client run on wined3d in the Steam prefix.

Even so, the TA advises **not** running it on the current build. The current build carries T1 and T2 and lacks P-a2. If the stakeholder chooses to hide the icon, the shipped binary would differ from the trialled one, and A4 and criteria 3-7 would have to be repeated, each time with the stakeholder doing the clicks.

| Option | Pros | Cons |
|---|---|---|
| **A (recommended)**: the stakeholder first chooses hide or keep; the Engineer rebuilds D1 + P-a2 (about 0.5 day); one trial | one round of stakeholder clicks, on the binary that would ship | starts about half a day later |
| B: run the trial now on D1 + T1 + T2 | Dock evidence today | repeated on the final binary if P-a2 is chosen; tests T1 and T2, which may be dropped |

## 5. One consolidated recommendation for the PM to put to the stakeholder

1. **Steam's menu-bar icon:** hide it in vuretro's Steam (DE option (a), variant P-a2). Steam's window stays reachable through Open Steam and its Dock icon.
2. **Patch scope:** D1 (one Dock icon) + P-a2 (no Steam menu-bar item); T1 and T2 dropped.
3. **Metal table:** ship without it under constraint C-1 (no DXMT or D3DMetal on the Steam copy, which matches today's behaviour). Write it as original code (d1) when REQ-STEAM-21 needs a Metal renderer for Steam games. Ask for Sikarugir's source (c) in parallel.
4. **Trial:** after the choice in item 1, on the rebuilt binary, with criteria 3-7 as amended in ADR-012.
5. **Separate choice:** quitting Steam after a game (DE option (c)) reverses D-Q05. It needs its own decision request.

## 6. Side finding (out of scope; for the PM to log)

`native/wine/Wine Staging.app` holds DXMT's `winemetal.so`, but its `winemac.so` does not export `macdrv_functions` (`nm`, 2026-12-23). DXMT games on the Wine Staging engine may therefore get no Metal view. Not verified by a run; the PM should log it in the backlog.

## Not verified

- Nothing was run.
- The renderer path is from reading code on this branch and from the files installed on one Mac.
- The DXMT consumer layout was not read from DXMT's source in this ruling.
- The 5,920-byte difference is only a size comparison.
- P-a2's line count and imports are the DE's estimates.
