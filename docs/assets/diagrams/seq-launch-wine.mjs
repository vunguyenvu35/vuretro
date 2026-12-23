// Source of seq-launch-wine.svg. Run: node docs/assets/diagrams/seq-launch-wine.mjs
// Content mirrors ARCHITECTURE.md section 5.2 (launch a Windows game through Wine, macOS). Style: docs/03-design/DIAGRAM-STYLE.md
// Re-checked 2026-12-23 (DOCREF-IMAGES-1) against main at ac225cf: src-tauri/src/commands/launch.rs
// (launch_game, launch_after_prepare, watch, stop_game), crates/core/src/service.rs (core_to_install,
// prepare_pc, launch_pc, begin, watch, quick_exit, finish), crates/library/src/adapters/launcher.rs.
// Fixed: Wine is fetched by core_to_install before the set-up; prepare_pc sends pc-preparing and
// pc-prepared; the front is yielded to Wine; Running goes back to the command, which starts the
// watcher thread; Stop goes through stop_game; the end is game-exited with the quick-exit rule.
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1660, 0, 'Launch a Windows game through Wine (sequence)',
  'The Player presses Play. The Svelte UI calls the Tauri command launch_game. If Wine is missing it is downloaded first, with core-downloading and core-progress events. The command sends pc-preparing, asks core::App to prepare the game (set up the first time, each line sent as pc-preparing), sends pc-prepared, yields the front to Wine and asks App to launch. App asks the NativeInstaller whether Wine is ready; if not, the command rejects with "Wine is not set up yet: press Play again". If ready, App takes the one playing slot, gets a NativeSpec from the installer, and ProcessLauncher starts the Wine process with its output in logs/native.log. The Wine process gives no events, only an exit status. After 0.6 s without an early failure App stores last played and returns the running game; the command takes the stop keys, starts the watcher thread and a thread that raises the Wine window, and resolves. Stop (button or keys) goes through stop_game: the launcher kills the program and ends what it started, Wine\'s server included. App frees the slot, adds the play time and applies the 15 s quick-exit rule, and the page gets game-exited.');
title(d, 'Launch a Windows game through Wine: no runner, no event stream');
const x = (i) => 140 + i * 230;
const L = [
  { id: 'P', kind: 'person', name: 'Player', x: x(0) },
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(1) },
  { id: 'SH', kind: 'app', name: 'Tauri command', sub: ['launch.rs, front.rs'], x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', sub: ['service.rs'], x: x(3) },
  { id: 'I', kind: 'app', name: 'NativeInstaller', sub: ['wine_installer, engines, gptk'], x: x(4) },
  { id: 'L', kind: 'app', name: 'ProcessLauncher', x: x(5) },
  { id: 'W', kind: 'down', name: 'Wine process', x: x(6) },
];
const { bottom } = sequence(d, { lifelines: L, hh: 80, hw: 200, steps: [
  { m: 1, from: 'P', to: 'UI', text: 'Play' },
  { m: 1, from: 'UI', to: 'SH', text: 'launch_game(path, slot)' },
  { open: 'opt: Wine is not here yet', ids: ['UI', 'APP'] },
  { m: 1, from: 'SH', to: 'APP', text: 'core_to_install, install_core: Wine is downloaded first', max: 26 },
  { m: 1, from: 'SH', to: 'UI', text: 'core-downloading, core-progress', dashed: true, max: 22 },
  { close: true },
  { m: 1, from: 'SH', to: 'APP', text: 'prepare_pc: the game is set up the first time', max: 26 },
  { m: 1, from: 'APP', to: 'I', text: 'prepare_pc_game (log lines)', max: 26 },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-preparing lines, then pc-prepared', dashed: true, max: 22 },
  { m: 1, from: 'SH', to: 'SH', text: 'yield the front to Wine (macOS 14+, at most 250 ms)', max: 30 },
  { m: 1, from: 'SH', to: 'APP', text: 'launch_game, which runs launch_pc', max: 26 },
  { m: 1, from: 'APP', to: 'I', text: 'pc_ready' },
  { open: 'alt: Wine not set up' },
  { m: 1, from: 'APP', to: 'SH', text: 'error: Wine is not set up yet, press Play again', dashed: true, max: 26 },
  { m: 1, from: 'SH', to: 'UI', text: 'launch_game rejects', dashed: true },
  { split: 'else: ready' },
  { m: 1, from: 'APP', to: 'APP', text: 'take the one playing slot', max: 28 },
  { m: 1, from: 'APP', to: 'I', text: 'prepare_pc_game (recipe, fixes, renderer, engine, env)', max: 26 },
  { m: 1, from: 'I', to: 'APP', text: 'NativeSpec (exe, args, cwd, env, stop command, zoom)', dashed: true, max: 26 },
  { m: 1, from: 'APP', to: 'L', text: 'spawn_native' },
  { m: 1, from: 'L', to: 'W', text: 'start, stdout and stderr to logs/native.log', max: 26 },
  { m: 1, from: 'APP', to: 'APP', text: 'no early failure in 0.6 s: store last played', max: 28 },
  { m: 1, from: 'APP', to: 'SH', text: 'Running', dashed: true },
  { m: 1, from: 'SH', to: 'SH', text: 'take the stop keys; start the watcher thread and the thread that raises the Wine window', max: 34 },
  { m: 1, from: 'SH', to: 'UI', text: 'launch_game resolves', dashed: true },
  { m: 1, from: 'P', to: 'UI', text: 'Stop (button or stop keys)', max: 22 },
  { m: 1, from: 'UI', to: 'SH', text: 'stop_game' },
  { m: 1, from: 'SH', to: 'APP', text: 'stop_game: set the stop flag', max: 26 },
  { m: 1, from: 'APP', to: 'L', text: 'stop: kill the program, end what it started (wineserver)', max: 30 },
  { m: 1, from: 'W', to: 'L', text: 'no protocol; exit status only', dashed: true },
  { m: 1, from: 'APP', to: 'APP', text: 'free the slot, add the play time; 15 s quick-exit rule', max: 28 },
  { m: 1, from: 'SH', to: 'UI', text: 'game-exited {quickExit}', dashed: true },
  { close: true },
] });
legend(d, 40, bottom + 40, [['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['line', 'call'], ['dashed', 'reply or event'], ['frame', 'option or alternative']]);
finish(d, 'seq-launch-wine', bottom + 80);
