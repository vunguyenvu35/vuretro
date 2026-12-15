// Source of netplay-layers-runner.svg. Run: node docs/assets/diagrams/netplay-layers-runner.mjs
// Content: NETPLAY section 3 "Layered architecture", picture 2 of 2 (runner process and shared crate). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Netplay layers, 2 of 2: the runner process and the shared crate',
  'The app process spawns the runner. In the runner, session.rs, frontend.rs and input.rs call the new net.rs and the existing libretro core. The new net.rs and the app adapter UdpLanDiscovery both use the shared vuretro-netplay crate (proto, compat, input, driver, discovery), which wraps ggrs 0.13.');
d.heading('Netplay layers, 2 of 2: the runner process and the shared crate');
const H = 90, R = (r) => 130 + r * 130;
d.group(390, 80, 290, 410, 'Runner process');
d.group(780, 190, 290, 340, 'Shared crate');
const pl = d.node('ref', 40, R(1), 260, H, ['ProcessLauncher'], ['app process, previous picture']);
const ud = d.node('ref', 40, R(3), 260, H, ['UdpLanDiscovery'], ['app process, previous picture']);
const r3 = d.node('ext', 420, R(0), 230, H, ['libretro core']);
const r2 = d.node('chg', 420, R(1), 230, H, ['session.rs, frontend.rs', 'input.rs']);
const r1 = d.node('app', 420, R(2), 230, H, ['net.rs']);
const n2 = d.node('ext', 810, R(1), 230, H, ['ggrs 0.13']);
const n1 = d.node('app', 810, R(2) - 10, 230, 110, ['vuretro-netplay'], ['proto, compat, input,', 'driver, discovery']);
d.connect(pl, r2, { dashed: true, label: ['spawns'] });
d.connect(r2, r3, { from: 't', to: 'b' });
d.connect(r2, r1, { from: 'b', to: 't' });
d.connect(r1, n1);
d.connect(n1, n2, { from: 't', to: 'b' });
d.connect(ud, n1, { from: 'r', to: 'b' });
d.finish([['app', 'New code'], ['chg', 'Changed code'], ['ext', 'Existing or external'], ['ref', 'In the previous picture'], ['solid', 'Calls'], ['dashed', 'Starts a process']]);
writeFileSync(new URL('./netplay-layers-runner.svg', import.meta.url), d.svg());
