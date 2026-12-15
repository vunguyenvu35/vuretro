// Source of charter-context.svg. Run: node docs/assets/diagrams/charter-context.mjs
// Content: CHARTER section 9 (context diagram). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'vuretro context: the player, the app, and what the app starts or reaches',
  'The player uses the vuretro app. The app starts the runner process, which loads libretro cores, and starts Wine directly. The app and the runner both read and write local files. The app optionally reaches the internet for the core installer and cover art.');
d.heading('vuretro context: who and what the app touches');
d.group(260, 80, 380, 380, 'vuretro');
const p = d.node('person', 40, 140, 170, 70, 'Player');
const ui = d.node('app', 290, 130, 320, 90, 'Tauri + Svelte UI', ['starts the runner and Wine']);
const run = d.node('app', 290, 340, 320, 90, 'vuretro-runner', ['one process per console game']);
const net = d.node('ext', 900, 115, 300, 80, 'Internet, optional', ['core buildbot, cover art sources']);
const wine = d.node('down', 900, 235, 300, 80, 'Wine', ['with DXVK, DXMT or D3DMetal']);
const cores = d.node('down', 900, 345, 300, 80, 'libretro cores');
const files = d.node('store', 290, 540, 320, 100, 'Local files', ['ROMs, BIOS, saves, config,', 'library.json']);
d.connect(p, ui);
d.connect(ui, run, { label: ['spawn'] });
d.connect(run, cores);
d.connect(ui, wine, { from: 'r@65', to: 'l', mid: 700, label: ['spawn_native'], at: 0.5 });
d.connect(ui, net, { from: 'r@25', to: 'l', mid: 640, dashed: true, label: ['core install, cover art,', 'opt-in'] });
d.connect(run, files, { both: true });
d.connect(ui, files, { from: 'l@80', to: 'l', via: [[235, 210], [235, 590]], both: true });
d.finish([['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['ext', 'External, optional'], ['store', 'Data store'], ['solid', 'Starts or uses'], ['dashed', 'Optional network']]);
writeFileSync(new URL('./charter-context.svg', import.meta.url), d.svg());
