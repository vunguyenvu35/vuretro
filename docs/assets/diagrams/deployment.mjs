// Source of deployment.svg. Run: node docs/assets/diagrams/deployment.mjs
// Content mirrors ARCHITECTURE.md section 6 (deployment view). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, arrow, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1260, 0, 'vuretro deployment view',
  'An installed package per OS holds the vuretro app binary (Tauri, webview of the OS) and the vuretro-runner sidecar next to it. Both read and write the per-user data directory, which is created at first run and holds settings, library, config, saves, BIOS, cores, DAT files, the runner app on macOS, Windows games, engines, Wine and logs.');
title(d, 'Deployment: one package per OS, one data folder per user');
d.group(40, 80, 420, 300, 'Installed package per OS');
d.group(700, 80, 520, 430, 'Data dir, per user, created at first run');
node(d, 'app', 70, 130, 360, 90, 'vuretro app binary', ['Tauri, webview of the OS']);
node(d, 'app', 70, 260, 360, 90, 'vuretro-runner sidecar', ['externalBin next to the app']);
node(d, 'store', 730, 130, 460, 90, 'Settings and saves', ['settings.json, library.json, config/, saves/, system/ BIOS']);
node(d, 'store', 730, 260, 460, 90, 'Cores and runner app', ['cores/, dats/, runner/Vuretro.app macOS']);
node(d, 'store', 730, 390, 460, 90, 'Windows games and logs', ['native/pc games and staging, engines, Wine, logs/']);
arrow(d, [[250, 220], [250, 260]]);
arrow(d, [[430, 175], [700, 175]]);
arrow(d, [[430, 305], [700, 305]]);
legend(d, 40, 555, [['app', 'vuretro code'], ['store', 'Data store'], ['frame', 'package or folder'], ['line', 'starts, reads and writes']]);
finish(d, 'deployment', 600);
