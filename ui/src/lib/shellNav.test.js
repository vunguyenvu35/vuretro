import test from 'node:test';
import assert from 'node:assert/strict';
import { viewFromHash, escapeTarget, shortcutLabel, HOME_ROW_LABEL } from './shellNav.js';

const free = { view: 'home', origin: null, key: 'Escape', defaultPrevented: false, overlayOpen: false, inField: false };

test('UI-09-R2 (dev hash): #home opens Home, the other known hashes keep their views, anything else is nothing', () => {
  assert.equal(viewFromHash('home'), 'home');
  for (const v of ['cores', 'controls', 'macros', 'settings', 'native']) assert.equal(viewFromHash(v), v);
  for (const v of ['', 'library', 'nope', undefined]) assert.equal(viewFromHash(v), null, String(v));
});

test('UI-09-R4: Escape on Home with nothing open goes to the Library', () => {
  assert.equal(escapeTarget(free), 'library');
});

test('UI-09-R4: with a menu, dialog or search open, or a field focused, or the key already used, Escape is not Home\'s', () => {
  assert.equal(escapeTarget({ ...free, overlayOpen: true }), null);
  assert.equal(escapeTarget({ ...free, inField: true }), null);
  assert.equal(escapeTarget({ ...free, defaultPrevented: true }), null);
});

test('UI-09-R4: only the Escape key counts', () => {
  for (const key of ['Enter', 'Backspace', 'h', 'ArrowLeft']) assert.equal(escapeTarget({ ...free, key }), null, key);
});

test('UI-09-R5: Escape on Settings goes back to Home only when Settings was opened from Home', () => {
  assert.equal(escapeTarget({ ...free, view: 'settings', origin: 'home' }), 'home');
  assert.equal(escapeTarget({ ...free, view: 'settings', origin: null }), null);
  assert.equal(escapeTarget({ ...free, view: 'settings', origin: 'home', overlayOpen: true }), null);
});

test('UI-09-R1: Escape on the Library and every other screen keeps today\'s behaviour (no target)', () => {
  for (const view of ['library', 'native', 'cores', 'controls', 'macros']) assert.equal(escapeTarget({ ...free, view, origin: 'home' }), null, view);
});

test('UI-09-R2: the shortcut is written ⌘⇧H on macOS and Ctrl+Shift+H elsewhere, and the row is named "Home screen"', () => {
  assert.equal(shortcutLabel(true), '⌘⇧H');
  assert.equal(shortcutLabel(false), 'Ctrl+Shift+H');
  assert.equal(HOME_ROW_LABEL, 'Home screen');
});
