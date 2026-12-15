// Source of netplay-transport-layers.svg. Run: node docs/assets/diagrams/netplay-transport-layers.mjs
// Content: NETPLAY section 17 "Internet and the transport layer" (three layers). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Netplay in three replaceable layers',
  'Layer 1 finds and joins a room: on a LAN by UDP broadcast on port 7847; on the Internet by a Steam Lobby (option A) or a self-run signaling server (option B). Layer 2 is the game transport: direct UDP on a LAN, Steam Networking Sockets, or a WebRTC data channel. Layer 3 is the shared rollback: ggrs and NetSession guess, save, load, re-run and checksum.');
d.heading('Netplay in three replaceable layers');
const W = 480, H = 130, Y = 80;
const l1 = d.node('step', 40, Y, W, H, ['Layer 1: find and join a room'], ['LAN: UDP broadcast 7847', 'Internet, option A: Steam Lobby (friends, invites)', 'Internet, option B: a self-run signaling server']);
const l2 = d.node('step', 590, Y, W, H, ['Layer 2: game transport'], ['LAN: direct UDP', 'Steam Networking Sockets (NAT traversal, Valve relay)', 'WebRTC data channel (NAT traversal, TURN fallback)']);
const l3 = d.node('app', 1140, Y, W, H, ['Layer 3: rollback (shared)'], ['ggrs + NetSession: guess, save, load,', 're-run, checksum']);
d.connect(l1, l2); d.connect(l2, l3);
d.finish([['step', 'Layer'], ['app', 'Shared layer'], ['solid', 'Then']]);
writeFileSync(new URL('./netplay-transport-layers.svg', import.meta.url), d.svg());
