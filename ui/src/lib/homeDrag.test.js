// UI-32: dragging the Home shelf (DRG1-DRG10, DRG22, DRG23). Pure: no DOM, no Svelte.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DRAG_THRESHOLD, RUBBER_LIMIT, canDrag, targetIndex, trackOffset, IDLE, dragPress, dragMove, dragRelease, dragCancel, isDragging, viewIndex,
} from './homeDrag.js';

const P = 212; // u = 1 (homeLayout PITCH, UI-39); half a pitch 106 snaps, the rubber band's limit stays 122 (UI-39 section 6)
const t = (dx, over = {}) => targetIndex({ start: 10, dx, pitch: P, count: 100, ...over });

test('constants: 6 CSS px, the rubber band keeps its 122u limit when the pitch is 212u', () => {
  assert.equal(DRAG_THRESHOLD, 6);
  assert.ok(Math.abs(RUBBER_LIMIT * 212 - 122) < 1e-9);
});

test('canDrag: nothing to drag with 0 or 1 tile (DRG10)', () => {
  assert.equal(canDrag(0), false);
  assert.equal(canDrag(1), false);
  assert.equal(canDrag(2), true);
  assert.equal(canDrag(1000), true);
  assert.equal(canDrag(NaN), false);
  assert.equal(canDrag(undefined), false);
});

test('targetIndex: the BA examples at u = 1, start 10, 100 tiles (DRG6)', () => {
  assert.equal(t(0), 10);
  assert.equal(t(-105), 10);
  assert.equal(t(-106), 10); // tie goes to the start tile (DRG7)
  assert.equal(t(-107), 11);
  assert.equal(t(-318), 11); // 1.5 tiles: tie, toward the start
  assert.equal(t(-319), 12);
  assert.equal(t(250), 9);
  assert.equal(t(-1000), 15);
  assert.equal(t(2000), 1);
});

test('targetIndex: the tie rule is symmetric (drag right too)', () => {
  assert.equal(t(106), 10);
  assert.equal(t(107), 9);
  assert.equal(t(318), 9);
  assert.equal(t(319), 8);
});

test('targetIndex: the same at u = 0.70 (the desktop floor, pitch 148.4) and u = 0.5 (VD16, UI-39)', () => {
  const p70 = 212 * 0.7;
  const at = (dx, pitch) => targetIndex({ start: 10, dx, pitch, count: 100 });
  assert.equal(at(-74, p70), 10);
  assert.equal(at(-75, p70), 11);
  assert.equal(at(-222, p70), 11);
  assert.equal(at(-223, p70), 12);
  assert.equal(at(250, p70), 8);
  assert.equal(at(-52, 106), 10);
  assert.equal(at(-53, 106), 10); // the tie at u = 0.5
  assert.equal(at(-54, 106), 11);
});

test('targetIndex: clamped to the ends, no wrap (DRG10)', () => {
  assert.equal(targetIndex({ start: 0, dx: 500, pitch: P, count: 100 }), 0);
  assert.equal(targetIndex({ start: 99, dx: -500, pitch: P, count: 100 }), 99);
  assert.equal(targetIndex({ start: 0, dx: -1e6, pitch: P, count: 100 }), 99);
  assert.equal(targetIndex({ start: 99, dx: 1e6, pitch: P, count: 100 }), 0);
});

test('targetIndex: 0 or 1 tile, and bad numbers, give the start and never throw', () => {
  assert.equal(targetIndex({ start: 0, dx: -900, pitch: P, count: 1 }), 0);
  assert.equal(targetIndex({ start: 0, dx: -900, pitch: P, count: 0 }), 0);
  assert.equal(targetIndex({ start: 7, dx: -900, pitch: P, count: 0 }), 7);
  assert.equal(targetIndex({ start: 10, dx: NaN, pitch: P, count: 100 }), 10);
  assert.equal(targetIndex({ start: 10, dx: -500, pitch: 0, count: 100 }), 10);
  assert.equal(targetIndex({ start: 10, dx: -500, pitch: NaN, count: 100 }), 10);
  assert.equal(targetIndex({ start: 10, dx: Infinity, pitch: P, count: 100 }), 10);
});

