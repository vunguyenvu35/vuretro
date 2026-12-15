// Source of netplay-rollback.svg. Run: node docs/assets/diagrams/netplay-rollback.mjs
// Content: NETPLAY section 7 "Rollback" (example: real buttons for frame 101 arrive late). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Rollback: guess ahead, then re-run when the real buttons differ',
  'Frame 100 is real, frames 101 to 103 are guessed. Then the real buttons for frame 101 arrive and differ from the guess, so the game loads the saved state for frame 101. Frames 101 to 103 are re-run with the real buttons, and frame 104 runs normally.');
d.heading('Rollback: guess ahead, then re-run when the real buttons differ');
const X = [40, 280, 520, 760], W = 180, H = 90, Y = [80, 330];
const f = (c, t, s) => d.node(s === 'guessed' ? 'chg' : 'step', X[c], Y[0], W, H, [t], [s]);
const f0 = f(0, '100', 'real'), f1 = f(1, '101', 'guessed'), f2 = f(2, '102', 'guessed'), f3 = f(3, '103', 'guessed');
const ev = d.node('dec', 1000, Y[0] - 10, 400, 110, ['Real buttons for 101 arrive'], ['and differ from the guess', 'LoadGameState(101)']);
const r = (c, t, s, kind = 'step') => d.node(kind, X[c], Y[1], W, H, [t], [s]);
const r1 = r(0, '101', 're-run, real'), r2 = r(1, '102', 're-run, real'), r3 = r(2, '103', 're-run, real'), r4 = r(3, '104', 'normal');
d.connect(f0, f1); d.connect(f1, f2); d.connect(f2, f3); d.connect(f3, ev, { from: 'r', to: 'l', mid: 975 });
d.connect(ev, r1, { from: 'b', to: 't' });
d.connect(r1, r2); d.connect(r2, r3); d.connect(r3, r4);
d.finish([['step', 'Real input'], ['chg', 'Guessed input'], ['dec', 'Event'], ['solid', 'Then']]);
writeFileSync(new URL('./netplay-rollback.svg', import.meta.url), d.svg());
