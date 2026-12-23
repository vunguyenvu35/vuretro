// Source of screen-map-play.svg. Run: node docs/assets/diagrams/screen-map-play.mjs
// Content: SCREEN-INVENTORY section 3, map 6 of 6 (Steam set-up, starting a Windows or Steam game, the components notice,
// retry and quick exit; DOCREF-SCRINV-1, read from ui/src on main b64f839). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const T = 'Screen map 6 of 6: Steam, setting a Windows game up, quick exit';
const d = new Diagram(0, 0, T,
  'The Set up Steam row of the add games menu opens the Steam setup dialog, which ends in Steam’s own window for the sign-in. Play of a Steam game shows the Steam wait card, which can open Steam’s window; Steam then starts the game window. Play of a Windows game that needs setting up shows the setup card before the game window. When a Windows component failed, the components notice appears, and the game menu’s Retry runs the setup card again. A game that closes within 15 seconds shows the quick-exit card, which also carries a failed Play through Steam.');
d.heading(T);
const Y = (r) => 80 + r * 110, H = 70, W = 320, X = [40, 560, 1080];
const add = d.node('mile', X[0], Y(0), W, H, 'Add games menu', ['OV-02, Set up Steam row']);
const dlg = d.node('mile', X[1], Y(0), W, H, 'Steam setup dialog', ['DL-08, five states']);
const play = d.node('ref', X[0], Y(1), W, H, 'Play', ['on Home or in the Library']);
const wait = d.node('mile', X[1], Y(1), W, H, 'Steam wait card', ['OV-14, after 1 s']);
const stw = d.node('ref', X[2], Y(1), W, H, 'Steam’s own window', ['not a vuretro screen']);
const setup = d.node('mile', X[1], Y(2), W, H, 'Setup card', ['OV-11, Windows game set up']);
const win = d.node('ref', X[2], Y(2), W, H, 'Game window', ['not a vuretro screen']);
const menu = d.node('mile', X[0], Y(3), W, H, 'Game menu', ['OV-01, Retry Windows components']);
const note = d.node('mile', X[1], Y(3), W, H, 'Components notice', ['OV-12, a component failed']);
const qx = d.node('mile', X[2], Y(3), W, H, 'Quick-exit card', ['OV-13, also a failed Steam Play']);
d.connect(add, dlg, { label: ['Set up Steam…'] });
d.connect(dlg, stw, { from: 'r', to: 't', label: ['sign in'], at: 0.5 });
d.connect(play, wait, { label: ['Steam game'] });
d.connect(wait, stw, { label: ['Open Steam'] });
d.connect(stw, win, { from: 'b', to: 't', label: ['starts the game'], beside: true });
d.connect(play, setup, { from: 'b:0.3', to: 'l:0.3', label: ['Windows game'], at: 0.6 });
d.connect(setup, win, { label: ['ready'] });
d.connect(setup, note, { from: 'b', to: 't', label: ['component failed'], beside: true });
d.connect(menu, setup, { from: 't:0.75', to: 'l:0.75', label: ['Retry'], at: 0.55 });
d.connect(win, qx, { from: 'b', to: 't', label: ['closed within 15 s'], beside: true });
d.finish([['mile', 'Dialog, menu or card'], ['ref', 'Lives elsewhere'], ['solid', 'Goes to']]);
writeFileSync(new URL('./screen-map-play.svg', import.meta.url), d.svg());
