// Tiny SVG kit for vuretro diagrams. Style rules: docs/03-design/DIAGRAM-STYLE.md. No dependencies.
export const C = {
  ink: '#150F26', muted: '#4A4560', bg: '#FFFFFF', line: '#4A4560',
  person: { fill: '#FFE3EE', stroke: '#C42760', text: '#150F26' },
  app: { fill: '#2A2150', stroke: '#150F26', text: '#FFFFFF', sub: '#E3DDFB' },
  ext: { fill: '#FFFFFF', stroke: '#4A4560', text: '#150F26', sub: '#4A4560' },
  store: { fill: '#FFF0CC', stroke: '#9A6200', text: '#150F26', sub: '#4A3A10' },
  down: { fill: '#DDF3EE', stroke: '#14705F', text: '#150F26', sub: '#14453B' },
  bound: { fill: '#F6F4FC', stroke: '#8D86A8', text: '#4A4560' },
  // flowchart kinds (added 2026-12-15): step = a plain step, chg = changed code, ref = lives in another picture,
  // dec = a decision (hexagon), mile = a milestone or terminal (pill)
  step: { fill: '#FFFFFF', stroke: '#2A2150', text: '#150F26', sub: '#4A4560' },
  chg: { fill: '#E3DDFB', stroke: '#2A2150', text: '#150F26', sub: '#2A2150' },
  ref: { fill: '#F6F4FC', stroke: '#8D86A8', text: '#4A4560', sub: '#4A4560' },
  dec: { fill: '#FFFFFF', stroke: '#150F26', text: '#150F26', sub: '#4A4560' },
  mile: { fill: '#E3DDFB', stroke: '#2A2150', text: '#150F26', sub: '#2A2150' },
  // planned or designed-not-built: white, dark, dotted outline (the official "planned" convention, DIAGRAM-STYLE section 2)
  plan: { fill: '#FFFFFF', stroke: '#150F26', text: '#150F26', sub: '#4A4560' },
};
const FONT = "-apple-system, 'Segoe UI', Helvetica, Arial, sans-serif";
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
export class Diagram {
  constructor(w, h, title, desc) { this.w = w; this.h = h; this.title = title; this.desc = desc; this.defs = ''; this.body = ''; this.top = ''; this.maxX = 0; this.maxY = 0; this.headW = 0; }
  bound(x, y, w, h) { this.maxX = Math.max(this.maxX, x + w); this.maxY = Math.max(this.maxY, y + h); }
  text(x, y, lines, { size = 16, weight = 400, fill = C.ink, anchor = 'middle', lh = 1.3 } = {}) {
    return lines.map((l, i) => `<text x="${x}" y="${y + i * size * lh}" font-size="${size}" font-weight="${weight}" fill="${fill}" text-anchor="${anchor}">${esc(l)}</text>`).join('');
  }
  group(x, y, w, h, label) {
    this.bound(x, y, w, h);
    this.body += `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="12" fill="${C.bound.fill}" stroke="${C.bound.stroke}" stroke-width="1.5" stroke-dasharray="6 4"/>`;
    this.body += this.text(x + 16, y + 26, [label], { size: 15, weight: 600, fill: C.bound.text, anchor: 'start' });
  }
  // kind: person | app | ext | store | down. title = bold line, sub = lines
  node(kind, x, y, w, h, title, sub = []) {
    const k = C[kind]; const cx = x + w / 2;
    const tl = Array.isArray(title) ? title : [title];
    this.bound(x, y, w, h);
    const need = Math.max(...tl.map((l) => l.length * 10), ...sub.map((l) => l.length * 6.3)) + (kind === 'dec' ? 90 : 24);
    const needH = tl.length * 23.4 + sub.length * 18.2 + 24;
    if (need > w || needH > h) console.warn(`WARN node "${tl[0]}" may overflow: needs ~${Math.ceil(need)}x${Math.ceil(needH)}, has ${w}x${h}`);
    const th = tl.length * 18 * 1.3, sh = 14 * 1.3;
    const total = th + sub.length * sh; let ty = y + (h - total) / 2 + 15;
    let shape;
    if (kind === 'store') {
      const e = 9;
      shape = `<path d="M${x} ${y + e}V${y + h - e}a${w / 2} ${e} 0 0 0 ${w} 0V${y + e}a${w / 2} ${e} 0 0 0 -${w} 0z" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"/><path d="M${x} ${y + e}a${w / 2} ${e} 0 0 0 ${w} 0" fill="none" stroke="${k.stroke}" stroke-width="2"/>`;
      ty += 6;
    } else if (kind === 'person') {
      shape = `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${h / 2}" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"/>`;
    } else if (kind === 'ext') {
      shape = `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="10" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2" stroke-dasharray="7 4"/>`;
    } else if (kind === 'down') {
      shape = `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="10" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"/><path d="M${x + 10} ${y}h-0a10 10 0 0 0 -10 10v${h - 20}a10 10 0 0 0 10 10h0z" fill="${k.stroke}" opacity="0"/><rect x="${x}" y="${y + 10}" width="8" height="${h - 20}" fill="${k.stroke}"/>`;
    } else if (kind === 'dec') {
      const i = 25;
      shape = `<path d="M${x + i} ${y}H${x + w - i}L${x + w} ${y + h / 2}L${x + w - i} ${y + h}H${x + i}L${x} ${y + h / 2}z" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2" stroke-linejoin="round"/>`;
    } else if (kind === 'plan') {
      shape = `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="10" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2" stroke-dasharray="2 4" stroke-linecap="round"/>`;
    } else if (kind === 'mile') {
      shape = `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${h / 2}" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"/>`;
    } else {
      shape = `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="10" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"/>`;
    }
    this.body += shape + this.text(cx, ty, tl, { size: 18, weight: 700, fill: k.text }) + this.text(cx, ty + th, sub, { size: 14, fill: k.sub || k.text });
    return { x, y, w, h };
  }
  // pts: [[x,y],...] orthogonal polyline; arrow ends: 'end' | 'both'; dashed for async/network
  arrow(pts, { both = false, dashed = false } = {}) {
    const d = pts.map((p, i) => (i ? 'L' : 'M') + p.join(' ')).join('');
    this.body += `<path d="${d}" fill="none" stroke="${C.line}" stroke-width="2" stroke-linejoin="round"${dashed ? ' stroke-dasharray="6 4"' : ''} marker-end="url(#a)"${both ? ' marker-start="url(#s)"' : ''}/>`;
  }
  // label pill sits on top of lines so it stays readable
  label(cx, cy, lines) {
    const w = Math.max(...lines.map((l) => l.length)) * 7.4 + 14, h = lines.length * 17 + 8;
    this.top += `<rect x="${cx - w / 2}" y="${cy - h / 2}" width="${w}" height="${h}" rx="6" fill="#FFFFFF" stroke="#D9D5E8"/>` + this.text(cx, cy - h / 2 + 18, lines, { size: 13, fill: C.ink, lh: 1.3 });
  }
  legend(x, y, items) {
    let cx = x; this.top += this.text(x, y + 4, ['Legend'], { size: 13, weight: 700, fill: C.muted, anchor: 'start' });
    cx += 62;
    for (const [kind, name] of items) {
      if (kind === 'solid' || kind === 'dashed') { // line samples
        this.top += `<path d="M${cx} ${y - 1}H${cx + 26}" stroke="${C.line}" stroke-width="2"${kind === 'dashed' ? ' stroke-dasharray="6 4"' : ''} marker-end="url(#a)"/>`;
      } else if (kind === 'plan') {
        this.top += `<rect x="${cx}" y="${y - 10}" width="26" height="18" rx="4" fill="#FFFFFF" stroke="${C.plan.stroke}" stroke-width="2" stroke-dasharray="2 4" stroke-linecap="round"/>`;
      } else if (kind === 'dec') {
        const k = C[kind];
        this.top += `<path d="M${cx + 6} ${y - 10}H${cx + 20}L${cx + 26} ${y - 1}L${cx + 20} ${y + 8}H${cx + 6}L${cx} ${y - 1}z" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2" stroke-linejoin="round"/>`;
      } else {
        const k = C[kind];
        const dash = kind === 'ext' ? ' stroke-dasharray="4 3"' : '';
        this.top += `<rect x="${cx}" y="${y - 10}" width="26" height="18" rx="${kind === 'person' || kind === 'mile' ? 9 : 4}" fill="${k.fill}" stroke="${k.stroke}" stroke-width="2"${dash}/>` + (kind === 'down' ? `<rect x="${cx}" y="${y - 7}" width="5" height="12" fill="${k.stroke}"/>` : '');
      }
      this.top += this.text(cx + 34, y + 4, [name], { size: 13, fill: C.ink, anchor: 'start' });
      cx += 34 + name.length * 7 + 24;
    }
    this.legendEnd = cx;
  }
  // ---- flowchart helpers (added 2026-12-15) ----
  heading(text) { this.headW = text.length * 15; this.top += this.text(40, 44, [text], { size: 26, weight: 700, anchor: 'start' }); }
  // side: 'l' | 'r' | 't' | 'b', optionally 'r:0.25' = a quarter of the way along that side
  port(n, side) {
    if (side.includes('@')) { // absolute offset in px from the top or left end of the side
      const [sd2, off] = side.split('@'); const o = Number(off);
      if (sd2 === 'l') return [n.x, n.y + o]; if (sd2 === 'r') return [n.x + n.w, n.y + o];
      return sd2 === 't' ? [n.x + o, n.y] : [n.x + o, n.y + n.h];
    }
    const [sd, f] = side.split(':'); const fr = f === undefined ? 0.5 : Number(f);
    const r5 = (v) => Math.round(v / 5) * 5;
    if (sd === 'l') return [n.x, f === undefined ? n.y + n.h / 2 : r5(n.y + n.h * fr)];
    if (sd === 'r') return [n.x + n.w, f === undefined ? n.y + n.h / 2 : r5(n.y + n.h * fr)];
    if (sd === 't') return [f === undefined ? n.x + n.w / 2 : r5(n.x + n.w * fr), n.y];
    return [f === undefined ? n.x + n.w / 2 : r5(n.x + n.w * fr), n.y + n.h];
  }
  // a, b: rects returned by node(). Orthogonal route; opts: from, to (sides), via (extra points), label (lines), at (0..1 along the longest segment), dashed, both
  connect(a, b, o = {}) {
    let from = o.from, to = o.to;
    if (!from) {
      if (b.x >= a.x + a.w) { from = 'r'; to = to || 'l'; } else if (b.x + b.w <= a.x) { from = 'l'; to = to || 'r'; } else if (b.y >= a.y + a.h) { from = 'b'; to = to || 't'; } else { from = 't'; to = to || 'b'; }
    }
    if (!to) to = { l: 'r', r: 'l', t: 'b', b: 't' }[from[0]];
    const p = this.port(a, from), q = this.port(b, to); let pts;
    if (o.via) pts = [p, ...o.via, q];
    else if (p[0] === q[0] || p[1] === q[1]) pts = [p, q];
    else if (from[0] === 'r' && to[0] === 'l' || from[0] === 'l' && to[0] === 'r') { const mx = o.mid ?? Math.round((p[0] + q[0]) / 10) * 5; pts = [p, [mx, p[1]], [mx, q[1]], q]; }
    else if (from[0] === 'b' && to[0] === 't' || from[0] === 't' && to[0] === 'b') { const my = o.mid ?? Math.round((p[1] + q[1]) / 10) * 5; pts = [p, [p[0], my], [q[0], my], q]; }
    else if (from[0] === 'r' || from[0] === 'l') pts = [p, [q[0], p[1]], q];
    else pts = [p, [p[0], q[1]], q];
    this.arrow(pts, o);
    if (o.label) {
      let best = 0, bi = 0;
      for (let i = 0; i < pts.length - 1; i++) { const l = Math.abs(pts[i + 1][0] - pts[i][0]) + Math.abs(pts[i + 1][1] - pts[i][1]); if (l > best) { best = l; bi = i; } }
      const f = o.at ?? 0.5, [s, e] = [pts[bi], pts[bi + 1]];
      let lx = Math.round(s[0] + (e[0] - s[0]) * f);
      // beside: on a vertical segment the pill sits to the right of the line, so no arrowhead is hidden (D12)
      if (o.beside && s[0] === e[0]) lx += Math.ceil((Math.max(...o.label.map((l) => l.length)) * 7.4 + 14) / 2) + 10;
      this.label(lx, Math.round(s[1] + (e[1] - s[1]) * f), o.label);
    }
    return pts;
  }
  // set the picture size from what was drawn and put the legend in the bottom left; call last
  finish(items) {
    const ly = this.maxY + 55;
    this.legend(40, ly, items);
    this.w = Math.max(this.maxX + 40, this.legendEnd + 20, this.headW + 80);
    this.h = ly + 48;
  }
  svg() {
    this.w = Math.ceil(this.w / 5) * 5; this.h = Math.ceil(this.h / 5) * 5; // D6: canvas on the grid of 5
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${this.w} ${this.h}" width="${this.w}" height="${this.h}" font-family="${FONT}" role="img" aria-labelledby="t d">
<title id="t">${esc(this.title)}</title><desc id="d">${esc(this.desc)}</desc>
<defs><marker id="a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto"><path d="M0 0L10 5L0 10z" fill="${C.line}"/></marker><marker id="s" viewBox="0 0 10 10" refX="1" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="${C.line}"/></marker></defs>
<rect width="${this.w}" height="${this.h}" fill="${C.bg}"/>
${this.body}${this.top}
</svg>
`;
  }
}
