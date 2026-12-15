// Source of netplay-frame-loop.svg. Run: node docs/assets/diagrams/netplay-frame-loop.mjs
// Content: NETPLAY section 6 "Data flow of one frame" (steps 1 to 9). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Data flow of one frame: nine steps, sixty times a second',
  'Each frame: read keyboard and pad, apply macros and auto-coin to get the local mask, add the local input for frame N plus the input delay, exchange buttons with the other player over UDP, then advance the frame, which returns a list of requests. For each request: save the state with a checksum, load a state and set resim, or write the masks to the core buttons and run the core. Video and audio callbacks drop re-run frames and keep the last one; the last frame is shown; pacing stretches the next frame if far ahead; then the loop returns to reading input.');
d.heading('Data flow of one frame: nine steps, sixty times a second');
const X = (c) => 40 + c * 335, Y = (r) => 80 + r * 180, W = 270, H = 110;
const n = d.node('ext', X(2), Y(0), W, 80, ['Network'], ['the other machine']);
const a = d.node('step', X(0), Y(1), W, H, ['① Read keyboard', 'and pad']);
const b = d.node('step', X(1), Y(1), W, H, ['② Macros and auto-coin'], ['local mask (u16)']);
const c = d.node('step', X(2), Y(1), W, H, ['③ add_local_input'], ['frame N + input delay']);
const dd = d.node('step', X(3), Y(1), W, H, ['⑤ advance_frame()'], ['returns a list of requests']);
const e = d.node('dec', X(2), Y(2), W, H, ['next request']);
const f = d.node('step', X(1), Y(3), W, H, ['⑥ save_state()', '+ checksum']);
const g = d.node('step', X(2), Y(3), W, H, ['⑥ load_state(),', 'set resim']);
const h = d.node('step', X(3), Y(3), W, H, ['⑥ write masks to', 'fe.buttons'], ['core.run()']);
const i = d.node('step', X(4), Y(3), W, H, ['⑦ video and audio', 'callbacks'], ['re-run frames: dropped (resim)', 'last frame: kept']);
const j = d.node('step', X(4), Y(4), W, H, ['⑧ Show the last frame'], ['Scale2x, CRT, LCD, audio queue']);
const k = d.node('step', X(3), Y(4), W, H, ['⑨ Pacing'], ['stretch the next frame', 'if far ahead']);
d.connect(a, b); d.connect(b, c);
d.connect(c, n, { from: 't', to: 'b', both: true, dashed: true, label: ['④ UDP: my buttons out,', "the other player's buttons in"] });
d.connect(c, dd);
d.connect(dd, e, { from: 'b', to: 't' });
d.connect(e, f, { from: 'b@45', to: 't', both: true, label: ['SaveGameState'] });
d.connect(e, g, { from: 'b', to: 't', both: true, label: ['LoadGameState'] });
d.connect(e, h, { from: 'b@225', to: 't', both: true, label: ['AdvanceFrame'] });
d.connect(h, i);
d.connect(i, j, { from: 'b', to: 't' });
d.connect(j, k);
d.connect(k, a, { from: 'l', to: 'b', dashed: true, label: ['next frame'] });
d.finish([['step', 'Step'], ['dec', 'Decision'], ['ext', 'Other machine'], ['solid', 'Then'], ['dashed', 'Network or next frame']]);
writeFileSync(new URL('./netplay-frame-loop.svg', import.meta.url), d.svg());
