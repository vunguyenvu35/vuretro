// Source of seq-archive-install.svg. Run: node docs/assets/diagrams/seq-archive-install.mjs
// Content mirrors ARCHITECTURE.md section 5.3 (archive install in the PC wizard, ADR-004). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1440, 0, 'Archive install in the PC wizard (sequence)',
  'The Player chooses an archive in the wizard. The UI calls inspect_pc_archive, which reads only the file list and returns an ArchivePlan. The UI then calls unpack_pc_archive, App claims the job slot and library::archive unpacks into native/pc staging with a cancel flag and progress events, at most four a second. If a question is needed, the outcome ask is returned; answering it with resolve_pc_archive is designed and in test, not merged to main. The Player can cancel, which renames the staging folder to .del-job and deletes it on a thread, or install, which renames the staged content into the game folder without copying.');
title(d, 'Archive install in the PC wizard: inspect, unpack in staging, then install or cancel');
const x = (i) => 140 + i * 230;
const L = [
  { id: 'P', kind: 'person', name: 'Player', x: x(0) },
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(1) },
  { id: 'CMD', kind: 'app', name: 'commands/pc.rs', x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', sub: ['job slot'], x: x(3) },
  { id: 'LIB', kind: 'app', name: 'library::archive', x: x(4) },
  { id: 'FS', kind: 'store', name: 'native/pc staging', x: x(5) },
];
const { bottom } = sequence(d, { lifelines: L, hh: 80, hw: 200, steps: [
  { m: 1, from: 'P', to: 'UI', text: 'choose an archive' },
  { m: 1, from: 'UI', to: 'CMD', text: 'inspect_pc_archive' },
  { m: 1, from: 'CMD', to: 'APP', text: 'inspect' },
  { m: 1, from: 'APP', to: 'LIB', text: 'inspect (reads the list only)' },
  { m: 1, from: 'LIB', to: 'UI', text: 'ArchivePlan (space verdict, game root)', dashed: true },
  { m: 1, from: 'UI', to: 'CMD', text: 'unpack_pc_archive' },
  { m: 1, from: 'CMD', to: 'APP', text: 'claim the job slot' },
  { m: 1, from: 'APP', to: 'LIB', text: 'unpack with Control (cancel flag, progress)' },
  { m: 1, from: 'LIB', to: 'FS', text: '.arc-job/content (same volume as the games)' },
  { open: 'loop at most 4 per second', ids: ['UI', 'LIB'] },
  { m: 1, from: 'LIB', to: 'UI', text: 'pc-archive-progress', dashed: true },
  { close: true },
  { open: 'alt: a question is needed (answering is designed, in test, not merged)', plan: true, ids: ['UI', 'LIB'] },
  { m: 1, from: 'LIB', to: 'UI', text: 'outcome ask (returned, no thread blocked)', dashed: true },
  { m: 1, from: 'UI', to: 'CMD', text: 'resolve_pc_archive(answer)' },
  { close: true },
  { open: 'alt: cancel' },
  { m: 1, from: 'UI', to: 'CMD', text: 'cancel_pc_archive' },
  { m: 1, from: 'CMD', to: 'APP', text: 'set the cancel flag' },
  { m: 1, from: 'LIB', to: 'FS', text: 'rename to .del-job, delete on a thread' },
  { split: 'else: install' },
  { m: 1, from: 'UI', to: 'CMD', text: 'install_pc_archive' },
  { m: 1, from: 'CMD', to: 'APP', text: 'install_pc_archive' },
  { m: 1, from: 'APP', to: 'LIB', text: 'install with the chosen profile' },
  { m: 1, from: 'LIB', to: 'FS', text: 'rename into the game folder (no copy)' },
  { close: true },
] });
legend(d, 40, bottom + 40, [['person', 'Person'], ['app', 'vuretro code'], ['store', 'Data store'], ['line', 'call'], ['dashed', 'reply or event'], ['frame', 'loop or alternative'], ['plan', 'designed, in test, not merged']]);
finish(d, 'seq-archive-install', bottom + 80);
