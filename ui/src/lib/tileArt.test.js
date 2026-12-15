// UI-PCART: the pure rules of the tile art (screen-spec VW-PCART-8..11, 13, 14, 16, 17, 18; section 4 and 3.2). No DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { fnv1a32, normalizeTitle, hueOf, HUE_SALT, plateGradient, monogramContrast, initials, pngSize, iconRender } from './tileArt.js';
import { pngDataUrl } from './tileArt.fixtures.js';
import { ART_SLOT, ART_SLOT_TOP, ART_SLOT_RADIUS, ART_TITLE_TOP, ART_TITLE_H, ART_TITLE_SIDE, ICON_MIN, ICON_SMOOTH_MIN, ART_FADE_MS } from './homeLayout.js';

test('FNV-1a 32 bit: the published vectors', () => {
  assert.equal(fnv1a32(''), 0x811c9dc5);
  assert.equal(fnv1a32('a'), 0xe40c292c);
  assert.equal(fnv1a32('foobar'), 0xbf9cf968);
});

test('the title is normalised before hashing: NFC, trim, one space, lowercase (spec 4.1)', () => {
  assert.equal(normalizeTitle('  BlazBlue   Centralfiction '), 'blazblue centralfiction');
  assert.equal(normalizeTitle('Café'), normalizeTitle('Café'));
  assert.equal(hueOf('  GUILTY  gear STRIVE'), hueOf('guilty gear strive'));
});

test('VW-PCART-17: the hue is the hash mod 360, deterministic, and a rename changes it', () => {
  const t = 'BlazBlue Centralfiction';
  assert.equal(hueOf(t), fnv1a32(HUE_SALT + normalizeTitle(t)) % 360);
  assert.equal(hueOf(t), hueOf(t));
  assert.notEqual(hueOf('Strive'), hueOf('Strive 2'));
  for (const s of ['', 'x', t]) assert.ok(hueOf(s) >= 0 && hueOf(s) < 360);
});

test('VW-PCART-13: the plate gradient is exactly the specified one, h2 = h1 + 40 mod 360', () => {
  const h = hueOf('NFS13');
  assert.equal(plateGradient('NFS13'), `linear-gradient(150deg, hsl(${h} 55% 28%), hsl(${(h + 40) % 360} 55% 20%))`);
});

test('VW-PCART-14: white on the lighter end has contrast >= 4.5 for every hue 0..359', () => {
  let worst = 99;
  for (let h = 0; h < 360; h++) worst = Math.min(worst, monogramContrast(h));
  assert.ok(worst >= 4.5, `worst ${worst}`);
  assert.ok(Math.abs(monogramContrast(60) - 5.3) < 0.2, 'yellow-green is about 5.3');
});

// Designer's ruling (spec 4.1): the hash is of HUE_SALT ('5:') + the normalised title.
test('VW-PCART-18: the five example titles are at least 15 degrees apart in hue', () => {
  assert.deepEqual(['BlazBlue Centralfiction', 'KC Ultimate Masters', 'YUGI POC YUGI', 'GUILTY GEAR STRIVE', 'NFS13'].map(hueOf), [150, 28, 64, 98, 215]);
  const five = ['BlazBlue Centralfiction', 'KC Ultimate Masters', 'YUGI POC YUGI', 'GUILTY GEAR STRIVE', 'NFS13'];
  const hs = five.map(hueOf);
  for (let i = 0; i < 5; i++) for (let j = i + 1; j < 5; j++) {
    const d = Math.abs(hs[i] - hs[j]);
    assert.ok(Math.min(d, 360 - d) >= 15, `${five[i]} ${hs[i]} / ${five[j]} ${hs[j]}`);
  }
});

test('VW-PCART-16: initials of the fixture titles', () => {
  const text = (t) => initials(t);
  const cases = {
    'BlazBlue Centralfiction': 'BC', BlazBlue: 'BB', NFS13: 'NF', A: 'A', 'KC Ultimate Masters': 'KU', 'YUGI POC YUGI': 'YP', 'GUILTY GEAR STRIVE': 'GG',
    'Ведьмак 3': 'В3', 'ブレイブルー': 'ブレ', '戰國無雙': '戰國', "Tom Clancy's GRAW 2": 'TC', 'The Witcher 3': 'W3', 'The Game': 'TG', 2048: '20', 'x_y-z': 'XY', 'a_b-c': 'BC',
  };
  for (const [t, want] of Object.entries(cases)) assert.deepEqual(text(String(t)), { kind: 'text', text: want }, t);
});

test('VW-PCART-16: an emoji-first title is that emoji alone; empty or punctuation-only is the Windows icon; Arabic is the first grapheme', () => {
  assert.deepEqual(initials('🎮 Arcade Night'), { kind: 'emoji', text: '🎮' });
  assert.deepEqual(initials(''), { kind: 'windows', text: '' });
  assert.deepEqual(initials('   '), { kind: 'windows', text: '' });
  assert.deepEqual(initials('...'), { kind: 'windows', text: '' });
  assert.deepEqual(initials('لعبة'), { kind: 'text', text: 'ل' });
  assert.equal(initials('x'.repeat(500)).text.length <= 2, true);
});

test('pngSize reads the width and height from the IHDR of a data URL; anything else is null', () => {
  assert.deepEqual(pngSize(pngDataUrl(48, 32)), { w: 48, h: 32 });
  assert.deepEqual(pngSize(pngDataUrl(256, 256)), { w: 256, h: 256 });
  assert.equal(pngSize('data:image/jpeg;base64,/9j/4AAQ'), null);
  assert.equal(pngSize('data:image/png;base64,AAAA'), null);
  assert.equal(pngSize(null), null);
  assert.equal(pngSize(undefined), null);
});

