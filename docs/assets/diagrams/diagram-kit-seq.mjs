// Extension of diagram-kit.mjs for sequence, ER, state and small flow diagrams.
// Imports the base kit and does not change it. Style rules: docs/03-design/DIAGRAM-STYLE.md. No dependencies.
import { Diagram, C } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
export { Diagram, C };

const FONT_PILL = 13;
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
// width estimate used everywhere for 13 px text (same factor as the base kit)
export const pillW = (lines) => Math.max(...lines.map((l) => l.length)) * 7.4 + 14;
export const pillH = (lines) => lines.length * 17 + 8;

// Split a text into lines of at most `max` characters, on spaces.
export function wrap(text, max) {
  const out = []; let cur = '';
  for (const w of text.split(' ')) {
    if (cur && (cur + ' ' + w).length > max) { out.push(cur); cur = w; } else cur = cur ? cur + ' ' + w : w;
  }
  if (cur) out.push(cur);
  return out;
}

// Tables of kinds drawn with a dashed outline = planned or not merged (legend kind 'plan')
export const PLAN = C.plan; // the planned convention now lives in diagram-kit.mjs

// node with a fit check (warns on stderr when the text probably crosses the border)
export function node(d, kind, x, y, w, h, title, sub = []) {
  const need = Math.max(title.length * 10.2, ...sub.map((s) => s.length * 6.9)) + 24;
  const needH = 18 * 1.3 + sub.length * 14 * 1.3 + 24;
  if (need > w) console.error(`FIT width: "${title}" needs ${Math.round(need)} has ${w}`);
  if (needH > h) console.error(`FIT height: "${title}" needs ${Math.round(needH)} has ${h}`);
  d.node(kind, x, y, w, h, title, sub);
}
export const nodeH = (nsub) => Math.ceil((18 * 1.3 + nsub * 14 * 1.3 + 24) / 10) * 10;

// raw arrow: pts orthogonal; opts dashed, both, cross (ends with an X instead of an arrowhead), none (no head at the end)
export function arrow(d, pts, { dashed = false, both = false, cross = false, none = false } = {}) {
  const p = pts.map((q, i) => (i ? 'L' : 'M') + q.join(' ')).join('');
  d.body += `<path d="${p}" fill="none" stroke="${C.line}" stroke-width="2" stroke-linejoin="round"${dashed ? ' stroke-dasharray="6 4"' : ''}${cross || none ? '' : ' marker-end="url(#a)"'}${both ? ' marker-start="url(#s)"' : ''}/>`;
  if (cross) {
    const [x, y] = pts[pts.length - 1]; const r = 7;
    d.body += `<path d="M${x - r} ${y - r}L${x + r} ${y + r}M${x - r} ${y + r}L${x + r} ${y - r}" stroke="${C.line}" stroke-width="2.5" fill="none"/>`;
  }
}
// label pill (white, 6 px radius). anchor 'middle' centres on x; 'start' puts the left edge at x. Returns its box.
export function pill(d, x, y, lines, { anchor = 'middle', note = false } = {}) {
  const w = pillW(lines), h = pillH(lines);
  const x0 = anchor === 'start' ? x : x - w / 2;
  const fill = note ? C.bound.fill : '#FFFFFF', stroke = note ? C.bound.stroke : '#D9D5E8';
  d.top += `<rect x="${x0}" y="${y - h / 2}" width="${w}" height="${h}" rx="6" fill="${fill}" stroke="${stroke}"/>` + d.text(x0 + w / 2, y - h / 2 + 18, lines, { size: FONT_PILL, fill: C.ink });
  return { x: x0, y: y - h / 2, w, h };
}
// numbered step badge (dark circle, white number)
export function badge(d, cx, cy, n) {
  d.top += `<circle cx="${cx}" cy="${cy}" r="11" fill="${C.ink}"/>` + d.text(cx, cy + 5, [String(n)], { size: 13, weight: 700, fill: '#FFFFFF' });
}
export function title(d, text) { d.top += d.text(40, 44, [text], { size: 26, weight: 700, anchor: 'start' }); }

