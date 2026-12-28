import test from 'node:test';
import assert from 'node:assert/strict';
import { gameMenuItems } from './gameMenu.js';

const steam = (extra = {}) => ({ path: 'steam:620', title: 'Portal 2', system: 'windows', source: 'steam', steam: { app_id: 620, playable: true }, favorite: false, blocked: null, imported: false, ...extra });
const calls = [];
const actions = new Proxy({}, { get: (_, name) => (...args) => calls.push([name, ...args]) });
const labels = (items) => items.map((i) => (i.separator ? '---' : i.label));
const find = (items, label) => items.find((i) => i.label === label);
const ABSENT = ['Apply patch…', 'Select…', 'Program and Windows settings…', 'Retry Windows components', 'Wine tools', 'Open folder', 'Remove from library…'];

test('VST-58: the Library menu of a Steam game', () => {
  const items = gameMenuItems(steam(), actions);
  assert.deepEqual(labels(items), ['Play', 'Add to favorites', 'Rename…', '---', 'Show in folder', 'Open Steam', '---', 'Uninstall in Steam…']);
  assert.equal(items[0].hint, '⏎');
  assert.equal(find(items, 'Add to favorites').hint, 'F');
  const u = find(items, 'Uninstall in Steam…');
  assert.equal(u.danger, true);
  assert.equal(u.hint, '⌫');
  assert.equal(u.disabled, false);
});

test('VST-59: the Home menu of a Steam game', () => {
  const items = gameMenuItems(steam(), actions, { home: true, baseFailed: true });
  assert.deepEqual(labels(items), ['Set a cover…', 'Add to favorites', 'Rename…', '---', 'Show in folder', 'Open Steam', '---', 'Uninstall in Steam…']);
  assert.equal(find(items, 'Uninstall in Steam…').danger, true);
});

test('VST-60: the rows that would act on the shared Windows or the files are absent', () => {
  for (const items of [gameMenuItems(steam(), actions, { baseFailed: true }), gameMenuItems(steam(), actions, { home: true, baseFailed: true })]) {
    for (const label of ABSENT) assert.equal(find(items, label), undefined, label);
  }
});

test('VST-61, VST-62b: open or updating locks the right rows; Open Steam stays', () => {
  const open = gameMenuItems(steam(), actions, { open: true });
  assert.equal(find(open, 'Uninstall in Steam…').disabled, true);
  assert.equal(find(open, 'Open Steam').disabled, false);
  const home = gameMenuItems(steam(), actions, { home: true, open: true });
  assert.equal(find(home, 'Uninstall in Steam…').disabled, true);
  const updating = gameMenuItems(steam({ blocked: 'Updating in Steam', steam: { app_id: 620, playable: false } }), actions);
  assert.equal(updating[0].label, 'Play (unavailable)');
  assert.equal(updating[0].disabled, true);
  assert.equal(find(updating, 'Open Steam').disabled, false);
  // locked by another open game (PLAY-LOCK-01): Open Steam starts no game
  const busy = gameMenuItems(steam(), actions, { busy: true });
  assert.equal(find(busy, 'Open Steam').disabled, false);
});

test('the Steam rows call their actions with the game', () => {
  calls.length = 0;
  const items = gameMenuItems(steam(), actions);
  find(items, 'Open Steam').action();
  find(items, 'Uninstall in Steam…').action();
  find(items, 'Show in folder').action();
  assert.deepEqual(calls.map((c) => c[0]), ['openSteam', 'uninstallSteam', 'reveal']);
  assert.equal(calls[1][1].path, 'steam:620');
});

test('STEAM-STARTING-1: while Steam opens the row says so and stays enabled', () => {
  for (const home of [false, true]) {
    let opening = true;
    const items = gameMenuItems(steam(), actions, { home, steamOpening: () => opening });
    assert.equal(find(items, 'Open Steam'), undefined);
    assert.equal(find(items, 'Opening Steam…').disabled, false);
    opening = false;
    assert.ok(find(items, 'Open Steam'), 'a menu that is open follows');
  }
});
