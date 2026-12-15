// Source of glossary-windows-install-play.svg. Run: node docs/assets/diagrams/glossary-windows-install-play.mjs
// Content: GLOSSARY section 5.3 "From import to play: a Windows game", part 2 of 2 (install and play). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'A Windows game: from the first Wine fetch to play',
  'On first use the app fetches Wine and makes a prefix. It runs the installer, silent if its kind allows, or copies the game folder; picks the program Play starts and reads it for disc-protection signs; and writes the profile, the ready file and the game entry. The game is then in the library with an exe icon or generated art. When the person presses Play, Wine starts the program with the chosen engine and renderer, known fixes are applied once, and play time is the process lifetime, approximate.');
d.heading('A Windows game, part 2 of 2: from the first Wine fetch to play');
const X = [40, 410, 780, 1150], Y = [80, 290], W = 300, H = 110;
const Hn = d.node('step', X[0], Y[0], W, H, ['First use fetches Wine'], ['(the engine); a prefix is made at', 'native/pc/id/prefix']);
const I = d.node('step', X[1], Y[0], W, H, ['Run the installer'], ['(silent if its kind allows),', 'or copy the game folder']);
const J = d.node('step', X[2], Y[0], W, H, ['Pick the program', 'Play starts'], ['read it for disc-protection signs']);
const K = d.node('step', X[3], Y[0], W, H, ['Write the files'], ['profile.json, the ready file', 'and the .pcgame entry']);
const L = d.node('step', X[0], Y[1], W, H, ['Game is in the library'], ['tile shows exe icon or', 'generated art']);
const M = d.node('step', X[1], Y[1], W, H, ['Person presses Play'], ['Wine starts the program with the', 'chosen engine and renderer']);
const N = d.node('step', X[2], Y[1], W, H, ['Known fixes are', 'applied once'], ['play time is the process', 'lifetime, approximate']);
d.connect(Hn, I); d.connect(I, J); d.connect(J, K);
d.connect(K, L, { from: 'b', to: 't' });
d.connect(L, M); d.connect(M, N);
d.finish([['step', 'Step'], ['solid', 'Then']]);
writeFileSync(new URL('./glossary-windows-install-play.svg', import.meta.url), d.svg());
