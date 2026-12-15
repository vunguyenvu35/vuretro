// Source of glossary-console-play.svg. Run: node docs/assets/diagrams/glossary-console-play.mjs
// Content: GLOSSARY section 5.2 "From import to play: a console game", part 2 of 2 (play). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'A console game: from Play to the saved play time',
  'The person presses Play. If something blocks the game (BIOS missing, core missing, system off) the reason is shown and Play stays locked; if only the core is missing it is downloaded and the game continues. Otherwise the app starts the runner as a separate process, the runner loads the core, the game and the save RAM, reports ready and then progress every 30 seconds, and on exit the play time and last played are saved.');
d.heading('A console game, part 2 of 2: from Play to the saved play time');
const X = [40, 370, 700, 1030, 1360], W = 260, H = 110, Y = [80, 270, 460];
const F = d.node('step', X[0], Y[1], W, H, ['Person presses Play']);
const G = d.node('dec', X[1], Y[1], W, H, ['Blocked?'], ['BIOS missing, core missing,', 'system off']);
const Hn = d.node('step', X[1], Y[0], W, H, ['Reason is shown;', 'Play stays locked']);
const I = d.node('step', X[1], Y[2], W, H, ['Core is downloaded,', 'then continue']);
const J = d.node('step', X[2], Y[1], W, H, ['App starts the runner', 'as a separate process']);
const K = d.node('step', X[3], Y[1], W, H, ['Runner loads the core', 'and the game'], ['save RAM is loaded']);
const L = d.node('step', X[4], Y[1], W, H, ['Events'], ['ready, then progress', 'every 30 s']);
const M = d.node('step', X[4], Y[2], W, H, ['Exit event'], ['play time and last played', 'are saved']);
d.connect(F, G);
d.connect(G, Hn, { from: 't', to: 'b', label: ['yes'] });
d.connect(G, I, { from: 'b', to: 't', label: ['core missing', 'only'] });
d.connect(G, J, { label: ['no'] });
d.connect(I, J, { from: 'r', to: 'l@85' });
d.connect(J, K);
d.connect(K, L);
d.connect(L, M);
d.finish([['step', 'Step'], ['dec', 'Decision'], ['solid', 'Then']]);
writeFileSync(new URL('./glossary-console-play.svg', import.meta.url), d.svg());
