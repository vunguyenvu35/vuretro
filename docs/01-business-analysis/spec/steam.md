---
id: SPEC-STEAM
status: approved (built in part, per the backlog row STEAM-1: slices 1-3 merged to main as 8ceb5d5, 5e3f3fc and 35150c3; slice 4, the guide, contract tests and clean-up with no new behaviour, belongs to the change that holds this line and counts as done only when that change is merged after the Tester's PASS; S2 parts such as REQ-STEAM-21 not built)
date: 2026-12-23
revised: 2026-12-23, DOCREF-SPECFIX-1 (BA): REQ-STEAM-05 open-number note, REQ-STEAM-10a placement note, REQ-STEAM-21 build state from correction C-06 of docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md, section 11.5 proposed priorities; no requirement meaning changed. 2026-12-28, DEF-034 (BA): one line added to REQ-STEAM-26, approved by the stakeholder the same day, "Duyệt, có báo" (relayed by the coordinator). 2026-12-29, slice 4 (BA): the source that meets the RULE-WINE-18 line of REQ-STEAM-27 recorded, on the TA's recommendation; status line brought up to date
approved: 2026-12-21, by the stakeholder (vuvn), "theo khuyến nghị, duyệt hết" (relayed by the PM); Q-01..Q-08 closed with the recommended options
author-role: ba
sources: >
  The stakeholder's message of 2026-12-21, "tôi đã xoá game BlazBlue-Cross-Tag-Battle-AnkerGames.zip. sẽ thử lại sau. Tập trung tích hợp steam vào vuretro",
  recorded as CD-027 (docs/06-governance/decisions/CD-027.md: Steam, the Windows client under Wine, is in scope; level 2);
  the stakeholder's login decision of 2026-12-21, "theo khuyến nghị, đăng nhập trong cửa sổ Steam" (relayed by the PM);
  Domain-expert spike docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md (all sections, E1 results, E2 preparation; RULE-WINE-10..21 as numbered there);
  Domain-expert diagnosis docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md (RULE-WINE-01..09 as numbered there);
  docs/01-business-analysis/spec/pc-quickexit.md (approved; REQ-QEXIT-*); docs/01-business-analysis/spec/play-lock.md (REQ-LOCK-*);
  docs/09-user-guide/PC-INSTALL.md (lines 54-62 not-goals, 79, 86, 132, 138); docs/02-architecture/ARCHITECTURE.md (context diagram hosts, line 32; one playing slot, line 77; pinned downloads, line 152);
  docs/04-wbs/backlog.md rows BBTAG-PLAY-1, PFX-WINVER-1, PC-HANDOFF-1, PC-QUICKEXIT-1, INST-ENGINE-1;
  AGENT.md (non-negotiables, "no manual configuration"). Nothing was run by the BA. No reference source with a restricted licence was read.
links: STEAM-1 (docs/04-wbs/backlog.md, row STEAM-1); CD-027; BBTAG-PLAY-1; PFX-WINVER-1; PC-HANDOFF-1; PC-QUICKEXIT-1; INST-ENGINE-1; ADR-007; docs/01-business-analysis/spec/pc-quickexit.md; docs/01-business-analysis/spec/play-lock.md; docs/09-user-guide/PC-INSTALL.md
---
# Play your Windows Steam games from vuretro on a Mac

Status approved by the stakeholder on 2026-12-21: "theo khuyến nghị, duyệt hết" (relayed by the PM). The stakeholder questions Q-01..Q-08 took the recommended options (D-Q01..D-Q08 below). The role questions Q-09..Q-27 stay open and are settled by the TA, the Designer and the Domain expert within these decisions. Backlog item: [STEAM-1](../../04-wbs/backlog.md). Sourcing labels used below: **observation** = seen on the stakeholder's Mac by the Domain expert (E1, 2026-12-21) or read in the code or docs (the BA ran nothing); **documentation** = public or vendor knowledge reported by the Domain expert, not re-read on 2026-12-21; **decision** = the stakeholder's choice; **hypothesis** = not confirmed, always with a question ID (Q-NN) that settles it.

## Decisions already taken
- D-SCOPE (CD-027, 2026-12-21): "tôi đã xoá game BlazBlue-Cross-Tag-Battle-AnkerGames.zip. sẽ thử lại sau. Tập trung tích hợp steam vào vuretro". The Windows Steam client run under Wine inside vuretro is in scope as a feature, level 2.
- D-LOGIN (stakeholder, 2026-12-21, relayed by the PM): "theo khuyến nghị, đăng nhập trong cửa sổ Steam". The person logs in only in Steam's own window: account name and password with Steam Guard, or the QR code with the Steam mobile app. "Remember me" is Steam's own. vuretro never sees, stores or sends credentials. Applied in REQ-STEAM-08.
  - Rejected for the MVP: vuretro asking for the password itself (a SteamCMD-style login).
  - Not chosen for the MVP and kept as a possible later slice (S4): "Link Steam account" through Sign in through Steam (OpenID) plus Steam's Web API list of owned games. The Web API key is a secret and can never go in the repository, so that slice would need the person's own key or a public Steam profile. This is not an open question for now.
- Stakeholder decisions of 2026-12-21, "theo khuyến nghị, duyệt hết" (relayed by the PM), each the recommended option of section 11.1:
  - D-Q01 (Q-01 = A): one shared Steam setup per Mac user; log in once, the client once, every Steam game reachable from it. Applied in REQ-STEAM-10 and -25.
  - D-Q02 (Q-02 = A): the MVP is the full S1, built in order so that "Set up Steam + log in + Open Steam" is a checkpoint inside it. Applied in section 7.
  - D-Q03 (Q-03 = A): imported games that need a running Steam client (US-5) are the later slice S3, after E2 and Q-20. Applied in section 7.
  - D-Q04 (Q-04 = A): "Remove" in vuretro on a Steam game opens Steam's own uninstall for that game. Applied in REQ-STEAM-13.
  - D-Q05 (Q-05 = A): Steam is started when needed, keeps running in the background while vuretro is open (also after Stop), and is closed when vuretro quits. Applied in REQ-STEAM-17, -19 and -26.
  - D-Q06 (Q-06 = A): Steam for Mac is out of scope. Applied in REQ-STEAM-11 and section 6.
  - D-Q07 (Q-07 = A): macOS only; nothing about Steam on the Windows and Linux builds. Applied in REQ-STEAM-01.
  - D-Q08 (Q-08 = A): the feasibility gate G-1 runs before the Engineer starts; the TA's design goes on in parallel. Applied in section 8.

## 1. Goal
The person owns Windows games on Steam. On their Mac they want to set up Steam once without configuring anything. Then they want to start those games from vuretro's library like any other game, with play time, the one-game lock and Stop working as they do today.

This reverses, for Steam only, the not-goal in `docs/09-user-guide/PC-INSTALL.md` lines 62 and 132 and RULE-WINE-18 (spike). Other store clients stay out of scope.

## 2. User stories
- US-1: As a person with Windows games on my Steam account, I set up Steam in vuretro with one action and log in in Steam's own window, so that I never type my password into vuretro.
- US-2: As that person, I install games in Steam's own window, and they appear in vuretro's library by themselves with their name.
- US-3: As that person, I press Play on a Steam game in vuretro and the game starts. Steam is started first if needed. Play time is counted, no other game can be started meanwhile, and Stop ends the game.
- US-4: As that person, I can see how much space Steam takes, and I can remove it completely.
- US-5 (later slice S3, D-Q03): As a person who imported a copy of a game myself, whose program needs a running Steam client, I can have it run next to vuretro's Steam.

How the spec treats third-party copies (decision, AGENT.md "Non-negotiable"; PC-QUICKEXIT REQ-QEXIT-12):
- vuretro launches the person's own files, as it does today for any imported game.
- It ships no cracks, finds none and downloads none. It names no release or site and gives no advice on where to get a copy.
- US-5 is written in terms of "a program that needs a running Steam client". Whether that program is a bought game copied from elsewhere or something else is not looked at, and it changes nothing in the app.
- The app never changes a game's files to make it run with or without Steam (RULE-WINE-17, spike: putting in a Steam emulator is DRM circumvention).

## 3. Words
- **Steam**: Valve's Windows Steam client (`steam.exe` and its helpers), run under Wine by vuretro. Not Steam for Mac.
- **Steam setup**: everything vuretro creates to run Steam:
  - the Wine prefix Steam is installed in;
  - the client files that Valve's installer and updater put there;
  - the games Steam installs into its own library folder in that prefix.
  Where those live is for the TA (REQ-STEAM-10).
- **Steam game**: a game installed by Steam into the Steam setup, identified by its Steam app ID.
- **Ready**: Steam is running, logged in and able to start a game (how the app tells is Q-14).
- **Run time, ended by itself, quick exit**: as in `pc-quickexit.md`.

## 4. Domain rules used
These come from the Domain expert. They are to be moved into `spec/domain-wine.md`, which does not exist yet.

Rule IDs below are those of the named reports, with the report in brackets. The IDs RULE-WINE-07..11 are used twice with different meanings (the quick-exit answers on one side, the diagnosis and spike on the other). Renumbering is Q-26 (Domain expert).

- RULE-WINE-20 (spike), **confirmed on this Mac, 2 runs, 2026-12-21 (observation)**: the Windows Steam client build 1797451042 shows a usable, redrawing "Sign in to Steam" form on the Sikarugir 10.0 (revision 3) engine. The prefix reports Windows 10, and `steam.exe` is started with no flags and no DLL overrides beyond the app's default `mscoree,mshtml=`.
- RULE-WINE-09 (diagnosis) and RULE-WINE-11 (spike), **confirmed (observation)**: on Wine Staging 11.21, the app's default engine, the same Steam build's window stays black with every flag tried. So Steam must not run on Staging 11.21. Why Sikarugir works is a hypothesis (Q-19).
- RULE-WINE-15 (spike), **confirmed (observation)**: the current Steam client needs the prefix to report Windows 10 or later. With Windows 7 it takes a legacy build and crashes.
- RULE-WINE-07 (diagnosis), **confirmed**: the app's base winetricks step `vcrun2015` leaves a prefix reporting Windows 7.
- RULE-WINE-21 (spike), **confirmed (observation)**: Sikarugir needs `DYLD_FALLBACK_LIBRARY_PATH` set to its `lib` and `lib/external` folders. A launcher under `/usr/bin` (for example `nohup`) strips that variable (SIP), and then `wineserver` fails.
- RULE-WINE-14 (spike), **hypothesis, Q-20**: a game that needs the Steam client must run in the same prefix, under the same wineserver, as a running, logged-in Steam.
- RULE-WINE-19 (spike), **hypothesis (documentation), Q-23**: the first login needs Steam's own window. `-silent` helps only after a saved login. `-login <user> <pass>` would put a password on a command line and is not acceptable (and is excluded by D-LOGIN).
- RULE-WINE-12/13 (spike), **confirmed as read, effect not run**: winetricks' `steam` verb and Porting Kit's preset both disable `gameoverlayrenderer`. Whether vuretro needs to do that is Q-22.
- RULE-WINE-17 (spike), **confirmed (project rule)**: vuretro never puts in a Steam emulator.
- RULE-WINE-01 (diagnosis; confirmed for one release in `pc-quickexit.md`): a program with OnlineFix files needs a running, logged-in Steam. That it then starts with Steam running is **not verified** (E2 postponed, CD-027; Q-20).

Not yet shown on any Mac (spike, "Not verified"):
- a successful login, or Steam Guard;
- Steam's library and store pages after login;
- a download;
- a game started next to Steam.

Every requirement that depends on these is gated by G-1 (section 8).

## 5. Requirements

### 5.1 Scope and boundaries
- **REQ-STEAM-01** (decision; source: CD-027, D-Q07): The feature runs the Windows Steam client under Wine, on macOS only.
  - On the Windows and Linux builds nothing about Steam is shown (decision, D-Q07).
  - Check: on a non-macOS build no Steam entry, action or message appears.
- **REQ-STEAM-02** (decision; source: AGENT.md non-negotiable, CD-027 section 3): vuretro does not ship any Steam file. The only Steam program vuretro downloads is Valve's official installer, from Valve's own server, on the person's machine. Everything else the client fetches, Steam fetches itself.
  - Check (review): the repository and the app bundle contain no Steam binary. The only Valve URL in the code is the installer's.
  - The new external host is listed with the others in the SAD's context (ARCHITECTURE.md line 32) before the change ships.
- **REQ-STEAM-03** (decision; source: AGENT.md, PC-QUICKEXIT REQ-QEXIT-12): No crack and no source.
  - No screen, message, doc or log written by vuretro for this feature links to or names a download site, a release group, or a way to get a game copy or a crack.
  - vuretro never adds, removes or edits a file inside a game's folder to change how the game uses Steam.
  - Check (review): the final strings (Designer) and the doc text contain no URL. The only Valve URL is the installer host in the code. Links that Steam shows in its own window are not vuretro's.

### 5.2 Setting up Steam, automatically
- **REQ-STEAM-04** (decision + observation; source: AGENT.md "no manual configuration"; RULE-WINE-20, -15, -21): One action ("Set up Steam"; name and place are the Designer's, Q-18) sets up everything. It asks no question and offers no setting. The steps are:
  1. The Sikarugir 10.0 engine is used. If it is not on the Mac yet, it is fetched first with the app's existing pinned download.
  2. A new prefix is made for Steam. At the end of setup it reports **Windows 10**, set after every winetricks step, so that a step such as `vcrun2015` cannot leave it on Windows 7.
  3. Valve's installer is downloaded and verified before it runs (how is Q-11), then run silently.
  4. Steam is started for the first time, updates itself, and its login window is shown to the person.
  - Given a Mac with no Steam setup and network access, When the person uses "Set up Steam", Then Steam's "Sign in to Steam" window appears with no other input. In E1 this took about 70 s from the first launch to the form (observation).
  - Given the Sikarugir engine is not on the Mac, Then it is fetched as part of the same action, with the same progress display.
  - Check: after setup, the prefix's registry reports Windows 10 (`ProductName "Microsoft Windows 10"`). A test proves the Windows-version step comes after every winetricks step.
  - Check: the installer is never run when its verification fails. The person sees a plain message (REQ-STEAM-24), and nothing half-made is left that blocks a retry.
  - The Steam setup ignores the person's default engine and renderer settings, because Steam must not run on Staging 11.21 (RULE-WINE-09). No setting changes Steam's engine in this feature. An override, if one is ever wanted, is a later item.
- **REQ-STEAM-05** (decision; source: ARCHITECTURE.md "Free space"): Before setup starts, free space is checked against the size the setup needs. The figure is Q-24; E1's prefix was 2.2 GB after the first update (observation).
  - With too little space the setup does not start, and the message says how much is needed and how much is free.
  - Open number (listed 2026-12-23, DOCREF-SPECFIX-1): the threshold this criterion checks against is not set in this spec. The Domain expert proposed 4 GB free, plus 1 GB when the engine must be fetched (docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md, Q-24; a proposal, not a decision). It is not written into the criterion here: the TA confirms the figure the build uses (slice 1 is merged; the BA did not read which figure the code uses), then the BA folds it in. Q-24 stays open until then.
  - An unreadable free-space value does not block, as today.
- **REQ-STEAM-06** (decision; source: UI-LAUNCHCARD-TEXT, PC-QUICKEXIT REQ-QEXIT-10): During setup the person sees progress in plain words: the steps of REQ-STEAM-04, with wording and look from the Designer.
  - The person never sees raw Wine, winetricks or Steam output.
  - While setup runs, the person can leave it and the app stays usable.
  - A second "Set up Steam" is refused with a plain message.
- **REQ-STEAM-07** (decision): Setup can be retried.
  - Given a setup that failed or was interrupted (the app quit, or the network was lost), When the person uses "Set up Steam" again, Then it completes without manual cleaning and reuses what is already valid.

### 5.3 Logging in (decided: D-LOGIN, 2026-12-21)
- **REQ-STEAM-08** (decision; source: D-LOGIN, "theo khuyến nghị, đăng nhập trong cửa sổ Steam", 2026-12-21; CD-027 section 3; AGENT.md "never put secrets"; RULE-WINE-19): The person logs in only in Steam's own window. That covers the account name and password with Steam Guard, or the QR code with the Steam mobile app. "Remember me" is Steam's own choice and Steam's own storage.
  - vuretro never shows a field of its own for an account name, a password or a Steam Guard code.
  - vuretro never passes credentials on a command line (no `-login`) and never feeds them to any Valve tool's prompt (no SteamCMD login, rejected by D-LOGIN).
  - vuretro never sends keystrokes or clicks to Steam's window. This is also the project rule against driving other apps.
  - vuretro never reads, copies, uploads or logs the content of Steam's credential or token files, and never writes Steam's account name into its own logs.
  - Check (review + test): no code path builds a Steam command line with `-login`. With a fixture Steam setup that contains token files, vuretro's logs and stored data hold none of their content.
  - Check (review): there is no text input for credentials in any vuretro screen of this feature.
- **REQ-STEAM-09** (hypothesis, Q-14): vuretro can tell whether Steam is Ready (running and logged in) without reading credentials. Play uses this to wait for Steam or to tell the person to sign in. The method is the TA's.
- **REQ-STEAM-10a** (decision; source: D-LOGIN; numbering note 2026-12-23, DOCREF-SPECFIX-1: the id keeps its letter and its place in section 5.3, where it belongs by topic, although it reads before REQ-STEAM-10 of section 5.4; it is not renumbered so that existing references stay valid): Logging out, switching account and Steam Guard settings are done in Steam itself. vuretro offers no account controls beyond "Open Steam" (REQ-STEAM-14). vuretro has no "Link Steam account" in this feature (D-LOGIN; possible later slice S4).

### 5.4 Where Steam lives
- **REQ-STEAM-10** (decision, D-Q01; technical form open, Q-09 TA; RULE-WINE-14): What the person sees is **one shared Steam setup per Mac user**. They log in once, Steam's client is downloaded once, and every game Steam installs is reachable from that one Steam.
  - Whether this is one shared prefix or something else is the TA's decision (ADR). It is constrained by RULE-WINE-14: a game that needs Steam runs in the same prefix as the running client.
  - Given Steam is set up and logged in, When the person installs a second and a third game in Steam, Then no further login and no further copy of the client is needed.
- **REQ-STEAM-11** (decision; D-Q06: Steam for Mac is out of scope): The Steam setup lives inside vuretro's own data folder and is separate from any Steam for Mac install. vuretro never reads, writes or starts Steam for Mac or `~/Library/Application Support/Steam`.
  - Check: with a fixture Steam for Mac folder present, setup, play and removal leave it byte-identical.

### 5.5 Steam games in the library
- **REQ-STEAM-12** (hypothesis, Q-13 TA, Q-21 DE): Games installed by Steam in the Steam setup appear in vuretro's library by themselves. They are listed under the Windows (PC) games, each one once, with the title Steam gives it.
  - Given Steam has finished installing a game, When the person comes back to vuretro, Then the game is in the library with its Steam title. "Coming back" means the start of the app, the end of a Steam session, or a refresh; exactly when is the TA's.
  - Given a game is still downloading or only partly installed in Steam, Then it is not shown as playable. Whether it is shown with a state or hidden is the Designer's.
  - Given Steam installed tools that are not games (redistributables, runtimes, tools, servers; rule: Q-21), Then they do not appear.
  - Cover art: the existing cover mechanism applies. Using Steam's own cached art is a later slice (S2) unless the TA finds it costs nothing extra (Q-13).
  - Check (automated): a fixture of Steam's library folder holds N game manifests, of which one is partly installed, plus one tool. The library gets exactly the N-1 complete games, with their titles, and not the tool.
- **REQ-STEAM-13** (decision, D-Q04): Removing a Steam game.
  - Given a Steam game in vuretro's library, When the person uses "Remove" on it, Then vuretro opens Steam's own uninstall for that game (starting Steam first if needed), and deletes nothing itself. The mechanism is the TA's; the wording is the Designer's.
  - Given a game is uninstalled in Steam, Then it disappears from vuretro's library at the next detection. Its play time stays recorded, as for other removed games.
  - vuretro itself never deletes a Steam game's files.
  - Check (automated, fake Steam): "Remove" on a Steam game issues the request to open Steam's uninstall for that app ID, and no file under the Steam setup is deleted or changed by vuretro.
- **REQ-STEAM-14** (decision): "Open Steam" starts Steam, or brings its window forward if it is already running (without UI automation). The person then browses the store, installs, updates or uninstalls games, and manages their account there. Games are installed only in Steam's window.
  - What the person sees until Steam's window is there, and when it does not come: [steam-starting.md](steam-starting.md) (STEAM-STARTING-1, approved 2026-12-28; its status line names the exceptions).

### 5.6 Playing a Steam game
- **REQ-STEAM-15** (hypothesis, Q-10 TA, Q-23 DE): Play on a Steam game.
  - Given Steam is Ready, When the person presses Play, Then the game starts through Steam, and vuretro's "starting" state ends when the game's process runs. The mechanism (for example `-applaunch <appid>` or `steam://rungameid/<appid>`) is the TA's.
  - Given Steam is not running and a login is saved, When Play is pressed, Then vuretro starts Steam first, waits until Ready, then starts the game. If Steam allows it, its main window is not shown (Q-23). The person presses Play once.
  - Given Steam is not logged in, When Play is pressed, Then Steam's login window is shown and vuretro says, in one plain sentence, to sign in there. Then either the game starts once Steam is Ready, or the person presses Play again; which one is for the Designer with the TA.
  - Given Steam does not become Ready within a time limit (value from the TA with the DE), Then the launch is abandoned with a plain message (REQ-STEAM-24) and the lock lifts.
  - The setup card of the existing Windows launch path is used for these waits (Designer).
- **REQ-STEAM-16** (decision; source: existing play-time rule): Play time counts the time the **game** runs, not the time Steam runs. Steam running alone adds no play time to anything.
  - Check (automated, fake processes): Steam alone for 10 min, then a game for 30 min, gives 30 min to the game.
- **REQ-STEAM-17** (decision; source: play-lock.md REQ-LOCK-01..03, ARCHITECTURE.md line 77): A Steam game, while starting or running, is the one open game. Every other way to start a game is locked, as for any game.
  - Steam running with no game is **not** an open game. The person can still play a console game or an imported Windows game while Steam sits idle in the background (D-Q05).
- **REQ-STEAM-18** (hypothesis, Q-10 TA; dependency PC-HANDOFF-1): The app follows the game, not the launcher. Starting a game through Steam is a hand-off: the process vuretro starts ends at once while the game keeps running. The lock, play time, Stop and the end of the game must follow the game's own process.
  - Given a Steam game runs for 20 min after a launcher process ended at 1 s, Then play time is about 20 min, the lock stays the whole time, and no quick-exit card appears.
  - Given the game ends, Then `game-exited` is sent exactly once (INTERFACE-SPEC rule 2) and the lock lifts.
- **REQ-STEAM-19** (decision; source: existing Stop, D-Q05): Stop (the button or the stop keys) ends the game. It does not log Steam out, and Steam keeps running in the background until vuretro quits (REQ-STEAM-26).
  - Check (automated, fake processes): after Stop the game process is gone and the Steam process is still running; no `wineserver -k` is sent to the Steam setup's prefix.
- **REQ-STEAM-20** (decision; source: pc-quickexit.md): A Steam game that ends by itself within 15 s gets the existing quick-exit card (PC-QUICKEXIT-1).
  - When the app has just started the game through a running Steam, the card's text must not tell the person to start the Steam client. The wording is the Designer's (Q-18). The cause rules are otherwise unchanged.
- **REQ-STEAM-21** (hypothesis, Q-16 TA, Q-22 DE): A Steam game gets the same automatic choices as an imported Windows game, where the Steam architecture allows it: the renderer chosen from the game's program, and known fixes from `game_fixes.json`.
  - Where the architecture does not allow it, the MVP runs the game with the Steam engine's default, and the spec records which games were tried.
  - Build state (2026-12-23, correction C-06 of the TA report docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md, read from the code on `main`): **not built** (slice S2); today Steam games get no renderer choice and no `game_fixes.json` fix.

### 5.7 Updates, space, removal, failures
- **REQ-STEAM-22** (decision; source: RULE-WINE-20, observation of the bootstrap update): Steam updates itself, as Steam does. vuretro neither pins nor blocks Steam's client updates. Engine updates stay vuretro's existing pinned engine updates.
  - If a later Steam update stops the window from drawing on the engine, the failure path of REQ-STEAM-24 applies: no silent black window. Keeping a fallback engine is not in scope.
- **REQ-STEAM-23** (decision): The person can see how much disk space the Steam setup takes, games included. Where it is shown is the Designer's.
- **REQ-STEAM-24** (decision; source: UI-LAUNCHCARD-TEXT, REQ-QEXIT-10): Every Steam failure the app can detect gives one plain message, with the log path when there is a log. The message never shows raw Wine, Steam or MoltenVK output, exit codes or hashes. The failures covered are at least:
  - the installer could not be downloaded, or failed verification;
  - Steam did not start, or ended within seconds of starting;
  - Steam's window did not appear within the time limit of REQ-STEAM-15. This covers the black-window case only as far as the app can detect it (hypothesis, Q-19);
  - there is not enough disk space (REQ-STEAM-05).
  - A wrong password or a Steam Guard failure is shown by Steam in its own window. vuretro adds nothing on top.
  - Check (automated): each failure maps to its Designer string. A log fixture made of real kinds of lines never appears in any message.
- **REQ-STEAM-25** (decision): Remove Steam is one action.
  - It first asks for confirmation. The confirmation says how much space is freed, and that **every game installed through Steam in vuretro will be deleted too**: with one shared setup (D-Q01) the games live in it, unless the TA's design places them elsewhere (Q-09).
  - It then stops Steam and removes the whole Steam setup, including any Steam login token saved in it.
  - Nothing outside vuretro's Steam folder is touched (REQ-STEAM-11), and play-time records stay.
  - Check (automated): with fixture folders, removal deletes only the Steam setup folder and uses a guarded path (never an empty or root path).
- **REQ-STEAM-26** (decision, D-Q05): Steam is started only when needed (Play, Open Steam, Remove on a Steam game), stays running in the background while vuretro is open, and is closed when vuretro quits. When vuretro quits, a Steam that vuretro started is closed cleanly: Steam's own shutdown first, and the prefix's wineserver only after that.
  - No Wine or Steam process of the Steam setup is left running after vuretro has quit.
    - **DEF-034 (approved 2026-12-28, "Duyệt, có báo"):** this includes a process that ignores a normal request to end. After Steam's own shutdown and the wineserver stop, what is left and proven to belong to the Steam setup is ended by force. The limits and the two exceptions are in REQ-STEAMPATCH-36 of [steam-engine-patch.md](steam-engine-patch.md); the check is AC-22 there.
  - vuretro does not start Steam at app start by itself.
  - Check (automated, fake processes): quitting the app sends Steam's shutdown before the wineserver stop, and no fake Steam process remains. Check (real Mac): R-4.

### 5.8 Documentation
- **REQ-STEAM-27** (decision; source: CD-027 section 2): The docs change with the feature:
  - `docs/09-user-guide/PC-INSTALL.md` no longer lists Steam as a not-goal. Other stores stay not-goals.
  - The user guide gets a Steam section: setting up, logging in in Steam's window, what vuretro never sees, playing, removing Steam, and the space it takes.
  - `TROUBLESHOOTING.md` gets the Steam failures of REQ-STEAM-24.
  - The Domain expert revises RULE-WINE-18.
    - **Met by** the Domain expert's report [2026-12-21-steam-answers-g1-plan.md](../reports/domain-expert/2026-12-21-steam-answers-g1-plan.md), Q-26, row "RULE-WINE-18 (revised)", status "confirmed (decision)": Steam, the Windows client under Wine, is supported (CD-027); other store clients stay not-goals; login happens only in Steam's window, and vuretro never handles credentials (D-LOGIN).
    - The approved text named the file `spec/domain-wine.md` as the place. That file does not exist. Recorded 2026-12-29 on the TA's recommendation ([slice 4 list](../../03-design/STEAM-1/slice4-list.md), section 6), for the final review: the report is the source until the file is made. The file with all the Wine rules is not part of STEAM-1 (backlog row RULE-WINE-RENUM-1).
  - The same no-source rule as REQ-STEAM-03 applies.
  - These files are edited in STEAM-1's change, not by this spec.
  - Check: a reading review only (the PM or Tester reads the changed docs against this list and REQ-STEAM-03). There is no automated test and no cargo or npm run for documentation (the stakeholder, 2026-12-21: "tài liệu không cần test, chỉ test khi thực sự có liên quan logic thôi"; CD-006).

## 6. Non-goals
- Steam for Mac and its games (decision, D-Q06).
- Other store clients (EA app, Ubisoft Connect, Epic, GOG Galaxy, Battle.net), unless the stakeholder asks (CD-027).
- vuretro asking for the Steam password or Steam Guard code itself, including a SteamCMD login (rejected, D-LOGIN).
- SteamCMD, or any download of games without Steam's own client (spike option A3).
- "Link Steam account" (OpenID sign-in plus the Web API owned-games list) in the MVP. It is kept as later slice S4 (D-LOGIN).
- Games with kernel anti-cheat (EasyAntiCheat, BattlEye and the like). They may show in the library because Steam installs them, but making them play is not a goal. Whether to tell the person is Q-25.
- Running a game without Steam by changing its files or adding an emulator (RULE-WINE-17).
- vuretro's own login, account or store screens.
- Steam's overlay, Steam Input controller mapping and Big Picture, unless Q-22 shows they are needed to play.
- Using Steam on the Windows and Linux builds (decision, D-Q07).

## 7. Slices
- **MVP (S1)** (decision, D-Q02): REQ-STEAM-01..20 and 22..27.
  - What the person gets: Steam set up automatically; login in Steam's window; Open Steam to install games; installed games listed with their titles; Play through Steam with the lock, play time, Stop and the quick-exit card; Remove on a Steam game opening Steam's uninstall; failure messages; the space shown; Remove Steam; Steam closed with vuretro; the docs.
  - Built in order, with a checkpoint inside S1: first "Set up Steam + log in in Steam's window + Open Steam" (REQ-STEAM-01..08, 10a, 11, 14, 22, 24 as far as they apply to setup), shown to the stakeholder; then the library, Play and removal parts. The checkpoint is not a separate release.
  - REQ-STEAM-21 goes as far as the architecture allows.
- **S2**: Steam's cached art in the library. Per-game renderer and fixes for Steam games, if they are not in S1 (REQ-STEAM-21). A Steam status line (running, signed in).
- **S3** (decision, D-Q03): run an imported game whose program needs a running Steam client next to vuretro's Steam (US-5). Comes after E2 and Q-20.
- **S4** (possible, not an open question now; D-LOGIN): "Link Steam account".
  - It uses Sign in through Steam (OpenID) to learn the account's public Steam ID, and the Steam Web API to list owned games, for example to show owned games that are not installed yet.
  - Constraint: a Web API key is a secret and never goes in the repository or in an agent instruction. The slice would use the person's own key, kept outside the repository, or only a public Steam profile's game list.
  - This still never touches the password (D-LOGIN).
- **Later, only if asked as its own item**: Steam for Mac games in the library (out of scope, D-Q06); another store client.

## 8. Gates and dependencies
- **G-1 feasibility (blocks the build, not the TA's design; decision, D-Q08).** Before the Engineer starts, a Domain-expert run on the stakeholder's Mac must show four things:
  1. login succeeds, done by the stakeholder in Steam's window;
  2. Steam's library page draws;
  3. one small game the stakeholder owns downloads;
  4. that game starts with `-applaunch` (or the TA's chosen mechanism) and plays for a few minutes.

  Evidence: window captures and the run log, recorded in a Domain-expert report. If G-1 fails, the spec goes back to the stakeholder.
- **PFX-WINVER-1: does not block.** The Steam setup sets Windows 10 itself (REQ-STEAM-04 step 2), as E1 did with `winecfg /v win10`. PFX-WINVER-1 stays the item for the default of game prefixes. Shared risk: if the Steam setup reuses the base winetricks step, the ordering rule of REQ-STEAM-04 is what keeps it on Windows 10.
- **Sikarugir 10.0 engine: does not block.** It is already a pinned app engine (LGPL, fetched and not shipped, SHA-pinned in `engines.rs`, spike). REQ-STEAM-04 fetches it if it is missing.
  - Related defect INST-ENGINE-1: installs and Play may use different engines. The Steam path must use Sikarugir for both setup and play. The TA says whether INST-ENGINE-1 must be fixed first (Q-12).
- **PC-HANDOFF-1: blocks REQ-STEAM-16..19, unless the TA designs a Steam-specific way to follow the game (Q-10).**
  - A launch through Steam is a hand-off by nature. Today the app would see the launcher end, run `wineserver -k`, and kill Steam and the game.
  - It does not block setup and login.
- **PC-QUICKEXIT-1: done (merged) and reused.** REQ-STEAM-20 adds a wording condition only.
- **CD-027: decided.** The backlog row [STEAM-1](../../04-wbs/backlog.md) exists.

## 9. Why the architecture changes (for the TA; the TA decides the ADRs, the stakeholder approves them)
The architecture changes. The reasons the BA sees:
1. A new fetched, proprietary program (Valve's installer) and a new external host. ADR-006 is the precedent for a fetched tool (Q-11, Q-17).
2. The model "one prefix per game, and a game is a folder under `native/pc/<id>/`" (PC-INSTALL.md line 86) does not fit a client that installs many games in its own prefix, which games must share (RULE-WINE-14, Q-09).
3. A new source of library entries: games found in Steam's library, keyed by app ID. The library, covers and play-time store key on a path today (PC-INSTALL.md line 138; Q-13).
4. A new launch path in which the started process is not the game (a hand-off). It touches the watch, Stop and `game-exited` (ADR-007; Q-10).
5. A long-lived background process (Steam) whose lifecycle is tied to the app (REQ-STEAM-26).

## 10. Tests required (the Tester derives the cases; the Engineer writes them first)
Tests cover behaviour and logic only. Documentation requirements (REQ-STEAM-27, and the SAD host listing in REQ-STEAM-02) and wording-only reviews (REQ-STEAM-03) are checked by reading, with no automated test (the stakeholder, 2026-12-21: "tài liệu không cần test, chỉ test khi thực sự có liên quan logic thôi").

Automated, with no Wine, no Steam and no network:
1. Setup order (REQ-STEAM-04): the setup plan ends with the Windows 10 step, after every winetricks step. It selects Sikarugir whatever the default engine is. It refuses to run an installer that fails verification.
2. Free space (REQ-STEAM-05): below the threshold the setup does not start, and the message has both figures. An unreadable value does not block.
3. Retry (REQ-STEAM-07): a half-made setup fixture completes on a second run.
4. Credentials (REQ-STEAM-08): no command line built for Steam contains `-login`. With token-file fixtures, vuretro's logs and stores hold none of their content. No credential input exists in the feature's components.
5. Library detection (REQ-STEAM-12): manifest fixtures (complete, partly installed, a tool, and two library folders if the TA supports them) give the expected entries and titles. An uninstall fixture removes the entry and keeps the play time (REQ-STEAM-13). "Remove" on a Steam game requests Steam's uninstall for its app ID and deletes nothing (REQ-STEAM-13).
6. Play (REQ-STEAM-15..19, -26), with fake processes:
   - a launcher ends at 1 s while the game keeps running;
   - play time is the game's;
   - the lock is held throughout;
   - Stop ends the game and leaves Steam running;
   - `game-exited` is sent once;
   - quitting the app shuts Steam down before the wineserver stop, and nothing is left;
   - Steam alone adds no time and holds no lock;
   - the not-Ready timeout lifts the lock and shows a message.
7. Quick exit (REQ-STEAM-20): a Steam game that ends at 4 s shows the card without the "start the Steam client" wording.
8. Messages (REQ-STEAM-06, -24): each failure maps to its string. Raw-line fixtures never appear.
9. Isolation and removal (REQ-STEAM-11, -25): a fixture Steam for Mac folder stays byte-identical. Removal deletes only the Steam setup folder, with a guarded path.
10. Non-macOS (REQ-STEAM-01): no Steam entry on other builds, as far as the UI tests can show it.
11. UI component tests and ui-shots for the Designer's screens. Scoped checks per CD-006.

On a real Mac, by the stakeholder (the Domain expert and the Tester cannot log in for them):
- R-1: from no Steam setup, use "Set up Steam", then log in in Steam's window, including Steam Guard or the QR code. G-1 covers the first time.
- R-2: install one small owned game in Steam. It appears in vuretro's library with its title.
- R-3: with Steam closed, press Play in vuretro. The game starts. After 5 min the play time is about 5 min. Another game cannot be started. Stop ends the game.
- R-4: quit vuretro. No Steam or Wine process of the Steam setup remains (check in Activity Monitor).
- R-5: Remove Steam. The space is freed, and Steam for Mac, if installed, still works.

Not covered by any of these: other Macs, other macOS versions, and later Steam client builds.

## 11. Open questions

### 11.1 For the stakeholder: closed 2026-12-21
All eight were answered on 2026-12-21 with "theo khuyến nghị, duyệt hết" (relayed by the PM): each took option A, the recommendation (D-Q01..D-Q08 in "Decisions already taken"). The tables are kept as the record of what was offered. Login (D-LOGIN) was decided earlier.

| Question | Closed with | Decision |
|---|---|---|
| Q-01 | A | One shared Steam setup (D-Q01) |
| Q-02 | A | Full S1, with the "setup + Open Steam" checkpoint inside it (D-Q02) |
| Q-03 | A | Imported Steam-dependent games later, S3 after E2 (D-Q03) |
| Q-04 | A | Remove on a Steam game opens Steam's uninstall (D-Q04) |
| Q-05 | A | Steam runs while vuretro is open, closes when vuretro quits (D-Q05) |
| Q-06 | A | Steam for Mac out of scope (D-Q06) |
| Q-07 | A | macOS only (D-Q07) |
| Q-08 | A | G-1 runs before the Engineer starts (D-Q08) |

**Q-01. One Steam for all games, or Steam in each game's own setup?** Closed: A (D-Q01).

| Option | What the person sees | Pros | Cons |
|---|---|---|---|
| A | One Steam setup: log in once, games installed once | Small (one client, about 2 GB, observation); one login; matches RULE-WINE-14 | Removing Steam removes all its games; one broken setup affects all Steam games |
| B | Steam installed again in each game's own prefix | Matches today's "one prefix per game" | About 1 GB and a login per game (spike, documentation); a game installed by Steam would not be in its own prefix anyway |

Recommendation: A. The technical form (a shared prefix or something else) stays the TA's ADR.

**Q-02. What is the first delivery (MVP)?** Closed: A (D-Q02).

| Option | Contents | Pros | Cons |
|---|---|---|---|
| A | S1 of section 7: set up, log in, Open Steam, Steam games in the library, Play/Stop/lock/play time, Remove Steam | Delivers "play my Steam games from vuretro" | Largest; needs the hand-off fix and library detection |
| B | Set up Steam, log in, and an "Open Steam" entry only; games are started from Steam's own window | Smallest; proves Steam in vuretro early | No play time, lock or Stop for Steam games; the games are not in vuretro's library |
| C | A plus imported games that need Steam (S3) | Covers third-party copies too | Not tested at all yet (E2 postponed); more risk |

Recommendation: A, built in that order, so that B is a natural checkpoint inside it.

**Q-03. Imported games whose program needs a running Steam client (US-5): when?** Closed: A (D-Q03).

| Option | When | Pros | Cons |
|---|---|---|---|
| A | Later slice S3, after E2 shows it works | Nothing is built on an unverified rule (RULE-WINE-14, and RULE-WINE-01 not run with Steam) | Such copies keep failing, with the quick-exit card, until then |
| B | In the MVP | One delivery covers both | Depends on E2, which waits for the game to come back |

Recommendation: A.

**Q-04. What does "Remove" in vuretro do for a Steam game?** Closed: A (D-Q04).

| Option | Behaviour | Pros | Cons |
|---|---|---|---|
| A | Opens Steam's own uninstall for that game | One source of truth; vuretro never deletes Steam's files | Two windows involved |
| B | Hides the game from vuretro's library only | Simple | The game still takes space; may confuse ("removed" but not removed) |
| C | vuretro deletes the files itself | One click | Steam's records become wrong; risk of deleting the wrong thing |

Recommendation: A.

**Q-05. When does Steam run?** Closed: A (D-Q05).

| Option | Behaviour | Pros | Cons |
|---|---|---|---|
| A | Started when needed (Play, Open Steam); stays running in the background while vuretro is open; closed when vuretro quits | The second game starts fast; nothing is left behind | Uses memory while idle |
| B | Closed after each game | Least memory | Every Play waits for Steam to start; downloads stop |
| C | Left running after vuretro quits | Downloads continue | A Wine process the person may not know about keeps running |

Recommendation: A.

**Q-06. Steam for Mac (native Mac games)?** Closed: A (D-Q06).

| Option | Behaviour | Pros | Cons |
|---|---|---|---|
| A | Out of scope: the person uses Steam for Mac directly | No overlap; smallest | Mac Steam games are not in vuretro's library |
| B | Later item: list Steam for Mac games and start them through Steam for Mac | One library for everything | Another integration to build and maintain |

Recommendation: A. It can be asked for later as its own item.

**Q-07. Platforms** Closed: A (D-Q07).

| Option | Behaviour | Pros | Cons |
|---|---|---|---|
| A | macOS only; nothing about Steam on the Windows and Linux builds | Matches what was tried; a Windows user has Steam natively | No Steam games in vuretro's library on Windows |
| B | Also list native Steam games on the Windows build | Wider | Untested path; extra work |

Recommendation: A.

**Q-08. Feasibility gate G-1 before the build?** Closed: A (D-Q08).

| Option | Behaviour | Pros | Cons |
|---|---|---|---|
| A | The Domain expert runs G-1 with the stakeholder logging in, before the Engineer starts; the TA's design goes on in parallel | Nothing is built on the part not yet shown (login, the library page, a game next to Steam) | About 1 h of the stakeholder's time; a small owned game is needed |
| B | Build straight away and find out at the end | Faster start | The whole feature may rest on something that does not work |

Recommendation: A.

### 11.2 For the TA
- Q-09: Where Steam lives (REQ-STEAM-10): one shared Steam prefix under the data folder, or another design. How it relates to `native/pc/<id>/`, and what Remove Steam deletes. ADR, for the stakeholder.
- Q-10: The launch mechanism: `-applaunch`, `steam://rungameid`, or the game's program with Steam running. How the app follows the game's process after the hand-off, for play time, Stop, the lock and `game-exited` (REQ-STEAM-18). Relation to PC-HANDOFF-1 and ADR-007.
- Q-11: Verifying Valve's installer. Valve's URL is not versioned, so a pinned SHA-256 breaks whenever Valve changes the file. Options: pin and refresh, check Valve's code signature on macOS, or both. ADR for a new fetched proprietary program (ADR-006 is the precedent).
- Q-12: The engine: Sikarugir for both setup and play of Steam. Does INST-ENGINE-1 have to be fixed first?
- Q-13: Library detection:
  - reading Steam's own app manifests and library-folder list (the format is the DE's);
  - identity by app ID;
  - how play time and covers key a Steam game, since they key on a path today;
  - when detection runs;
  - whether Steam's cached art is cheap enough for S1.
- Q-14: How to tell that Steam is Ready (running and logged in) without reading credential content (REQ-STEAM-09).
- Q-15: The environment: the Steam path must use the engine environment (`DYLD_FALLBACK_LIBRARY_PATH`, RULE-WINE-21) and must never start through a `/usr/bin` launcher.
- Q-16: Per-game renderer and known fixes inside a shared prefix (REQ-STEAM-21). Is this possible (per-program DLL overrides), or does the MVP use the engine default?
- Q-17: The new external host in the SAD context and in the allow-lists. The time limits of REQ-STEAM-15 and REQ-STEAM-24, set with the DE.

### 11.3 For the Designer
- Q-18: The Steam screens and wording. No clutter: a person who never sets Steam up sees no Steam UI beyond one entry point.
  - Where "Set up Steam", "Open Steam", the Steam space line and "Remove Steam" live (Settings, the PC wizard, or the Library).
  - The setup steps, and the sentence telling the person to sign in in Steam's window.
  - How a Steam game is marked in the library, and how a partly installed game looks.
  - The not-Ready and failure strings (REQ-STEAM-24).
  - The Remove Steam confirmation.
  - The quick-exit wording for a game started through Steam (REQ-STEAM-20).

### 11.4 For the Domain expert
- Q-19: Why does Sikarugir draw Steam when Staging does not (RULE-WINE-11)? Can the app detect a black window, or only "no window within N s"?
- Q-20: Confirm RULE-WINE-14 (same prefix and wineserver) with a real game. Then run E2 for imported copies (S3).
- Q-21: Which app IDs or manifest marks are not games (redistributables, runtimes, tools, servers) and must be hidden?
- Q-22: Should the overlay (`gameoverlayrenderer`) be disabled, as winetricks and Porting Kit do? Do controllers work in a Steam game under Wine on macOS without Steam Input?
- Q-23: Does `-silent` start Steam without its window after a saved login on Sikarugir? How long after Steam starts can a game be started?
- Q-24: How much space does the setup need (client, prefix and first update), and what is a safe threshold for REQ-STEAM-05?
- Q-25: How can kernel anti-cheat games be recognised, and should the person be told before Play?
- Q-26: RULE-WINE-07..11 each have two meanings (the quick-exit answers vs the diagnosis and spike). Renumber them when creating `spec/domain-wine.md`, and add RULE-WINE-18 as revised by CD-027 and D-LOGIN. Answered in the Domain expert's report of 2026-12-21 (numbering table, line of REQ-STEAM-27); making the file is the backlog row RULE-WINE-RENUM-1.
- Q-27: Do SteamStub-wrapped owned games start normally under Wine when they are launched through a logged-in Steam, with no extra step?

### 11.5 Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The BA's proposal only; not decided, and the approval of 2026-12-21 is not changed by it. The slices of section 7 already fix the order of delivery.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-STEAM-01..08, 10, 11, 13..20, 24..26 | M | The approved MVP (S1, D-Q02): setup, login in Steam's window, one shared setup, library, Remove, Play, Stop, lock, play time, failures, Steam closed on quit; and the non-negotiables (no Steam file shipped, no crack, no credentials) |
| REQ-STEAM-09, 12 | M | Needed by Play and the library; their method is the TA's (hypotheses Q-13, Q-14) |
| REQ-STEAM-10a | M | Follows D-LOGIN (no account controls in vuretro) |
| REQ-STEAM-21 | S | Placed in slice S2 by section 7; not built (C-06) |
| REQ-STEAM-22, 23 | S | Steam updates itself (nothing to build) and a space line (Designer) |
| REQ-STEAM-27 | M | Docs change with the feature (slice 4) |

## 12. Licences
- The Steam client is Valve's proprietary software. The person's machine downloads it from Valve. It is never shipped or stored in the repository (REQ-STEAM-02). The person accepts the Steam Subscriber Agreement in Steam itself.
- Sikarugir 10.0 is LGPL and already an app engine (spike).
- No reference source with a restricted licence was read for this spec, so there is nothing to log in `CLEANROOM-LOG.md`.
- The Domain expert read Porting Kit's preset from a local cached configuration (data, not code). The spec takes only behaviour from it, and none of its settings are required here.
- S4 (the Web API) would need the person's own key. No key is ever put in the repository (AGENT.md).

## 13. Not verified
- The BA ran nothing.
- Steam on this Mac was seen only up to the login form: E1, 2 runs, one Mac (M5 Pro, macOS 26), Steam build 1797451042. Login, Steam Guard, the library and store pages, downloads, and a game started next to Steam have not been shown (G-1).
- Every "documentation" item in the spike was not re-read on 2026-12-21. That includes the flags, `-silent`, `-applaunch`, the manifest formats and Valve's Windows 7 end date.
- RULE-WINE-14 (same prefix) has not been run, and neither has RULE-WINE-01 with a running Steam.
- It is not known whether the result holds after the next Steam client update or on another Mac.
- The size figure (2.2 GB) comes from one test prefix.
- I read ARCHITECTURE.md and PC-INSTALL.md by search, not in full. The STEAM-1 backlog row was added by the PM after the first draft; its presence was checked, its text was not reviewed by the BA.
- D-LOGIN and the approval with D-Q01..D-Q08 were relayed by the PM. I did not see the stakeholder's messages myself; the quotes are the PM's.
