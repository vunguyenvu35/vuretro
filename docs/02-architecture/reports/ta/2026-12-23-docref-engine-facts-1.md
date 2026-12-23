---
id: TA-RULING-DOCREF-ENGINE-FACTS-1
status: draft
date: 2026-12-23
author-role: ta
sources: >
  Code on main at 0a05bdf (read only): crates/library/src/adapters/engines.rs, wine_installer.rs, game_fixes.rs, pe_info.rs,
  pc_profile.rs, pc_recipes.rs, machine.rs, steam/real.rs, steam/command.rs; crates/library/data/pc_games.json, game_fixes.json;
  .github/workflows/release.yml. Documents: docs/04-wbs/backlog.md (DOCREF-ENGINE-FACTS-1, WINE-STAGING-METAL-1, BASE-PREINST,
  BASE-ALLGAMES); docs/01-business-analysis/reports/ba/2026-12-23-reference-ch2-requirements.md (#6, #7, #18, Q-02, Q-03);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-reference-ch3-domain.md (#16, lines 75-94, 325);
  docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md (X-09, Q-A07, Q-A08); GLOSSARY.md; USE-CASES.md UC-13;
  docs/01-business-analysis/spec/steam.md, docs/01-business-analysis/spec/pc-game-window.md, docs/01-business-analysis/spec/wiz-archive.md, docs/01-business-analysis/spec/base-runtimes-retry.md; docs/09-user-guide/PC-INSTALL.md,
  USAGE.md; docs/02-architecture/ARCHITECTURE.md, DATA-DICTIONARY.md; docs/08-implementation/DEVELOPMENT.md;
  docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md; docs/06-governance/PENDING-DECISIONS.md (P-12).
  No Wine, game or Steam was started; nothing was built; no cargo or npm (docs only, CD-006).
links: DOCREF-ENGINE-FACTS-1; DOCREF-SRS-1; DOCREF-SPECFIX-1; DOCREF-DOMRULES-1; DOCREF-USERGUIDE-1; WINE-STAGING-METAL-1;
  BASE-PREINST; P-12; DOC-REF-1
---
Role: ta

# DOCREF-ENGINE-FACTS-1: four engine facts read from the code on `main`

All line numbers are at `main` 0a05bdf. "Fact" means the code does this today; the documents must follow it. "Choice" means a stakeholder could want something else; those are listed in section 6.

## 1. The default Wine engine (Ch2 #6, Q-02, Q-A07, X-09)

**Fact.** The engine a Windows game gets when nothing is named (`engine` absent or `"default"`) is **"the Wine the app fetches": Wine Staging 11.21 from github.com/Gcenx**. It is not Sikarugir. More precisely it is the first Wine found in this order: `VURETRO_WINE`, the app's fetched copy (`<data>/native/wine/Wine Staging.app`), a `wine`/`wine64` on the search path, CrossOver's `wine`. Staging 11.21 is fetched only when none of these is there. So on a Mac that already has a Wine on `PATH`, the "default" is that Wine, not 11.21.

There is one exception and one separate path:
- A game whose **profile** says `renderer: dxmt` and names no engine is **played** on Sikarugir 10.0 (in a DXMT copy of it). This is decided in `engine_for`.
- **Steam** and every Steam game always run on Sikarugir 10.0. Steam does not read profiles or the default.

| Path | Engine when none is named | Where decided |
|---|---|---|
| Library game: Play / first set-up (`prepare_with`) | default (Staging 11.21 or a found Wine); Sikarugir copy if the profile's renderer is `dxmt` | `wine_installer.rs:3003-3014` `resolve_wine` → `engines.rs:145-150` `engine_for` → `engines.rs:128-130` `locate` → `wine_installer.rs:369-378` `locate_wine` |
| "Retry Windows components" (`retry_base`) | same as Play | `wine_installer.rs:3039` |
| Wizard install (installer or picked folder or archive) | **default, whatever the renderer**: `engine_for` is not called | `wine_installer.rs:3794-3795` `engines::locate_or_fetch(paths, profile.engine)` |
| "Run the disc's installer…" | always the default, even if the profile names an engine | `wine_installer.rs:3251` `locate_wine` |
| Wine tools (winecfg and others) | the profile's engine, else the default; the renderer is not looked at | `wine_installer.rs:3334` `engines::locate` |
| Steam setup, Steam, Steam games | always Sikarugir 10.0 | `steam/real.rs:242-248`, `steam/command.rs:83-87` |

Evidence:
- `engines.rs:19-20`: `DEFAULT = "default"`, "The id of the Wine that the app fetches".
- `engines.rs:22-24`: `SIKARUGIR = "sikarugir-10.0"`, "The app fetches it when a game asks for it".
- `engines.rs:88-89`: the engine list shows the default as "Wine (the one the app fetches)".
- `wine_installer.rs:32`: the pinned URL `wine-staging-11.21-osx64.tar.xz`. `:43` is the program path inside `Wine Staging.app`.
- `engines.rs:660-674`: the unit test pins `engine_for`. DXMT with no engine or with `default` gives Sikarugir. A named engine wins. Everything else gives `None`, which means the default.

Documents:
- **Agree:**
  - `docs/01-business-analysis/spec/steam.md:73, 115, 264`: "Wine Staging 11.21, the app's default engine".
  - `docs/08-implementation/DEVELOPMENT.md:155`.
  - `docs/09-user-guide/PC-INSTALL.md:35, 221`.
  - `docs/09-user-guide/USAGE.md:48`: "an existing Wine on the computer is used instead".
  - `ARCHITECTURE.md:95`.
  - ADR-008 lines 16 and 53.
  - The Domain chapter (`reference-ch3-domain.md:78`).
- **Disagree:**
  - `GLOSSARY.md:55` (Engine): "`default`, Sikarugir's Wine 10.0".
  - `USE-CASES.md:188` UC-13 step 2: "engine (the fetched Sikarugir Wine 10.0, or one added)".
- **Incomplete:** `DATA-DICTIONARY.md:308`: "null is the default engine" does not say which engine that is.

Verdict: **a fact. The documents must follow it.** Ch2 #6 / Q-02 / Q-A07 is answered: the default is Wine Staging 11.21 (or a Wine already on the Mac). Sikarugir 10.0 is used only for profile-DXMT games at play time and for Steam. Changing the default would be a new stakeholder choice. Nobody has proposed it, and CD-027 line 28 already says any default the user sees is the stakeholder's. So no decision is requested now.

## 2. Scope of `game_fixes.json` (Ch2 #7, Q-03, Q-A08, X-09)

**Fact.** The fixes apply only to **Windows games run through Wine with one prefix per game**: library disc games and games added by the PC wizard, on macOS (and Linux). They are applied only when `machine::translated()` is true. They do **not** apply to:
- Steam games;
- native macOS games;
- Windows games on a Windows host.

Evidence:
- `game_fixes.rs:1-3, 198-207`: the module says the fixes are "settings of a game that are known to make it stutter on a Mac that runs it translated by Rosetta". `apply` returns at once when `translated` is false.
- The one caller is `wine_installer.rs:2016-2022`, inside `prepare_with`, on the path where the game is already set up (`Ready` exists). The first set-up does not apply fixes. The game has not written its ini file yet, and the next Play does it.
- `prepare_with` returns early on a Windows host (`wine_installer.rs:1922-1924`, `windows_pc::prepare`), so no fix is applied there.
- The Steam adapter never calls `game_fixes` (a grep of `adapters/steam/` finds no use). Steam games are started by Steam inside Steam's prefix.
- Native macOS games (ADR-002) do not go through `wine_installer`.
- The other two lists in the same module, `game_windows.json` and `game_desktops.json`, are also used only by the Wine launch (`wine_installer.rs:579-593`).
- The single entry today is `fix:nfs13-reverb` for `NFS13.exe` (`crates/library/data/game_fixes.json`).

Documents:
- **Agree, mostly:**
  - `GLOSSARY.md:58` (Fix): "one Windows game … to stop stutter under Rosetta". It should add "Wine games of the library and the wizard; not Steam games".
  - `USE-CASES.md:188` UC-13 step 4: correct for wizard and library games.
  - `DATA-DICTIONARY.md:473-477`.
- **Disagree:** `docs/01-business-analysis/spec/pc-game-window.md:37` (REQ-WIN-12): "`game_fixes.json` is for Rosetta fixes of native macOS games, not Wine games". This is wrong. It is the reverse.
- **Not a contradiction but easily misread:** `docs/01-business-analysis/spec/steam.md:176` REQ-STEAM-21 asks for fixes from `game_fixes.json` for Steam games. It is a **hypothesis requirement for slice S2, not built**. Today Steam games get no fix. The spec should say "not built; S2" so a reader does not take it as current behaviour.

Verdict: **a fact. The documents must follow it.**

**Side finding (possible defect, not verified by a run).** `machine::translated()` (`machine.rs:73-83`) asks whether *vuretro's own process* runs under Rosetta (`sysctl.proc_translated`). It does not ask about the game's Wine process. The release build is `universal-apple-darwin` (`.github/workflows/release.yml:20`), so on an Apple-chip Mac vuretro runs natively and `translated()` is false. The x86_64 Wine still runs under Rosetta. As written, the NFS reverb fix is therefore applied only when vuretro itself was started under Rosetta (an Intel-only build, or "Open using Rosetta"). The same condition sets `ROSETTA_ADVERTISE_AVX` (`machine_env`, `wine_installer.rs:538-552`). I did not run it. The PM may log this as a New defect for reproduction. Whether the reverb fix is wanted on every Apple-chip Mac is a domain question for the Domain expert, not a stakeholder choice.

## 3. `preinstalled` folders and base runtimes (Ch2 #18)

**Fact.** A game added from a folder that is already installed (`preinstalled`) **gets the base runtimes**. These are `corefonts` and `vcrun2015` through winetricks. Only a game that an installer installed gets `nobase`. This is REQ-WIZA-58 as decided (Q-14 A, 2026-12-14) and it is built. BASE-PREINST (make `preinstalled` games `nobase`) is **not built**. It is a pending stakeholder choice (P-12).

Evidence:
- `wine_installer.rs:3929-3936` `base_marks`: `Installer` gives `["installed", "nobase"]`. `Folder` gives `["installed"]`. The doc comment cites REQ-WIZA-58.
- `wine_installer.rs:3815-3829`: a wizard file counts as `preinstalled` when the profile says so or the app guesses it (`profile.preinstalled.unwrap_or(info.preinstalled)`). It is never `preinstalled` for an `.iso`. A preinstalled file becomes `PlaceSource::Folder`. An archive's installed game (`Start::Archived`, `:3832-3843`) is also `Folder`.
- `wine_installer.rs:2514-2519` `pending_base_verbs` and `:2538-2542` `base_not_done`: only `nobase` skips the base set.
- `apply_winetricks` calls `pending_base_verbs` at `:2880`.
- The wizard runs the base set through `apply_profile` at the end of the install (`:4283-4285`). It reports `runtimes_failed`.
- Tests pin the rule:
  - `the_base_runtimes_are_skipped_only_for_a_game_that_an_installer_installed` (`:6974-6990`);
  - the Feeding Frenzy folder test (`:7246-7251`) asserts `corefonts` ran and there is no `nobase`.
- Related: a library disc game set up by its recipe starts with no marks (`prepare_with`, `:2048-2051`), so it also gets the base set at first set-up.

Documents:
- **Agree:**
  - `docs/01-business-analysis/spec/wiz-archive.md:138` REQ-WIZA-58.
  - `docs/03-design/WIZ-ARCHIVE/tech-design.md:13, 32, 282`.
  - `PC-INSTALL.md:42`, for the installer half.
  - `USE-CASES.md:150` UC-09.
- **Read as a contradiction because of its wording:** `docs/01-business-analysis/spec/base-runtimes-retry.md:54` REQ-BASE-06: "BASE-PREINST: `preinstalled` as `nobase`; today's rule and its tests stay as they are". It means "this item does not do BASE-PREINST; today's rule (REQ-WIZA-58: preinstalled gets the base set) stays". It reads as if `preinstalled` were `nobase` today.
- **Stale:**
  - `docs/01-business-analysis/spec/wiz-archive.md:52` RULE-WIZA-17: "`install_game` marks every game `installed` and `nobase` … about 2957". This was true before REQ-WIZA-58.
  - Backlog BASE-PREINST: the line references "~3091-3092, tests ~6046-6060, 6115" are now `3929-3936` and `6974-6990`, `7246-7251`.
- **Incomplete:** `PC-INSTALL.md:42` should add that a game added from a folder or an archive's installed game gets the base set (REQ-WIZA-58).

Verdict: **a fact. The documents must follow it.** Whether to change it is BASE-PREINST, already in front of the stakeholder (P-12). No new decision request.

## 4. How a DXMT game reaches the Staging engine (Ch3 #16, WINE-STAGING-METAL-1)

`engine_for` sends a DXMT game with no named engine to Sikarugir, but only where `engine_for` is called. That is `resolve_wine`, and it reads only the **profile's** renderer (`wine_installer.rs:3008`). The code has four ways around it.

| # | Path | What happens | Draws on Staging? | Today |
|---|---|---|---|---|
| P1 | **Wizard install on an Apple-chip Mac of a Direct3D 10/11 game** (the usual case) | `install_game_with` takes the Wine from `profile.engine` only (`:3795`), so it is Staging. The prefix is made and the installer runs under Staging. After the install, `pe_info::fit_to` turns the suggestion to `dxmt` (`pe_info.rs:179-193`, note "the engine of Sikarugir runs it"). `chosen.renderer` takes it (`:4260-4262`). `apply_profile(&env, …)` (`:4283`) runs `dxvk_for("dxmt")` (`:2211-2216`). That runs `install_unix_lib(&env.wine, …)`, which copies DXMT's **`winemetal.so` into the Staging engine itself** (`:863-878`: `<engine>/lib/wine/x86_64-unix`) | No: the next Play goes through `resolve_wine`, so the game draws on the Sikarugir DXMT copy. The Staging engine is changed, against the stated intent of `dxmt_engine` (`:939-943`: "the engine the app fetched is not changed"). The prefix was made by Staging 11.21 and is then run by Sikarugir 10.0 (an older Wine on a prefix of a newer one; risk, not verified) | **Happens.** This is the most likely way `winemetal.so` got into `Wine Staging.app` (TA ruling 2026-12-23, line 27) |
| P2 | **Recipe with `"renderer": "dxmt"`** in `pc_games.json` and no profile renderer | `resolve_wine` sees no profile renderer, so the engine is the default. `with_profile` / `pc_profile::over` keep the recipe's renderer (`pc_profile.rs` `over`, about line 37). `apply_recipe` / `apply_profile` install DXMT into the prefix and `winemetal.so` into Staging. `Launch.dxmt` is true (`:511`) | **Yes**: the case WINE-STAGING-METAL-1 describes (no Metal view expected) | **Latent**: no recipe names `dxmt` today (`pc_games.json` has `road-rash` and `megaman-x8`, neither has a renderer). Recipes have no `engine` field (`pc_recipes.rs`) |
| P3 | The person names an **added** engine with DXMT | `engine_for` returns the named engine (by design: a named engine wins) | Possibly, if that engine has no Metal table | Person's override; by design |
| P4 | **Wine tools** for a DXMT game with no engine | `run_tool` uses `engines::locate(profile.engine)`, which gives Staging (`:3334`) | No drawing by the game; the tools run on another engine than the game | Happens; minor inconsistency |

Paths that do **not** lead there:
- A profile that names `default` with DXMT goes to Sikarugir (`engines.rs:146` filters `default`).
- Steam is always Sikarugir, and no DXMT reaches the Steam path (CD-037 C-1).
- "Retry Windows components" uses `resolve_wine`.

Verdict: **a fact** (paths read from the code; none was run). WINE-STAGING-METAL-1 can now state its reproduction precisely:
- P2 is the only path where a DXMT game would draw on Staging, and it is not used today.
- P1 is real and leaves `winemetal.so` in the fetched engine, but the game is played on Sikarugir.

What to do about P1 and P2 is a technical fix (section 6, D-1). It does not change what the user sees by default when it is done as recommended.

## 5. Corrections owed, per document and owner

None of these was applied by me. The owners apply them in the named items.

| # | Document (line) | Correction | Owner, item |
|---|---|---|---|
| C-01 | `docs/01-business-analysis/GLOSSARY.md:55` (Engine) | Replace "(`default`, Sikarugir's Wine 10.0)" with: "the default, `default`: the Wine the app fetches, Wine Staging 11.21 from Gcenx, or a Wine already on the Mac; Sikarugir's Wine 10.0, `sikarugir-10.0`, is fetched when a game needs it: a DXMT game that names no engine, and Steam" | BA, DOCREF-SRS-1 |
| C-02 | `GLOSSARY.md:58` (Fix) | Add scope: "applied to Windows games of the library and the wizard (one prefix each), when the app runs translated by Rosetta; not to Steam games or native macOS games" | BA, DOCREF-SRS-1 |
| C-03 | `docs/01-business-analysis/USE-CASES.md:188` UC-13 step 2 | "engine (the default, Wine Staging 11.21, or Sikarugir Wine 10.0, or one added)"; step 4: add "for games of the library and the wizard, not Steam games" | BA, DOCREF-SRS-1 |
| C-04 | `USE-CASES.md:190` UC-13 E1 | Add that the wizard installs on the default engine and the game is then played on Sikarugir (P1), until D-1 is decided | BA, DOCREF-SRS-1 |
| C-05 | `docs/01-business-analysis/spec/pc-game-window.md:37` REQ-WIN-12 | Replace "for Rosetta fixes of native macOS games, not Wine games" with "for Rosetta fixes of Windows games run through Wine (library and wizard games); not for this item because it holds ini settings, not window modes" | BA, DOCREF-SPECFIX-1 |
| C-06 | `docs/01-business-analysis/spec/steam.md:176` REQ-STEAM-21 | Mark "not built (S2); today Steam games get no renderer choice and no `game_fixes.json` fix" | BA, DOCREF-SPECFIX-1 |
| C-07 | `docs/01-business-analysis/spec/base-runtimes-retry.md:54` REQ-BASE-06 | Reword: "This item does not change which games get the base set: today an installer game is `nobase` and a game added from a folder or an archive's installed game gets the base set (REQ-WIZA-58). BASE-PREINST, which would make `preinstalled` games `nobase`, is a pending stakeholder choice (P-12) and is not done here" | BA, DOCREF-SPECFIX-1 |
| C-08 | `docs/01-business-analysis/spec/wiz-archive.md:52` RULE-WIZA-17 | Mark the sentence "`install_game` marks every game `installed` and `nobase`" as the state before REQ-WIZA-58, with the current code reference `wine_installer.rs` `base_marks` | BA, DOCREF-SPECFIX-1 (Domain expert confirms the rule text, DOCREF-DOMRULES-1) |
| C-09 | `reports/domain-expert/2026-12-23-reference-ch3-domain.md:75, 78, 94, 325` and the Wine domain rules (`docs/01-business-analysis/spec/domain-wine.md`, which RULE-WINE-RENUM-1 is to create; it does not exist on `main` yet) where they state the engine rule | Rule: "named engine wins; at Play a profile renderer `dxmt` with no engine gives Sikarugir; the wizard install, the disc installer and the Wine tools use the default; a recipe renderer is not considered" (P1, P2, P4). Line 325 (WINE-STAGING-METAL-1): name P1 and P2 | Domain expert, DOCREF-DOMRULES-1 |
| C-10 | `docs/09-user-guide/PC-INSTALL.md:221` | After "names no engine is therefore run by the engine of Sikarugir", add "(at Play; the install itself runs on the default Wine)" | DOCREF-USERGUIDE-1 owner (Engineer; renderer facts checked by the Domain expert) |
| C-11 | `PC-INSTALL.md:42` | Add: "A game added from a folder, or found installed in an archive, does get them (REQ-WIZA-58)" | same as C-10 |
| C-12 | `docs/02-architecture/DATA-DICTIONARY.md:308` | "null is the default engine (the Wine the app fetches, Staging 11.21, or a Wine found on the Mac); for a DXMT profile at Play, Sikarugir" | TA, DOCREF-IFDD-1 |
| C-13 | `docs/04-wbs/backlog.md` BASE-PREINST row | Update the code line references (section 3) | PM |
| C-14 | `docs/04-wbs/backlog.md` WINE-STAGING-METAL-1 row | Add the paths P1 (happens; changes the fetched engine; game played on Sikarugir) and P2 (latent; the only path that draws DXMT on Staging), with this report as the reference | PM |

The appendix rows X-09, Q-A07 and Q-A08 and Ch2 Q-02 and Q-03 are answered by sections 1 and 2. Their owners (PM; BA) can mark them answered with a link to this report.

## 6. Decision requests and items for the PM

(a) and (c) are **facts, not choices**. No stakeholder decision is needed to correct the documents. The two open choices that touch them already exist and are not reopened here:
- changing the default engine: nobody proposes it;
- BASE-PREINST: P-12.

**D-1 (for the PM to triage into WINE-STAGING-METAL-1; technical, level 1 unless the PM sees a default change).** P1 writes into the fetched engine, and P2 would draw DXMT on Staging.

| Option | What | Pros | Cons, cost |
|---|---|---|---|
| A | Leave the code; documents only (section 5) | No code | Staging keeps a foreign `winemetal.so`; a future `dxmt` recipe would hit P2; prefix made by 11.21, played by 10.0 |
| B | (1) `install_unix_lib` only into a DXMT engine copy, never into an engine the app fetched or the person added. The Play path already puts `winemetal.so` in the copy (`dxmt_engine`, about `:975-990`). (2) `resolve_wine` uses the effective renderer (recipe plus profile), so a `dxmt` recipe goes to Sikarugir too | Closes P1's side effect and P2; small change in one file; nothing the person sees changes; unit-testable with the existing fakes | Needs tests (a DXMT recipe resolves to Sikarugir; the fetched engine's lib folder is untouched after a wizard DXMT install). The 11.21-made prefix remains |
| C | B, plus run the wizard install on the engine the game will play on when the renderer is already `dxmt` before the install (chosen in Advanced) | Prefix made by the same Wine that plays it, in that case | Does not help the common case: the `dxmt` suggestion comes from the installed program, after the install. More change |

