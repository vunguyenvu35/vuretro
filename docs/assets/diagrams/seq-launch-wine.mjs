// Source of seq-launch-wine.svg. Run: node docs/assets/diagrams/seq-launch-wine.mjs
// Content mirrors ARCHITECTURE.md section 5.2 (launch a Windows game through Wine, macOS). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1660, 0, 'Launch a Windows game through Wine (sequence)',
  'The Player presses Play. The Svelte UI calls the Tauri command launch_game, which first sets Wine and the game up if needed, then asks core::App to launch. App asks the NativeInstaller whether Wine is ready. If not, it returns an error telling the Player to press Play again. If ready, App takes the one playing slot, gets a NativeSpec from the installer, and ProcessLauncher starts the Wine process with output in logs/native.log. The Wine process gives no events, only an exit status. When the Player closes the game, App stops it and runs the stop command that ends wineserver.');
title(d, 'Launch a Windows game through Wine: no runner, no event stream');
const x = (i) => 140 + i * 230;
const L = [
  { id: 'P', kind: 'person', name: 'Player', x: x(0) },
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(1) },
  { id: 'SH', kind: 'app', name: 'Tauri command', x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', x: x(3) },
  { id: 'I', kind: 'app', name: 'NativeInstaller', sub: ['wine_installer, engines, gptk'], x: x(4) },
  { id: 'L', kind: 'app', name: 'ProcessLauncher', x: x(5) },
  { id: 'W', kind: 'down', name: 'Wine process', x: x(6) },
];
const { bottom } = sequence(d, { lifelines: L, hh: 80, hw: 200, steps: [
  { m: 1, from: 'P', to: 'UI', text: 'Play' },
  { m: 1, from: 'UI', to: 'SH', text: 'launch_game(path)' },
  { m: 1, from: 'SH', to: 'APP', text: 'prepare_pc: Wine and the game are set up the first time' },
  { m: 1, from: 'SH', to: 'APP', text: 'launch_game, which runs launch_pc for a Windows game' },
  { m: 1, from: 'APP', to: 'I', text: 'pc_ready' },
  { open: 'alt: Wine not set up' },
  { m: 1, from: 'APP', to: 'SH', text: 'error: Wine is not set up yet, press Play again to get it', dashed: true },
  { split: 'else: ready' },
  { m: 1, from: 'APP', to: 'APP', text: 'take the one playing slot', max: 28 },
  { m: 1, from: 'APP', to: 'I', text: 'prepare_pc_game (recipe, fixes, renderer, engine, env)' },
  { m: 1, from: 'I', to: 'APP', text: 'NativeSpec (exe, args, cwd, env, stop command, zoom)', dashed: true },
  { m: 1, from: 'APP', to: 'L', text: 'spawn_native' },
  { m: 1, from: 'L', to: 'W', text: 'start, stdout and stderr to logs/native.log' },
  { m: 1, from: 'W', to: 'L', text: 'no protocol; exit status only', dashed: true },
  { m: 1, from: 'L', to: 'APP', text: 'poll', dashed: true },
  { m: 1, from: 'APP', to: 'UI', text: 'running', dashed: true },
  { m: 1, from: 'P', to: 'UI', text: 'close the game' },
  { m: 1, from: 'APP', to: 'L', text: 'stop, run stop command (ends wineserver)' },
  { close: true },
] });
legend(d, 40, bottom + 40, [['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['line', 'call'], ['dashed', 'reply or event'], ['frame', 'alternative']]);
finish(d, 'seq-launch-wine', bottom + 80);
