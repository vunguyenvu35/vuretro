import test from 'node:test';
import assert from 'node:assert/strict';
import { shouldAnnounce, announceText, ANNOUNCE_AFTER_MS } from './updateNotice.js';

// The state in which everything holds on Home: the toast is due.
const ok = {
  pending: '9.9.9', announced: null, checkUpdates: true, loaded: true, view: 'home', homeState: 'shelf',
  firstFocusAgeMs: 2000, playing: false, overlayOpen: false, otherToast: false,
};
const go = (over = {}) => shouldAnnounce({ ...ok, ...over });
const yes = { announce: true, waitMs: null };
const no = { announce: false, waitMs: null };

test('UI-31-R83: the text is exactly "Update {version} available"', () => {
  assert.equal(announceText('9.9.9'), 'Update 9.9.9 available');
  assert.equal(announceText('1.2.3'), 'Update 1.2.3 available');
});

test('UI-31-R89: on Home with every condition true the toast is announced', () => {
  assert.deepEqual(go(), yes);
  assert.deepEqual(go({ homeState: 'empty-tab' }), yes);
  assert.equal(ANNOUNCE_AFTER_MS, 1500);
});

test('UI-31-R83: nothing found by the start-up check (pending null) is never announced', () => {
  assert.deepEqual(go({ pending: null }), no);
  assert.deepEqual(go({ pending: null, view: 'library' }), no);
});

test('UI-31-R86: with update checking off nothing is announced on any screen', () => {
  for (const view of ['home', 'library', 'settings']) assert.deepEqual(go({ checkUpdates: false, view }), no, view);
});

test('UI-31-R87: once announced, the same version is not announced again on any screen', () => {
  for (const view of ['home', 'library', 'settings']) assert.deepEqual(go({ announced: '9.9.9', view }), no, view);
});

test('UI-31-R87: a different version found later is announced', () => {
  assert.deepEqual(go({ announced: '9.9.8' }), yes);
});

test('UI-31-R89 (b): not before the library is loaded, on any screen', () => {
  for (const view of ['home', 'library', 'settings']) assert.deepEqual(go({ loaded: false, view }), no, view);
});

test('UI-31-R89 (b): on Home never while loading and never over the Welcome state', () => {
  assert.deepEqual(go({ homeState: 'loading' }), no);
  assert.deepEqual(go({ homeState: 'empty' }), no);
  assert.deepEqual(go({ homeState: null }), no);
});

test('UI-31-R89 (d, e): on Home a running or starting game, an open menu, search, rename or dialog, or another toast blocks it', () => {
  assert.deepEqual(go({ playing: true }), no);
  assert.deepEqual(go({ overlayOpen: true }), no);
  assert.deepEqual(go({ otherToast: true }), no);
});

test('UI-31-R89 (c): 1500 ms must have passed since the first tile was focused; a shorter age says how long to wait', () => {
  assert.deepEqual(go({ firstFocusAgeMs: 1499 }), { announce: false, waitMs: 1 });
  assert.deepEqual(go({ firstFocusAgeMs: 0 }), { announce: false, waitMs: 1500 });
  assert.deepEqual(go({ firstFocusAgeMs: 400 }), { announce: false, waitMs: 1100 });
  assert.deepEqual(go({ firstFocusAgeMs: 1500 }), yes);
});

test('UI-31-R89 (c): before the first tile has been focused there is nothing to wait for (no timer)', () => {
  assert.deepEqual(go({ firstFocusAgeMs: -1 }), no);
});

test('UI-31-R89: a blocking condition wins over a short age (no timer while blocked)', () => {
  assert.deepEqual(go({ firstFocusAgeMs: 100, playing: true }), no);
  assert.deepEqual(go({ firstFocusAgeMs: 100, otherToast: true }), no);
});

test('UI-31-R87/V134: on the Library, Settings and other views it needs only the loaded library', () => {
  for (const view of ['library', 'settings', 'cores', 'controls', 'macros', 'native']) {
    assert.deepEqual(go({ view, homeState: null, firstFocusAgeMs: -1, playing: true, overlayOpen: true, otherToast: true }), yes, view);
  }
});

test('UI-31-R87: leaving Home while the toast waits makes it due at once on the new screen', () => {
  assert.deepEqual(go({ firstFocusAgeMs: 300 }), { announce: false, waitMs: 1200 });
  assert.deepEqual(go({ firstFocusAgeMs: 300, view: 'library' }), yes);
});
