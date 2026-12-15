// Source of screen-map-app.svg. Run: node docs/assets/diagrams/screen-map-app.mjs
// Content: SCREEN-INVENTORY section 3, map 1 of 5 (the nine places a player can be). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const T = 'Screen map 1 of 5: the full screens and how they connect';
const d = new Diagram(0, 0, T,
  'The app opens on Home. Home and the Library lead to each other. From the Library the sidebar leads to Programs, Cores and BIOS, Controls, Macros and Settings. Settings opened from Home returns to Home. Play from Home or the Library opens a game window that is not a vuretro screen.');
d.heading(T);
const Y = (r) => 80 + r * 110, H = 70;
const p = d.node('person', 40, Y(2), 170, H, 'Player');
const home = d.node('step', 280, Y(2), 200, H, 'Home', ['SC-01']);
const lib = d.node('step', 740, Y(2), 240, H, 'Library', ['SC-03 with sidebar PN-01']);
const dest = [
  ['Programs', 'SC-05'], ['Cores & BIOS', 'SC-06'], ['Controls', 'SC-07'], ['Macros', 'SC-08'], ['Settings', 'SC-09'],
].map(([t, s], r) => d.node('step', 1100, Y(r), 300, H, t, [s]));
const win = d.node('ref', 740, Y(3), 240, H, 'Game window', ['not a vuretro screen']);
d.connect(p, home);
d.connect(home, lib, { both: true, label: ['Esc or B / Library', 'Home screen row'] });
for (const x of dest) d.connect(lib, x, { mid: 1040 });
d.connect(lib, win, { label: ['Play'], beside: true });
d.connect(home, win, { from: 'b', to: 'l', label: ['Play'], at: 0.5 });
d.connect(home, dest[4], { from: 'b', to: 'b', via: [[380, 630], [1250, 630]], label: ['Settings icon; Esc returns'], at: 0.5 });
d.bound(380, 640, 1, 1);
d.finish([['person', 'Actor'], ['step', 'Full screen'], ['ref', 'Lives elsewhere'], ['solid', 'Goes to (Esc or B goes back where noted)']]);
writeFileSync(new URL('./screen-map-app.svg', import.meta.url), d.svg());
