import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DEFAULTS,
  OVERRIDABLE_FIELDS,
  SETTINGS_TABS,
  tabById,
  tabFields,
  overridableFields,
  hasGameSettings,
  showsScopeBar,
  showsReset,
  resetTabFields,
  parseTab,
  moveTab,
} from './settingsTabs.js';

const IDS = ['display', 'gameplay', 'sound', 'data', 'shortcuts', 'help'];
const GAME = ['display', 'gameplay', 'sound'];

test('REQ-SET-01: six tabs in the agreed order with their labels', () => {
  assert.deepEqual(SETTINGS_TABS.map((t) => t.id), IDS);
  assert.deepEqual(SETTINGS_TABS.map((t) => t.label), ['Display', 'Gameplay', 'Sound', 'Data', 'Shortcuts', 'Help']);
});

test('REQ-SET-07/10/12: only the three game tabs have the scope bar, reset and the Saved pill', () => {
  for (const t of SETTINGS_TABS) {
    const game = GAME.includes(t.id);
    assert.equal(t.kind, game ? 'game' : 'app', t.id);
    assert.equal(showsScopeBar(t.id), game, `scope bar on ${t.id}`);
    assert.equal(showsReset(t.id), game, `reset on ${t.id}`);
    assert.equal(t.saved, game, `saved pill on ${t.id}`);
    assert.ok(t.subtitle.trim().length > 0, `subtitle of ${t.id}`);
  }
  assert.equal(showsScopeBar('nope'), false);
  assert.equal(showsReset('nope'), false);
});

test('REQ-SET-12: game tabs say it applies next game start, app tabs do not', () => {
  for (const t of SETTINGS_TABS) assert.equal(/next time you start a game/i.test(t.subtitle), GAME.includes(t.id), t.id);
  assert.match(tabById('data').subtitle, /back up/i);
});

test('REQ-SET-03: every settings key is in exactly one game tab', () => {
  const seen = new Map();
  for (const id of GAME) {
    for (const f of tabFields(id)) {
      assert.ok(!seen.has(f), `${f} is in both ${seen.get(f)} and ${id}`);
      seen.set(f, id);
    }
  }
  assert.deepEqual([...seen.keys()].sort(), Object.keys(DEFAULTS).sort());
});

test('REQ-SET-03: the picture looks are on Display, nothing moved besides what the spec says', () => {
  assert.deepEqual(
    [...tabFields('display')].sort(),
    ['crt', 'fullscreen', 'integer_scale', 'lcd', 'scale2x', 'smooth', 'sync_display', 'window_scale'],
  );
  assert.deepEqual(
    [...tabFields('gameplay')].sort(),
    ['auto_coin', 'fast_forward', 'ff_sound', 'pause_on_blur', 'resume', 'rewind', 'rumble'],
  );
  assert.deepEqual([...tabFields('sound')].sort(), ['sound', 'volume']);
});

test('REQ-SET-03: app tabs and unknown ids have no fields', () => {
  for (const id of ['data', 'shortcuts', 'help', 'nope']) assert.deepEqual(tabFields(id), []);
});

test('REQ-SET-09: every field a system or game can override belongs to a game tab, and the tabs split them', () => {
  const all = GAME.flatMap((id) => overridableFields(id));
  assert.deepEqual([...all].sort(), [...OVERRIDABLE_FIELDS].sort());
  assert.equal(new Set(all).size, all.length);
  for (const f of OVERRIDABLE_FIELDS) assert.ok(f in DEFAULTS, f);
  assert.deepEqual([...overridableFields('display')].sort(), ['crt', 'integer_scale', 'lcd', 'scale2x', 'smooth', 'window_scale']);
  assert.deepEqual([...overridableFields('gameplay')].sort(), ['auto_coin', 'fast_forward', 'resume', 'rewind']);
  assert.deepEqual(overridableFields('sound'), ['sound']);
  assert.deepEqual(overridableFields('data'), []);
});

test('DEF-GAME-SETTINGS: with no tab (the Library details panel) every setting a game can override is offered', () => {
  assert.deepEqual([...overridableFields()].sort(), [...OVERRIDABLE_FIELDS].sort());
  assert.deepEqual(overridableFields('nope'), [], 'an unknown tab still has none');
});

test('DEF-GAME-SETTINGS: only the console runner reads these settings, so a Windows game has none', () => {
  assert.equal(hasGameSettings('windows'), false);
  for (const id of ['snes', 'neogeo', 'arcade', 'psx']) assert.equal(hasGameSettings(id), true, id);
});

test('REQ-SET-11: reset restores only the fields of its tab', () => {
  const current = { ...DEFAULTS, window_scale: 5, crt: true, volume: 20, sound: false, rewind: true };
  const afterSound = resetTabFields(current, 'sound', DEFAULTS);
  assert.equal(afterSound.volume, DEFAULTS.volume);
  assert.equal(afterSound.sound, DEFAULTS.sound);
  assert.equal(afterSound.window_scale, 5, 'Display kept');
  assert.equal(afterSound.crt, true);
  assert.equal(afterSound.rewind, true, 'Gameplay kept');
  const afterDisplay = resetTabFields(current, 'display', DEFAULTS);
  assert.equal(afterDisplay.window_scale, DEFAULTS.window_scale);
  assert.equal(afterDisplay.crt, false);
  assert.equal(afterDisplay.volume, 20);
  assert.equal(current.window_scale, 5, 'the input is not changed');
  assert.deepEqual(resetTabFields(current, 'data', DEFAULTS), current);
});

test('REQ-SET-13: parseTab keeps a valid id and falls back to display otherwise', () => {
  for (const id of IDS) assert.equal(parseTab(id), id);
  for (const bad of [null, undefined, '', 'nope', 3, {}, [], '__proto__', 'constructor', 'toString', 'Display']) {
    assert.equal(parseTab(bad), 'display', String(bad));
  }
});

test('REQ-SET-20: moveTab wraps, Home/End jump, other keys do not move', () => {
  assert.equal(moveTab('display', 'ArrowRight'), 'gameplay');
  assert.equal(moveTab('help', 'ArrowRight'), 'display');
  assert.equal(moveTab('display', 'ArrowLeft'), 'help');
  assert.equal(moveTab('sound', 'ArrowLeft'), 'gameplay');
  assert.equal(moveTab('sound', 'Home'), 'display');
  assert.equal(moveTab('sound', 'End'), 'help');
  for (const k of ['Enter', ' ', 'Tab', 'ArrowDown', 'a', '', undefined]) assert.equal(moveTab('sound', k), null, String(k));
  assert.equal(moveTab('nope', 'ArrowRight'), null);
});

test('DEFAULTS keep their values (moved out of Settings.svelte unchanged)', () => {
  assert.deepEqual(DEFAULTS, {
    window_scale: 2, sound: true, volume: 100, sync_display: true, pause_on_blur: false, crt: false, rewind: false,
    fast_forward: 4, ff_sound: false, resume: false, lcd: false, scale2x: false, integer_scale: false, smooth: false,
    fullscreen: false, rumble: true, auto_coin: false,
  });
});
