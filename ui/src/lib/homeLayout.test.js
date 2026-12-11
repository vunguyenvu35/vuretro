import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { homeScale, homeGeometry, shelfWindow, wheelSteps, TILE, PITCH, BAND, CAPTION_TOP, FOCUS_SCALE, SHELF_BUFFER, homeMenuCap, homeTileMenuLimits, homeSlotWidth, pointerMoved } from './homeLayout.js';

const near = (a, b, tol = 0.005) => Math.abs(a - b) <= tol;

test('UI-39-VF17: --u at the seven reference windows (floor 0.70 from 1000x640, else 0.5)', () => {
  const table = [[1280, 800, 0.7], [1440, 900, 0.75], [1512, 982, 0.7875], [1920, 1080, 1.0], [2560, 1440, 1.3333], [1000, 640, 0.7], [640, 400, 0.5]];
  for (const [w, h, u] of table) assert.ok(near(homeScale(w, h), u), `${w}x${h}: ${homeScale(w, h)} vs ${u}`);
});

test('UI-39-V1: the scale follows the smaller of height/1080 and width/1920 and is capped at 2', () => {
  assert.equal(homeScale(3840, 2160), 2);
  assert.equal(homeScale(7680, 4320), 2);
  assert.ok(Math.abs(homeScale(2560, 1440) - 1.3333) < 0.001);
  assert.ok(Math.abs(homeScale(1920, 1200) - 1) < 1e-9, 'wide window: the height decides');
  assert.ok(Math.abs(homeScale(1700, 1080) - 1700 / 1920) < 1e-9, 'narrow window: the width decides');
  assert.ok(Math.abs(homeScale(1600, 1080) - 1600 / 1920) < 1e-9, 'above the 0.70 floor the fit shows (0.833)');
  assert.equal(homeScale(1280, 720), 0.7, 'under the 0.70 floor the floor wins (fit 0.667)');
});

test('UI-39-V1: a window just under 1000x640 drops the 0.70 floor to 0.5 (the plain scale shows), a tiny or broken size never gives 0 or NaN', () => {
  assert.ok(Math.abs(homeScale(999, 640) - 999 / 1920) < 1e-9);
  assert.ok(Math.abs(homeScale(1280, 639) - 639 / 1080) < 1e-9);
  assert.equal(homeScale(800, 500), 0.5);
  for (const [w, h] of [[0, 0], [NaN, 100], [-5, 10], [undefined, undefined]]) {
    const u = homeScale(w, h);
    assert.ok(Number.isFinite(u) && u >= 0.5 && u <= 2, `${w}x${h} gives ${u}`);
  }
});

test('UI-39-V1: monotonic non-decreasing in each dimension inside each regime', () => {
  for (let w = 1000; w <= 4000; w += 97) for (let h = 640; h < 2200; h += 13) {
    assert.ok(homeScale(w + 50, h) >= homeScale(w, h) && homeScale(w, h + 50) >= homeScale(w, h), `${w}x${h}`);
  }
  for (let w = 300; w < 1000; w += 37) for (let h = 200; h < 640; h += 11) {
    assert.ok(homeScale(w + 5, h) >= homeScale(w, h) && homeScale(w, h + 5) >= homeScale(w, h), `${w}x${h}`);
  }
});

test('UI-39-VF5: the layout constants: tile 184, pitch 212 (gap 28), band 224, caption top 320', () => {
  assert.equal(TILE, 184);
  assert.equal(PITCH, 212);
  assert.equal(PITCH - TILE, 28);
  assert.equal(BAND, 224);
  assert.equal(CAPTION_TOP, 320);
  assert.equal(FOCUS_SCALE, 1.12);
});

test('UI-39-VF7-VF17: homeGeometry at the table windows (tile, share of the height of the shelf+caption block, text sizes)', () => {
  // [w, h, tile, block share % of H, body px, smallest text px]
  const rows = [
    [1000, 640, 129, 44.2, 16.8, 14.0], [1280, 800, 129, 35.4, 16.8, 14.0], [1440, 900, 138, 33.7, 18.0, 15.0], [1512, 982, 145, 32.4, 18.9, 15.8],
    [1920, 1080, 184, 37.4, 24, 20], [2560, 1440, 245, 37.4, 32, 26.7], [640, 400, 92, 50.5, 12, 10],
  ];
  for (const [w, h, tile, share, body, small] of rows) {
    const g = homeGeometry(w, h);
    assert.ok(Math.abs(g.tile - tile) <= 1, `${w}x${h} tile ${g.tile}`);
    assert.ok(Math.abs((g.block / h) * 100 - share) <= 1, `${w}x${h} block share ${(g.block / h) * 100}`);
    assert.ok(Math.abs(g.bodyPx - body) <= 0.3, `${w}x${h} body ${g.bodyPx}`);
    assert.ok(Math.abs(g.smallPx - small) <= 0.3, `${w}x${h} small ${g.smallPx}`);
    assert.ok(Math.abs(g.band - 224 * g.u) < 1e-9 && Math.abs(g.pitch - 212 * g.u) < 1e-9);
  }
});

