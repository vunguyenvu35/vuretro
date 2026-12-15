// Source of screen-map-library.svg. Run: node docs/assets/diagrams/screen-map-library.mjs
// Content: SCREEN-INVENTORY section 3, map 3 of 5 (what opens from the Library). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const T = 'Screen map 3 of 5: what opens from the Library';
const d = new Diagram(0, 0, T,
  'The Library shows its Welcome state when it has no games. From the Library the player opens the add games menu, the game menu, the sort panel, the details panel, the remove confirmation, the Windows install wizard and the game settings box of a Windows game, the Macros screen, and the game window with the core download banner.');
d.heading(T);
const Y = (r) => 80 + r * 110, H = 70;
const lib = d.node('step', 400, Y(2), 240, H, 'Library', ['SC-03']);
const wel = d.node('step', 40, Y(1), 240, H, 'Library Welcome state', ['SC-04, no games yet']);
const add = d.node('mile', 40, Y(2), 240, H, 'Add games menu', ['OV-02, sidebar']);
const wz = d.node('mile', 40, Y(3), 240, H, 'Install wizard', ['DL-06']);
const gs = d.node('mile', 400, Y(4), 240, H, 'Game settings box', ['DL-07, Windows games']);
const sort = d.node('mile', 760, Y(0), 280, H, 'Sort panel', ['OV-04']);
const gm = d.node('mile', 760, Y(1), 280, H, 'Game menu', ['OV-01, right-click']);
const det = d.node('step', 760, Y(2), 280, H, 'Details panel', ['PN-02, a game selected']);
const cf = d.node('mile', 760, Y(3), 280, H, 'Remove confirmation', ['DL-03']);
const mac = d.node('step', 760, Y(4), 280, H, 'Macros', ['SC-08, from the details']);
const win = d.node('ref', 400, Y(0), 240, H, 'Game window', ['not a vuretro screen']);
const dl = d.node('mile', 400, Y(1), 240, H, 'Core download banner', ['OV-06']);
d.connect(lib, wel, { from: 'l:0.2', to: 'r', mid: 330, dashed: true, label: ['no games'], beside: true });
d.connect(add, lib, {});
d.connect(add, wz, { from: 'b', to: 't', label: ['Windows game'], beside: true });
d.connect(lib, gs, { from: 'b', to: 't', label: ['Windows game'], beside: true });
d.connect(lib, sort, { from: 'r:0.15', to: 'l', mid: 700 });
d.connect(lib, gm, { from: 'r:0.35', to: 'l', mid: 715 });
d.connect(lib, det, { from: 'r', to: 'l' });
d.connect(det, cf, { from: 'b', to: 't', beside: true, label: ['Remove'] });
d.connect(det, mac, { from: 'r', to: 'r', via: [[1090, Y(2) + 35], [1090, Y(4) + 35]], label: ['Macros'], beside: true });
d.connect(lib, dl, { from: 't', to: 'b', label: ['Play'], beside: true, both: false });
d.connect(dl, win, { from: 't', to: 'b' });
d.bound(1165, Y(2), 1, 1); // room for the Macros edge and its label inside the canvas (D15)
d.finish([['step', 'Screen or panel'], ['mile', 'Dialog, menu or banner'], ['ref', 'Lives elsewhere'], ['solid', 'Goes to'], ['dashed', 'Only in that state']]);
writeFileSync(new URL('./screen-map-library.svg', import.meta.url), d.svg());
