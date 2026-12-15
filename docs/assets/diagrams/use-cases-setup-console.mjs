// Source of use-cases-setup-console.svg. Run: node docs/assets/diagrams/use-cases-setup-console.mjs
// Content: USE-CASES section 2.2 overview, picture 1 of 4 (get started and add console games). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Use cases, 1 of 4: get started and add console games',
  'The player starts seven use cases: first run, add console games, add BIOS files, install a core, download by torrent (planned, not built), apply a patch, and add a native game from a folder. Installing a core may reach the core download source. Downloading by torrent is planned and not built; it would reach torrent peers and hand over to adding console games and to adding a Windows game from an archive, which is shown in another picture.');
d.heading('Use cases, 1 of 4: get started and add console games');
const Y = (r) => 80 + r * 120, UX = 330, W = 280, H = 80, RX = 760;
const uc = (r, t) => d.node('step', UX, Y(r), W, H, t);
const u01 = uc(0, ['UC-01 First run']);
const u02 = uc(1, ['UC-02 Add console', 'games']);
const u19 = d.node('plan', UX, Y(2), W, H, ['UC-19 Download by', 'torrent (planned)']);
const u03 = uc(3, ['UC-03 Add BIOS files']);
const u04 = uc(4, ['UC-04 Install a core']);
const u21 = uc(5, ['UC-21 Apply a patch']);
const u22 = uc(6, ['UC-22 Native game', 'from a folder']);
const p = d.node('person', 40, Y(3), 170, 80, 'Player');
const ext4 = d.node('plan', RX, Y(1), 300, H, ['Torrent peers', '(planned)']);
const ref10 = d.node('ref', RX, Y(2), 300, H, ['UC-10 Windows game', 'from archive'], []);
const ext1 = d.node('ext', RX, Y(4), 300, H, 'Core download source');
for (const u of [u01, u02, u19, u03, u04, u21, u22]) d.connect(p, u, { mid: 270 });
d.connect(u19, u02, { dashed: true, from: 't', to: 'b', label: ['hand over'], beside: true });
d.connect(u19, ref10, { dashed: true, label: ['hand over'] });
d.connect(u19, ext4, { dashed: true, from: 'r@15', to: 'l' });
d.connect(u04, ext1, { dashed: true });
d.finish([['person', 'Actor'], ['step', 'Use case'], ['ref', 'In another picture'], ['plan', 'Planned, not built'], ['ext', 'External party'], ['solid', 'Actor starts it'], ['dashed', 'Hand over or may reach']]);
writeFileSync(new URL('./use-cases-setup-console.svg', import.meta.url), d.svg());
