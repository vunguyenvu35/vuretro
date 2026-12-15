// Source of glossary-console-add.svg. Run: node docs/assets/diagrams/glossary-console-add.mjs
// Content: GLOSSARY section 5.2 "From import to play: a console game", part 1 of 2 (import). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'A console game: from import to the library',
  'A person drops a file or folder, or links a ROM folder. The app detects the system by folder name, then by a one-system extension; an archive with no folder makes the person select the system first. The entry joins the library with its game record. BIOS files found among the files are installed, and a cover is chosen, downloaded or previewed. The next picture starts at Play.');
d.heading('A console game, part 1 of 2: from import to the library');
const X = [40, 410, 780, 1150], Y = [80, 270], W = 300, H = 110;
const A = d.node('step', X[0], Y[0], W, H, ['Add the game'], ['Person drops a file or folder,', 'or links a ROM folder']);
const B = d.node('step', X[1], Y[0], W, H, ['Detect the system'], ['system-named folder, then', 'a one-system extension']);
const B2 = d.node('step', X[1], Y[1], W, H, ['Person selects', 'the system first']);
const C = d.node('step', X[2], Y[0], W, H, ['Entry joins the library'], ['GameMeta is created (added_at)']);
const D = d.node('step', X[3], Y[0], W, H, ['BIOS files installed'], ['found among the files,', 'installed in system/']);
const E = d.node('step', X[3], Y[1], W, H, ['Cover'], ['chosen or downloaded art, else a', 'preview is made when the card', 'is on screen']);
const F = d.node('ref', X[2], Y[1], W, H, ['Person presses Play'], ['next picture']);
d.connect(A, B);
d.connect(B, C, { from: 'r@35', to: 'l@35' });
d.connect(B, B2, { label: ['archive with', 'no folder'] });
d.connect(B2, C, { from: 'r', to: 'l@80' });
d.connect(C, D, { from: 'r@35', to: 'l@35' });
d.connect(C, E, { from: 'r@85', to: 'l' });
d.connect(C, F);
d.finish([['step', 'Step'], ['ref', 'Continues in the next picture'], ['solid', 'Then']]);
writeFileSync(new URL('./glossary-console-add.svg', import.meta.url), d.svg());
