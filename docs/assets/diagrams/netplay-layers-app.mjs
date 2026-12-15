// Source of netplay-layers-app.svg. Run: node docs/assets/diagrams/netplay-layers-app.mjs
// Content: NETPLAY section 3 "Layered architecture", picture 1 of 2 (the app process). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Netplay layers, 1 of 2: the app process',
  'In the app process (Tauri), the UI screen PlayOverLan and the Library and Help menu call the app shell commands lan_addresses, lan_find_rooms, lan_host and lan_join. The shell calls the core use cases host_room, find_rooms and join_room, which use the NetplayRoom model, the NetRole and the LanDiscovery port, and the changed LaunchSpec.net. The adapters UdpLanDiscovery and ProcessLauncher implement them; they reach the shared netplay crate and the runner process, shown in the next picture.');
d.heading('Netplay layers, 1 of 2: the app process (Tauri)');
const GX = [40, 380, 720, 1060], GW = 290, NW = 230, NX = (i) => GX[i] + 30, R = (r) => 130 + r * 130, H = 90;
d.group(GX[0], 80, GW, 410, 'UI (Svelte)');
d.group(GX[1], 80, GW, 410, 'App shell (src-tauri)');
d.group(GX[2], 80, GW, 410, 'Core (vuretro-core, pure)');
d.group(GX[3], 80, GW, 410, 'Adapters (vuretro-library)');
const u1 = d.node('app', NX(0), R(0), NW, H, ['PlayOverLan.svelte']);
const u2 = d.node('chg', NX(0), R(2), NW, H, ['Library, Help menu']);
const s1 = d.node('app', NX(1), R(1) - 10, NW, 110, ['lan_addresses,', 'lan_find_rooms,', 'lan_host, lan_join']);
const c1 = d.node('app', NX(2), R(0), NW, H, ['NetplayRoom, NetRole'], ['LanDiscovery port']);
const c2 = d.node('app', NX(2), R(1), NW, H, ['host_room, find_rooms', 'join_room']);
const c3 = d.node('chg', NX(2), R(2), NW, H, ['LaunchSpec.net']);
const a1 = d.node('app', NX(3), R(0), NW, H, ['UdpLanDiscovery'], ['IP listing']);
const a2 = d.node('chg', NX(3), R(2), NW, H, ['ProcessLauncher'], ['--netplay-* flags']);
const x1 = d.node('ref', 1400, R(0), 260, H, ['vuretro-netplay'], ['shared crate, next picture']);
const x2 = d.node('ref', 1400, R(2), 260, H, ['Runner process'], ['next picture']);
d.connect(u1, s1, { from: 'r', to: 'l@25' });
d.connect(u2, s1, { from: 'r', to: 'l@85' });
d.connect(s1, c2);
d.connect(c2, c1, { from: 't', to: 'b' });
d.connect(c2, c3, { from: 'b', to: 't' });
d.connect(c1, a1);
d.connect(c3, a2);
d.connect(a1, x1);
d.connect(a2, x2, { dashed: true, label: ['spawns'], at: 0.4 });
d.finish([['app', 'New code'], ['chg', 'Changed code'], ['ref', 'In the next picture'], ['solid', 'Calls'], ['dashed', 'Starts a process']]);
writeFileSync(new URL('./netplay-layers-app.svg', import.meta.url), d.svg());