test('targetIndex: never returns -0 and takes no speed or time (DRG8)', () => {
  assert.ok(Object.is(targetIndex({ start: 0, dx: -10, pitch: P, count: 100 }), 0));
  assert.ok(Object.is(targetIndex({ start: 0, dx: 10, pitch: P, count: 100 }), 0));
  // the same dx gives the same answer whatever else is on the object
  assert.equal(targetIndex({ start: 10, dx: -300, pitch: P, count: 100, speed: 5000, time: 1 }), targetIndex({ start: 10, dx: -300, pitch: P, count: 100 }));
});

test('trackOffset: equals dx inside the reachable range', () => {
  assert.equal(trackOffset({ start: 10, dx: -121, pitch: P, count: 100 }), -121);
  assert.equal(trackOffset({ start: 10, dx: 2000, pitch: P, count: 100 }), 2000);
  assert.equal(trackOffset({ start: 10, dx: 0, pitch: P, count: 100 }), 0);
  assert.equal(trackOffset({ start: 0, dx: -500, pitch: P, count: 100 }), -500);
});

test('trackOffset: the rubber band past the first tile (VD26 values at u = 1)', () => {
  const o = (x) => trackOffset({ start: 0, dx: x, pitch: P, count: 100 });
  const near = (a, b) => assert.ok(Math.abs(a - b) < 0.1, `${a} vs ${b}`);
  assert.equal(o(0), 0);
  near(o(10), 9.2);
  near(o(61), 40.7);
  near(o(122), 61);
  near(o(244), 81.3);
  near(o(488), 97.6);
  near(o(1220), 110.9);
});

test('trackOffset: the same past the last tile, mirrored', () => {
  const o = (x) => trackOffset({ start: 99, dx: -x, pitch: P, count: 100 });
  assert.ok(Math.abs(o(122) + 61) < 0.1);
  assert.ok(Math.abs(o(1220) + 110.9) < 0.1);
});

test('trackOffset: beyond an end of a start in the middle, the excess is what bends', () => {
  // start 2: 2 pitches to the first tile; dx = 2 pitches + 122 is 122 px of excess
  const v = trackOffset({ start: 2, dx: 2 * P + 122, pitch: P, count: 100 });
  assert.ok(Math.abs(v - (2 * P + 61)) < 0.1);
});

test('trackOffset: bounded by half a pitch, monotonic, scales with the pitch', () => {
  let last = -Infinity;
  for (const x of [0, 1, 10, 100, 500, 1000, 5000, 1e6]) {
    const v = trackOffset({ start: 0, dx: x, pitch: P, count: 100 });
    assert.ok(v >= last, 'monotonic');
    assert.ok(v < 122, `below the 122 limit at ${x}`);
    last = v;
  }
  assert.ok(122 - trackOffset({ start: 0, dx: 5000, pitch: P, count: 100 }) < 3);
  assert.ok(Math.abs(trackOffset({ start: 0, dx: 122 * 0.7, pitch: 212 * 0.7, count: 10 }) - 61 * 0.7) < 0.1);
});

test('trackOffset: 0 for fewer than 2 tiles, and no NaN for bad input', () => {
  assert.equal(trackOffset({ start: 0, dx: 100, pitch: P, count: 1 }), 0);
  assert.equal(trackOffset({ start: 0, dx: 100, pitch: P, count: 0 }), 0);
  assert.equal(trackOffset({ start: 0, dx: NaN, pitch: P, count: 5 }), 0);
  assert.equal(trackOffset({ start: 0, dx: 100, pitch: NaN, count: 5 }), 0);
});

// ---- the state machine --------------------------------------------------------------------------------------------
const press = (x = 500, over = {}) => dragPress(x, { start: 10, count: 100, pitch: P, ...over });

test('dragPress: pressed with the numbers kept; idle when there is nothing to drag', () => {
  const s = press();
  assert.equal(s.phase, 'pressed');
  assert.equal(s.x0, 500);
  assert.equal(s.start, 10);
  assert.equal(s.dx, 0);
  assert.equal(press(500, { count: 1 }).phase, 'idle');
  assert.equal(press(500, { count: 0 }).phase, 'idle');
  assert.equal(press(NaN).phase, 'idle');
  assert.equal(IDLE.phase, 'idle');
  assert.ok(Object.isFrozen(IDLE));
  assert.ok(Object.isFrozen(s));
});

