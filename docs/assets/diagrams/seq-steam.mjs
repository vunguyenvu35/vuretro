// Source of seq-steam.svg. Run: node docs/assets/diagrams/seq-steam.mjs
// Content mirrors ARCHITECTURE.md section 5.4 (Steam: set up, play a Steam game, quit; macOS). Style: docs/03-design/DIAGRAM-STYLE.md
// Added 2026-12-23 (DOCREF-SAD-2). Checked against main at f115e30: src-tauri/src/commands/steam.rs (setup_steam, watch),
// closeguard.rs (on_exit, 2026-12-29), steam_play.rs (play_steam_game, yield_if_seen), main.rs (on_run_event), crates/core/src/service/steam*.rs,
// crates/core/src/steam.rs (limits), crates/library/src/adapters/steam/ (command.rs, play.rs).
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1660, 0, 'Steam: set up, play a Steam game, quit (sequence, macOS)',
  'Set up: the Player chooses Set up Steam; setup_steam takes the steam claim and the Steam adapter runs a resumable plan (free space, the Sikarugir engine, the prefix, Windows 10 set last, SteamSetup.exe checked against the pinned SHA-256 list and installed silently, then the first start until steamwebhelper.exe is seen), with steam-setup-progress events; the Player signs in in Steam\'s own window. A supervisor thread calls App::steam_tick every 10 s while Steam or setup is busy and every 60 s otherwise; the state comes from a probe of the processes tied to the Steam prefix by its Wine server directory. Play: launchGame routes a steam: key to play_steam_game; App takes the one playing slot, the adapter starts Steam if needed and waits for it to be ready (pc-preparing lines), sends steam.exe -applaunch, then follows the game\'s own processes every 2 s; once the game is seen the shell yields the front to Wine and sends pc-prepared. When the last game process has been gone 5 s, App frees the slot, counts play time with ran_for and applies the 15 s quick-exit rule, and the page gets game-exited. Stop ends only the game\'s processes. Quit: when Steam runs, the exit is prevented, the windows are hidden, App::steam_shutdown runs steam.exe -shutdown and then wineserver -k for the Steam prefix only, bounded to 35 s, and the app exits.');
title(d, 'Steam: set up once, play through Steam, close Steam on quit (macOS)');
const x = (i) => 140 + i * 230;
const L = [
  { id: 'P', kind: 'person', name: 'Player', x: x(0) },
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(1) },
  { id: 'SH', kind: 'app', name: 'Tauri shell', sub: ['commands/steam*.rs, watch'], x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', sub: ['service/steam*.rs'], x: x(3) },
  { id: 'AD', kind: 'app', name: 'SteamAdapter', sub: ['adapters/steam/'], x: x(4) },
  { id: 'ST', kind: 'down', name: 'Steam client', sub: ['steam.exe in the prefix'], x: x(5) },
  { id: 'G', kind: 'down', name: 'Steam game', sub: ['its own processes'], x: x(6) },
];
const { bottom } = sequence(d, { lifelines: L, hh: 80, hw: 200, steps: [
  { open: 'Set up (once, resumable; marks in native/steam/state.json v1)' },
  { m: 1, from: 'P', to: 'UI', text: 'Set up Steam' },
  { m: 1, from: 'UI', to: 'SH', text: 'setup_steam' },
  { m: 1, from: 'SH', to: 'APP', text: 'take the steam claim' },
  { m: 1, from: 'APP', to: 'AD', text: 'resumable plan (engine, prefix, win10)' },
  { m: 1, from: 'AD', to: 'AD', text: 'SteamSetup.exe: at most 8 MiB, SHA-256 on the pinned list, installed with /S', max: 42 },
  { m: 1, from: 'AD', to: 'ST', text: 'first start (to steamwebhelper)' },
  { m: 1, from: 'SH', to: 'UI', text: 'steam-setup-progress', dashed: true },
  { m: 1, from: 'P', to: 'ST', text: 'sign in in Steam\'s own window; vuretro never sees a credential' },
  { close: true },
  { note: 1, over: ['SH', 'AD'], text: 'Supervisor: watch calls App::steam_tick every 10 s while Steam or setup is busy, 60 s otherwise; state from the probe of processes holding the Steam prefix\'s Wine server directory (ADR-011)' },
  { open: 'Play a Steam game' },
  { m: 1, from: 'P', to: 'UI', text: 'Play' },
  { m: 1, from: 'UI', to: 'SH', text: 'play_steam_game (a steam: key)', max: 22 },
  { m: 1, from: 'SH', to: 'APP', text: 'play_steam_game' },
  { m: 1, from: 'APP', to: 'APP', text: 'take the one playing slot', max: 28 },
  { m: 1, from: 'APP', to: 'AD', text: 'start Steam if needed, wait', max: 22 },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-preparing lines', dashed: true },
  { m: 1, from: 'AD', to: 'ST', text: 'steam.exe -applaunch <appid>', max: 30 },
  { m: 1, from: 'ST', to: 'G', text: 'starts the game' },
  { m: 1, from: 'AD', to: 'G', text: 'follow its processes every 2 s (program path under the game folder)', dashed: true },
  { m: 1, from: 'SH', to: 'SH', text: 'game seen: yield the front to Wine (macOS 14+); pc-prepared', max: 36 },
  { m: 1, from: 'G', to: 'AD', text: 'last game process gone for 5 s', dashed: true },
  { m: 1, from: 'APP', to: 'SH', text: 'ended: slot freed, ran_for() play time, 15 s quick-exit rule', dashed: true, max: 30 },
  { m: 1, from: 'SH', to: 'UI', text: 'game-exited (steam: key)', dashed: true, max: 30 },
  { close: true },
  { open: 'Quit vuretro while Steam runs' },
  { m: 1, from: 'P', to: 'UI', text: 'Quit' },
  { m: 1, from: 'SH', to: 'SH', text: 'ExitRequested, on_exit: prevent the exit, hide the windows', max: 44 },
  { m: 1, from: 'SH', to: 'APP', text: 'steam_shutdown' },
  { m: 1, from: 'APP', to: 'AD', text: 'shutdown' },
  { m: 1, from: 'AD', to: 'ST', text: '-shutdown, then wineserver -k (Steam prefix only), 35 s at most', max: 34 },
  { m: 1, from: 'APP', to: 'SH', text: 'done: the app exits', dashed: true },
  { close: true },
] });
legend(d, 40, bottom + 40, [['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['line', 'call'], ['dashed', 'reply, event or watch'], ['note', 'note'], ['frame', 'phase']]);
finish(d, 'seq-steam', bottom + 80);
