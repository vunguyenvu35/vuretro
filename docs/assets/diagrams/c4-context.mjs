// Source of c4-context.svg. Run: node docs/assets/diagrams/c4-context.mjs
// Content mirrors ARCHITECTURE.md section 2 (C4 level 1). Style: docs/03-design/DIAGRAM-STYLE.md
// Redrawn 2026-12-23 (DOCREF-SAD-2): the Steam installer host and the Steam client (STEAM-1, ADR-008/009, merged 8ceb5d5).
import { Diagram, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1200, 0, 'vuretro context (C4 level 1)',
  'The Player uses the vuretro desktop app. The app reads and writes local files and, over HTTPS, reaches GitHub (updates, Wine, renderers, engines, game sources), the libretro buildbot (cores, system assets), thumbnails.libretro.com (cover art, opt-in), ScreenScraper at api.screenscraper.fr (cover art, opt-in) and, on macOS, cdn.cloudflare.steamstatic.com (Valve\'s Steam installer, checked against a pinned SHA-256). On macOS the app also installs, starts and probes the Steam client; the Player signs in in Steam\'s own window, and the Steam client talks to Valve\'s servers by itself, not through vuretro.');
title(d, 'vuretro context: one desktop app, local files, five web sources, Steam');
node(d, 'store', 330, 90, 380, 110, 'Local files', ['ROMs, BIOS, saves, config, library.json']);
node(d, 'app', 330, 240, 380, 550, 'vuretro', ['desktop app: library, play consoles through', 'libretro cores, run Windows games', 'through Wine and Steam games', 'through the Steam client on macOS']);
node(d, 'person', 50, 400, 180, 70, 'Player');
node(d, 'down', 40, 560, 200, 100, 'Steam client', ['Valve, macOS; installed', 'and started by vuretro']);
node(d, 'ext', 40, 700, 200, 90, 'Valve\'s servers', ['reached by Steam itself,', 'not by vuretro']);
const ext = [
  ['GitHub', ['app updates, Wine, renderers,', 'engines, game sources'], ['HTTPS']],
  ['libretro buildbot', ['cores, system assets'], ['HTTPS']],
  ['thumbnails.libretro.com', ['cover art, opt-in'], ['HTTPS,', 'opt-in']],
  ['api.screenscraper.fr', ['ScreenScraper', 'cover art, opt-in'], ['HTTPS,', 'opt-in']],
  ['cdn.cloudflare.steamstatic.com', ['SteamSetup.exe (macOS),', 'pinned SHA-256'], ['HTTPS']],
];
ext.forEach(([name, sub, label], i) => {
  const y = 240 + i * 115, cy = y + 45;
  node(d, 'ext', 820, y, 340, 90, name, sub);
  arrow(d, [[710, cy], [820, cy]], { dashed: true });
  pill(d, 765, cy, label);
});
arrow(d, [[230, 435], [330, 435]]);
arrow(d, [[520, 200], [520, 240]], { both: true });
arrow(d, [[330, 610], [240, 610]]);
pill(d, 290, 610, ['starts,', 'probes']);
arrow(d, [[140, 470], [140, 560]]);
pill(d, 140, 515, ['signs in']);
arrow(d, [[140, 660], [140, 700]], { dashed: true });
legend(d, 40, 850, [['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party, downloaded'], ['ext', 'External system'], ['store', 'Data store'], ['line', 'call or data flow'], ['dashed', 'network']]);
finish(d, 'c4-context', 890);