test('dragMove: 5 px is still a press, 6 px is a drag, either direction (DRG1)', () => {
  assert.equal(dragMove(press(), 505).phase, 'pressed');
  assert.equal(dragMove(press(), 495).phase, 'pressed');
  assert.equal(dragMove(press(), 506).phase, 'dragging');
  assert.equal(dragMove(press(), 494).phase, 'dragging');
  assert.equal(dragMove(press(), 500).phase, 'pressed');
});

test('dragMove: dx counts from the press point, no jump at the threshold (DRG2)', () => {
  const s = dragMove(press(), 494);
  assert.equal(s.dx, -6);
  assert.equal(dragMove(s, 300).dx, -200);
});

test('dragMove: latched, it stays a drag when the pointer comes back (DRG9, DRG13)', () => {
  let s = dragMove(press(), 560);
  s = dragMove(s, 500);
  assert.equal(s.phase, 'dragging');
  assert.equal(s.dx, 0);
  assert.equal(dragRelease(s, 500).result.kind, 'drag');
});

test('dragMove: does not change the state it is given, ignores idle and non-finite x', () => {
  const s = press();
  dragMove(s, 900);
  assert.equal(s.phase, 'pressed');
  assert.equal(dragMove(IDLE, 900), IDLE);
  assert.equal(dragMove(s, NaN), s);
});

test('dragRelease: without crossing it is a click (DRG12)', () => {
  const r = dragRelease(press(), 503);
  assert.deepEqual(r.result, { kind: 'click' });
  assert.equal(r.state.phase, 'idle');
});

test('dragRelease: the x of the release counts, a quick move and release is a drag', () => {
  const r = dragRelease(press(), 500 - 300);
  assert.equal(r.result.kind, 'drag');
  assert.equal(r.result.index, 11); // 300 / 212 = 1.42
  assert.equal(r.result.changed, true);
});

test('dragRelease: the BA numbers through the machine', () => {
  const via = (x1) => dragRelease(dragMove(press(1000), x1), x1).result;
  assert.equal(via(1000 - 107).index, 11);
  assert.equal(via(1000 - 106).index, 10);
  assert.equal(via(1000 - 106).changed, false);
  assert.equal(via(1000 + 250).index, 9);
  assert.equal(via(1000 - 1000).index, 15);
});

test('dragRelease: idle gives none, and state is idle (DRG23: a release after a cancel does nothing)', () => {
  assert.deepEqual(dragRelease(IDLE, 10), { state: IDLE, result: { kind: 'none' } });
  const c = dragCancel(dragMove(press(), 300));
  assert.deepEqual(dragRelease(c.state, 300).result, { kind: 'none' });
});

test('dragCancel: back to the start tile, and says whether the threshold was crossed', () => {
  const d = dragCancel(dragMove(press(), 300));
  assert.equal(d.state.phase, 'idle');
  assert.equal(d.result.kind, 'cancel');
  assert.equal(d.result.index, 10);
  assert.equal(d.result.crossed, true);
  assert.equal(dragCancel(press()).result.crossed, false);
  assert.deepEqual(dragCancel(IDLE), { state: IDLE, result: { kind: 'none' } });
});

test('isDragging and viewIndex: the window follows the nearest tile, no churn at the release', () => {
  const p = press(1000);
  assert.equal(isDragging(p), false);
  assert.equal(viewIndex(IDLE), null);
  assert.equal(viewIndex(p), 10);
  const d = dragMove(p, 1000 - 400);
  assert.equal(isDragging(d), true);
  assert.equal(viewIndex(d), targetIndex(d));
  assert.equal(viewIndex(d), 12);
  assert.equal(dragRelease(d, 600).result.index, viewIndex(d));
});

test('a second press does not need a release (the shelf resets it): the machine just starts over', () => {
  const a = dragMove(press(500), 800);
  const b = press(100);
  assert.equal(b.phase, 'pressed');
  assert.equal(b.x0, 100);
  assert.equal(a.phase, 'dragging');
});
