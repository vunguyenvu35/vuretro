// Source of state-netplay-session.svg. Run: node docs/assets/diagrams/state-netplay-session.mjs
// Content mirrors docs/09-user-guide/NETPLAY.md section 5 (session state machine; a plan, no code yet). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, C, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1610, 0, 'Netplay session state machine (planned)',
  'A session starts in Idle. The host opens a room (Listening) or the guest connects (Dialing). Both reach Handshake. If Hello matches it goes to StateSync, then Countdown, then Running; if the game or PIN differs it goes to Rejected. Running can stall while waiting for the other player\'s buttons and return, or end as Desynced when checksums differ, Disconnected on Bye or 5 seconds without contact, or Ended on a normal exit. Rejected, Desynced and Disconnected all go to Ended.');
title(d, 'Netplay session: from Idle to Ended, with three ways to stop early');
const W = 150, H = 70;
const S = (name, x, y) => node(d, 'app', x, y, W, H, name);
S('Idle', 40, 290); S('Listening', 300, 130); S('Dialing', 300, 450); S('Handshake', 560, 290); S('Rejected', 560, 450);
S('StateSync', 820, 290); S('Countdown', 1080, 290); S('Running', 1340, 290); S('Stalled', 1340, 130);
S('Desynced', 1080, 450); S('Disconnected', 1340, 450);
S('Ended', 1340, 590);
// Ended is the final state: a second outline inside
d.body += `<rect x="1346" y="596" width="138" height="58" rx="6" fill="none" stroke="#FFFFFF" stroke-width="1.5"/>`;
// start marker
d.body += `<circle cx="115" cy="240" r="10" fill="${C.ink}"/>`;
arrow(d, [[115, 250], [115, 290]]);
arrow(d, [[190, 310], [245, 310], [245, 165], [300, 165]]); pill(d, 245, 237, ['Host opens', 'a room']);
arrow(d, [[190, 340], [245, 340], [245, 485], [300, 485]]); pill(d, 245, 412, ['Guest', 'connects']);
arrow(d, [[450, 165], [505, 165], [505, 310], [560, 310]]); pill(d, 505, 237, ['a connection', 'arrives']);
arrow(d, [[450, 485], [505, 485], [505, 340], [560, 340]]); pill(d, 505, 412, ['connected']);
arrow(d, [[710, 325], [820, 325]]); pill(d, 765, 325, ['Hello', 'matches']);
arrow(d, [[635, 360], [635, 450]]); pill(d, 635, 405, ['game or PIN', 'differs']);
arrow(d, [[970, 325], [1080, 325]]); pill(d, 1025, 291, ['state crc', 'is correct']);
arrow(d, [[1230, 325], [1340, 325]]); pill(d, 1285, 291, ['Start, ggrs', 'in sync']);
arrow(d, [[1390, 290], [1390, 200]]); pill(d, 1285, 235, ["waiting for the other", "player's buttons for", 'over 2 frames']);
arrow(d, [[1440, 200], [1440, 290]]); pill(d, 1450, 245, ['buttons arrive'], { anchor: 'start' });
arrow(d, [[1350, 360], [1350, 385], [1155, 385], [1155, 450]]); pill(d, 1250, 385, ['checksums', 'differ']);
arrow(d, [[1415, 360], [1415, 450]]); pill(d, 1415, 405, ['Bye or no contact', 'for 5 seconds']);
arrow(d, [[1490, 310], [1540, 310], [1540, 625], [1490, 625]]); pill(d, 1540, 470, ['normal', 'exit']);
arrow(d, [[1155, 520], [1155, 625], [1340, 625]]);
arrow(d, [[1415, 520], [1415, 590]]);
arrow(d, [[635, 520], [635, 640], [1340, 640]]);
legend(d, 40, 715, [['app', 'State'], ['line', 'transition (the text says when)']]);
finish(d, 'state-netplay-session', 760);
