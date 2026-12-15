// Source of screen-map-setup.svg. Run: node docs/assets/diagrams/screen-map-setup.mjs
// Content: SCREEN-INVENTORY section 3, map 5 of 5 (Cores, Controls, Macros, Programs and what they open). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const T = 'Screen map 5 of 5: the setup screens';
const d = new Diagram(0, 0, T,
  'Cores and BIOS opens the core options box and takes BIOS files dropped on it. Controls records a key or pad button in place. Programs asks which program starts the game when the folder holds several. Macros opens from the sidebar and from a game in the Library details panel.');
d.heading(T);
const Y = (r) => 80 + r * 110, H = 70;
const cores = d.node('step', 40, Y(0) + 55, 260, H, 'Cores & BIOS', ['SC-06']);
const opt = d.node('mile', 420, Y(0), 300, H, 'Core options box', ['DL-05']);
const bios = d.node('step', 420, Y(1), 300, H, 'BIOS drop zone', ['inside SC-06, drop or click']);
const ctl = d.node('step', 40, Y(2), 260, H, 'Controls', ['SC-07']);
const cap = d.node('step', 420, Y(2), 300, H, 'Recording a key or button', ['inside SC-07, Esc cancels']);
const prog = d.node('step', 40, Y(3), 260, H, 'Programs', ['SC-05']);
const pick = d.node('step', 420, Y(3), 300, H, 'Which one starts the game?', ['inside SC-05, several found']);
const mac = d.node('step', 40, Y(4), 260, H, 'Macros', ['SC-08, also from a game']);
d.connect(cores, opt, { from: 'r', to: 'l', mid: 360 });
d.connect(cores, bios, { from: 'r', to: 'l', mid: 360, dashed: true });
d.connect(ctl, cap, {});
d.connect(prog, pick, { dashed: true });
d.finish([['step', 'Screen or state inside it'], ['mile', 'Dialog'], ['solid', 'Goes to'], ['dashed', 'Only in that state']]);
writeFileSync(new URL('./screen-map-setup.svg', import.meta.url), d.svg());
