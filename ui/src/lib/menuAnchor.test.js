import test from 'node:test';
import assert from 'node:assert/strict';
import { anchorFor, placeMenu } from './menuAnchor.js';

test('UI-09-R19: a menu opened from a button is anchored to the button, not to the pointer', () => {
  const a = anchorFor({ left: 120, top: 900, right: 200, bottom: 972, width: 80, height: 72 });
  assert.deepEqual(a, { x: 120, y: 972, top: 900, bottom: 972 });
});

test('anchorFor reads a DOMRect-like object with x and y only', () => {
  const a = anchorFor({ x: 10, y: 20, width: 30, height: 40 });
  assert.deepEqual(a, { x: 10, y: 60, top: 20, bottom: 60 });
});

test('anchorFor never gives NaN for a missing or empty rectangle (a click made by Enter has no pointer)', () => {
  assert.deepEqual(anchorFor(null), { x: 0, y: 0, top: 0, bottom: 0 });
  assert.deepEqual(anchorFor({}), { x: 0, y: 0, top: 0, bottom: 0 });
});

// ---- placeMenu (UI-09 W3 step 2, R19, tech-design 9e) ----
const WIN = { width: 1000, height: 700 };
const MENU = { width: 240, height: 300 };
const btn = (top, left = 100, h = 40) => anchorFor({ left, top, bottom: top + h, width: 40, height: h });
const at = (a) => ({ anchor: { top: a.top, bottom: a.bottom }, x: a.x, y: a.y });

test('placeMenu, no anchor: today\'s clamp, a table of 6 points', () => {
  // today: x = max(pad, min(x, W - width - pad)), y = max(pad, min(y, H - height - pad)), pad 20
  const old = (x, y, m, w, pad = 20) => ({ x: Math.max(pad, Math.min(x, w.width - m.width - pad)), y: Math.max(pad, Math.min(y, w.height - m.height - pad)) });
  for (const [x, y] of [[0, 0], [10, 15], [500, 300], [900, 100], [100, 650], [990, 690]]) {
    const r = placeMenu({ x, y }, MENU, WIN);
    assert.deepEqual({ x: r.x, y: r.y }, old(x, y, MENU, WIN), `point ${x},${y}`);
    assert.equal(r.above, false);
    assert.equal(r.maxHeight, null);
  }
  assert.deepEqual({ ...placeMenu({ x: 5, y: 5 }, MENU, { width: 200, height: 200 }) }, { x: 20, y: 20, above: false, maxHeight: null }, 'a window smaller than the menu: pad wins, like today');
});

test('placeMenu: a button near the top opens the menu below it', () => {
  const a = btn(30);
  const r = placeMenu(at(a), MENU, WIN);
  assert.equal(r.above, false);
  assert.equal(r.y, a.bottom + 4);
  assert.equal(r.x, 100);
  assert.equal(r.maxHeight, null);
});

test('placeMenu: a button in the middle opens below when the menu fits', () => {
  const a = btn(300);
  const r = placeMenu(at(a), MENU, WIN);
  assert.equal(r.above, false);
  assert.equal(r.y, a.bottom + 4);
  assert.ok(r.y + MENU.height <= WIN.height - 20);
});

test('placeMenu: a button near the bottom opens above it, the menu\'s bottom edge at or above the button\'s top', () => {
  const a = btn(640);
  const r = placeMenu(at(a), MENU, WIN);
  assert.equal(r.above, true);
  assert.equal(r.y, a.top - 4 - MENU.height);
  assert.ok(r.y + MENU.height <= a.top, 'never overlaps the button');
  assert.ok(r.y >= 20);
  assert.equal(r.maxHeight, null);
});

test('placeMenu: a tall menu that fits neither side takes the side with more room, capped, never over the button', () => {
  const tall = { width: 240, height: 900 };
  const low = btn(500); // room above 476, below 700 - 20 - 544 = 136
  const r = placeMenu(at(low), tall, WIN);
  assert.equal(r.above, true);
  assert.equal(r.maxHeight, low.top - 4 - 20);
  assert.equal(r.y, 20);
  assert.ok(r.y + r.maxHeight <= low.top, 'bottom edge above the button');
  const high = btn(40);
  const s = placeMenu(at(high), tall, WIN);
  assert.equal(s.above, false);
  assert.equal(s.y, high.bottom + 4);
  assert.equal(s.maxHeight, WIN.height - 20 - (high.bottom + 4));
  assert.ok(s.y >= high.bottom, 'top edge below the button');
});

test('placeMenu: at the right edge x is clamped into [pad, W - width - pad]', () => {
  const r = placeMenu(at(btn(100, 950)), MENU, WIN);
  assert.equal(r.x, WIN.width - MENU.width - 20);
  const l = placeMenu({ anchor: { top: 100, bottom: 140 }, x: -30, y: 140 }, MENU, WIN);
  assert.equal(l.x, 20);
});

test('placeMenu: a menu that grows after the first placement keeps its side while it still fits there', () => {
  const a = btn(640);
  const first = placeMenu(at(a), { width: 240, height: 200 }, WIN);
  assert.equal(first.above, true);
  const grown = placeMenu(at(a), { width: 240, height: 320 }, WIN, 20, first.above);
  assert.equal(grown.above, true);
  assert.equal(grown.y + 320, a.top - 4, 'it grows upward: the edge next to the button stays put');
  // opened below with room, then grows past the bottom: below no longer fits, above does, so it moves (never overlaps)
  const b = btn(400);
  const f = placeMenu(at(b), { width: 240, height: 200 }, WIN);
  assert.equal(f.above, false);
  const g = placeMenu(at(b), { width: 240, height: 300 }, WIN, 20, f.above);
  assert.equal(g.above, true);
  assert.ok(g.y + 300 <= b.top);
  // it stays on its side while it still fits there
  const h = placeMenu(at(b), { width: 240, height: 230 }, WIN, 20, f.above);
  assert.equal(h.above, false);
});
