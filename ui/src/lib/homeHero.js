// UI-09 W4: the pure hero pipeline of Home (docs/03-design/UI-09/tech-design.md section 3 and 5).
// No DOM, no canvas, no Svelte: pixel buffers are RGBA Uint8ClampedArray, as getImageData returns them.
// The component (Hero.svelte) draws the picture into a HERO_W x HERO_H canvas, calls plausible and
// boxBlur here, and keeps the result in one LruCache.
//
// Drift note: `plausible` ports the ideas of crates/play/src/cover.rs (richness: colour count, top-2
// share, neighbour noise). That file should point back here.
import { colorOf } from './systems.js';

/** The hero canvas is small; the compositor stretches it to the window (the second half of the blur). */
export const HERO_W = 160;
export const HERO_H = 90;

// ---- plausibility (R22, DR-7, DR-11) --------------------------------------
// UI-15 calibration C1 (2026-12-08): checked on 172 real pictures (124 saved covers, 48 headless captures of 5 games on
// 3 systems: Neo Geo, arcade, PlayStation), decoded in headless Chrome to 160x90 like the canvas path. Changed on that
// evidence: MIN_COLOURS 16 -> 32 and MIN_MEAN_LUMA 8 -> 11. Kept (not contradicted, no data to move them): the others.
// NOT covered by the data: 8-bit and handheld screens (few colours), box art, JPEG covers, static noise, soft art.
// Evidence and the numbers: docs/08-implementation/reports/engineer/2026-12-08-handoff-UI-15.md.
export const PLAUSIBLE = {
  /** Distinct colours (4 bits per channel) a game screen needs; a black or one-colour boot screen has 1 to 3.
   *  Real: an emulator "missing files" text page has 21, real game screens 89 or more (32 sits between, 11 over the pages). */
  MIN_COLOURS: 32,
  /** If two colours cover more than this share, it is a flat fill or stripes, not a game screen. */
  MAX_TOP2_SHARE: 0.88,
  /** If more than this share of neighbouring pixels differ, it is static. */
  MAX_NOISE: 0.92,
  /** Mean luminance (0-255) under this is a black frame. Real: black boot frames with a text box 6.6-9.4, dark real scenes 13.0 and up. */
  MIN_MEAN_LUMA: 11,
  /** Luminance standard deviation (0-255) under this is a near-uniform picture (also a fade to one colour). */
  MIN_LUMA_SPREAD: 8,
  /** Share of neighbouring pixel pairs whose luminance differs by at least DETAIL_STEP; under it: no detail (a pure fade). */
  MIN_DETAIL_SHARE: 0.03,
  /** Luminance difference that counts as an edge. */
  DETAIL_STEP: 8,
  /** Fewer pixels than this is too small to judge. */
  MIN_PIXELS: 256,
};

const luma = (r, g, b) => 0.299 * r + 0.587 * g + 0.114 * b;

/** Is this picture usable as the hero? `{ ok, reason }`; reason is null when ok. Never throws. */
export function plausible(rgba, w, h) {
  const P = PLAUSIBLE;
  const n = w * h;
  if (!rgba || !(n > 0) || rgba.length !== n * 4) return { ok: false, reason: 'empty' };
  if (n < P.MIN_PIXELS) return { ok: false, reason: 'tiny' };
  const lum = new Float32Array(n);
  const counts = new Map();
  let sum = 0;
  for (let i = 0, p = 0; p < n; p++, i += 4) {
    const l = luma(rgba[i], rgba[i + 1], rgba[i + 2]);
    lum[p] = l;
    sum += l;
    const q = ((rgba[i] >> 4) << 8) | ((rgba[i + 1] >> 4) << 4) | (rgba[i + 2] >> 4);
    counts.set(q, (counts.get(q) ?? 0) + 1);
  }
  const mean = sum / n;
  if (mean < P.MIN_MEAN_LUMA) return { ok: false, reason: 'black' };
  if (counts.size < P.MIN_COLOURS) return { ok: false, reason: 'flat' };
  const top = [...counts.values()].sort((a, b) => b - a);
  if ((top[0] + (top[1] ?? 0)) / n > P.MAX_TOP2_SHARE) return { ok: false, reason: 'flat' };
  let v = 0;
  for (let p = 0; p < n; p++) v += (lum[p] - mean) ** 2;
  if (Math.sqrt(v / n) < P.MIN_LUMA_SPREAD) return { ok: false, reason: 'flat' };
  // neighbours, right and below
  let pairs = 0, edges = 0, differ = 0, hpairs = 0;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const p = y * w + x;
      if (x + 1 < w) {
        pairs++; hpairs++;
        if (Math.abs(lum[p] - lum[p + 1]) >= P.DETAIL_STEP) edges++;
        if (quant(rgba, p) !== quant(rgba, p + 1)) differ++;
      }
      if (y + 1 < h) {
        pairs++;
        if (Math.abs(lum[p] - lum[p + w]) >= P.DETAIL_STEP) edges++;
      }
    }
  }
  if (hpairs > 0 && differ / hpairs > P.MAX_NOISE) return { ok: false, reason: 'noise' };
  if (pairs > 0 && edges / pairs < P.MIN_DETAIL_SHARE) return { ok: false, reason: 'fade' };
  return { ok: true, reason: null };
}

