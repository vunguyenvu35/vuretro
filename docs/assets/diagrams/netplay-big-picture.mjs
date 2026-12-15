// Source of netplay-big-picture.svg. Run: node docs/assets/diagrams/netplay-big-picture.mjs
// Content: NETPLAY section 2 "Big picture". Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Netplay big picture: two machines, three network paths',
  'Each machine runs the Vuretro app and a vuretro-runner. On the host, the app spawns the runner with netplay-host; on the guest, the app spawns the runner with netplay-join. Keyboard and pad feed the runner and the runner drives window and speakers. The two runners talk over TCP 7845 for the handshake and initial state, and over UDP 7846 for the buttons every frame. The host runner broadcasts the room on UDP 7847 to the guest app.');
d.heading('Netplay big picture: two machines, three network paths');
d.group(40, 80, 520, 480, 'Host machine');
d.group(820, 80, 520, 480, 'Guest machine');
const hp = d.node('person', 70, 130, 200, 80, 'Keyboard, pad', ['player 1']);
const ha = d.node('app', 290, 130, 240, 80, 'Host app (Tauri)', ['opens the room, shows IP and PIN']);
const hr = d.node('app', 70, 280, 460, 110, 'Host runner', ['Session, NetSession (ggrs),', 'libretro core']);
const ho = d.node('step', 70, 460, 460, 70, 'Window, speakers');
const ga = d.node('app', 850, 130, 240, 80, 'Guest app (Tauri)', ['finds rooms, enters PIN']);
const gp = d.node('person', 1110, 130, 200, 80, 'Keyboard, pad', ['player 2']);
const gr = d.node('app', 850, 280, 460, 110, 'Guest runner', ['Session, NetSession (ggrs),', 'libretro core, same build,', 'same ROM']);
const go = d.node('step', 850, 460, 460, 70, 'Window, speakers');
d.connect(hp, hr, { from: 'b', to: 't@100' });
d.connect(ha, hr, { from: 'b', to: 't@340', label: ['spawn', '--netplay-host'], beside: true });
d.connect(hr, ho);
d.connect(gp, gr, { from: 'b', to: 't@360' });
d.connect(ga, gr, { from: 'b', to: 't@120', label: ['spawn', '--netplay-join'], beside: true });
d.connect(gr, go);
d.connect(hr, gr, { from: 'r@55', to: 'l@55', both: true, label: ['TCP 7845: handshake,', 'initial state'] });
d.connect(hr, gr, { from: 'r@100', to: 'l@100', both: true, dashed: true, label: ['UDP 7846:', 'buttons every frame'] });
d.connect(hr, ga, { from: 'r@15', to: 'l', via: [[585, 295], [585, 170]], dashed: true, label: ['UDP 7847:', 'room broadcast'] });
d.finish([['person', 'Input'], ['app', 'vuretro code'], ['step', 'Output'], ['solid', 'Spawn or TCP'], ['dashed', 'UDP']]);
writeFileSync(new URL('./netplay-big-picture.svg', import.meta.url), d.svg());
