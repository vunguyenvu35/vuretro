// Source of srs-product-perspective.svg. Run: node docs/assets/diagrams/srs-product-perspective.mjs
// Content: SRS section 3 (product perspective). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'vuretro product perspective: the player, the app, the runner and the outside',
  'The player uses the Tauri and Svelte UI. The UI calls the core use cases, which start one runner process per game and start Wine directly through spawn_native. The runner loads libretro cores. The core use cases and the runner both read and write the data directory. The UI optionally reaches the internet. A torrent download is planned and not built; it is drawn as a planned box.');
d.heading('vuretro product perspective: one app, one runner per game');
d.group(260, 80, 380, 450, 'vuretro');
const p = d.node('person', 40, 140, 170, 70, 'Player');
const ui = d.node('app', 290, 130, 320, 90, 'Tauri + Svelte UI');
const core = d.node('app', 290, 270, 320, 90, 'Core use cases and ports');
const run = d.node('app', 290, 410, 320, 90, 'vuretro-runner', ['one process per game']);
const net = d.node('ext', 900, 130, 300, 90, 'Internet, optional', ['core buildbot, cover art']);
const tor = d.node('plan', 1250, 130, 300, 90, 'Torrent download', ['planned, not built (ADR-003', 'Proposed)']);
const wine = d.node('down', 900, 270, 300, 90, 'Wine engine', ['wined3d, DXVK, DXMT or D3DMetal']);
const cores = d.node('down', 900, 410, 300, 90, 'libretro cores');
const files = d.node('store', 290, 610, 320, 100, 'Data directory', ['ROMs, BIOS, saves, config,', 'native/pc']);
d.connect(p, ui);
d.connect(ui, core);
d.connect(core, run);
d.connect(run, cores);
d.connect(core, wine, { label: ['spawn_native'] });
d.connect(ui, net, { dashed: true, label: ['opt-in'] });
d.connect(ui, tor, { dashed: true, from: 't@160', to: 't', via: [[450, 105], [1400, 105]] });
d.connect(run, files, { both: true });
d.connect(core, files, { from: 'l@70', to: 'l', via: [[235, 340], [235, 660]], both: true });
d.finish([['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['ext', 'External, optional'], ['plan', 'Planned, not built'], ['store', 'Data store'], ['solid', 'Starts or uses'], ['dashed', 'Optional network']]);
writeFileSync(new URL('./srs-product-perspective.svg', import.meta.url), d.svg());
