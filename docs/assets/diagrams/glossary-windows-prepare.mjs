// Source of glossary-windows-prepare.svg. Run: node docs/assets/diagrams/glossary-windows-prepare.mjs
// Content: GLOSSARY section 5.3 "From import to play: a Windows game", part 1 of 2 (choose and prepare). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'A Windows game: from the chosen file to the Advanced step',
  'In the wizard the person chooses an installer, a disc image or an archive. For an archive the app reads the file list, checks free space, unpacks into staging and classifies the content; otherwise it detects the installer kind by signature. Then come the agreement, asked once per computer, and the Advanced step with Windows version, window mode, renderer, dependencies and engine. The next picture starts with the first fetch of Wine.');
d.heading('A Windows game, part 1 of 2: from the chosen file to the Advanced step');
const X = [40, 410, 780, 1150], Y = [80, 270, 460], W = 300, H = 110;
const A = d.node('step', X[0], Y[0], W, H, ['Person chooses a file', 'in the wizard'], ['installer, disc image or archive']);
const B = d.node('dec', X[1], Y[0], W, H, ['Archive?']);
const C = d.node('step', X[1], Y[1], W, H, ['Read the file list'], ['check free space,', 'unpack into staging']);
const D = d.node('step', X[2], Y[1], W, H, ['Classify the content'], ['installer, installed game folder,', 'disc image, or ask']);
const E = d.node('step', X[2], Y[0], W, H, ['Detect the installer kind', 'by signature']);
const F = d.node('step', X[3], Y[0], W, H, ['Agreement'], ['asked once per computer']);
const G = d.node('step', X[3], Y[1], W, H, ['Advanced'], ['Windows version, window mode,', 'renderer, dependencies, engine']);
const Hn = d.node('ref', X[3], Y[2], W, H, ['First use fetches Wine'], ['next picture']);
d.connect(A, B);
d.connect(B, C, { label: ['yes'] });
d.connect(B, E, { label: ['no'] });
d.connect(C, D);
d.connect(D, E);
d.connect(E, F);
d.connect(F, G);
d.connect(G, Hn);
d.finish([['step', 'Step'], ['dec', 'Decision'], ['ref', 'Continues in the next picture'], ['solid', 'Then']]);
writeFileSync(new URL('./glossary-windows-prepare.svg', import.meta.url), d.svg());
