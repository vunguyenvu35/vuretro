import test from 'node:test';
import assert from 'node:assert/strict';
import { parseBlurSetting, blurOn, fadeOn, SlowFrames, watchReducedMotion, REDUCED_MOTION_QUERY } from './motion.js';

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
  for (let i = 0; i < n; i++, t += dt) level = sf.frame(t, focused);
  return { level, t };
}

test('UI-09-R28: five slow frames are not enough, six within 1.5 s raise the level to 1', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.frame(1000); // baseline: no delta yet
  let t = 1000;
  for (let i = 0; i < 5; i++) assert.equal(sf.frame((t += 50)), 0, `slow frame ${i + 1}`);
  assert.equal(sf.frame((t += 50)), 1, 'the 6th');
});

test('UI-09-R28: slow frames spread over more than 1.5 s do not count together', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.frame(1000);
  let t = 1000;
  // one slow frame every 350 ms (each a slow delta below the hidden limit): any 6 span 1.75 s
  for (let i = 0; i < 30; i++) sf.frame((t += 350));
  assert.equal(sf.level, 0);
});

test('UI-09-R28: fast frames never count', () => {
  const sf = new SlowFrames();
  sf.open(0);
  assert.equal(feed(sf, 1000, 300, 16.7).level, 0);
  assert.equal(feed(sf, 7000, 100, 40).level, 0, '40 ms exactly is not slow (over 40 is)');
});

test('UI-09-R28: the first 800 ms after Home opens are ignored', () => {
  const sf = new SlowFrames();
  sf.open(10_000);
  assert.equal(feed(sf, 10_000, 15, 50).level, 0, '15 slow frames during start-up (750 ms)');
  assert.equal(sf.level, 0);
});

test('UI-09-R28: a gap over 400 ms (hidden or blocked page) is not a slow frame', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.frame(1000);
  let t = 1000;
  for (let i = 0; i < 20; i++) sf.frame((t += 5000));
  assert.equal(sf.level, 0);
});

test('UI-09-R28: frames while the window has no focus are ignored, and the gap after refocus does not count', () => {
  const sf = new SlowFrames();
  sf.open(0);
  assert.equal(feed(sf, 1000, 20, 50, false).level, 0);
  sf.frame(3000, true);
  assert.equal(sf.frame(3050, true), 0, 'one slow delta only');
});

test('UI-09-R56: pause() forgets the last frame so the idle gap between motion windows is not measured', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.frame(1000);
  sf.pause();
  let level = 0;
  let t = 2000;
  for (let i = 0; i < 3; i++) level = sf.frame((t += 30)); // 30 ms: fine, and the first one has no delta
  assert.equal(level, 0);
});

test('UI-09-R55: level 2 needs a second run of 6 slow frames at least 1 s after level 1', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.frame(1000);
  let t = 1000;
  for (let i = 0; i < 6; i++) sf.frame((t += 50));
  assert.equal(sf.level, 1);
  // slow frames right after level 1 (within 1 s) do not count towards level 2
  for (let i = 0; i < 10; i++) sf.frame((t += 50));
  assert.equal(sf.level, 1, '500 ms later: still 1');
  t += 1000; // settle
  sf.pause();
  sf.frame((t += 20));
  for (let i = 0; i < 5; i++) sf.frame((t += 50));
  assert.equal(sf.level, 1, '5 slow frames: not yet');
  sf.frame((t += 50));
  assert.equal(sf.level, 2, 'the 6th');
});

test('UI-09-R28: the level never drops and never passes 2', () => {
  const sf = new SlowFrames();
  sf.open(0);
  sf.frame(1000);
  let t = 1000;
  for (let i = 0; i < 6; i++) sf.frame((t += 50));
  const after1 = sf.level;
  assert.equal(after1, 1);
  t += 2000;
  sf.pause();
  for (let i = 0; i < 400; i++) sf.frame((t += 16));
  assert.equal(sf.level, 1, 'smooth frames do not bring the blur back');
  t += 2000;
  sf.pause();
  sf.frame((t += 20));
  for (let i = 0; i < 100; i++) sf.frame((t += 50));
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
