// Source of screen-map-settings.svg. Run: node docs/assets/diagrams/screen-map-settings.mjs
// Content: SCREEN-INVENTORY section 3, map 4 of 6 (Settings: six tabs and what opens from them). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const T = 'Screen map 4 of 6: Settings, six tabs';
const d = new Diagram(0, 0, T,
  'Settings is one screen with six tabs: Display, Gameplay and Sound for game settings, then Data, Shortcuts and Help for the app. Data opens a confirmation before it cleans a leftover folder or removes Steam. Help opens the About box and the Support box.');
d.heading(T);
const Y = (r) => 80 + r * 110, H = 70;
const set = d.node('step', 40, Y(2) + 55, 240, H, 'Settings', ['SC-09, one tab shown']);
const tabs = [['Display', 'SC-09.1, game'], ['Gameplay', 'SC-09.2, game'], ['Sound', 'SC-09.3, game'], ['Data', 'SC-09.4, app'], ['Shortcuts', 'SC-09.5, app'], ['Help', 'SC-09.6, app']]
  .map(([t, s], r) => d.node('step', 420, Y(r), 260, H, t, [s]));
const cf = d.node('mile', 860, Y(3), 280, H, 'Confirmation', ['DL-03, red warning']);
const ab = d.node('mile', 860, Y(4), 280, H, 'About', ['DL-01']);
const su = d.node('mile', 860, Y(5), 280, H, 'Support', ['DL-02']);
for (const t of tabs) d.connect(set, t, { mid: 350 });
d.connect(tabs[3], cf, { label: ['Clean', 'Remove Steam…'] });
d.connect(tabs[5], ab, { from: 'r:0.2', to: 'l', mid: 770 });
d.connect(tabs[5], su, { from: 'r:0.8', to: 'l', mid: 770 });
d.finish([['step', 'Screen or tab'], ['mile', 'Dialog'], ['solid', 'Goes to']]);
writeFileSync(new URL('./screen-map-settings.svg', import.meta.url), d.svg());
