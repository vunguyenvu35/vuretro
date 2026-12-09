// UI-09 W4: the pure hero pipeline (docs/03-design/UI-09/tech-design.md section 3 and 5).
// Pixel fixtures are synthetic RGBA arrays; no DOM, no canvas.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  HERO_W, HERO_H, HERO_CACHE_ENTRIES, HERO_CACHE_BYTES, HERO_VARIANT, HERO_OVERLAY, PLAUSIBLE,
  plausible, boxBlur, blurRadius, gradientFor, systemGradient, LruCache, fingerprint, cacheKey,
  contrastRatio, overlayAt, heroTone, scrimAlpha, heroCandidates, heroSource,
} from './homeHero.js';
import { colorOf } from './systems.js';

// ---- fixtures -------------------------------------------------------------
const W = HERO_W, H = HERO_H;
const make = (fn, w = W, h = H) => {
  const a = new Uint8ClampedArray(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const [r, g, b] = fn(x, y);
    const i = (y * w + x) * 4;
    a[i] = r; a[i + 1] = g; a[i + 2] = b; a[i + 3] = 255;
  }
  return a;
};
const hash = (n) => { let v = (n * 2654435761) >>> 0; v ^= v >>> 13; v = Math.imul(v, 0x5bd1e995) >>> 0; return v ^ (v >>> 15); };
const black = () => make(() => [0, 0, 0]);
const flat = (c = [90, 120, 200]) => make(() => c);
// something like a game screen: blocks of many colours with a few big areas
const scene = () => make((x, y) => {
  const b = hash((x >> 3) + (y >> 3) * 31);
  return [(b & 255), (b >> 8) & 255, (b >> 16) & 255];
});
const noise = () => make((x, y) => { const v = hash(x + y * 1000); return [v & 255, (v >> 8) & 255, (v >> 16) & 255]; });
// a smooth fade from dark to light across the width
const fade = () => make((x) => { const v = Math.round((x / (W - 1)) * 255); return [v, v, v]; });
// a real scene darkened to 10 %: a fade-out frame
const fadedScene = () => { const s = scene(); const o = new Uint8ClampedArray(s); for (let i = 0; i < o.length; i += 4) { o[i] *= 0.08; o[i + 1] *= 0.08; o[i + 2] *= 0.08; } return o; };
// the documented bad boot screen: two-colour stripes with a patch of garbage tiles
const stripesWithGarbage = () => make((x, y) => {
  if (x < 24 && y < 16) { const v = hash(x + y * 100); return [v & 255, (v >> 8) & 255, (v >> 16) & 255]; }
  return y % 8 < 4 ? [200, 30, 30] : [30, 30, 200];
});
const mean = (a) => { let s = 0, n = 0; for (let i = 0; i < a.length; i += 4) { s += a[i] + a[i + 1] + a[i + 2]; n += 3; } return s / n; };

// ---- plausible ------------------------------------------------------------
test('plausible: a game-like scene is accepted', () => {
  assert.deepEqual(plausible(scene(), W, H), { ok: true, reason: null });
});

test('plausible: black, flat, fade, faded scene, garbage stripes and noise are each rejected with a reason', () => {
  assert.equal(plausible(black(), W, H).reason, 'black');
  assert.equal(plausible(flat(), W, H).reason, 'flat');
  assert.equal(plausible(flat([255, 255, 255]), W, H).ok, false);
  assert.equal(plausible(fade(), W, H).ok, false, 'a pure fade has no detail');
  assert.equal(plausible(fadedScene(), W, H).ok, false, 'a scene faded to near black');
  assert.equal(plausible(stripesWithGarbage(), W, H).ok, false, 'two-colour stripes with a patch of garbage (cover.rs case)');
  assert.equal(plausible(noise(), W, H).reason, 'noise');
});

test('plausible: bad input (empty, wrong length, tiny) is not ok and never throws', () => {
  assert.equal(plausible(new Uint8ClampedArray(0), 0, 0).ok, false);
  assert.equal(plausible(new Uint8ClampedArray(10), W, H).ok, false);
  assert.equal(plausible(make(() => [1, 2, 3], 4, 4), 4, 4).ok, false);
  assert.equal(plausible(null, W, H).ok, false);
});

