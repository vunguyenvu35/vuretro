// Source of seq-interface-launch-events.svg. Run: node docs/assets/diagrams/seq-interface-launch-events.mjs
// Content mirrors INTERFACE-SPEC.md sections 2.4, 2.5, 2.8 (Play of a Steam game) and 2.9 (yield to Wine), as built on main:
// src-tauri/src/commands/launch.rs (launch_game, launch_after_prepare, renewal_for, watch), commands/steam_play.rs
// (play_steam_game, yield_if_seen), src-tauri/src/front.rs, crates/core/src/service.rs (App::launch_game, prepare_pc, watch).
// Redrawn for DOCREF-IFDD-2. Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1560, 0, 'Launch events: what the page hears when it plays a game (sequence)',
  'api.launchGame sends a steam: key to play_steam_game and every other path to launch_game. ' +
  'launch_game: when the core, or Wine for a Windows game, is not installed yet, it emits core-downloading and core-progress around install_core. ' +
  'It always emits pc-preparing "Starting", runs prepare_pc, which forwards its lines as pc-preparing and returns Ok(true) for a Windows game made ready, Ok(false) for any other game, or an error, ' +
  'then emits pc-prepared with baseStep, true when a line was a base-step line; pc-prepared is not sent when the error is PC_BUSY. ' +
  'On an error the command rejects and nothing is yielded or started. For a Windows game it then yields the front to Wine (macOS 14 and later, only while the app is in front, waiting at most 250 ms). ' +
  'App::launch_game refuses a steam: key, takes the one playing slot and starts vuretro-runner with --events for a console game or the Wine program for a Windows game; ' +
  'the command resolves after ready or the grace period (1.5 s for the runner, 0.6 s for a native program). It takes the stop keys, starts the watcher thread and, for a started game, a thread that raises the Wine window, renewing the yield for a Windows game. ' +
  'play_steam_game: App takes the playing slot, starts Steam and waits for it, telling each wait as pc-preparing; when the game is seen running the command yields the front to Wine once, then emits pc-prepared with baseStep false and resolves, or rejects with a SteamIssue. ' +
  'For both, the watcher thread polls every 100 ms, forwards each runner event as game-event and finally emits game-exited with quickExit, which is null unless a Windows or Steam game closed by itself within 15 s.');
