// Source of seq-interface-launch-events.svg. Run: node docs/assets/diagrams/seq-interface-launch-events.mjs
// Content mirrors INTERFACE-SPEC.md sections 2.4 and 3 (events of launch_game). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1500, 0, 'Launch events: what the page hears during launch_game (sequence)',
  'The Svelte UI invokes launch_game. The command first asks App whether a core must be downloaded and, if so, emits core-downloading and core-progress. It then always emits pc-preparing and pc-prepared around prepare_pc, which does nothing for a console game. App takes the playing slot and ProcessLauncher spawns vuretro-runner with the events flag; the runner reports ready. The command returns, then a watcher thread forwards every runner event as game-event and finally emits game-exited.');
title(d, 'Launch events: launch_game, then the watcher thread');
const x = (i) => 130 + i * 310;
const L = [
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(0) },
  { id: 'SH', kind: 'app', name: 'Tauri command', x: x(1) },
  { id: 'APP', kind: 'app', name: 'core::App', x: x(2) },
  { id: 'L', kind: 'app', name: 'ProcessLauncher', x: x(3) },
  { id: 'R', kind: 'app', name: 'vuretro-runner', x: x(4) },
];
const { bottom } = sequence(d, { lifelines: L, steps: [
  { m: 1, from: 'UI', to: 'SH', text: 'invoke launch_game(path, slot)' },
  { m: 1, from: 'SH', to: 'APP', text: 'core_to_install(path)' },
  { open: 'alt: the core is not installed yet', ids: ['UI', 'SH', 'APP'] },
  { m: 1, from: 'SH', to: 'UI', text: 'core-downloading (stem)', dashed: true },
  { m: 1, from: 'SH', to: 'APP', text: 'install_core(stem)' },
  { m: 1, from: 'SH', to: 'UI', text: 'core-progress {core, percent}', dashed: true },
  { close: true },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-preparing "Starting" (for every game)', dashed: true },
  { m: 1, from: 'SH', to: 'APP', text: 'prepare_pc(path): Ok(false) for a console game' },
  { m: 1, from: 'SH', to: 'UI', text: 'pc-prepared (not sent when the game is Busy)', dashed: true },
  { m: 1, from: 'SH', to: 'APP', text: 'launch_game(path, slot)' },
  { m: 1, from: 'APP', to: 'L', text: 'spawn(LaunchSpec)' },
  { m: 1, from: 'L', to: 'R', text: 'start with --events' },
  { m: 1, from: 'R', to: 'L', text: 'ready (or error, or exit)', dashed: true },
  { m: 1, from: 'SH', to: 'UI', text: 'launch_game resolves Ok (or rejects with a string)', dashed: true },
  { open: 'loop: the watcher thread polls every 100 ms', ids: ['UI', 'SH', 'APP', 'L', 'R'] },
  { m: 1, from: 'R', to: 'L', text: 'progress, state, screenshot', dashed: true },
  { m: 1, from: 'SH', to: 'UI', text: 'game-event (the event, as JSON)', dashed: true },
  { close: true },
  { m: 1, from: 'R', to: 'L', text: 'exit {played_secs}', dashed: true },
  { m: 1, from: 'SH', to: 'UI', text: 'game-exited', dashed: true },
] });
legend(d, 40, bottom + 40, [['app', 'vuretro code'], ['line', 'call'], ['dashed', 'event or reply'], ['frame', 'loop or alternative']]);
finish(d, 'seq-interface-launch-events', bottom + 80);
