// Source of c4-context.svg. Run: node docs/assets/diagrams/c4-context.mjs
// Content mirrors ARCHITECTURE.md section 2 (C4 level 1). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1200, 0, 'vuretro context (C4 level 1)',
  'The Player uses the vuretro desktop app. The app reads and writes local files and, over HTTPS, reaches GitHub (updates, Wine, renderers, engines, game sources), the libretro buildbot (cores, system assets) and thumbnails.libretro.com (cover art, opt-in) and, at api.screenscraper.fr, ScreenScraper (cover art, opt-in).');
title(d, 'vuretro context: one desktop app, local files, four web sources');
node(d, 'person', 40, 340, 170, 70, 'Player');
node(d, 'app', 330, 300, 380, 150, 'vuretro', ['desktop app: library, play consoles through', 'libretro cores, run Windows games', 'through Wine on macOS']);
node(d, 'store', 330, 120, 380, 110, 'Local files', ['ROMs, BIOS, saves, config, library.json']);
node(d, 'ext', 880, 195, 280, 90, 'GitHub', ['app updates, Wine, renderers,', 'engines, game sources']);
node(d, 'ext', 880, 330, 280, 90, 'libretro buildbot', ['cores, system assets']);
node(d, 'ext', 880, 465, 280, 90, 'thumbnails.libretro.com', ['cover art, opt-in']);
node(d, 'ext', 880, 600, 280, 90, 'api.screenscraper.fr', ['ScreenScraper', 'cover art, opt-in']);
arrow(d, [[520, 450], [520, 645], [880, 645]], { dashed: true });
pill(d, 700, 645, ['HTTPS,', 'opt-in']);
arrow(d, [[210, 375], [330, 375]]);
arrow(d, [[520, 300], [520, 230]], { both: true });
arrow(d, [[710, 340], [790, 340], [790, 240], [880, 240]], { dashed: true });
arrow(d, [[710, 375], [880, 375]], { dashed: true });
arrow(d, [[710, 410], [790, 410], [790, 510], [880, 510]], { dashed: true });
pill(d, 835, 240, ['HTTPS']); pill(d, 795, 375, ['HTTPS']); pill(d, 790, 460, ['HTTPS,', 'opt-in']);
legend(d, 40, 740, [['person', 'Person'], ['app', 'vuretro code'], ['ext', 'External system'], ['store', 'Data store'], ['line', 'call or data flow'], ['dashed', 'network']]);
finish(d, 'c4-context', 790);