test('UI-39-VF7: at 1000x640 the shelf band is 157 px = 24.5 % of the height (+/- 1 point)', () => {
  const g = homeGeometry(1000, 640);
  assert.ok(Math.abs(g.band - 157) <= 1);
  assert.ok(Math.abs((g.band / 640) * 100 - 24.5) <= 1);
});

test('UI-39-VF7-VF17: invariants over a grid of windows (caps, text floor, the block above Play, the mount window covers the screen)', () => {
  for (let w = 640; w <= 7680; w += 160) for (let h = 400; h <= 4320; h += 80) {
    const g = homeGeometry(w, h);
    assert.ok(Number.isFinite(g.u) && g.u >= 0.5 && g.u <= 2);
    // the block (caption bottom 0.05H + 404u) stays above Play's top (0.95H - 128u): 532u <= 0.9H
    assert.ok(532 * g.u <= 0.9 * h + 1e-6, `${w}x${h}: 532u = ${532 * g.u} vs 0.9H = ${0.9 * h}`);
    // tiles on screen (0.9W / pitch) are inside the mounted window: buffer + the focus + 4 spare (up to 32:9, 5120x1440 and wider monitors of that shape)
    if (w <= 3.6 * h) assert.ok((0.9 * w) / g.pitch < SHELF_BUFFER + 1 + 4, `${w}x${h}: ${(0.9 * w) / g.pitch} tiles on screen`);
    if (w >= 1000 && h >= 640) {
      assert.ok(g.tile <= 0.25 * h + 1e-6 && g.tile <= 0.15 * w + 1e-6, `${w}x${h}: tile ${g.tile}`);
      assert.ok(g.band <= 0.3 * h + 1e-6, `${w}x${h}: band ${g.band}`);
      assert.ok(g.bodyPx >= 16 - 1e-6 && g.smallPx >= 14 - 1e-6, `${w}x${h}: body ${g.bodyPx}, small ${g.smallPx}`);
    }
  }
});

test('UI-39-VF19: at 5120x1440 the mounted window reaches the right fade (no empty stretch wider than one pitch)', () => {
  const g = homeGeometry(5120, 1440);
  const onScreen = Math.ceil((0.9 * 5120) / g.pitch);
  const w = shelfWindow(500, 1000, { buffer: SHELF_BUFFER });
  assert.ok(w.end - 500 - 1 >= onScreen - 1, `${w.end - 501} tiles right of the focus, ${onScreen} needed`);
});

test('UI-39: no stray old layout number (216, 244, 256, 352) is left in the Home components', () => {
  const dir = fileURLToPath(new URL('../components/', import.meta.url));
  for (const f of ['Home.svelte', 'home/Tile.svelte', 'home/Shelf.svelte', 'home/InfoBlock.svelte']) {
    const src = readFileSync(dir + f, 'utf8');
    for (const n of ['216', '244', '256', '352']) assert.doesNotMatch(src, new RegExp(`(?<![\\w.#-])${n}(?![\\w%])`), `${f} still has ${n}`);
  }
});

test('UI-09-R14: the shelf window holds the focus plus a buffer on each side, never more than 60 tiles, whatever the library size', () => {
  assert.deepEqual(shelfWindow(500, 1000), { start: 485, end: 516 });
  assert.deepEqual(shelfWindow(0, 1000), { start: 0, end: 16 });
  assert.deepEqual(shelfWindow(999, 1000), { start: 984, end: 1000 });
  assert.deepEqual(shelfWindow(2, 5), { start: 0, end: 5 });
  for (const f of [0, 1, 17, 500, 998, 999]) {
    const w = shelfWindow(f, 1000, { buffer: 40 });
    assert.ok(w.end - w.start <= 60, `${f}: ${w.end - w.start} tiles`);
    assert.ok(w.start <= f && f < w.end, 'the focused tile is in it');
  }
});

test('UI-09-R14: an empty shelf has an empty window, an out-of-range focus is clamped', () => {
  assert.deepEqual(shelfWindow(-1, 0), { start: 0, end: 0 });
  assert.deepEqual(shelfWindow(0, 0), { start: 0, end: 0 });
  assert.deepEqual(shelfWindow(50, 10), { start: 0, end: 10 });
  assert.deepEqual(shelfWindow(-3, 10), { start: 0, end: 10 });
});

test('UI-09-R49: wheel and swipe step one tile per 60 px of accumulated movement, in either direction, keeping the remainder', () => {
  assert.deepEqual(wheelSteps(0, 30), { steps: 0, acc: 30 });
  assert.deepEqual(wheelSteps(30, 40), { steps: 1, acc: 10 });
  assert.deepEqual(wheelSteps(0, 130), { steps: 2, acc: 10 });
  assert.deepEqual(wheelSteps(0, -61), { steps: -1, acc: -1 });
  assert.deepEqual(wheelSteps(50, -120), { steps: -1, acc: -10 });
  assert.deepEqual(wheelSteps(0, 0), { steps: 0, acc: 0 });
});

