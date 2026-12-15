// Source of use-cases-library.svg. Run: node docs/assets/diagrams/use-cases-library.mjs
// Content: USE-CASES section 2.2 overview, picture 4 of 4 (keep the library). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Use cases, 4 of 4: keep the library',
  'The player starts six use cases: manage covers and art, browse Home and Library, remove a game and clean leftovers, settings per scope, backup restore and export, and official names and collections. Managing covers and art may reach the cover art sources.');
d.heading('Use cases, 4 of 4: keep the library');
const Y = (r) => 80 + r * 120, UX = 330, W = 280, H = 80, RX = 760;
const uc = (r, t) => d.node('step', UX, Y(r), W, H, t);
const list = [
  uc(0, ['UC-14 Manage covers', 'and art']),
  uc(1, ['UC-15 Browse Home', 'and Library']),
  uc(2, ['UC-16 Remove a game,', 'clean leftovers']),
  uc(3, ['UC-17 Settings per scope']),
  uc(4, ['UC-18 Backup, restore,', 'export']),
  uc(5, ['UC-23 Official names', 'and collections']),
];
const p = d.node('person', 40, Y(2) + 60, 170, 80, 'Player');
const ext2 = d.node('ext', RX, Y(0), 300, H, 'Cover art sources');
for (const u of list) d.connect(p, u, { mid: 270 });
d.connect(list[0], ext2, { dashed: true });
d.finish([['person', 'Actor'], ['step', 'Use case'], ['ext', 'External party'], ['solid', 'Actor starts it'], ['dashed', 'May reach']]);
writeFileSync(new URL('./use-cases-library.svg', import.meta.url), d.svg());
