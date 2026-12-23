// Source of seq-launch-console.svg. Run: node docs/assets/diagrams/seq-launch-console.mjs
// Content mirrors ARCHITECTURE.md section 5.1 (launch a console game). Style: docs/03-design/DIAGRAM-STYLE.md
// Re-checked 2026-12-23 (DOCREF-IMAGES-1) against main at ac225cf: src-tauri/src/commands/launch.rs
// (launch_game, watch), crates/core/src/service.rs (begin, watch, finish), crates/play/src/session.rs.
// Fixed: last played is stored when the game is up (not at exit); events reach the page through
// the watcher thread of the command layer (game-event), and the end is game-exited.
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1640, 0, 'Launch a console game (sequence)',
  'The Player presses Play. The Svelte UI calls the Tauri command launch_game, which downloads a missing core first and calls core::App. App checks the BIOS, finds the core and takes the one playing slot, then asks ProcessLauncher to spawn vuretro-runner with --events. The runner loads the libretro core and reports ready; App stores last played and hands the running game back, and the command starts a watcher thread and resolves. While the runner runs the game loop it reports progress, state and screenshots, which the watcher thread passes to the page as game-event. When the runner exits, App frees the slot and adds the play time, and the page gets game-exited.');
title(d, 'Launch a console game: Play to exit, across two processes');
const x = (i) => 130 + i * 230;
const L = [
  { id: 'P', kind: 'person', name: 'Player', x: x(0) },
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(1) },
  { id: 'SH', kind: 'app', name: 'Tauri command', sub: ['launch.rs'], x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', sub: ['service.rs'], x: x(3) },
  { id: 'L', kind: 'app', name: 'ProcessLauncher', x: x(4) },
  { id: 'R', kind: 'app', name: 'vuretro-runner', x: x(5) },
  { id: 'C', kind: 'down', name: 'libretro core', x: x(6) },
];
const { bottom } = sequence(d, { lifelines: L, hh: 80, steps: [
  { m: 1, from: 'P', to: 'UI', text: 'Play' },
  { m: 1, from: 'UI', to: 'SH', text: 'launch_game(path, slot)' },
  { m: 1, from: 'SH', to: 'APP', text: 'launch_game (a missing core is downloaded first)' },
  { m: 1, from: 'APP', to: 'APP', text: 'check BIOS, find core and runner, take the one playing slot (refuse if a game is open)', max: 28 },
  { m: 1, from: 'APP', to: 'L', text: 'spawn(LaunchSpec)' },
  { m: 1, from: 'L', to: 'R', text: 'start with arguments and --events' },
  { m: 1, from: 'L', to: 'L', text: 'reader thread: stdout lines to events', dashed: true, max: 28 },
  { m: 1, from: 'R', to: 'C', text: 'dlopen, retro_init, load_game' },
  { m: 1, from: 'R', to: 'L', text: 'ready (or error)', dashed: true },
  { m: 1, from: 'APP', to: 'APP', text: 'ready seen, or 1.5 s with no word: store last played', max: 28 },
  { m: 1, from: 'APP', to: 'SH', text: 'Running', dashed: true },
  { m: 1, from: 'SH', to: 'SH', text: 'take the stop keys, start the watcher thread', max: 28 },
  { m: 1, from: 'SH', to: 'UI', text: 'launch_game resolves', dashed: true },
  { open: 'loop every frame', ids: ['R', 'C'] },
  { m: 1, from: 'R', to: 'C', text: 'retro_run' },
  { m: 1, from: 'C', to: 'R', text: 'video and audio callbacks', dashed: true },
  { close: true },
  { m: 1, from: 'R', to: 'L', text: 'progress every 30 s, state, screenshot', dashed: true },
  { m: 1, from: 'L', to: 'APP', text: 'events (polled every 100 ms)', dashed: true },
  { m: 1, from: 'APP', to: 'SH', text: 'each event to the watcher thread', dashed: true },
  { m: 1, from: 'SH', to: 'UI', text: 'game-event', dashed: true },
  { m: 1, from: 'R', to: 'L', text: 'exit with played_secs', dashed: true },
  { m: 1, from: 'APP', to: 'APP', text: 'free the slot, add the play time', max: 28 },
  { m: 1, from: 'SH', to: 'UI', text: 'game-exited {quickExit: null}', dashed: true },
] });
legend(d, 40, bottom + 40, [['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['line', 'call'], ['dashed', 'reply or event'], ['frame', 'loop']]);
finish(d, 'seq-launch-console', bottom + 80);