**Recommendation: B**, reproduced first as WINE-STAGING-METAL-1 already requires. Use one real check: install a D3D11 game through the wizard on an Apple-chip Mac, then confirm whether `winemetal.so` appears in `Wine Staging.app` and on which engine the game draws. The prefix-version question (11.21 prefix, 10.0 runtime) goes to the Domain expert as a question, not a decision.

**D-2 (for the PM, possible defect).** As written, `game_fixes` and `ROSETTA_ADVERTISE_AVX` depend on vuretro's own process being translated, not on the game's (section 2, side finding). My recommendation is to log it as New for reproduction. Whether the reverb fix is wanted on every Apple-chip Mac is a domain question.

## 7. What was not verified

- Nothing was run: no Wine, no game, no wizard install, no Steam. All facts come from reading the code at 0a05bdf.
- P1 as the cause of `winemetal.so` in `Wine Staging.app` is the only writer I found in the code (`install_unix_lib` with the install's Wine). I did not reproduce it.
- That P2 draws no Metal view rests on the TA ruling's binary reading (no `macdrv_functions` in Staging's `winemac.so`). No game was run.
- The effect of an 11.21-made prefix run by Sikarugir 10.0 is not known.
- The `translated()` finding assumes the shipped app is native arm64 on Apple chips (release target `universal-apple-darwin`). I did not check a built app's process, and I did not check how the dev build is launched on the stakeholder's Mac.
- `locate_wine`'s fallback order (a `wine` on `PATH` or CrossOver used as the default) was read, not tried.
- Line numbers outside the quoted ranges are approximate ("about") where marked. The documents were read only at the cited lines, not in full.
