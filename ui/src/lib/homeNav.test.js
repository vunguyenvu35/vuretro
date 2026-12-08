import test from 'node:test';
import assert from 'node:assert/strict';
import { backTarget, settingsOriginFor } from './homeNav.js';

test('UI-09-R4: Esc and B on Home go back to the Library', () => {
  assert.equal(backTarget('home', null), 'library');
  assert.equal(backTarget('home', 'home'), 'library');
});

test('UI-09-R5: Settings opened from Home goes back to Home', () => {
  assert.equal(backTarget('settings', 'home'), 'home');
});

test('UI-09-R5: Settings opened from anywhere else keeps today\'s behaviour (no target)', () => {
  assert.equal(backTarget('settings', null), null);
  assert.equal(backTarget('settings', undefined), null);
  assert.equal(backTarget('settings', 'library'), null);
});

test('other views have no back target of their own', () => {
  for (const v of ['library', 'native', 'cores', 'controls', 'macros']) assert.equal(backTarget(v, 'home'), null, v);
});

test('UI-09-R5: the Settings origin is recorded only when Settings is opened from Home', () => {
  assert.equal(settingsOriginFor('home'), 'home');
  for (const v of ['library', 'cores', 'controls', 'macros', 'native', 'settings', undefined]) assert.equal(settingsOriginFor(v), null, String(v));
});
