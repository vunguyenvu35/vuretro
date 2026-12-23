// Source of deployment.svg. Run: node docs/assets/diagrams/deployment.mjs
// Content mirrors ARCHITECTURE.md section 6 (deployment view). Style: docs/03-design/DIAGRAM-STYLE.md
// Re-checked 2026-12-23 (DOCREF-IMAGES-1) against ARCHITECTURE.md section 6 and "Data directory":
// added the Steam folder (native/steam, macOS only, ADR-008, built in STEAM-1 slices 1-3) and covers/.
import { Diagram, node, arrow, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1260, 0, 'vuretro deployment view',
  'An installed package per OS holds the vuretro app binary (Tauri, webview of the OS) and the vuretro-runner sidecar next to it; the app starts the runner. Both read and write the per-user data directory, which is created at first run and holds settings, library, config, saves, BIOS and covers; cores, DAT files and the runner app on macOS; Windows games, engines, Wine and logs; and, on macOS only, the Steam folder with its state file and Steam\'s Wine prefix.');
title(d, 'Deployment: one package per OS, one data folder per user');
d.group(40, 80, 420, 300, 'Installed package per OS');
d.group(700, 80, 520, 560, 'Data dir, per user, created at first run');
node(d, 'app', 70, 130, 360, 90, 'vuretro app binary', ['Tauri, webview of the OS']);
node(d, 'app', 70, 260, 360, 90, 'vuretro-runner sidecar', ['externalBin next to the app']);
node(d, 'store', 730, 130, 460, 90, 'Settings and saves', ['settings.json, library.json, config/, saves/, system/, covers/']);
node(d, 'store', 730, 260, 460, 90, 'Cores and runner app', ['cores/, dats/, runner/Vuretro.app (macOS)']);
node(d, 'store', 730, 390, 460, 90, 'Windows games and logs', ['native/pc games and staging, engines, Wine, logs/']);
node(d, 'store', 730, 520, 460, 90, 'Steam (macOS only)', ['native/steam: state.json, prefix/ (client, games)']);
arrow(d, [[250, 220], [250, 260]]);
arrow(d, [[430, 175], [700, 175]]);
arrow(d, [[430, 305], [700, 305]]);
legend(d, 40, 685, [['app', 'vuretro code'], ['store', 'Data store'], ['frame', 'package or folder'], ['line', 'starts, reads and writes']]);
finish(d, 'deployment', 730);
