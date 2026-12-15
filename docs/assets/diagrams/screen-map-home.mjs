// Source of screen-map-home.svg. Run: node docs/assets/diagrams/screen-map-home.mjs
// Content: SCREEN-INVENTORY section 3, map 2 of 5 (what opens from Home). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const T = 'Screen map 2 of 5: what opens from Home';
const d = new Diagram(0, 0, T,
  'Home leads to the Library, to Settings (Esc returns to Home), to the game window when Play is pressed, to the system menu, the game menu, the rename box and the remove confirmation. With no games Home shows its Welcome state, which starts the Windows install wizard. An update notice may appear as a toast.');
d.heading(T);
const Y = (r) => 80 + r * 110, H = 70;
const lib = d.node('step', 40, Y(0), 240, H, 'Library', ['SC-03']);
const set = d.node('step', 40, Y(1), 240, H, 'Settings', ['SC-09, Esc returns to Home']);
const home = d.node('step', 420, Y(2), 240, H, 'Home', ['SC-01, the start screen']);
const wel = d.node('step', 40, Y(3), 240, H, 'Home Welcome state', ['SC-02, no games yet']);
const win = d.node('ref', 420, Y(3), 240, H, 'Game window', ['not a vuretro screen']);
const wz = d.node('mile', 420, Y(4), 240, H, 'Install wizard', ['DL-06, from Welcome']);
const R = 840, W = 300;
const sys = d.node('mile', R, Y(0), W, H, 'System menu', ['OV-03']);
const gm = d.node('mile', R, Y(1), W, H, 'Game menu', ['OV-01, the ... button']);
const ren = d.node('mile', R, Y(2), W, H, 'Rename box', ['DL-04']);
const cf = d.node('mile', R, Y(3), W, H, 'Remove confirmation', ['DL-03']);
const up = d.node('mile', R, Y(5), W, H, 'Update notice toast', ['OV-08']);
d.connect(home, lib, { both: true, from: 't:0.5', to: 'r', via: [[540, Y(0) + 35]], label: ['Library, Esc'], at: 0.5 });
d.connect(home, set, { from: 't:0.25', to: 'r', via: [[480, Y(1) + 35]], label: ['Settings icon'], at: 0.5 });
d.connect(home, wel, { from: 'l', to: 'r', dashed: true, label: ['no games'] });
d.connect(home, win, { from: 'b', to: 't', label: ['Play'], beside: true });
d.connect(wel, wz, { from: 'b', to: 'l', dashed: true });
d.connect(home, sys, { from: 'r:0.25', to: 'l', mid: 750 });
d.connect(home, gm, { from: 'r:0.5', to: 'l', mid: 780 });
d.connect(gm, ren, { from: 'b', to: 't', label: ['Rename'], beside: true });
d.connect(gm, cf, { from: 'r', to: 'r', via: [[R + W + 40, Y(1) + 35], [R + W + 40, Y(3) + 35]], label: ['Remove'], at: 0.5, beside: true });
d.connect(home, up, { from: 'r:0.9', to: 'l', dashed: true, mid: 810 });
d.bound(R + W + 100, Y(1), 1, 1); // room for the Remove edge and its label inside the canvas (D15)
d.finish([['step', 'Full screen'], ['mile', 'Dialog, menu or toast'], ['ref', 'Lives elsewhere'], ['solid', 'Goes to'], ['dashed', 'Only in that state']]);
writeFileSync(new URL('./screen-map-home.svg', import.meta.url), d.svg());
