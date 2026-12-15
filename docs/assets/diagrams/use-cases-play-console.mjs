// Source of use-cases-play-console.svg. Run: node docs/assets/diagrams/use-cases-play-console.mjs
// Content: USE-CASES section 2.2 overview, picture 3 of 4 (play console games). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Use cases, 3 of 4: play console games and play together',
  'The player starts five use cases: macros, save and load a state, play a console game, set up controllers and netplay (planned). The second player takes part in playing a console game, setting up controllers and netplay. Playing includes installing a core and extends to adding BIOS files when a BIOS is missing; both are shown in other pictures. Netplay may reach a netplay peer.');
d.heading('Use cases, 3 of 4: play console games and play together');
const Y = (r) => 80 + r * 120, UX = 330, W = 280, H = 80, RX = 840;
const uc = (r, t) => d.node('step', UX, Y(r), W, H, t);
const u08 = uc(0, ['UC-08 Macros']);
const u06 = uc(1, ['UC-06 Save and load', 'a state']);
const u05 = uc(2, ['UC-05 Play a', 'console game']);
const u07 = uc(3, ['UC-07 Set up', 'controllers']);
const u20 = uc(4, ['UC-20 Netplay', '(planned)']);
const p = d.node('person', 40, Y(1), 170, 80, 'Player');
const p2 = d.node('person', 40, Y(4), 170, 80, 'Second player');
const r03 = d.node('ref', RX, Y(1), 300, H, ['UC-03 Add BIOS files']);
const r04 = d.node('ref', RX, Y(2), 300, H, ['UC-04 Install a core']);
const peer = d.node('ext', RX, Y(4), 300, H, 'Netplay peer');
for (const u of [u08, u06, u05, u07, u20]) d.connect(p, u, { from: 'r', to: 'l@25', mid: 290 });
for (const u of [u05, u07, u20]) d.connect(p2, u, { from: 'r', to: 'l@50', mid: 250 });
d.connect(u05, r04, { dashed: true, label: ['include'] });
d.connect(u05, r03, { dashed: true, from: 'r@15', to: 'l', mid: 680, label: ['extend:', 'BIOS missing'], at: 0.5 });
d.connect(u20, peer, { dashed: true });
d.finish([['person', 'Actor'], ['step', 'Use case'], ['ref', 'In another picture'], ['ext', 'External party'], ['solid', 'Actor starts it'], ['dashed', 'Include, extend or may reach']]);
writeFileSync(new URL('./use-cases-play-console.svg', import.meta.url), d.svg());
