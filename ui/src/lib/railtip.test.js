// UI-03 / UI-05: the rail tooltip's text, position and timing rules (docs/work/design/UI-03/screen-spec.md section 4).
import test from 'node:test';
import assert from 'node:assert/strict';
import { plural, tipLabel, splitTip, tipPlace, tipDelay, visiblePart, TIP_DELAY, TIP_GRACE, TIP_GAP, TIP_MARGIN } from './railtip.js';

test('the count is "N games", "1 game" for one, "0 games" for none', () => {
  assert.equal(plural(32), '32 games');
  assert.equal(plural(1), '1 game');
  assert.equal(plural(0), '0 games');
});

test('tipLabel: name, count, and "no core" for a system that cannot run yet', () => {
  assert.equal(tipLabel('Nintendo 64', 32), 'Nintendo 64 · 32 games');
  assert.equal(tipLabel('Recent', 1), 'Recent · 1 game');
  assert.equal(tipLabel('Sega Saturn', 12, 'no core'), 'Sega Saturn · 12 games · no core');
  assert.equal(tipLabel('Sega Saturn', 0, 'no core'), 'Sega Saturn · 0 games · no core');
});

test('splitTip: the name is bright, everything after the first " · " is dim', () => {
  assert.deepEqual(splitTip('Nintendo 64 · 32 games'), { name: 'Nintendo 64', rest: ' · 32 games' });
  assert.deepEqual(splitTip('Sega Saturn · 12 games · no core'), { name: 'Sega Saturn', rest: ' · 12 games · no core' });
  assert.deepEqual(splitTip('Open the sidebar · Ctrl/⌘ B'), { name: 'Open the sidebar', rest: ' · Ctrl/⌘ B' });
  assert.deepEqual(splitTip('Controls'), { name: 'Controls', rest: '' });
});

test('tipPlace: 8 px right of the rail, centred on the item, clamped inside the window with 8 px margins', () => {
  assert.equal(TIP_GAP, 8);
  assert.equal(TIP_MARGIN, 8);
  const base = { railRight: 64, w: 150, h: 30, vw: 1280, vh: 800 };
  assert.deepEqual(tipPlace({ ...base, item: { top: 200, bottom: 240 } }), { left: 72, top: 205 });
  // first row near the top: clamped to 8 px
  assert.deepEqual(tipPlace({ ...base, item: { top: 0, bottom: 20 } }), { left: 72, top: 8 });
  // bottom tile at the end of a 400 px window: clamped to 8 px above the bottom
  assert.deepEqual(tipPlace({ ...base, vh: 400, item: { top: 380, bottom: 420 } }), { left: 72, top: 362 });
  // a window narrower than rail + tooltip: kept 8 px inside the right edge
  assert.equal(tipPlace({ ...base, vw: 200, item: { top: 200, bottom: 240 } }).left, 42);
  // taller than the window: the top wins (the name is the point)
  assert.equal(tipPlace({ ...base, h: 500, vh: 400, item: { top: 100, bottom: 140 } }).top, 8);
});

test('tipDelay: 400 ms for a resting pointer, none while one is shown or within 300 ms of one hiding, none for the keyboard', () => {
  assert.equal(TIP_DELAY, 400);
  assert.equal(TIP_GRACE, 300);
  assert.equal(tipDelay({ via: 'pointer', visible: false, hiddenAt: 0, now: 10_000 }), 400);
  assert.equal(tipDelay({ via: 'pointer', visible: true, hiddenAt: 0, now: 10_000 }), 0);
  assert.equal(tipDelay({ via: 'pointer', visible: false, hiddenAt: 9_800, now: 10_000 }), 0);
  assert.equal(tipDelay({ via: 'pointer', visible: false, hiddenAt: 9_600, now: 10_000 }), 400);
  assert.equal(tipDelay({ via: 'focus', visible: false, hiddenAt: 0, now: 10_000 }), 0);
});

test('DEF-002 visiblePart: the item box cut by its scroll container; the whole box when there is no container', () => {
  const item = { top: 100, bottom: 136, left: 6, right: 58 };
  assert.deepEqual(visiblePart(item, null), item);
  // the 31 px list of the 400 px window shows the lower 20 px of a row that starts above it
  assert.deepEqual(visiblePart({ top: 90, bottom: 126, left: 6, right: 58 }, { top: 106, bottom: 137, left: 6, right: 58 }), { top: 106, bottom: 126, left: 6, right: 58 });
  // the row's upper part, below the list's top
  assert.deepEqual(visiblePart({ top: 120, bottom: 156, left: 6, right: 58 }, { top: 106, bottom: 137, left: 6, right: 58 }), { top: 120, bottom: 137, left: 6, right: 58 });
  // a row inside the list is whole
  assert.deepEqual(visiblePart(item, { top: 0, bottom: 800, left: 0, right: 64 }), item);
});

test('DEF-002 tipPlace: a half-hidden row gets the tooltip level with the part the list shows', () => {
  const base = { railRight: 64, w: 150, h: 30, vw: 1280, vh: 400 };
  const row = { top: 90, bottom: 126, left: 6, right: 58 }; // 20 px of it show: 106 to 126
  const list = { top: 106, bottom: 137, left: 6, right: 58 };
  assert.equal(tipPlace({ ...base, item: row }).top, 93); // the whole box would centre on 108
  assert.equal(tipPlace({ ...base, item: visiblePart(row, list) }).top, 101); // visible centre 116 -> 101
});
