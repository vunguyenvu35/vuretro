// Source of netplay-phases.svg. Run: node docs/assets/diagrams/netplay-phases.mjs
// Content: NETPLAY section 11 "Step-by-step plan" (phases P0 to P5, milestones M1 to M5). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Netplay plan: six phases, five milestones',
  'The plan runs in order: P0 measure determinism (1.5 days) gives M1, the determinism report; P1 the vuretro-netplay crate (3 days); P2 the runner without a window (3 days) gives M2, two processes in sync; P3 run with a window (3 days) gives M3, the first play test; P4 app and UI (4 days) gives M4, UI done; P5 polish and release (2 days) gives M5, release.');
d.heading('Netplay plan: six phases, five milestones');
const X = (c) => 40 + c * 270, Y = [80, 280], W = 230, H = 100;
const P = (c, r, t, days) => d.node('step', X(c), Y[r], W, H, t, [days]);
const M = (c, r, t) => d.node('mile', X(c), Y[r], W, H, t);
const p0 = P(0, 0, ['P0 Measure', 'determinism'], '1.5 days');
const m1 = M(1, 0, ['M1: determinism', 'report']);
const p1 = P(2, 0, ['P1 vuretro-netplay', 'crate'], '3 days');
const p2 = P(3, 0, ['P2 Runner without', 'a window'], '3 days');
const m2 = M(4, 0, ['M2: two processes', 'in sync']);
const p3 = P(5, 0, ['P3 Run with', 'a window'], '3 days');
const m3 = M(0, 1, ['M3: first play test']);
const p4 = P(1, 1, ['P4 App and UI'], '4 days');
const m4 = M(2, 1, ['M4: UI done']);
const p5 = P(3, 1, ['P5 Polish and', 'release'], '2 days');
const m5 = M(4, 1, ['M5: release']);
d.connect(p0, m1); d.connect(m1, p1); d.connect(p1, p2); d.connect(p2, m2); d.connect(m2, p3);
d.connect(p3, m3, { from: 'b', to: 't' });
d.connect(m3, p4); d.connect(p4, m4); d.connect(m4, p5); d.connect(p5, m5);
d.finish([['step', 'Phase, with its estimate'], ['mile', 'Milestone'], ['solid', 'Then']]);
writeFileSync(new URL('./netplay-phases.svg', import.meta.url), d.svg());
