import test from 'node:test';
import assert from 'node:assert/strict';
import { viewFromHash, escapeTarget, shortcutLabel, HOME_ROW_LABEL, START_VIEW } from './shellNav.js';

const free = { view: 'home', origin: null, key: 'Escape', defaultPrevented: false, overlayOpen: false, inField: false };

test('UI-09-R2 (dev hash): #home opens Home, the other known hashes keep their views, anything else is nothing', () => {
  assert.equal(viewFromHash('home'), 'home');
  for (const v of ['library', 'cores', 'controls', 'macros', 'settings', 'native']) assert.equal(viewFromHash(v), v);
  for (const v of ['', 'nope', 'update', 'lateload', undefined]) assert.equal(viewFromHash(v), null, String(v));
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

// ---- UI-09 W3 step 5: what counts as "something is open" for Escape, now that Home has a search and a rename box ----
import { overlayOpen, inField } from './shellNav.js';

const none = { menu: false, confirm: false, dialog: false, wizard: false, capturing: false, view: 'home', homeSearch: false, homeRename: false };

test('UI-09-R4: nothing open means no overlay', () => {
  assert.equal(overlayOpen(none), false);
});

test('UI-09-R4: each existing overlay counts (menu, confirm box, About/Support, the PC wizard, a capture on Controls)', () => {
  for (const k of ['menu', 'confirm', 'dialog', 'wizard', 'capturing']) assert.equal(overlayOpen({ ...none, [k]: true }), true, k);
});

test('UI-09-R4-V65: Home\'s open search and its rename box count, but only on Home (a stale flag never blocks Escape elsewhere)', () => {
  assert.equal(overlayOpen({ ...none, homeSearch: true }), true);
  assert.equal(overlayOpen({ ...none, homeRename: true }), true);
  assert.equal(overlayOpen({ ...none, view: 'library', homeSearch: true }), false);
  assert.equal(overlayOpen({ ...none, view: 'settings', homeRename: true }), false);
});

test('UI-09-R4: inField is true inside a text field, a select or an open list, false on a button, on the page and for no target', () => {
  const el = (...matches) => ({ closest: (sel) => (matches.some((m) => sel.includes(m)) ? {} : null) });
  for (const m of ['input', 'textarea', 'select', '[role="listbox"]']) assert.equal(inField(el(m)), true, m);
  assert.equal(inField(el()), false);
  assert.equal(inField(null), false);
  assert.equal(inField({}), false);
});

test('UI-31-R7: the app starts on Home, and Home is a view the shell knows (the store starts from START_VIEW)', () => {
  assert.equal(START_VIEW, 'home');
  assert.equal(viewFromHash(START_VIEW), START_VIEW);
});

test('UI-31-R81: Escape on the start view still leads to the Library, and the Library has no Escape target', () => {
  assert.equal(escapeTarget({ ...free, view: START_VIEW }), 'library');
  assert.equal(escapeTarget({ ...free, view: 'library' }), null);
});
