import test from 'node:test';
import assert from 'node:assert/strict';
import { homeScale, shelfWindow, wheelSteps, TILE, PITCH, homeMenuCap, homeTileMenuLimits, homeSlotWidth, pointerMoved } from './homeLayout.js';

test('UI-09-V1: --u at the four reference windows (floor 0.85 from 1000x640, else 0.5)', () => {
  const near = (a, b) => Math.abs(a - b) <= 0.01;
  assert.ok(near(homeScale(1920, 1080), 1.0));
  assert.ok(near(homeScale(1280, 800), 0.85));
  assert.ok(near(homeScale(1000, 640), 0.85));
  assert.ok(near(homeScale(640, 400), 0.5));
});

test('UI-09-V1: the scale follows the smaller of height/1080 and width/1920 and is capped at 2', () => {
  assert.equal(homeScale(3840, 2160), 2);
  assert.equal(homeScale(7680, 4320), 2);
  assert.ok(Math.abs(homeScale(2560, 1440) - 1.3333) < 0.001);
  assert.ok(Math.abs(homeScale(1920, 1200) - 1) < 1e-9, 'wide window: the height decides');
  assert.ok(Math.abs(homeScale(1700, 1080) - 1700 / 1920) < 1e-9, 'narrow window: the width decides');
  assert.equal(homeScale(1600, 1080), 0.85, 'under the 0.85 floor the floor wins');
});

test('UI-09-V1: a window just under 1000x640 drops the 0.85 floor to 0.5 (the plain scale shows), a tiny or broken size never gives 0 or NaN', () => {
  assert.ok(Math.abs(homeScale(999, 640) - 999 / 1920) < 1e-9);
  assert.ok(Math.abs(homeScale(1280, 639) - 639 / 1080) < 1e-9);
  assert.equal(homeScale(800, 500), 0.5);
  for (const [w, h] of [[0, 0], [NaN, 100], [-5, 10], [undefined, undefined]]) {
    const u = homeScale(w, h);
    assert.ok(Number.isFinite(u) && u >= 0.5 && u <= 2, `${w}x${h} gives ${u}`);
  }
});

test('UI-09-V14-V15: tile 216 and pitch 244 design px', () => {
  assert.equal(TILE, 216);
  assert.equal(PITCH, 244);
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