test('plausible: thresholds are named constants and the check is deterministic and fast', () => {
  for (const k of ['MIN_COLOURS', 'MAX_TOP2_SHARE', 'MAX_NOISE', 'MIN_MEAN_LUMA', 'MIN_LUMA_SPREAD', 'MIN_DETAIL_SHARE']) assert.equal(typeof PLAUSIBLE[k], 'number', k);
  assert.equal(PLAUSIBLE.MIN_COLOURS, 32); // was 16 before UI-15 (C1): the pin follows the calibrated number
  assert.equal(PLAUSIBLE.MAX_TOP2_SHARE, 0.88);
  assert.equal(PLAUSIBLE.MAX_NOISE, 0.92);
  const px = scene();
  assert.deepEqual(plausible(px, W, H), plausible(px, W, H));
  const t = performance.now();
  for (let i = 0; i < 20; i++) plausible(px, W, H);
  assert.ok((performance.now() - t) / 20 < 5, 'well under a frame');
});

// ---- UI-15 calibration C1 (DEF-W4-02): synthetic fixtures that reproduce the STATISTICS (never the pixels) of the
// real pictures seen when the thresholds were checked on a real library (docs/08-implementation/reports/engineer/2026-12-08-handoff-UI-15.md).
// An emulator "missing files" text page: a light page, a blue strip at the top and short grey lines of text.
// Real ones: about 21 distinct colours (4 bits per channel), mean luma 216-227, spread 40-44, top colour 60-86 %.
const hash2 = (n) => hash(hash(n) + 12345) >>> 0;
const textPage = () => make((x, y) => {
  if (y < 2) return [x < 32 ? 0 : x < 64 ? 20 : x < 96 ? 40 : 60, 20, x < 32 ? 220 : x < 64 ? 200 : x < 96 ? 180 : 160];
  const line = y >= 8 && y < 84 && (y % 5) < 2 && x >= 8 && x < 152;
  if (!line || hash2(x + y * 977) % 100 < 45) return [242, 242, 242];
  const v = 16 * (hash2(x * 7 + y) % 15);
  return [v, v, v];
});
// A boot warning: black screen with a small bordered text box. Real ones: mean luma 6.6-9.4 (one at 9.4), 12-46 colours,
// top two colours 82-94 %.
const bootWarning = () => make((x, y) => {
  if (x < 6 || x >= 110 || y < 24 || y >= 76) return [0, 0, 0];
  if (x === 6 || x === 109 || y === 24 || y === 75) return [128, 128, 128];
  const h = hash2(x * 13 + y * 101);
  if (h % 100 < 15) return [0, 0, 0];
  return [10 + 10 * ((h >> 8) % 7), 10 + 10 * ((h >> 12) % 7), 10 + 10 * ((h >> 16) % 7)];
});
// A dark but real scene (an intro card with a little art on black). Real ones: mean luma 13-14 and up, 90-1200 colours,
// the top colour 55-80 %.
const darkScene = () => make((x, y) => {
  if (hash((x >> 4) + (y >> 4) * 17) % 100 < 70) return [0, 0, 0];
  const b = hash(x + y * 1000);
  return [(b & 255) * 0.7, ((b >> 8) & 255) * 0.7, ((b >> 16) & 255) * 0.7];
});
// soft painted art (the Tester's DEF-W4-02 case A): a smooth gradient with real structure
const softCover = () => make((x, y) => { const a = 128 + 25 * Math.sin(x / 17) + 20 * Math.cos(y / 11); return [a, 0.9 * a, 0.8 * a + 10]; });

test('plausible (C1): an emulator text page on a light background is rejected (it has about 21 colours, a game has 90 or more)', () => {
  const px = textPage();
  assert.equal(plausible(px, W, H).ok, false);
  assert.equal(plausible(px, W, H).reason, 'flat');
});