test('VW-PCART-9: 32 <= n < 96 is pixelated at the integer factor k = max(1, floor(S / n)), S in device pixels', () => {
  // 1080p, 1x: slot 96 css px
  assert.deepEqual(iconRender(32, 32, { side: 96, dpr: 1 }), { mode: 'pixel', k: 3, width: 96, height: 96 });
  assert.deepEqual(iconRender(48, 48, { side: 96, dpr: 1 }), { mode: 'pixel', k: 2, width: 96, height: 96 });
  assert.deepEqual(iconRender(64, 64, { side: 96, dpr: 1 }), { mode: 'pixel', k: 1, width: 64, height: 64 });
  // 2x display
  assert.equal(iconRender(32, 32, { side: 96, dpr: 2 }).k, 6);
  assert.equal(iconRender(48, 48, { side: 96, dpr: 2 }).k, 4);
  assert.equal(iconRender(64, 64, { side: 96, dpr: 2 }).k, 3);
  assert.equal(iconRender(32, 32, { side: 96, dpr: 2 }).width, 96, 'whole device pixels: 32 * 6 / 2');
  // 1280x800: u 0.70, slot 67.2 css px: 48 -> k 1
  assert.equal(iconRender(48, 48, { side: 67.2, dpr: 1 }).k, 1);
  assert.equal(iconRender(32, 32, { side: 67.2, dpr: 1 }).k, 2);
  // the longer side decides
  assert.equal(iconRender(48, 32, { side: 96, dpr: 1 }).k, 2);
});

test('VW-PCART-8, 11: n >= 96 is smooth and contained, whatever its shape (a 256 px square is not routed through imageKind)', () => {
  for (const n of [96, 128, 256]) assert.deepEqual(iconRender(n, n, { side: 96, dpr: 1 }), { mode: 'smooth', k: null, width: null, height: null });
  assert.equal(iconRender(256, 256, { side: 96, dpr: 1 }).mode, 'smooth');
});

test('VW-PCART-10: n < 32 is no icon (the backend already says so; the guard keeps a stray one out)', () => {
  assert.equal(iconRender(16, 16, { side: 96, dpr: 1 }).mode, 'none');
  assert.equal(iconRender(31, 20, { side: 96, dpr: 1 }).mode, 'none');
  assert.equal(iconRender(0, 0, { side: 96, dpr: 1 }).mode, 'none');
  assert.equal(iconRender(NaN, 5, { side: 96, dpr: 1 }).mode, 'none');
});

test('an unknown slot size (not measured yet) draws a smooth contained icon, never a guess at k', () => {
  assert.equal(iconRender(48, 48, { side: 0, dpr: 1 }).mode, 'smooth');
});

test('the numbers of screen-spec section 8 are named constants in homeLayout.js', () => {
  assert.deepEqual([ART_SLOT, ART_SLOT_TOP, ART_SLOT_RADIUS, ART_TITLE_TOP, ART_TITLE_H, ART_TITLE_SIDE, ICON_MIN, ICON_SMOOTH_MIN, ART_FADE_MS], [96, 44, 22, 146, 28, 12, 32, 96, 150]);
});

test('DEF-PCARTUI-01: a plate smaller than a 32-95 px icon draws it smooth and contained (never pixelated, never larger than the plate)', () => {
  // Library list thumb: plate 28.6 css px, 64 px icon
  assert.deepEqual(iconRender(64, 64, { side: 28.6, dpr: 1 }), { mode: 'smooth', k: null, width: null, height: null });
  // Home at a small window (67 px plate) and the detail plate (77 px) with 80-95 px icons
  for (const n of [80, 95]) for (const side of [67.2, 77]) assert.equal(iconRender(n, n, { side, dpr: 1 }).mode, 'smooth', `${n} in ${side}`);
  // a 2x display: 64 px icon in a 28.6 px plate is 57.2 device px
  assert.equal(iconRender(64, 64, { side: 28.6, dpr: 2 }).mode, 'smooth');
  // exactly fitting stays pixelated; a non-square icon whose long side does not fit is smooth too
  assert.equal(iconRender(64, 64, { side: 64, dpr: 1 }).mode, 'pixel');
  assert.equal(iconRender(64, 40, { side: 50, dpr: 1 }).mode, 'smooth');
  // whenever it is pixelated it fits the plate on both sides
  for (const n of [32, 48, 64, 80, 95]) for (const side of [20, 28.6, 40, 67.2, 77, 96, 150]) {
    const r = iconRender(n, n, { side, dpr: 1 });
    if (r.mode === 'pixel') assert.ok(r.width <= side + 1e-9 && r.height <= side + 1e-9, `${n} in ${side}`);
  }
});

test('VW-PCART-25: boundaries around P == n (P = plate side in device px): P < n smooth, P == n pixel k 1, P > n pixel k floor(P / n)', () => {
  assert.equal(iconRender(48, 48, { side: 47.9, dpr: 1 }).mode, 'smooth');
  assert.deepEqual(iconRender(48, 48, { side: 48, dpr: 1 }), { mode: 'pixel', k: 1, width: 48, height: 48 });
  assert.equal(iconRender(48, 48, { side: 95.9, dpr: 1 }).k, 1);
  assert.equal(iconRender(48, 48, { side: 96, dpr: 1 }).k, 2);
  // device pixels, not CSS pixels: 24 css px at 2x is P = 48
  assert.equal(iconRender(48, 48, { side: 24, dpr: 2 }).mode, 'pixel');
  assert.equal(iconRender(48, 48, { side: 23.9, dpr: 2 }).mode, 'smooth');
});
