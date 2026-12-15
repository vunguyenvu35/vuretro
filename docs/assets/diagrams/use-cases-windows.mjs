// Source of use-cases-windows.svg. Run: node docs/assets/diagrams/use-cases-windows.mjs
// Content: USE-CASES section 2.2 overview, picture 2 of 4 (add and run Windows games). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Use cases, 2 of 4: add and run Windows games',
  'The player starts five use cases: Windows game from a disc image, from an archive, from an installer, play a Windows game, and change renderer, engine or fix. The archive use case includes the installer use case and, when a disc is found, extends to the disc image use case. The installer use case includes play, in the sense that the wizard ends by offering Play. Installing and playing may reach the engine and renderer hosts.');
d.heading('Use cases, 2 of 4: add and run Windows games');
const Y = (r) => 80 + r * 120, UX = 330, W = 280, H = 80, RX = 760;
const uc = (r, t) => d.node('step', UX, Y(r), W, H, t);
const u11 = uc(0, ['UC-11 Windows game', 'from disc image']);
const u10 = uc(1, ['UC-10 Windows game', 'from archive']);
const u09 = uc(2, ['UC-09 Windows game', 'from installer']);
const u12 = uc(3, ['UC-12 Play a', 'Windows game']);
const u13 = uc(4, ['UC-13 Change renderer,', 'engine or fix']);
const p = d.node('person', 40, Y(2), 170, 80, 'Player');
const ext3 = d.node('ext', RX, Y(2), 300, 200, 'Engine and renderer hosts');
for (const u of [u11, u10, u09, u12, u13]) d.connect(p, u, { mid: 270 });
d.connect(u10, u11, { dashed: true, from: 't', to: 'b', label: ['extend: disc found'], beside: true });
d.connect(u10, u09, { dashed: true, from: 'b', to: 't', label: ['include'], beside: true });
d.connect(u09, u12, { dashed: true, from: 'b', to: 't', label: ['include'], beside: true });
d.connect(u09, ext3, { dashed: true, from: 'r', to: 'l@40' });
d.connect(u12, ext3, { dashed: true, from: 'r', to: 'l@160' });
d.finish([['person', 'Actor'], ['step', 'Use case'], ['ext', 'External party'], ['solid', 'Actor starts it'], ['dashed', 'Include, extend or may reach']]);
writeFileSync(new URL('./use-cases-windows.svg', import.meta.url), d.svg());
