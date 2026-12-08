// UI-09 W4 / R28 / R55: the slow-frame ladder, fed with synthetic rAF timestamps (tech-design.md section 3).
import test from 'node:test';
import assert from 'node:assert/strict';
import { SlowFrames, SLOW_FRAME_MS, SLOW_FRAMES_TO_RAISE, SLOW_WINDOW_MS, STARTUP_IGNORE_MS, HIDDEN_GAP_MS, LEVEL2_DELAY_MS } from './slowFrames.js';

// feed `n` frames starting at t with a given delta; returns the last level and the time
const feed = (s, t, n, dt, focused = true) => { let lvl = s.level; for (let i = 0; i < n; i++) { t += dt; lvl = s.push(t, focused); } return { t, lvl }; };
// a warmed-up object: opened at 0, start-up window over, one normal frame seen
const warm = () => { const s = new SlowFrames(); s.open(0); s.push(0); return { s, t: STARTUP_IGNORE_MS + 100 }; };

test('constants: 40 ms, six frames, 1.5 s, 800 ms start-up, 400 ms hidden gap, 1 s before level 2', () => {
  assert.equal(SLOW_FRAME_MS, 40);
  assert.equal(SLOW_FRAMES_TO_RAISE, 6);
  assert.equal(SLOW_WINDOW_MS, 1500);
  assert.equal(STARTUP_IGNORE_MS, 800);
  assert.equal(HIDDEN_GAP_MS, 400);
  assert.equal(LEVEL2_DELAY_MS, 1000);
});

test('smooth frames (16.7 ms) and frames of exactly 40 ms never raise the level', () => {
  const { s, t } = warm();
  s.push(t);
  assert.equal(feed(s, t, 300, 16.7).lvl, 0);
  assert.equal(feed(s, t + 6000, 100, 40).lvl, 0, 'exactly 40 ms is not slow (over 40 is)');
});

test('five slow frames give level 0; six within 1.5 s give level 1 (blur off)', () => {
  const { s, t } = warm();
  s.push(t);
  let r = feed(s, t, 5, 50);
  assert.equal(r.lvl, 0);
  r = feed(s, r.t, 1, 50);
  assert.equal(r.lvl, 1);
});

test('six slow frames spread over more than 1.5 s do not count', () => {
  const { s, t } = warm();
  s.push(t);
  assert.equal(feed(s, t, 6, 350).lvl, 0, 'first to last slow frame is 1.75 s');
});

test('slow frames separated by good frames still count while inside the 1.5 s window', () => {
  const { s, t0 } = (() => { const w = warm(); w.s.push(w.t); return { s: w.s, t0: w.t }; })();
  let t = t0, lvl = 0;
  for (let i = 0; i < 6; i++) { lvl = s.push((t += 50)); lvl = s.push((t += 16)); }
  assert.equal(lvl, 1);
});

test('level 2 (cross-fade off) needs a second run of six, starting at least 1 s after level 1; the level never drops', () => {
  const { s, t } = warm();
  s.push(t);
  let r = feed(s, t, 6, 50);
  assert.equal(r.lvl, 1);
  r = feed(s, r.t, 10, 50); // 500 ms: inside the 1 s hold, these do not count
  assert.equal(r.lvl, 1);
  r = feed(s, r.t, 20, 16);
  r = feed(s, r.t + 600, 6, 50); // the first frame has a 650 ms gap and is ignored: five slow
  assert.equal(r.lvl, 1, 'five are not six');
  r = feed(s, r.t, 1, 50);
  assert.equal(r.lvl, 2);
  assert.equal(feed(s, r.t, 500, 16).lvl, 2, 'smooth again, still 2');
  assert.equal(feed(s, r.t + 1e6, 100, 100).lvl, 2, 'never above 2');
});

test('the first 800 ms after open are ignored (first paint, decode)', () => {
  const s = new SlowFrames();
  s.open(1000);
  s.push(1000);
  let r = feed(s, 1000, 6, 100); // 1100..1600: inside start-up
  assert.equal(r.lvl, 0);
  r = feed(s, 1900, 6, 50);
  assert.equal(r.lvl, 1);
});

test('open() again keeps the level but restarts the start-up window and drops the previous timestamp', () => {
  const { s, t } = warm();
  s.push(t);
  assert.equal(feed(s, t, 6, 50).lvl, 1);
  s.open(100000);
  assert.equal(s.push(100000), 1);
  assert.equal(s.push(100500), 1, 'a long gap after open is not a slow frame');
  assert.equal(s.level, 1);
});

test('a gap over 400 ms (hidden or blocked page) and an unfocused window are not slow frames', () => {
  const { s, t } = warm();
  s.push(t);
  let lvl = 0, tt = t;
  for (let i = 0; i < 10; i++) lvl = s.push((tt += 401));
  assert.equal(lvl, 0);
  for (let i = 0; i < 10; i++) lvl = s.push((tt += 60), false);
  assert.equal(lvl, 0, 'unfocused');
  lvl = s.push((tt += 60), true);
  assert.equal(lvl, 0, 'the first focused frame after being unfocused has no valid delta');
});

test('resume() (a new motion window) drops the previous timestamp so the idle gap is not a slow frame, but earlier slow frames still count', () => {
  const { s, t } = warm();
  s.push(t);
  let tt = t;
  for (let i = 0; i < 5; i++) tt = feed(s, tt, 1, 50).t;
  s.resume();
  assert.equal(s.push(tt + 300), 0, 'no previous frame after resume');
  assert.equal(s.push(tt + 300 + 50), 1, 'five slow before + this slow one = six within 1.5 s');
});

test('timestamps going backwards are ignored', () => {
  const { s, t } = warm();
  s.push(t);
  assert.equal(feed(s, t, 3, -50).lvl, 0);
});