// ---- Designer rulings 15.2, 15.3, 15.6 (DEF-W3C-02, -03, -04) ----------------------------------------------------------
test('UI-09-V102: the menu cap is (Play top - 16u) - (bar bottom + 24u): the menu never reaches above the bar bottom + 24u', () => {
  const near = (a, b) => Math.abs(a - b) <= 0.01;
  // 1920x1080: Play top 898, bar 54..110
  assert.ok(near(homeMenuCap({ playTop: 898, barBottom: 110, u: 1 }), 748));
  // 640x400: Play top 316, bar 20..48 (u 0.5)
  assert.ok(near(homeMenuCap({ playTop: 316, barBottom: 48, u: 0.5 }), 248));
  // 1280x800: Play top 651.2, bar bottom 87.6; 1000x640: Play top 499.2, bar bottom 79.6 (u 0.85)
  assert.ok(near(homeMenuCap({ playTop: 651.2, barBottom: 87.6, u: 0.85 }), 651.2 - 13.6 - (87.6 + 20.4)));
  assert.ok(near(homeMenuCap({ playTop: 499.2, barBottom: 79.6, u: 0.85 }), 499.2 - 13.6 - (79.6 + 20.4)));
});

test('UI-09-V102: a nonsense measurement gives no cap (null) instead of a zero-high menu', () => {
  for (const bad of [{ playTop: NaN, barBottom: 50, u: 1 }, { playTop: 100, barBottom: 90, u: 1 }, { playTop: undefined, barBottom: 0, u: 1 }]) assert.equal(homeMenuCap(bad), null);
});

test('UI-09-V104: the banner and toast slot is min(760u, panel left - 24u - safe x), the panel being 560u or 400u wide (0 when there is none)', () => {
  const near = (a, b) => Math.abs(a - b) <= 0.5;
  // 1000x640, u 0.85, panel with a thumbnail: left 474, so 474 - 20.4 - 50 = 403.6
  assert.ok(near(homeSlotWidth({ width: 1000, u: 0.85, panel: 560 }), 403.6));
  // 1280x800: 740 - 20.4 - 64 = 655.6 (below 760u = 646: the cap wins)
  assert.ok(near(homeSlotWidth({ width: 1280, u: 0.85, panel: 560 }), 646));
  // 1920x1080: the cap, 760
  assert.ok(near(homeSlotWidth({ width: 1920, u: 1, panel: 560 }), 760));
  // 640x400, u 0.5, panel without a thumbnail (200 px, left 408): 408 - 12 - 32 = 364 (under 760u = 380)
  assert.ok(near(homeSlotWidth({ width: 640, u: 0.5, panel: 400 }), 364));
  // no panel (the empty library): the whole safe width less the gap, capped
  assert.ok(near(homeSlotWidth({ width: 1000, u: 0.85, panel: 0 }), 646));
  assert.equal(homeSlotWidth({ width: 100, u: 1, panel: 560 }), 0, 'never negative');
});

test('UI-09-V52: only a real pointer move counts as "mouse": it needs movement, or a different position from the last one', () => {
  assert.equal(pointerMoved(null, { clientX: 10, clientY: 10, movementX: 0, movementY: 0 }), false, 'the first event of a still pointer is a baseline');
  assert.equal(pointerMoved(null, { clientX: 10, clientY: 10, movementX: 3, movementY: 0 }), true, 'the event itself reports movement');
  assert.equal(pointerMoved({ x: 10, y: 10 }, { clientX: 10, clientY: 10, movementX: 0, movementY: 0 }), false, 'a layout shift under a still pointer');
  assert.equal(pointerMoved({ x: 10, y: 10 }, { clientX: 11, clientY: 10, movementX: 0, movementY: 0 }), true);
  assert.equal(pointerMoved({ x: 10, y: 10 }, { clientX: 10, clientY: 12 }), true, 'no movement fields: the position decides');
});

test('UI-09-V102b: the right-click menu on a tile stays between the bar + 24u and the bottom safe margin, and is capped to that room', () => {
  const near = (a, b) => Math.abs(a - b) <= 0.01;
  // 1000x640, u 0.85: bar bottom 79.6 -> top 100; bottom 640 - 32 = 608 -> room 508
  const a = homeTileMenuLimits({ barBottom: 79.6, winHeight: 640, u: 0.85 });
  assert.ok(near(a.top, 100) && near(a.bottom, 608) && near(a.cap, 508), JSON.stringify(a));
  // 640x400, u 0.5: bar bottom 48 -> top 60; bottom 380 -> room 320
  const b = homeTileMenuLimits({ barBottom: 48, winHeight: 400, u: 0.5 });
  assert.ok(near(b.top, 60) && near(b.bottom, 380) && near(b.cap, 320), JSON.stringify(b));
  assert.equal(homeTileMenuLimits({ barBottom: NaN, winHeight: 400, u: 0.5 }), null);
  assert.equal(homeTileMenuLimits({ barBottom: 390, winHeight: 400, u: 0.5 }), null);
});
