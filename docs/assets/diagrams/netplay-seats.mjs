// Source of netplay-seats.svg. Run: node docs/assets/diagrams/netplay-seats.mjs
// Content: NETPLAY section 16 "Rooms of 2 to 4 machines" (full mesh). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Rooms of 2 to 4 machines: every seat connects to every other seat',
  'Four seats, where seat 1 is the host and seats 3 and 4 exist only in a four-seat room. Every pair of seats is connected directly in both directions: six links in total.');
d.heading('Rooms of 2 to 4 machines: every seat connects to every other seat');
const X = [40, 370, 700, 1030], Y = 230, W = 230, H = 90;
const s1 = d.node('step', X[0], Y, W, H, ['Seat 1'], ['Host']);
const s2 = d.node('step', X[1], Y, W, H, ['Seat 2']);
const s3 = d.node('step', X[2], Y, W, H, ['Seat 3'], ['(4-seat room)']);
const s4 = d.node('step', X[3], Y, W, H, ['Seat 4'], ['(4-seat room)']);
d.connect(s1, s2, { both: true }); d.connect(s2, s3, { both: true }); d.connect(s3, s4, { both: true });
const top = (n, o) => d.port(n, 't@' + o), bot = (n, o) => d.port(n, 'b@' + o);
// above the row: 1-3 (inner) and 1-4 (outer); below the row: 2-4
const a = top(s1, 150), b = top(s3, 80); d.arrow([a, [a[0], 180], [b[0], 180], b], { both: true });
const c = top(s1, 60), e = top(s4, 170); d.arrow([c, [c[0], 130], [e[0], 130], e], { both: true });
const f = bot(s2, 150), g = bot(s4, 80); d.arrow([f, [f[0], 370], [g[0], 370], g], { both: true });
d.bound(40, 370, 1, 10);
d.finish([['step', 'Seat (one machine)'], ['solid', 'Direct connection, both ways']]);
writeFileSync(new URL('./netplay-seats.svg', import.meta.url), d.svg());