test('plausible (C1): a black boot warning with a text box (mean luma about 9) is rejected as black', () => {
  const px = bootWarning();
  const m = mean(px);
  assert.ok(m > 7 && m < 10.5, `fixture mean ${m}`);
  assert.equal(plausible(px, W, H).reason, 'black');
});

test('plausible (C1): a dark scene with real art (mean luma 13 or more, many colours) is still accepted', () => {
  const px = darkScene();
  const m = mean(px);
  assert.ok(m > 13 && m < 30, `fixture mean ${m}`);
  assert.deepEqual(plausible(px, W, H), { ok: true, reason: null });
});

test('plausible (C1): the calibrated numbers are pinned (colours 32, mean luma 11); the others were checked and kept', () => {
  assert.equal(PLAUSIBLE.MIN_COLOURS, 32);
  assert.equal(PLAUSIBLE.MIN_MEAN_LUMA, 11);
  assert.equal(PLAUSIBLE.MAX_TOP2_SHARE, 0.88);
  assert.equal(PLAUSIBLE.MIN_LUMA_SPREAD, 8);
  assert.equal(PLAUSIBLE.MIN_DETAIL_SHARE, 0.03);
  assert.equal(PLAUSIBLE.DETAIL_STEP, 8);
});

test('plausible (C1): soft painted art is still rejected, as fade or as flat (DEF-W4-02 stays a documented rejection: no real soft art was available)', () => {
  assert.equal(plausible(softCover(), W, H).ok, false);
});

// ---- boxBlur --------------------------------------------------------------
test('boxBlur: a constant image stays constant (edges included) and the input is not modified', () => {
  const src = flat([10, 200, 77]);
  const copy = new Uint8ClampedArray(src);
  const out = boxBlur(src, W, H, 5, 3);
  assert.deepEqual(out, copy);
  assert.deepEqual(src, copy);
  assert.notEqual(out, src);
  assert.equal(out.length, src.length);
});

test('boxBlur: the mean colour is kept within 1, also for a radius larger than the image', () => {
  const src = scene();
  for (const r of [1, 3, 8, 200]) assert.ok(Math.abs(mean(boxBlur(src, W, H, r, 3)) - mean(src)) <= 1, `r=${r}`);
});

test('boxBlur: deterministic, radius 0 is the identity, and a stripe pattern becomes smooth', () => {
  const src = scene();
  assert.deepEqual(boxBlur(src, W, H, 4), boxBlur(src, W, H, 4));
  assert.deepEqual(boxBlur(src, W, H, 0), src);
  const stripes = make((x) => (x % 2 ? [255, 255, 255] : [0, 0, 0]));
  const out = boxBlur(stripes, W, H, blurRadius(W), 3);
  let maxStep = 0;
  for (let x = 1; x < W; x++) maxStep = Math.max(maxStep, Math.abs(out[x * 4] - out[(x - 1) * 4]));
  assert.ok(maxStep <= 8, 'neighbouring pixels differ by little: ' + maxStep);
});

test('boxBlur: edges are mirrored (no dark or light border): a bright left column stays bright', () => {
  const src = make((x) => (x < 8 ? [250, 250, 250] : [250, 250, 250]));
  const out = boxBlur(src, W, H, 6, 3);
  assert.equal(out[0], 250);
  assert.equal(out[(W * H - 1) * 4], 250);
  const half = make((x) => (x < W / 2 ? [255, 255, 255] : [0, 0, 0]));
  const o2 = boxBlur(half, W, H, 6, 3);
  assert.ok(o2[0] >= 250, 'left edge keeps its colour: ' + o2[0]);
  assert.ok(o2[(W - 1) * 4] <= 5, 'right edge keeps its colour: ' + o2[(W - 1) * 4]);
});

test('blurRadius scales with the width (resolution independent) and is at least 1', () => {
  assert.equal(blurRadius(160), 3);
  assert.ok(blurRadius(320) >= 2 * blurRadius(160) - 1);
  assert.equal(blurRadius(10), 1);
});