function quant(a, p) {
  const i = p * 4;
  return ((a[i] >> 4) << 8) | ((a[i + 1] >> 4) << 4) | (a[i + 2] >> 4);
}

// ---- box blur (R27) --------------------------------------------------------
/** Blur radius for a picture `w` pixels wide: a fraction of the width, so the look does not depend on size.
 *  3 passes of this radius is close to a CSS blur of about 1.7 % of the width (32 px at 1920). */
export const BLUR_RADIUS_FRACTION = 0.0167;
export const BLUR_PASSES = 3;
export const blurRadius = (w) => Math.max(1, Math.round(w * BLUR_RADIUS_FRACTION));

/** Mirror an index into 0..n-1 (the edge pixel is repeated: a b | b a), also for far outside. */
function fold(i, n) {
  const m = ((i % (2 * n)) + 2 * n) % (2 * n);
  return m < n ? m : 2 * n - 1 - m;
}

/** One sliding-window pass over `n` samples (stride `st`) of `buf` from `off`, window 2r+1, mirrored edges.
 *  The mirrored operator is symmetric and its rows sum to 1, so the mean colour is exactly kept. */
function blurLine(buf, off, st, n, r, tmp) {
  const k = 2 * r + 1;
  let acc = 0;
  for (let j = -r; j <= r; j++) acc += buf[off + fold(j, n) * st];
  for (let i = 0; i < n; i++) {
    tmp[i] = acc / k;
    acc += buf[off + fold(i + r + 1, n) * st] - buf[off + fold(i - r, n) * st];
  }
  for (let i = 0; i < n; i++) buf[off + i * st] = tmp[i];
}

/** Box blur (default 3 passes, each a horizontal then a vertical sliding window) of an RGBA buffer.
 *  Edges are mirrored. Intermediate values stay in floats; only the result is rounded. Returns a new
 *  Uint8ClampedArray; the input is not changed. Radius 0 is a copy. */
export function boxBlur(rgba, w, h, radius, passes = BLUR_PASSES) {
  const out = new Uint8ClampedArray(rgba);
  const r = Math.max(0, Math.floor(radius));
  if (r === 0 || passes <= 0 || w <= 0 || h <= 0) return out;
  const buf = Float32Array.from(rgba);
  const tmp = new Float32Array(Math.max(w, h));
  for (let pass = 0; pass < passes; pass++) {
    for (let c = 0; c < 4; c++) {
      for (let y = 0; y < h; y++) blurLine(buf, y * w * 4 + c, 4, w, r, tmp);
      for (let x = 0; x < w; x++) blurLine(buf, x * 4 + c, w * 4, h, r, tmp);
    }
  }
  for (let i = 0; i < buf.length; i++) out[i] = buf[i];
  return out;
}

// ---- gradients (R24) -------------------------------------------------------
const hex2 = (v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0');
const toHex = ([r, g, b]) => `#${hex2(r)}${hex2(g)}${hex2(b)}`;
function parseColor(c) {
  if (Array.isArray(c)) return c;
  let s = String(c).replace('#', '');
  if (s.length === 3) s = [...s].map((d) => d + d).join('');
  return [0, 2, 4].map((i) => parseInt(s.slice(i, i + 2), 16));
}

/** Two colours from a picture: the mean of its top half and of its bottom half. Deterministic.
 *  null when the buffer is not a picture. */
export function gradientFor(rgba, w, h) {
  if (!rgba || !(w > 0) || !(h > 0) || rgba.length !== w * h * 4) return null;
  const half = Math.max(1, Math.floor(h / 2));
  const mean = (y0, y1) => {
    const s = [0, 0, 0];
    let n = 0;
    for (let y = y0; y < y1; y++) for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4;
      s[0] += rgba[i]; s[1] += rgba[i + 1]; s[2] += rgba[i + 2];
      n++;
    }
    return toHex(s.map((v) => v / n));
  };
  return { top: mean(0, half), bottom: mean(h > 1 ? half : 0, h) };
}

