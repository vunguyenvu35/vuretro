import test from 'node:test';
import assert from 'node:assert/strict';
import { parseBlurSetting, blurOn, fadeOn, SlowFrames, watchReducedMotion, REDUCED_MOTION_QUERY } from './motion.js';
import { SlowFrames as SlowFramesW4, SLOW_FRAME_MS, HIDDEN_GAP_MS } from './slowFrames.js';

test('UI-09-R29: parseBlurSetting accepts auto, on, off and gives auto for anything else', () => {
  for (const v of ['auto', 'on', 'off']) assert.equal(parseBlurSetting(v), v);
  for (const v of [undefined, null, '', 'ON', 'yes', 3, {}]) assert.equal(parseBlurSetting(v), 'auto');
});

test('UI-09-R29: blurOn truth table (setting x reduced motion x slow level)', () => {
  for (const reduced of [false, true]) for (const level of [0, 1, 2]) {
    assert.equal(blurOn('on', reduced, level), true, `on, ${reduced}, ${level}: On overrides everything`);
    assert.equal(blurOn('off', reduced, level), false, `off, ${reduced}, ${level}`);
  }
  assert.equal(blurOn('auto', false, 0), true);
  assert.equal(blurOn('auto', true, 0), false, 'reduced motion drops the blur');
  assert.equal(blurOn('auto', false, 1), false, 'slow frames drop the blur');
  assert.equal(blurOn('auto', false, 2), false);
  assert.equal(blurOn('auto', true, 2), false);
  assert.equal(blurOn('garbage', false, 0), true, 'an unknown setting is Auto');
  assert.equal(blurOn(undefined, true, 0), false);
});

test('UI-09-R53 and R55: fadeOn is off with reduced motion and at slow level 2 only', () => {
  assert.equal(fadeOn(false, 0), true);
  assert.equal(fadeOn(false, 1), true, 'level 1 drops the blur first, not the fade');
  assert.equal(fadeOn(false, 2), false);
  assert.equal(fadeOn(true, 0), false);
  assert.equal(fadeOn(true, 2), false);
});

/** Feed `n` frames `dt` ms apart from `t0`; returns the last level and the time after the last frame. */
function feed(sf, t0, n, dt, focused = true) {
  let level = sf.level;
  let t = t0;
  for (let i = 0; i < n; i++, t += dt) level = sf.push(t, focused);
  return { level, t };
}

test('UI-09-R28: motion.js re-exports the one SlowFrames of slowFrames.js', () => {
  assert.equal(SlowFrames, SlowFramesW4);
});

test('UI-09-R28: five slow frames are not enough, six within 1.5 s raise the level to 1', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(1000); // baseline: no delta yet
  let t = 1000;
  for (let i = 0; i < 5; i++) assert.equal(sf.push((t += 50)), 0, `slow frame ${i + 1}`);
  assert.equal(sf.push((t += 50)), 1, 'the 6th');
});

test('UI-09-R28: slow frames spread over more than 1.5 s do not count together', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(1000);
  let t = 1000;
  for (let i = 0; i < 30; i++) sf.push((t += 350)); // any 6 span 1.75 s
  assert.equal(sf.level, 0);
});

test('UI-09-R28: fast frames never count; 40 ms is not slow, 41 ms is', () => {
  const sf = new SlowFrames();
  sf.open(0);
  assert.equal(feed(sf, 1000, 300, 16.7).level, 0);
  assert.equal(feed(sf, 7000, 100, SLOW_FRAME_MS).level, 0, '40 ms exactly is not slow');
  const s2 = new SlowFrames();
  s2.open(0);
  assert.equal(feed(s2, 1000, 8, 41).level, 1, '41 ms frames count');
});

test('UI-09-R28: the first 800 ms after Home opens are ignored, and 800 ms exactly is judged', () => {
  const sf = new SlowFrames();
  sf.open(10_000);
  assert.equal(feed(sf, 10_000, 15, 50).level, 0, '15 slow frames during start-up (750 ms)');
  const edge = new SlowFrames();
  edge.open(0);
  edge.push(750);
  for (let i = 0; i < 5; i++) edge.push(800 + i * 50); // first delta at t = 800 is judged
  assert.equal(edge.level, 0);
  assert.equal(edge.push(1050), 1, 'the 6th slow frame, the first at exactly 800 ms');
});

test('UI-09-R28: with no open() call the start-up window runs from the first frame', () => {
  const sf = new SlowFrames();
  assert.equal(feed(sf, 50_000, 15, 50).level, 0, '750 ms of slow frames right after the first frame');
  assert.equal(feed(sf, 50_750, 10, 50).level, 1, 'then they count');
});

test('UI-09-R28: a gap over 400 ms (hidden or blocked page) is not a slow frame, 400 ms exactly is', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(1000);
  let t = 1000;
  for (let i = 0; i < 20; i++) sf.push((t += 5000));
  assert.equal(sf.level, 0);
  const edge = new SlowFrames();
  edge.open(0);
  edge.push(1000);
  for (let i = 1; i <= 5; i++) edge.push(1000 + i * 50);
  assert.equal(edge.push(1250 + HIDDEN_GAP_MS), 1, 'a 400 ms delta is the 6th slow frame, not hidden');
  const over = new SlowFrames();
  over.open(0);
  over.push(1000);
  for (let i = 1; i <= 5; i++) over.push(1000 + i * 50);
  assert.equal(over.push(1250 + HIDDEN_GAP_MS + 1), 0, '401 ms is hidden');
});