title(d, 'Launch events: launch_game or play_steam_game, then the watcher thread');
const x = (i) => 130 + i * 260;
const L = [
  { id: 'UI', kind: 'app', name: 'Svelte UI', sub: ['api.launchGame'], x: x(0) },
  { id: 'SH', kind: 'app', name: 'Tauri command', sub: ['launch.rs, steam_play.rs'], x: x(1) },
  { id: 'FR', kind: 'app', name: 'front.rs', sub: ['yield to Wine (macOS)'], x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', sub: ['service.rs'], x: x(3) },
  { id: 'L', kind: 'app', name: 'Launcher port', sub: ['ProcessLauncher;', 'SteamHost for Steam'], x: x(4) },
  { id: 'G', kind: 'down', name: 'Game process', sub: ['runner, Wine program', 'or Steam game'], x: x(5) },
];
const { bottom } = sequence(d, { lifelines: L, hh: 90, hw: 210, steps: [
  { open: 'alt: any path but a steam: key' },
  { m: 1, from: 'UI', to: 'SH', text: 'invoke launch_game(path, slot)', max: 40 },
  { m: 1, from: 'SH', to: 'APP', text: 'core_to_install(path)' },
  { open: 'opt: the core, or Wine for a Windows game, is not installed yet' },
  { m: 1, from: 'SH', to: 'UI', text: 'core-downloading (stem)', dashed: true, max: 40 },
  { m: 1, from: 'SH', to: 'APP', text: 'install_core(stem)' },
  { m: 1, from: 'SH', to: 'UI', text: 'core-progress {core, percent}', dashed: true, max: 40 },
  { close: true },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-preparing "Starting" (every game, also a console game)', dashed: true, max: 40 },
  { m: 1, from: 'SH', to: 'APP', text: 'prepare_pc(path, log)', max: 40 },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-preparing: each line of the set-up (a base-step line sets baseStep)', dashed: true, max: 40 },
  { m: 1, from: 'APP', to: 'SH', text: 'Ok(true) Windows game made ready; Ok(false) any other game; or an error', dashed: true, max: 40 },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-prepared {baseStep} (not sent when the error is PC_BUSY)', dashed: true, max: 40 },
  { open: 'alt: prepare_pc gave an error' },
  { m: 1, from: 'SH', to: 'UI', text: 'launch_game rejects with the string; nothing is yielded or started', dashed: true, max: 40 },
  { split: 'else: Ok' },
  { open: 'opt: Ok(true), a Windows game' },
  { m: 1, from: 'SH', to: 'FR', text: 'yield_to_wine_now: macOS 14+, only while the app is in front, at most 250 ms', max: 40 },
  { close: true },
  { m: 1, from: 'SH', to: 'APP', text: 'launch_game(path, slot): a steam: key is refused here; "<name> is already open" when the slot is taken', max: 56 },
  { m: 1, from: 'APP', to: 'L', text: ['spawn(LaunchSpec); for a Windows game', 'spawn_native(NativeSpec)'] },
  { m: 1, from: 'L', to: 'G', text: 'start: vuretro-runner --events, or the Wine program (output to native.log)', max: 40 },
  { m: 1, from: 'G', to: 'L', text: 'ready or error (runner); otherwise the grace period: 1.5 s runner, 0.6 s native', dashed: true, max: 40 },
  { m: 1, from: 'SH', to: 'SH', text: 'take the stop keys CommandOrControl+Alt+Q; start the watcher thread', max: 40 },
  { m: 1, from: 'SH', to: 'FR', text: 'thread: raise_wine_game; renews the yield for a Windows game', max: 40 },
  { m: 1, from: 'SH', to: 'UI', text: 'launch_game resolves Ok (or rejects with the string)', dashed: true, max: 40 },
  { close: true },
  { split: 'else: a steam: key (macOS; ADR-010)' },
  { m: 1, from: 'UI', to: 'SH', text: 'invoke play_steam_game(key)', max: 40 },
  { m: 1, from: 'SH', to: 'APP', text: 'play_steam_game(key, log): the playing slot is taken at once', max: 40 },
  { m: 1, from: 'APP', to: 'L', text: 'SteamHost.launch: start Steam, wait for the sign-in', max: 40 },
  { m: 1, from: 'L', to: 'G', text: 'Steam -applaunch <appid>; the game is followed by its processes', max: 40 },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-preparing: the three Steam wait lines', dashed: true, max: 40 },
  { m: 1, from: 'APP', to: 'SH', text: 'Ok(Some(game seen running)), Ok(None) already ended, or a SteamIssue', dashed: true, max: 40 },
  { open: 'opt: the game was seen running' },
  { m: 1, from: 'SH', to: 'FR', text: 'yield_to_wine_now, once; never during the waits', max: 40 },
  { close: true },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-prepared {baseStep: false} (always)', dashed: true, max: 40 },
  { m: 1, from: 'SH', to: 'SH', text: 'take the stop keys; start the watcher thread (no window raise)', max: 40 },
  { m: 1, from: 'SH', to: 'UI', text: 'play_steam_game resolves Ok, or rejects with a SteamIssue {kind, log, logShown}', dashed: true, max: 40 },
  { close: true },
  { open: 'loop: the watcher thread polls every 100 ms (stop flag, events, exit)' },
  { m: 1, from: 'G', to: 'L', text: 'progress, state, screenshot (JSON lines; only the runner has them)', dashed: true, max: 40 },
  { m: 1, from: 'SH', to: 'UI', text: 'game-event (the event, as JSON)', dashed: true, max: 40 },
  { close: true },
  { m: 1, from: 'G', to: 'L', text: 'exit (runner: exit {played_secs})', dashed: true, max: 40 },
  { m: 1, from: 'SH', to: 'UI', text: 'game-exited {quickExit}: null unless a Windows or Steam game closed by itself within 15 s (ADR-007)', dashed: true, max: 40 },
] });
legend(d, 40, bottom + 40, [['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['line', 'call'], ['dashed', 'event or reply'], ['frame', 'loop, option or alternative']]);
finish(d, 'seq-interface-launch-events', bottom + 80);
