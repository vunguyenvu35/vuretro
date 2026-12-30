// Source of seq-archive-install.svg. Run: node docs/assets/diagrams/seq-archive-install.mjs
// Content mirrors ARCHITECTURE.md section 5.3 (archive install in the PC wizard, ADR-004). Style: docs/03-design/DIAGRAM-STYLE.md
// Re-checked 2026-12-23 (DOCREF-IMAGES-1) against main at ac225cf: src-tauri/src/commands/pc.rs
// (inspect/unpack/cancel/discard/install_pc_archive, ProgressEmitter), crates/core/src/service.rs,
// crates/library/src/adapters/native_installer.rs, wine_installer.rs (install_from_job).
// 2026-12-30: the question (ask, resolve_pc_archive) is on main, checked at 3c44373c.
// Fixed: progress goes from library::archive to the command, whose emitter sends pc-archive-progress
// at most four a second; the unpack returns an outcome (installer, installed game or disc image);
// install runs the installer or moves the game folder in, with pc-install-log lines; discard.
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1440, 0, 'Archive install in the PC wizard (sequence)',
  'The Player chooses an archive in the wizard. The UI calls inspect_pc_archive, which reads only the file list and returns an ArchivePlan. The UI then calls unpack_pc_archive; App claims the job slot and library::archive unpacks into native/pc staging with a cancel flag. Progress goes back to the command, whose emitter sends pc-archive-progress at most four times a second. The unpack returns an outcome: an installer, an installed game or a disc image. When it is not clear which one is the game, the outcome is ask: the Player picks a row and resolve_pc_archive answers with one of the three. The Player can cancel, which renames the staging folder to .del-job and deletes it on a thread, leave, which discards the staging, or install, which runs the installer or moves the game folder in by rename, with pc-install-log lines; the staging is removed at the end.');
title(d, 'Archive install in the PC wizard: inspect, unpack in staging, then install or cancel');
const x = (i) => 140 + i * 230;
const L = [
  { id: 'P', kind: 'person', name: 'Player', x: x(0) },
  { id: 'UI', kind: 'app', name: 'Svelte UI', x: x(1) },
  { id: 'CMD', kind: 'app', name: 'commands/pc.rs', sub: ['ProgressEmitter'], x: x(2) },
  { id: 'APP', kind: 'app', name: 'core::App', sub: ['job slot'], x: x(3) },
  { id: 'LIB', kind: 'app', name: 'library::archive', sub: ['via NativeInstaller'], x: x(4) },
  { id: 'FS', kind: 'store', name: 'native/pc staging', x: x(5) },
];
const { bottom } = sequence(d, { lifelines: L, hh: 80, hw: 200, steps: [
  { m: 1, from: 'P', to: 'UI', text: 'choose an archive' },
  { m: 1, from: 'UI', to: 'CMD', text: 'inspect_pc_archive' },
  { m: 1, from: 'CMD', to: 'APP', text: 'inspect_pc_archive' },
  { m: 1, from: 'APP', to: 'LIB', text: 'inspect (reads the list only)' },
  { m: 1, from: 'CMD', to: 'UI', text: 'ArchivePlan (space verdict, game root)', dashed: true },
  { m: 1, from: 'UI', to: 'CMD', text: 'unpack_pc_archive' },
  { m: 1, from: 'CMD', to: 'APP', text: 'unpack_pc_archive: claim the job slot', max: 24 },
  { m: 1, from: 'APP', to: 'LIB', text: 'unpack with a cancel flag and a progress callback', max: 24 },
  { m: 1, from: 'LIB', to: 'FS', text: '.arc-job/content (same volume as the games)' },
  { open: 'loop while unpacking', ids: ['UI', 'LIB'] },
  { m: 1, from: 'LIB', to: 'CMD', text: 'progress (cumulative)', dashed: true },
  { m: 1, from: 'CMD', to: 'UI', text: 'pc-archive-progress, at most 4 a second', dashed: true, max: 22 },
  { close: true },
  { m: 1, from: 'CMD', to: 'UI', text: 'outcome: installer, installed game or disc image', dashed: true, max: 24 },
  { open: 'alt: not clear which one is the game', ids: ['P', 'LIB'] },
  { m: 1, from: 'CMD', to: 'UI', text: 'outcome ask (returned, no thread blocked)', dashed: true, max: 26 },
  { m: 1, from: 'P', to: 'UI', text: 'pick a row' },
  { m: 1, from: 'UI', to: 'CMD', text: 'resolve_pc_archive(job, choice)', max: 22 },
  { m: 1, from: 'CMD', to: 'APP', text: 'resolve_pc_archive' },
  { m: 1, from: 'APP', to: 'LIB', text: 'compare with the rows, read the file', max: 24 },
  { m: 1, from: 'CMD', to: 'UI', text: 'one of the three outcomes', dashed: true, max: 24 },
  { close: true },
  { open: 'alt: cancel during the unpack' },
  { m: 1, from: 'UI', to: 'CMD', text: 'cancel_pc_archive' },
  { m: 1, from: 'CMD', to: 'APP', text: 'set the cancel flag' },
  { m: 1, from: 'LIB', to: 'FS', text: 'rename to .del-job, delete on a thread' },
  { split: 'else: leave the wizard after the unpack' },
  { m: 1, from: 'UI', to: 'CMD', text: 'discard_pc_archive(job)' },
  { m: 1, from: 'APP', to: 'LIB', text: 'discard the job' },
  { m: 1, from: 'LIB', to: 'FS', text: 'remove the staging' },
  { split: 'else: install' },
  { m: 1, from: 'UI', to: 'CMD', text: 'install_pc_archive(job, pick, profile)', max: 22 },
  { m: 1, from: 'CMD', to: 'APP', text: 'install_pc_archive' },
  { m: 1, from: 'APP', to: 'LIB', text: 'install with the chosen profile' },
  { m: 1, from: 'LIB', to: 'FS', text: 'run the installer, or move the game folder in by rename (no copy); staging removed', max: 30 },
  { m: 1, from: 'CMD', to: 'UI', text: 'pc-install-log lines, then PcInstalled', dashed: true, max: 22 },
  { close: true },
] });
legend(d, 40, bottom + 40, [['person', 'Person'], ['app', 'vuretro code'], ['store', 'Data store'], ['line', 'call'], ['dashed', 'reply or event'], ['frame', 'loop or alternative']]);
finish(d, 'seq-archive-install', bottom + 80);
