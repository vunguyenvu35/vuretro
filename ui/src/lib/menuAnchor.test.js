import test from 'node:test';
import assert from 'node:assert/strict';
import { anchorFor } from './menuAnchor.js';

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