/** The gradient of a system colour: the colour and a light tone of it (45 % colour, 55 % mist #f4f1ff), as the brand scene tint. */
export function systemGradient(color) {
  const a = parseColor(color), mist = [0xf4, 0xf1, 0xff];
  return { top: toHex(a), bottom: toHex(a.map((v, i) => v * 0.45 + mist[i] * 0.55)) };
}

// ---- cache (R27, R58) ------------------------------------------------------
export const HERO_CACHE_ENTRIES = 96;
export const HERO_CACHE_BYTES = 8 * 1024 * 1024;
const ENTRY_OVERHEAD = 256;

/** Bytes an entry holds: its pixel buffer plus a small overhead for the rest. */
function sizeOf(value) {
  const px = value?.pixels?.byteLength ?? value?.byteLength ?? 0;
  return px + ENTRY_OVERHEAD;
}

/** In-memory LRU bounded by entry count and by bytes (the oldest unused goes first). Session only, never persisted. */
export class LruCache {
  #map = new Map();
  #bytes = 0;
  constructor({ maxEntries = HERO_CACHE_ENTRIES, maxBytes = HERO_CACHE_BYTES } = {}) {
    this.maxEntries = maxEntries;
    this.maxBytes = maxBytes;
  }
  get size() { return this.#map.size; }
  get bytes() { return this.#bytes; }
  keys() { return this.#map.keys(); }
  has(key) { return this.#map.has(key); }
  /** Returns the value and marks it as most recently used. */
  get(key) {
    const e = this.#map.get(key);
    if (!e) return undefined;
    this.#map.delete(key);
    this.#map.set(key, e);
    return e.value;
  }
  /** Stores a value (bytes default to its pixels plus overhead). false when it alone is over the byte cap. */
  set(key, value, bytes = sizeOf(value)) {
    this.delete(key);
    if (bytes > this.maxBytes) return false;
    this.#map.set(key, { value, bytes });
    this.#bytes += bytes;
    while (this.#map.size > this.maxEntries || this.#bytes > this.maxBytes) {
      const oldest = this.#map.keys().next().value;
      this.delete(oldest);
    }
    return true;
  }
  delete(key) {
    const e = this.#map.get(key);
    if (!e) return false;
    this.#bytes -= e.bytes;
    return this.#map.delete(key);
  }
  clear() { this.#map.clear(); this.#bytes = 0; }
}

/** Carries the blur parameters, so changing a constant makes every old entry a miss. */
export const HERO_VARIANT = `b1-${HERO_W}x${HERO_H}-r${BLUR_RADIUS_FRACTION}-p${BLUR_PASSES}`;

/** A cheap hash of a data URL: its length and a sampled FNV-1a over about every 997th character. */
export function fingerprint(dataUrl) {
  const s = String(dataUrl ?? '');
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i += 997) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193) >>> 0;
  if (s.length) h = Math.imul(h ^ s.charCodeAt(s.length - 1), 0x01000193) >>> 0;
  return `${s.length.toString(36)}-${h.toString(36)}`;
}

export const cacheKey = (fp, variant = HERO_VARIANT) => `${fp}|${variant}`;

// ---- contrast and the overlay (R25, R60) -----------------------------------
const lin = (v) => { const c = v / 255; return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
const relLum = ([r, g, b]) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);

/** WCAG 2.1 contrast ratio of two colours ('#rrggbb' or [r, g, b]), 1 to 21. */
export function contrastRatio(a, b) {
  const la = relLum(parseColor(a)), lb = relLum(parseColor(b));
  const [hi, lo] = la >= lb ? [la, lb] : [lb, la];
  return (hi + 0.05) / (lo + 0.05);
}

/** The layers over the hero (screen-spec.md section 4, V43, V81). Positions are fractions of the window height. */
export const HERO_OVERLAY = {
  base: [9, 11, 16], // --bg
  // over a picture
  picture: {
    dim: 0.32,
    top: { alpha: 0.64, solidTo: 0.46, zeroAt: 0.62 },
    bottom: { alpha: 0.90, solidTo: 0.26, zeroAt: 0.52 },
    // compact windows (height 700 or less, screen-spec 15.5, V43b): the title block sits lower in the window, so the
    // bottom scrim reaches further up; the other numbers are unchanged
    bottomCompact: { alpha: 0.90, solidTo: 0.26, zeroAt: 0.66 },
  },
  // over the brand scene (dark by itself: no dim, lighter scrims)
  scene: {
    dim: 0,
    top: { alpha: 0.28, solidTo: 0.46, zeroAt: 0.62 },
    bottom: { alpha: 0.50, solidTo: 0.26, zeroAt: 0.52 },
    // compact windows (screen-spec 15.8, V81): the same reach as the picture's, with the scene's own alpha
    bottomCompact: { alpha: 0.50, solidTo: 0.26, zeroAt: 0.66 },
  },
  // faint brand glow behind real artwork, at the bottom corners (V86)
  glow: [
    { color: [255, 79, 139], alpha: 0.14, x: 0.06, y: 1.04 },
    { color: [255, 185, 59], alpha: 0.09, x: 0.98, y: 1.04 },
  ],
};

/** Alpha of a scrim at height `y` (0 top, 1 bottom): solid to `solidTo` from its edge, linear to 0 at `zeroAt`. */
export function scrimAlpha(profile, y, side) {
  const d = side === 'top' ? y : 1 - y;
  if (d <= profile.solidTo) return profile.alpha;
  if (d >= profile.zeroAt) return 0;
  return (profile.alpha * (profile.zeroAt - d)) / (profile.zeroAt - profile.solidTo);
}

const over = (under, top, a) => under.map((v, i) => v * (1 - a) + top[i] * a);

/** The colour a picture pixel `rgb` has at height `y` once the dim and both scrims are on it
 *  (no blur: the worst case for contrast is a flat picture, which blur does not change). `kind` is 'picture' or 'scene'; `compact` is a window of 700 px height or less (V43b). */
export function overlayAt(rgb, y, kind = 'picture', overlay = HERO_OVERLAY, compact = false) {
  const p = overlay[kind];
  let c = over(parseColor(rgb), overlay.base, p.dim);
  c = over(c, overlay.base, scrimAlpha(p.top, y, 'top'));
  return over(c, overlay.base, scrimAlpha(compact ? (p.bottomCompact ?? p.bottom) : p.bottom, y, 'bottom'));
}
export const heroTone = overlayAt;

// ---- hero source (R22, R24, R30, Q4 = B) -----------------------------------
const hasText = (s) => typeof s === 'string' && s.length > 0;

/** The slot whose picture may be the hero: the newest `saved_at` (ties: the lowest slot number), only if it has a picture. */
function newestSlot(slots) {
  let best = null;
  for (const s of slots ?? []) {
    if (!Number.isFinite(s?.saved_at)) continue;
    if (!best || s.saved_at > best.saved_at || (s.saved_at === best.saved_at && s.slot < best.slot)) best = s;
  }
  return best && best.has_thumb ? best : null;
}

/**
 * The ordered list of hero sources for a game (R30: one list; a per-game user image would be one more
 * element at the front, `ctx.override`). Order: override, cover, newest slot thumbnail, logo.
 *   ctx = { cover: dataUrl|null, slots: [{slot, saved_at, has_thumb}], thumb: (slot) => dataUrl|undefined, override?: dataUrl }
 * Each item: { kind: 'override'|'cover'|'thumb'|'logo', key, src, loaded, slot?, saved_at?, color? }.
 * The logo (brand scene tinted by the system colour) is last, always usable, and its key is constant per system,
 * so it never enters the blur cache.
 */
export function heroCandidates(game, ctx = {}) {
  const list = [];
  if (!game) return [{ kind: 'logo', key: 'logo|none', src: null, loaded: true, color: colorOf(undefined) }];
  if (hasText(ctx.override)) list.push({ kind: 'override', key: fingerprint(ctx.override), src: ctx.override, loaded: true });
  if (hasText(ctx.cover)) list.push({ kind: 'cover', key: fingerprint(ctx.cover), src: ctx.cover, loaded: true });
  const slot = newestSlot(ctx.slots);
  if (slot) {
    const src = ctx.thumb?.(slot.slot);
    list.push({
      kind: 'thumb', key: `${game.path}|slot${slot.slot}|${slot.saved_at}`, slot: slot.slot, saved_at: slot.saved_at,
      src: hasText(src) ? src : null, loaded: hasText(src),
    });
  }
  const system = game.system;
  list.push({ kind: 'logo', key: `logo|${system ?? 'none'}`, src: null, loaded: true, color: colorOf(system) });
  return list;
}

/**
 * The source to show now: the first candidate that is not known to be implausible.
 *   ctx.plausible(candidate) -> true | false | undefined (not checked yet)
 * `checked` is true when the choice is verified (always for the logo). When it is false the caller decodes the
 * picture, runs `plausible` on its pixels, remembers the answer and calls this again: an implausible picture
 * falls to the next candidate. Pure: the same inputs give the same result.
 */
export function heroSource(game, ctx = {}) {
  for (const c of heroCandidates(game, ctx)) {
    if (c.kind === 'logo') return { ...c, checked: true };
    const verdict = c.loaded ? ctx.plausible?.(c) : undefined;
    if (verdict === false) continue;
    return { ...c, checked: verdict === true };
  }
  /* unreachable: the logo is always last */
  return null;
}
