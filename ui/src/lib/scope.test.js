// DEF-018: what "Applies to" offers on Settings and on Controls (docs/03-design/SET-13/screen-spec.md, section 9.2).
import test from 'node:test';
import assert from 'node:assert/strict';
import { gameScope, parseScope, scopeOptions, settingsScope } from './scope.js';
import { hasGameSettings } from './settingsTabs.js';

const overview = {
  systems: [{ id: 'neogeo', name: 'Neo Geo' }, { id: 'windows', name: 'PC (Windows)' }, { id: 'snes', name: 'Super Nintendo' }],
  games: [
    { system: 'snes', title: 'Console Game', path: '/r/a.sfc' },
    { system: 'windows', title: 'Disc Game', path: '/r/c.zip' },
    { system: 'windows', title: 'Steam Game', path: 'steam:1', source: 'steam' },
  ],
};
const WINDOWS = ['windows', gameScope('/r/c.zip'), gameScope('steam:1')];
const labels = (scope, offers) => scopeOptions(overview, scope, offers).map((o) => o.label);

test('T-SCP-1 / T-SCP-2: Settings offers All games, the systems in their order without PC (Windows), and the console game being edited', () => {
  assert.deepEqual(labels('', hasGameSettings), ['All games', 'Neo Geo', 'Super Nintendo']);
  assert.deepEqual(labels(gameScope('/r/a.sfc'), hasGameSettings), ['All games', 'Neo Geo', 'Super Nintendo', 'Console Game']);
  for (const s of WINDOWS) assert.deepEqual(labels(s, hasGameSettings), ['All games', 'Neo Geo', 'Super Nintendo'], s);
});

test('T-SCP-11: Controls still offers every system and any game being edited, with the same values and hints', () => {
  assert.deepEqual(scopeOptions(overview, gameScope('steam:1')), [
    { value: '', label: 'All games', hint: 'general' },
    { value: 'neogeo', label: 'Neo Geo' },
    { value: 'windows', label: 'PC (Windows)' },
    { value: 'snes', label: 'Super Nintendo' },
    { value: 'game:steam:1', label: 'Steam Game', hint: 'this game' },
  ]);
  assert.deepEqual(labels(gameScope('/r/c.zip')).at(-1), 'Disc Game');
  assert.deepEqual(scopeOptions(null, ''), [{ value: '', label: 'All games', hint: 'general' }], 'before the library has loaded');
});

test('T-SCP-4: on Settings a Windows choice reads as All games, any other choice as itself', () => {
  for (const s of WINDOWS) assert.equal(settingsScope(s, overview), '', s);
  for (const s of ['', 'snes', gameScope('/r/a.sfc')]) assert.equal(settingsScope(s, overview), s, s);
  assert.deepEqual(parseScope(settingsScope('windows', overview)), { kind: 'all', id: '' });
});

test('T-SCP-9: the list shows systems, so a library with only Windows games changes nothing in it', () => {
  const only = { ...overview, games: overview.games.filter((g) => g.system === 'windows') };
  assert.deepEqual(scopeOptions(only, 'windows', hasGameSettings).map((o) => o.label), ['All games', 'Neo Geo', 'Super Nintendo']);
});