test('UI-09-R28: a clock that goes backwards is ignored', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(5000);
  let t = 5000;
  for (let i = 0; i < 3; i++) sf.push((t += 50)); // 3 slow
  sf.push(1000); // backwards: ignored, previous frame kept
  for (let i = 0; i < 2; i++) assert.equal(sf.push((t += 50)), 0);
  assert.equal(sf.push((t += 50)), 1, 'the backwards frame did not reset the run or count: the 6th slow frame raises');
});

test('UI-09-R28: frames while the window has no focus are ignored, and the gap after refocus does not count', () => {
  const sf = new SlowFrames();
  sf.open(0);
  assert.equal(feed(sf, 1000, 20, 50, false).level, 0);
  sf.push(3000, true);
  assert.equal(sf.push(3050, true), 0, 'one slow delta only');
});

test('UI-09-R56: resume() forgets the last frame so the idle gap between motion windows is not measured', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(1000);
  sf.resume();
  let level = 0;
  let t = 2000;
  for (let i = 0; i < 3; i++) level = sf.push((t += 30));
  assert.equal(level, 0);
});

test('UI-09-R55: level 2 needs a second run of 6 slow frames at least 1 s after level 1', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(1000);
  let t = 1000;
  for (let i = 0; i < 6; i++) sf.push((t += 50));
  assert.equal(sf.level, 1);
  const raised = t;
  // slow frames right after the raise (hold of 1 s) do not count towards level 2
  for (let i = 0; i < 10; i++) sf.push((t += 50));
  assert.equal(sf.level, 1, 'inside the hold: still 1');
  t = raised + 2000;
  sf.resume();
  sf.push((t += 20));
  for (let i = 0; i < 5; i++) sf.push((t += 50));
  assert.equal(sf.level, 1, '5 slow frames: not yet');
  sf.push((t += 50));
  assert.equal(sf.level, 2, 'the 6th');
});

test('UI-09-R55: the hold ends at exactly 1000 ms after the raise', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(1000);
  let t = 1000;
  for (let i = 0; i < 6; i++) sf.push((t += 50));
  const raised = t;
  assert.equal(sf.level, 1);
  sf.resume();
  sf.push(raised + 950); // baseline, no delta
  for (let i = 0; i < 5; i++) sf.push(raised + 1000 + i * 50); // first one exactly at +1000
  assert.equal(sf.level, 1);
  assert.equal(sf.push(raised + 1250), 2, 'run of 6 starting exactly at the end of the hold');
});

test('UI-09-R28: the 1.5 s window is inclusive: 6 slow frames spanning exactly 1500 ms raise, 1501 ms do not', () => {
  const run = (lastGap) => {
    const sf = new SlowFrames();
    sf.open(0);
    sf.push(1000); // baseline
    const times = [1300, 1600, 1900, 2200, 2500]; // five slow frames, 300 ms apart
    for (const x of times) sf.push(x);
    sf.push(1300 + 1200 + lastGap); // the 6th, span from the first = 1200 + lastGap
    return sf.level;
  };
  assert.equal(run(300), 1, 'span exactly 1500 ms');
  assert.equal(run(301), 0, 'span 1501 ms: the first slow frame has left the window');
});

test('UI-09-R28: the level never drops and never passes 2', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.push(1000);
  let t = 1000;
  for (let i = 0; i < 6; i++) sf.push((t += 50));
  assert.equal(sf.level, 1);
  t += 2000;
  sf.resume();
  for (let i = 0; i < 400; i++) sf.push((t += 16));
  assert.equal(sf.level, 1, 'smooth frames do not bring the blur back');
  t += 2000;
  sf.resume();
  sf.push((t += 20));
  for (let i = 0; i < 100; i++) sf.push((t += 50));
  assert.equal(sf.level, 2);
  assert.equal(feed(sf, t, 400, 16).level, 2);
});

/** A fake matchMedia whose result can be flipped. */
function fakeMedia(initial) {
  const listeners = new Set();
  const mql = {
    matches: initial,
    media: '',
    addEventListener: (type, fn) => type === 'change' && listeners.add(fn),
    removeEventListener: (type, fn) => type === 'change' && listeners.delete(fn),
  };
  const asked = [];
  return {
    mql,
    listeners,
    asked,
    matchMedia: (q) => (asked.push(q), mql),
    set(v) {
      mql.matches = v;
      [...listeners].forEach((fn) => fn({ matches: v }));
    },
  };
}

test('UI-09-R28 and R53: watchReducedMotion reads the media query and follows its change events', () => {
  const m = fakeMedia(false);
  const seen = [];
  const w = watchReducedMotion((v) => seen.push(v), m.matchMedia);
  assert.deepEqual(m.asked, [REDUCED_MOTION_QUERY]);
  assert.equal(REDUCED_MOTION_QUERY, '(prefers-reduced-motion: reduce)');
  assert.equal(w.matches(), false);
  m.set(true);
  assert.equal(w.matches(), true);
  m.set(false);
  assert.deepEqual(seen, [true, false]);
  w.stop();
  assert.equal(m.listeners.size, 0, 'the listener is removed');
  m.set(true);
  assert.deepEqual(seen, [true, false], 'nothing after stop');
});

test('watchReducedMotion works with no matchMedia (reads as motion allowed) and with an old-style MediaQueryList', () => {
  const none = watchReducedMotion(() => {}, undefined);
  assert.equal(none.matches(), false);
  none.stop();
  let handler = null;
  const old = { matches: true, addListener: (fn) => (handler = fn), removeListener: (fn) => { if (handler === fn) handler = null; } };
  const seen = [];
  const w = watchReducedMotion((v) => seen.push(v), () => old);
  assert.equal(w.matches(), true);
  handler({ matches: false });
  assert.deepEqual(seen, [false]);
  w.stop();
  assert.equal(handler, null);
});
