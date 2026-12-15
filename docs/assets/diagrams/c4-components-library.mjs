// Source of c4-components-library.svg. Run: node docs/assets/diagrams/c4-components-library.mjs
// Content mirrors ARCHITECTURE.md section 4.2 (C4 level 3, vuretro-library adapters). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1400, 0, 'vuretro-library adapters (C4 level 3)',
  'The adapters in vuretro-library (JSON store, catalog and locator, process launcher, core installer, art sources, the Wine and PC adapters, machine detection, backup) implement the ports of vuretro-core. The Wine and PC adapters use the archive module, drawn in the next picture.');
title(d, 'vuretro-library: adapters that implement the core ports');
d.group(40, 80, 860, 560, 'adapters/');
node(d, 'app', 70, 130, 380, 90, 'JsonStore, storage', ['library.json, settings, controls, saves, art']);
node(d, 'app', 70, 260, 380, 90, 'FsCatalog, FsLocator', ['scan, DAT, BIOS, ROM import']);
node(d, 'app', 70, 390, 380, 90, 'ProcessLauncher', ['spawn runner, spawn_native, event reader thread']);
node(d, 'app', 70, 520, 380, 90, 'BuildbotInstaller', ['core download']);
node(d, 'app', 490, 130, 380, 90, 'ThumbnailsArt, ScreenScraperArt');
node(d, 'app', 490, 260, 380, 90, 'Wine and PC adapters', ['wine_installer, engines, gptk, windows_pc,', 'RoadRashInstaller, pc_recipes, game_fixes, pe_info']);
node(d, 'app', 490, 390, 380, 90, 'SysMachine', ['machine detection']);
node(d, 'app', 490, 520, 380, 90, 'ZipBackup');
node(d, 'app', 1040, 260, 300, 90, 'archive/', ['next picture']);
node(d, 'app', 280, 730, 380, 90, 'vuretro-core ports');
arrow(d, [[870, 305], [1040, 305]]);
arrow(d, [[470, 640], [470, 730]], { dashed: true });
pill(d, 470, 685, ['implements']);
legend(d, 40, 875, [['app', 'vuretro code'], ['frame', 'module group'], ['line', 'uses'], ['dashed', 'implements']]);
finish(d, 'c4-components-library', 920);