// ---- gradientFor / systemGradient ----------------------------------------
test('gradientFor: top and bottom colours are the means of the two halves, deterministic', () => {
  const src = make((x, y) => (y < H / 2 ? [200, 0, 0] : [0, 0, 100]));
  assert.deepEqual(gradientFor(src, W, H), { top: '#c80000', bottom: '#000064' });
  assert.deepEqual(gradientFor(src, W, H), gradientFor(src, W, H));
  assert.equal(gradientFor(new Uint8ClampedArray(0), 0, 0), null);
});

test('systemGradient and colorOf: the system colour, a light tone of it, and Windows is #6ea8fe', () => {
  assert.equal(colorOf('windows'), '#6ea8fe');
  assert.equal(colorOf('snes'), '#b79cff');
  assert.equal(colorOf('nothing-known'), '#8b93a7');
  const g = systemGradient('#6ea8fe');
  assert.equal(g.top, '#6ea8fe');
  assert.match(g.bottom, /^#[0-9a-f]{6}$/);
  assert.notEqual(g.bottom, g.top);
  assert.deepEqual(systemGradient('#6ea8fe'), g);
  // 45 % colour + 55 % mist #f4f1ff
  assert.equal(systemGradient('#000000').bottom, '#86858c');
});

// ---- LruCache -------------------------------------------------------------
const entry = (n) => ({ pixels: new Uint8ClampedArray(n) });

test('LruCache: defaults are 96 entries and 8 MB (session only, in memory)', () => {
  assert.equal(HERO_CACHE_ENTRIES, 96);
  assert.equal(HERO_CACHE_BYTES, 8 * 1024 * 1024);
  const c = new LruCache();
  assert.equal(c.maxEntries, 96);
  assert.equal(c.maxBytes, 8 * 1024 * 1024);
});

test('LruCache: the entry cap drops the oldest first; get refreshes', () => {
  const c = new LruCache({ maxEntries: 3, maxBytes: 1e9 });
  c.set('a', entry(10)); c.set('b', entry(10)); c.set('c', entry(10));
  assert.ok(c.get('a'));
  c.set('d', entry(10)); // b is the oldest unused
  assert.deepEqual([...c.keys()], ['c', 'a', 'd']);
  assert.equal(c.get('b'), undefined);
  assert.equal(c.size, 3);
});

test('LruCache: the byte cap drops the oldest first until it fits; bytes are tracked', () => {
  const c = new LruCache({ maxEntries: 96, maxBytes: 1000 });
  c.set('a', entry(300), 300); c.set('b', entry(300), 300); c.set('c', entry(300), 300);
  assert.equal(c.bytes, 900);
  c.get('a');
  c.set('d', entry(300), 300);
  assert.deepEqual([...c.keys()], ['c', 'a', 'd']);
  assert.equal(c.bytes, 900);
  c.set('big', entry(700), 700);
  assert.deepEqual([...c.keys()], ['d', 'big']);
  assert.equal(c.bytes, 1000);
});

test('LruCache: replacing a key updates bytes and recency; an entry over the byte cap is not stored', () => {
  const c = new LruCache({ maxEntries: 5, maxBytes: 1000 });
  c.set('a', entry(100), 100); c.set('b', entry(100), 100);
  c.set('a', entry(400), 400);
  assert.equal(c.bytes, 500);
  assert.deepEqual([...c.keys()], ['b', 'a']);
  assert.equal(c.set('huge', entry(2000), 2000), false);
  assert.equal(c.has('huge'), false);
  assert.equal(c.bytes, 500);
  c.delete('a'); assert.equal(c.bytes, 100);
  c.clear(); assert.equal(c.size, 0); assert.equal(c.bytes, 0);
});

test('LruCache: the default byte size of a hero entry is its pixels plus a small overhead; 96 hero entries fit in 8 MB', () => {
  const c = new LruCache();
  const px = W * H * 4;
  for (let i = 0; i < 200; i++) c.set('k' + i, { ...entry(px), top: '#000000', bottom: '#ffffff' });
  assert.equal(c.size, 96);
  assert.ok(c.bytes >= 96 * px && c.bytes <= HERO_CACHE_BYTES);
  assert.equal(c.has('k0'), false);
  assert.equal(c.has('k199'), true);
});

test('fingerprint and cacheKey: same picture same key, a changed picture a new key, key is fingerprint|variant', () => {
  const a = 'data:image/png;base64,' + 'A'.repeat(5000);
  const b = 'data:image/png;base64,' + 'A'.repeat(2500) + 'B' + 'A'.repeat(2499);
  assert.equal(fingerprint(a), fingerprint('' + a));
  assert.notEqual(fingerprint(a), fingerprint(a + 'A'));
  assert.notEqual(fingerprint(a), fingerprint(b.slice(0, 3000) + 'C'.repeat(2000)));
  assert.equal(cacheKey('fp', 'v1'), 'fp|v1');
  assert.ok(HERO_VARIANT.length > 0);
});

// ---- contrast and HERO_OVERLAY -------------------------------------------
test('contrastRatio: the WCAG formula', () => {
  assert.equal(contrastRatio('#000000', '#ffffff'), 21);
  assert.equal(contrastRatio([255, 255, 255], [255, 255, 255]), 1);
  assert.ok(Math.abs(contrastRatio('#777777', '#ffffff') - 4.48) < 0.02);
  assert.equal(contrastRatio('#123456', '#abcdef'), contrastRatio('#abcdef', '#123456'));
});

test('scrimAlpha: solid up to solidTo, linear to zero at zeroAt', () => {
  const t = HERO_OVERLAY.picture.top;
  assert.equal(scrimAlpha(t, 0, 'top'), 0.64);
  assert.equal(scrimAlpha(t, 0.46, 'top'), 0.64);
  assert.ok(Math.abs(scrimAlpha(t, 0.54, 'top') - 0.32) < 1e-9);
  assert.equal(scrimAlpha(t, 0.62, 'top'), 0);
  assert.equal(scrimAlpha(t, 1, 'top'), 0);
  const b = HERO_OVERLAY.picture.bottom;
  assert.equal(scrimAlpha(b, 1, 'bottom'), 0.90);
  assert.equal(scrimAlpha(b, 0.74, 'bottom'), 0.90);
  assert.equal(scrimAlpha(b, 0.48, 'bottom'), 0);
  assert.equal(scrimAlpha(b, 0, 'bottom'), 0);
});

test('HERO_OVERLAY holds the screen-spec numbers', () => {
  const p = HERO_OVERLAY.picture;
  assert.equal(p.dim, 0.32);
  assert.deepEqual(p.top, { alpha: 0.64, solidTo: 0.46, zeroAt: 0.62 });
  assert.deepEqual(p.bottom, { alpha: 0.90, solidTo: 0.26, zeroAt: 0.52 });
  const s = HERO_OVERLAY.scene;
  assert.equal(s.dim, 0);
  assert.deepEqual(s.top, { alpha: 0.28, solidTo: 0.46, zeroAt: 0.62 });
  assert.deepEqual(s.bottom, { alpha: 0.50, solidTo: 0.26, zeroAt: 0.52 });
  assert.deepEqual(HERO_OVERLAY.base, [9, 11, 16]);
});

const TEXT = '#e8eaf0', TEXT2 = '#c4cad8', ACCENT = '#ffb347';
const TOP_ROWS = [0.03, 0.08, 0.15, 0.25, 0.35, 0.46];     // bar, shelf, title block, info row (top 46 %)
const BOTTOM_ROWS = [0.74, 0.8, 0.88, 0.95, 1];            // Play row, panel, hints (bottom 26 %)

test('R25/V45: over a pure white picture, text and text-2 reach 4.5:1 at the top and bottom text rows', () => {
  for (const y of [...TOP_ROWS, ...BOTTOM_ROWS]) {
    const bg = overlayAt([255, 255, 255], y);
    assert.ok(contrastRatio(TEXT, bg) >= 4.5, `text at ${y}: ${contrastRatio(TEXT, bg)}`);
    assert.ok(contrastRatio(TEXT2, bg) >= 4.5, `text-2 at ${y}: ${contrastRatio(TEXT2, bg)}`);
  }
});

test('V45 numbers: the screen spec measures 7.7 / 5.65 in the top zone and 14.2 / 10.4 at the bottom (this unblurred model must agree within 0.5)', () => {
  const top = overlayAt([255, 255, 255], 0.15), bot = overlayAt([255, 255, 255], 0.9);
  assert.ok(Math.abs(contrastRatio(TEXT, top) - 7.7) < 0.5, String(contrastRatio(TEXT, top)));
  assert.ok(Math.abs(contrastRatio(TEXT2, top) - 5.65) < 0.5, String(contrastRatio(TEXT2, top)));
  assert.ok(contrastRatio(TEXT, bot) >= 13 && contrastRatio(TEXT2, bot) >= 9.5, `${contrastRatio(TEXT, bot)} ${contrastRatio(TEXT2, bot)}`);
});

test('R25: the focus ring accent keeps 3:1 against the dimmed white picture next to the shelf, and text-2 stays 4.5:1 over black', () => {
  for (const y of [0.08, 0.15, 0.25]) assert.ok(contrastRatio(ACCENT, overlayAt([255, 255, 255], y)) >= 3, `ring at ${y}`);
  for (const y of [...TOP_ROWS, ...BOTTOM_ROWS]) assert.ok(contrastRatio(TEXT2, overlayAt([0, 0, 0], y)) >= 4.5);
});

test('the contrast test has teeth: a weaker top scrim or a missing dim would fail the 4.5:1 floor for text-2', () => {
  const weak = { ...HERO_OVERLAY, picture: { ...HERO_OVERLAY.picture, top: { ...HERO_OVERLAY.picture.top, alpha: 0.45 } } };
  assert.ok(contrastRatio(TEXT2, overlayAt([255, 255, 255], 0.15, 'picture', weak)) < 4.5);
  const nodim = { ...HERO_OVERLAY, picture: { ...HERO_OVERLAY.picture, dim: 0 } };
  assert.ok(contrastRatio(TEXT2, overlayAt([255, 255, 255], 0.15, 'picture', nodim)) < contrastRatio(TEXT2, overlayAt([255, 255, 255], 0.15)));
});

test('over the brand scene (dark, light scrims) text-2 reaches 4.5:1 at every text row for the night base colour', () => {
  // Only the base colour is modelled here; the spec's measured numbers with tinted glows (V82) need the rendered scene.
  for (const y of [...TOP_ROWS, ...BOTTOM_ROWS]) assert.ok(contrastRatio(TEXT2, overlayAt([27, 21, 48], y, 'scene')) >= 4.5, `y=${y}`);
});

test('heroTone is the same as overlayAt (alias for the Hero component)', () => {
  assert.deepEqual(heroTone([255, 255, 255], 0.2), overlayAt([255, 255, 255], 0.2));
});

// ---- heroSource (R22, R24, R30, Q4 = B) -----------------------------------
const COVER = 'data:image/png;base64,' + 'C'.repeat(3000);
const THUMB = 'data:image/png;base64,' + 'T'.repeat(3000);
const game = (o = {}) => ({ path: '/roms/zelda.sfc', system: 'snes', ...o });
const slots = [
  { slot: 1, saved_at: 100, has_thumb: true },
  { slot: 2, saved_at: 300, has_thumb: true },
  { slot: 3, saved_at: 200, has_thumb: true },
];
const thumbs = { 1: 'T1', 2: THUMB, 3: 'T3' };
const ctx = (o = {}) => ({ cover: COVER, slots, thumb: (n) => thumbs[n], plausible: () => undefined, ...o });

test('heroSource: a cover wins over a thumbnail, then the newest-saved_at thumbnail, then the logo', () => {
  assert.equal(heroSource(game(), ctx()).kind, 'cover');
  assert.equal(heroSource(game(), ctx({ cover: null })).kind, 'thumb');
  assert.equal(heroSource(game(), ctx({ cover: null })).slot, 2, 'newest saved_at, not the highest slot number');
  assert.equal(heroSource(game(), ctx({ cover: null, slots: [] })).kind, 'logo');
});

test('heroSource: an implausible (black) cover falls to the thumbnail, an implausible thumbnail falls to the logo', () => {
  const [cov, thb] = heroCandidates(game(), ctx());
  const only = (bad) => (c) => (bad.includes(c.key) ? false : true);
  assert.equal(heroSource(game(), ctx({ plausible: only([cov.key]) })).kind, 'thumb');
  assert.equal(heroSource(game(), ctx({ plausible: only([cov.key, thb.key]) })).kind, 'logo');
});

test('heroSource: an unchecked picture is offered to be checked (checked false); a verified one has checked true', () => {
  const r = heroSource(game(), ctx());
  assert.equal(r.checked, false);
  assert.equal(heroSource(game(), ctx({ plausible: () => true })).checked, true);
  assert.equal(heroSource(game(), ctx({ cover: null, slots: [], plausible: () => true })).checked, true);
});

test('heroSource: ties on saved_at go to the lowest slot; a newest slot without a thumbnail gives no thumb; a thumb not loaded yet is marked', () => {
  const tie = [{ slot: 5, saved_at: 9, has_thumb: true }, { slot: 2, saved_at: 9, has_thumb: true }];
  assert.equal(heroSource(game(), ctx({ cover: null, slots: tie })).slot, 2);
  const nothumb = [{ slot: 1, saved_at: 5, has_thumb: true }, { slot: 2, saved_at: 9, has_thumb: false }];
  assert.equal(heroSource(game(), ctx({ cover: null, slots: nothumb })).kind, 'logo');
  const r = heroSource(game(), ctx({ cover: null, thumb: () => undefined }));
  assert.equal(r.kind, 'thumb');
  assert.equal(r.src, null);
  assert.equal(r.loaded, false);
});

test('heroSource: a Windows game with no cover gets the logo with the Windows colour; the same game gives the same result', () => {
  const win = game({ system: 'windows', path: 'C:/Games/Foo.exe' });
  const r = heroSource(win, ctx({ cover: null, slots: [] }));
  assert.equal(r.kind, 'logo');
  assert.equal(r.color, '#6ea8fe');
  assert.deepEqual(heroSource(win, ctx({ cover: null, slots: [] })), r);
});

test('heroSource: the logo key is constant per system (never enters the LRU); cover keys use the fingerprint; thumb keys use path|slot|saved_at', () => {
  const l1 = heroSource(game(), ctx({ cover: null, slots: [] })), l2 = heroSource(game({ path: '/other.sfc' }), ctx({ cover: null, slots: [] }));
  assert.equal(l1.key, l2.key);
  assert.notEqual(l1.key, heroSource(game({ system: 'gba' }), ctx({ cover: null, slots: [] })).key);
  assert.equal(heroSource(game(), ctx()).key, fingerprint(COVER));
  assert.equal(heroSource(game(), ctx({ cover: null })).key, '/roms/zelda.sfc|slot2|300');
});

test('heroSource: one ordered list (R30): an override goes first without changing the rest; no game gives the logo', () => {
  const list = heroCandidates(game(), ctx());
  assert.deepEqual(list.map((c) => c.kind), ['cover', 'thumb', 'logo']);
  const withOverride = heroCandidates(game(), ctx({ override: 'data:image/png;base64,OVR' }));
  assert.deepEqual(withOverride.map((c) => c.kind), ['override', 'cover', 'thumb', 'logo']);
  assert.equal(heroSource(null, ctx()).kind, 'logo');
  assert.equal(heroCandidates(game(), ctx()).at(-1).kind, 'logo');
});

// ---- Designer ruling 15.5 (DEF-W3C-06): compact windows get a longer bottom scrim ---------------------------------
test('V43b: for compact windows (height 700 or less) the bottom scrim over a picture is .90 solid to 26 % and reaches 0 at 66 %; the normal one is unchanged', () => {
  const p = HERO_OVERLAY.picture;
  assert.deepEqual(p.bottom, { alpha: 0.90, solidTo: 0.26, zeroAt: 0.52 });
  assert.deepEqual(p.bottomCompact, { alpha: 0.90, solidTo: 0.26, zeroAt: 0.66 });
  // Designer ruling 15.8 (DEF-W3C-10, V81): the brand scene gets a compact bottom scrim too, lighter than the picture's
  assert.deepEqual(HERO_OVERLAY.scene.bottomCompact, { alpha: 0.50, solidTo: 0.26, zeroAt: 0.66 });
  assert.deepEqual(HERO_OVERLAY.scene.bottom, { alpha: 0.50, solidTo: 0.26, zeroAt: 0.52 }, 'the scene scrim above 700 px high is unchanged, byte for byte');
  assert.equal(scrimAlpha(p.bottomCompact, 1 - 0.26, 'bottom'), 0.90);
  assert.equal(scrimAlpha(p.bottomCompact, 1 - 0.66, 'bottom'), 0);
});

test('V43b: overlayAt with compact = false is the old colour to the last digit; compact = true is darker between 48 % and 74 % of the height only', () => {
  for (const y of [0.1, 0.3, 0.46, 0.5, 0.9]) assert.deepEqual(overlayAt([255, 255, 255], y, 'picture', HERO_OVERLAY, false), overlayAt([255, 255, 255], y));
  const lum = (c) => c[0] + c[1] + c[2];
  assert.ok(lum(overlayAt([255, 255, 255], 0.55, 'picture', HERO_OVERLAY, true)) < lum(overlayAt([255, 255, 255], 0.55)));
  assert.deepEqual(overlayAt([255, 255, 255], 0.2, 'picture', HERO_OVERLAY, true), overlayAt([255, 255, 255], 0.2), 'the top zone is the same');
  assert.deepEqual(overlayAt([255, 255, 255], 0.9, 'picture', HERO_OVERLAY, true), overlayAt([255, 255, 255], 0.9), 'the bottom zone is the same');
  // the scene: compact is darker only in the band between 48 % and 74 % of the height (15.8); not compact is the old colour
  assert.deepEqual(overlayAt([30, 40, 50], 0.55, 'scene', HERO_OVERLAY, false), overlayAt([30, 40, 50], 0.55, 'scene'));
  assert.ok(lum(overlayAt([30, 40, 50], 0.55, 'scene', HERO_OVERLAY, true)) < lum(overlayAt([30, 40, 50], 0.55, 'scene')), 'the compact scene scrim reaches further up');
  assert.deepEqual(overlayAt([30, 40, 50], 0.2, 'scene', HERO_OVERLAY, true), overlayAt([30, 40, 50], 0.2, 'scene'), 'the scene top zone is the same');
  assert.deepEqual(overlayAt([30, 40, 50], 0.9, 'scene', HERO_OVERLAY, true), overlayAt([30, 40, 50], 0.9, 'scene'), 'the scene bottom zone is the same');
});

test('V45b: over a white picture with the compact scrim the info line (text-2) and the title (text) reach 4.5:1 at 1000x640 and 640x400', () => {
  // top of the info row (the worst place of the line: the bottom scrim is weakest there): 1000x640 p top 375.4 of 640; 640x400 p top 222 of 400
  // title row top: 1000x640 331.2 / 640; 640x400 196 / 400
  const rows = { '1000x640': { info: 375.4 / 640, title: 331.2 / 640 }, '640x400': { info: 222 / 400, title: 196 / 400 } };
  for (const [win, r] of Object.entries(rows)) {
    const info = overlayAt([255, 255, 255], r.info, 'picture', HERO_OVERLAY, true);
    const title = overlayAt([255, 255, 255], r.title, 'picture', HERO_OVERLAY, true);
    assert.ok(contrastRatio(TEXT2, info) >= 4.5, `${win} info line: ${contrastRatio(TEXT2, info).toFixed(2)}`);
    assert.ok(contrastRatio(TEXT, title) >= 4.5, `${win} title: ${contrastRatio(TEXT, title).toFixed(2)}`);
    // and the old profile really did fail there for the info line (the defect), so this test can fail
    assert.ok(contrastRatio(TEXT2, overlayAt([255, 255, 255], r.info)) < contrastRatio(TEXT2, info), `${win}: the compact scrim must help`);
  }
});