// legend in one row. items: [kind, name] for node kinds (person app ext store down plan),
// ['line', name], ['dashed', name], ['note', name], ['frame', name]
export function legend(d, x, y, items) {
  let cx = x; d.top += d.text(x, y + 4, ['Legend'], { size: 13, weight: 700, fill: C.muted, anchor: 'start' }); cx += 62;
  for (const [kind, name] of items) {
    let sw = 26;
    if (kind === 'line' || kind === 'dashed') {
      d.top += `<path d="M${cx} ${y - 1}H${cx + 26}" stroke="${C.line}" stroke-width="2" ${kind === 'dashed' ? 'stroke-dasharray="6 4"' : ''} marker-end="url(#a)"/>`;
    } else if (kind === 'note') {
      d.top += `<rect x="${cx}" y="${y - 10}" width="26" height="18" rx="6" fill="${C.bound.fill}" stroke="${C.bound.stroke}" stroke-width="1.5"/>`;
    } else if (kind === 'frame') {
      d.top += `<rect x="${cx}" y="${y - 10}" width="26" height="18" rx="4" fill="${C.bound.fill}" stroke="${C.bound.stroke}" stroke-width="1.5" stroke-dasharray="6 4"/>`;
    } else if (kind === 'plan') {
      d.top += `<rect x="${cx}" y="${y - 10}" width="26" height="18" rx="4" fill="#FFFFFF" stroke="${PLAN.stroke}" stroke-width="2" stroke-dasharray="2 4" stroke-linecap="round"/>`;
    } else if (kind === 'store') {
      const k = C.store;
      d.top += `<path d="M${cx} ${y - 5}V${y + 3}a13 4 0 0 0 26 0V${y - 5}a13 4 0 0 0 -26 0z" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"/><path d="M${cx} ${y - 5}a13 4 0 0 0 26 0" fill="none" stroke="${k.stroke}" stroke-width="2"/>`;
    } else {
      const k = C[kind]; const dash = kind === 'ext' ? ' stroke-dasharray="4 3"' : '';
      d.top += `<rect x="${cx}" y="${y - 10}" width="26" height="18" rx="${kind === 'person' ? 9 : 4}" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"${dash}/>` + (kind === 'down' ? `<rect x="${cx}" y="${y - 7}" width="5" height="12" fill="${k.stroke}"/>` : '');
    }
    d.top += d.text(cx + sw + 8, y + 4, [name], { size: 13, fill: C.ink, anchor: 'start' });
    cx += sw + 8 + name.length * 7 + 24;
  }
}
export function finish(d, name, bottom) {
  d.h = bottom; writeFileSync(new URL(`./${name}.svg`, import.meta.url), d.svg());
}

// ---------- sequence diagrams ----------
// lifelines: [{id, kind, name, sub, x}] (x = centre, multiple of 5; header width hw)
// steps: {m, from, to, dashed, both, cross}  a message (from == to is a self message, drawn as a loop)
//        {note, over:[ids], text}            a note over lifelines
//        {open, label, ids?}  ... {split: label} ... {close:true}   a frame (phase, loop, alt)
// text may be a string (wrapped to fit) or an array of lines.
export function sequence(d, { lifelines, steps, top = 90, hw = 180, hh = 70, maxFor }) {
  const X = Object.fromEntries(lifelines.map((l) => [l.id, l.x]));
  const xmin = Math.min(...lifelines.map((l) => l.x)) - hw / 2, xmax = Math.max(...lifelines.map((l) => l.x)) + hw / 2;
  let y = top + hh + 40, n = 0; const frames = [], stack = [], dividers = [], msgs = [], pills = [], badges = [];
  for (const s of steps) {
    if (s.open !== undefined) {
      const ids = s.ids || lifelines.map((l) => l.id);
      const xs = ids.map((i) => X[i]);
      const depth = stack.length;
      const f = { y1: y, label: s.open, plan: !!s.plan, x1: Math.min(...xs) - (s.ids ? 60 : hw / 2) + depth * 15, x2: Math.max(...xs) + (s.ids ? 60 : hw / 2) - depth * 15 };
      stack.push(f); frames.push(f); y += 46;
    } else if (s.split !== undefined) {
      const f = stack[stack.length - 1]; y += 6;
      dividers.push({ y, label: s.split, x1: f.x1, x2: f.x2 }); y += 40;
    } else if (s.close) {
      const f = stack.pop(); f.y2 = y + 5; y += 35;
    } else if (s.note) {
      const xs = s.over.map((i) => X[i]); const cx = (Math.min(...xs) + Math.max(...xs)) / 2;
      const span = Math.max(Math.max(...xs) - Math.min(...xs), 200);
      const lines = Array.isArray(s.text) ? s.text : wrap(s.text, Math.floor((span - 14) / 7.4));
      pills.push({ cx, cy: y + pillH(lines) / 2, lines, note: true }); y += pillH(lines) + 30;
    } else {
      n += 1;
      const a = X[s.from], b = X[s.to];
      if (s.from === s.to) {
        const lines = Array.isArray(s.text) ? s.text : wrap(s.text, s.max || 34);
        const ph = pillH(lines), blk = Math.max(ph, 40), y0 = y + (blk - 40) / 2;
        msgs.push({ pts: [[a, y0], [a + 40, y0], [a + 40, y0 + 40], [a, y0 + 40]], ...s });
        const px = a + 100; pills.push({ x: px, cy: y + blk / 2, lines, anchor: 'start' });
        badges.push({ cx: a + 64, cy: y + blk / 2, n });
        y += blk + 30;
      } else {
        const span = Math.abs(b - a);
        const lines = Array.isArray(s.text) ? s.text : wrap(s.text, s.max || Math.floor((span - 60) / 7.4));
        const ph = pillH(lines); const ay = y + ph + 14;
        const cx = (a + b) / 2;
        msgs.push({ pts: [[a, ay], [b, ay]], ...s });
        pills.push({ cx, cy: y + ph / 2, lines, anchor: 'middle' });
        const w = pillW(lines); badges.push({ cx: cx - w / 2 - 16, cy: y + ph / 2, n });
        y += ph + 14 + 34;
      }
    }
  }
  const bottom = y + 10;
  const labels = [];
  for (const f of frames) {
    const st = f.plan ? `stroke="${PLAN.stroke}" stroke-width="2" stroke-dasharray="2 4" stroke-linecap="round"` : `stroke="${C.bound.stroke}" stroke-width="1.5" stroke-dasharray="6 4"`;
    d.body += `<rect x="${f.x1}" y="${f.y1}" width="${f.x2 - f.x1}" height="${f.y2 - f.y1}" rx="12" fill="${C.bound.fill}" ${st}/>`;
    labels.push({ x: f.x1 + 16, y: f.y1 + 26, t: f.label, c: f.plan ? C.ink : C.bound.text });
  }
  for (const dv of dividers) {
    d.body += `<path d="M${dv.x1} ${dv.y}H${dv.x2}" stroke="${C.bound.stroke}" stroke-width="1.5" stroke-dasharray="6 4"/>`;
    labels.push({ x: dv.x1 + 16, y: dv.y + 24, t: dv.label, c: C.bound.text });
  }
  for (const l of lifelines) d.body += `<path d="M${l.x} ${top + hh}V${bottom}" stroke="${C.bound.stroke}" stroke-width="1.5" stroke-dasharray="6 4"/>`;
  for (const l of lifelines) node(d, l.kind, l.x - hw / 2, top, hw, hh, l.name, l.sub || []);
  // frame labels sit on top of the lifelines, on a patch of the frame colour, so no line crosses the text
  for (const l of labels) d.body += `<rect x="${l.x - 6}" y="${l.y - 17}" width="${l.t.length * 8 + 12}" height="24" fill="${C.bound.fill}"/>` + d.text(l.x, l.y, [l.t], { size: 15, weight: 600, fill: l.c, anchor: 'start' });
  for (const m of msgs) arrow(d, m.pts, { dashed: m.dashed, both: m.both, cross: m.cross });
  for (const p of pills) pill(d, p.anchor === 'start' ? p.x : p.cx, p.cy, p.lines, { anchor: p.anchor || 'middle', note: p.note });
  for (const b of badges) badge(d, b.cx, b.cy, b.n);
  return { bottom, xmin, xmax };
}

