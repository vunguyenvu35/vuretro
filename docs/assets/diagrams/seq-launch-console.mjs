// Source of seq-launch-console.svg. Run: node docs/assets/diagrams/seq-launch-console.mjs
// Content mirrors ARCHITECTURE.md section 5.1 (launch a console game). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1640, 0, 'Launch a console game (sequence)',
  'The Player presses Play. The Svelte UI calls the Tauri command launch_game, which calls core::App. App checks the BIOS, finds the core and takes the one playing slot, then asks ProcessLauncher to spawn vuretro-runner with --events. The runner loads the libretro core, reports ready, runs the game loop frame by frame and reports progress, state and screenshots. When it exits, App frees the slot and stores last played and play time.');
title(d, 'Launch a console game: Play to exit, across two processes');
const x = (i) => 130 + i * 230;
const L = [
  { id: 'P', kind: 'person', name: 'Player', x: x(0) },
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(1) },
  { id: 'SH', kind: 'app', name: 'Tauri command', x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', x: x(3) },
  { id: 'L', kind: 'app', name: 'ProcessLauncher', x: x(4) },
  { id: 'R', kind: 'app', name: 'vuretro-runner', x: x(5) },
  { id: 'C', kind: 'down', name: 'libretro core', x: x(6) },
];
const { bottom } = sequence(d, { lifelines: L, steps: [
  { m: 1, from: 'P', to: 'UI', text: 'Play' },
  { m: 1, from: 'UI', to: 'SH', text: 'launch_game(path)' },
  { m: 1, from: 'SH', to: 'APP', text: 'launch_game (a missing core is downloaded first)' },
  { m: 1, from: 'APP', to: 'APP', text: 'check BIOS, find core and runner, take the one playing slot (refuse if a game is open)', max: 28 },
  { m: 1, from: 'APP', to: 'L', text: 'spawn(LaunchSpec)' },
  { m: 1, from: 'L', to: 'R', text: 'start with arguments and --events' },
  { m: 1, from: 'L', to: 'L', text: 'reader thread: stdout lines to events', dashed: true, max: 28 },
  { m: 1, from: 'R', to: 'C', text: 'dlopen, retro_init, load_game' },
  { m: 1, from: 'R', to: 'L', text: 'ready (or error)', dashed: true },
  { m: 1, from: 'L', to: 'APP', text: 'events', dashed: true },
  { m: 1, from: 'APP', to: 'UI', text: 'started (waits up to 1.5 s if nothing is said)', dashed: true },
  { open: 'loop every frame', ids: ['R', 'C'] },
  { m: 1, from: 'R', to: 'C', text: 'retro_run' },
  { m: 1, from: 'C', to: 'R', text: 'video and audio callbacks', dashed: true },
  { close: true },
  { m: 1, from: 'R', to: 'L', text: 'progress every 30 s, state, screenshot', dashed: true },
  { m: 1, from: 'L', to: 'UI', text: 'game-event', dashed: true },
  { m: 1, from: 'R', to: 'L', text: 'exit with played_secs', dashed: true },
  { m: 1, from: 'APP', to: 'APP', text: 'free the slot, store last played and play time', max: 28 },
] });
legend(d, 40, bottom + 40, [['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['line', 'call'], ['dashed', 'reply or event'], ['frame', 'loop']]);
finish(d, 'seq-launch-console', bottom + 80);
