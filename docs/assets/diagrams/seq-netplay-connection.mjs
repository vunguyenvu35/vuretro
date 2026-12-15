// Source of seq-netplay-connection.svg. Run: node docs/assets/diagrams/seq-netplay-connection.mjs
// Content mirrors docs/09-user-guide/NETPLAY.md section 4 (connection flow; a plan, no code yet). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, sequence, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1480, 0, 'Netplay connection flow (sequence, planned)',
  'Seven phases. A: the host app starts its runner, which opens TCP 7845 and UDP 7846. B: the host runner broadcasts the room over UDP, the guest app picks it and starts the guest runner. C: the guest connects over TCP, both send Hello and check that core, ROM, BIOS, options and PIN match, otherwise the host rejects. D: the host sends its saved state in 64 KB chunks and the guest acknowledges it. E: Ready and Start with a 3 second countdown, then ggrs synchronises over UDP. F: play with rollback. G: Bye, 5 seconds of silence or a checksum mismatch stops both sides.');
title(d, 'Netplay connection: from opening a room to the first frame');
const L = [
  { id: 'HA', kind: 'app', name: 'Host app', x: 140 },
  { id: 'HR', kind: 'app', name: 'Host runner', x: 540 },
  { id: 'GR', kind: 'app', name: 'Guest runner', x: 940 },
  { id: 'GA', kind: 'app', name: 'Guest app', x: 1340 },
];
const { bottom } = sequence(d, { lifelines: L, hw: 200, steps: [
  { open: 'A. Open the room' },
  { m: 1, from: 'HA', to: 'HR', text: 'spawn --netplay-host --pin 4821' },
  { note: 1, over: ['HR'], text: 'open TCP 7845 and UDP 7846, wait' },
  { close: true },
  { open: 'B. Find and join' },
  { m: 1, from: 'HR', to: 'GA', text: 'UDP broadcast every second (game, port, PIN needed)', dashed: true, max: 60 },
  { note: 1, over: ['GA'], text: 'user picks the room and enters the PIN' },
  { m: 1, from: 'GA', to: 'GR', text: 'spawn --netplay-join IP:7845 --pin' },
  { close: true },
  { open: 'C. Handshake and checks' },
  { m: 1, from: 'GR', to: 'HR', text: 'TCP connect, Hello (core, ROM crc, BIOS, options, PIN)', max: 60 },
  { m: 1, from: 'HR', to: 'GR', text: 'Host Hello' },
  { note: 1, over: ['HR', 'GR'], text: 'compat check: do all items match?' },
  { m: 1, from: 'HR', to: 'GR', text: 'on mismatch: Reject (code, reason)', dashed: true, cross: true },
  { close: true },
  { open: 'D. Sync the initial state' },
  { note: 1, over: ['HR'], text: 'run 1 frame, save_state (about 415 KB)' },
  { m: 1, from: 'HR', to: 'GR', text: 'StateOffer, then StateChunk x N (64 KB)' },
  { m: 1, from: 'GR', to: 'HR', text: 'StateAck (crc matches), then load_state' },
  { close: true },
  { open: 'E. Start' },
  { m: 1, from: 'HR', to: 'GR', text: 'Ready, then Start (3 second countdown)' },
  { m: 1, from: 'HR', to: 'GR', text: 'UDP ggrs sync until Synchronized', dashed: true, both: true },
  { close: true },
  { open: 'F. Play' },
  { note: 1, over: ['HR', 'GR'], text: 'buttons, acks and checksums every frame, rollback on a wrong guess, checksum compare every 60 frames' },
  { close: true },
  { open: 'G. End or error' },
  { note: 1, over: ['HR', 'GR'], text: 'Bye, 5 seconds of silence, or a checksum mismatch stops both sides' },
  { close: true },
] });
legend(d, 40, bottom + 40, [['app', 'vuretro code'], ['line', 'TCP message'], ['dashed', 'UDP or rejected'], ['note', 'note'], ['frame', 'phase']]);
finish(d, 'seq-netplay-connection', bottom + 80);