// ---------- ER diagrams ----------
// relation between two entities: pts orthogonal polyline from entity A to entity B (read: A verb B).
// cardA / cardB: '1', '0..1', '0..*', '1..*'. Arrowhead at B shows the reading direction of the verb.
export function rel(d, pts, { label, cardA, cardB, seg = -1, at = 0, labelDx = 0, labelDy = 0, cardSide = 1 }) {
  arrow(d, pts);
  const dirOf = (p, q) => [Math.sign(q[0] - p[0]), Math.sign(q[1] - p[1])];
  const put = (p, q, text) => {
    const [dx, dy] = dirOf(p, q);
    const off = 24; const side = 14 * cardSide;
    const x = p[0] + dx * off + (dy !== 0 ? side + 8 : 0), y = p[1] + dy * off + (dx !== 0 ? -side + 5 : 4);
    d.top += d.text(x, y, [text], { size: 13, weight: 700, fill: C.ink, anchor: dy !== 0 ? 'start' : 'middle' });
  };
  put(pts[0], pts[1], cardA);
  put(pts[pts.length - 1], pts[pts.length - 2], cardB);
  // label on the longest segment
  let best = 0, bl = -1;
  for (let i = 0; i < pts.length - 1; i++) { const l = Math.abs(pts[i + 1][0] - pts[i][0]) + Math.abs(pts[i + 1][1] - pts[i][1]); if (l > bl) { bl = l; best = i; } }
  if (seg >= 0) best = seg;
  const [p, q] = [pts[best], pts[best + 1]];
  pill(d, (p[0] + q[0]) / 2 + labelDx, (p[1] + q[1]) / 2 + labelDy, Array.isArray(label) ? label : [label]);
}
export const attrs = (list) => list;

// entity box: kind store (stored on disk), app (embedded in the binary), down (downloaded). attrs = lines under the name.
export function entity(d, kind, x, y, w, name, attrLines = [], h = 0) {
  const hh = h || Math.max(70, nodeH(attrLines.length));
  node(d, kind, x, y, w, hh, name, attrLines);
  return hh;
}
