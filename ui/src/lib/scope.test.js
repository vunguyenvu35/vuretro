// DEF-018, DEF-019: what "Applies to" offers on Settings and on Controls (docs/03-design/SET-13/screen-spec.md, sections 9.2 and 9.3).
import test from 'node:test';
import assert from 'node:assert/strict';
import { gameScope, parseScope, scopeOptions, editedScope } from './scope.js';

const overview = {
  systems: [{ id: 'neogeo', name: 'Neo Geo' }, { id: 'windows', name: 'PC (Windows)' }, { id: 'snes', name: 'Super Nintendo' }],
  games: [
    { system: 'snes', title: 'Console Game', path: '/r/a.sfc' },
    { system: 'windows', title: 'Disc Game', path: '/r/c.zip' },
    { system: 'windows', title: 'Steam Game', path: 'steam:1', source: 'steam' },
  ],
};
const WINDOWS = ['windows', gameScope('/r/c.zip'), gameScope('steam:1')];
const labels = (scope) => scopeOptions(overview, scope).map((o) => o.label);

test('T-SCP-1 / T-SCP-2 / T-SCP-11 / T-CWN-1: Settings and Controls offer All games, the systems in their order without PC (Windows), and the console game being edited', () => {
  assert.deepEqual(labels(''), ['All games', 'Neo Geo', 'Super Nintendo']);
  assert.deepEqual(labels(gameScope('/r/a.sfc')), ['All games', 'Neo Geo', 'Super Nintendo', 'Console Game']);
  for (const s of WINDOWS) assert.deepEqual(labels(s), ['All games', 'Neo Geo', 'Super Nintendo'], s);
});

test('T-CWN-1: the values and hints of the entries; before the library has loaded only All games', () => {
  assert.deepEqual(scopeOptions(overview, gameScope('/r/a.sfc')), [
    { value: '', label: 'All games', hint: 'general' },
    { value: 'neogeo', label: 'Neo Geo' },
    { value: 'snes', label: 'Super Nintendo' },
    { value: 'game:/r/a.sfc', label: 'Console Game', hint: 'this game' },
  ]);
  assert.deepEqual(scopeOptions(null, ''), [{ value: '', label: 'All games', hint: 'general' }]);
});

test('T-SCP-4 / T-CWN-3: a Windows choice reads as All games, any other choice as itself', () => {
  for (const s of WINDOWS) assert.equal(editedScope(s, overview), '', s);
  for (const s of ['', 'snes', gameScope('/r/a.sfc')]) assert.equal(editedScope(s, overview), s, s);
  assert.deepEqual(parseScope(editedScope('windows', overview)), { kind: 'all', id: '' });
});

test('T-SCP-9: the list shows systems, so a library with only Windows games changes nothing in it', () => {
  const only = { ...overview, games: overview.games.filter((g) => g.system === 'windows') };
  assert.deepEqual(scopeOptions(only, 'windows').map((o) => o.label), ['All games', 'Neo Geo', 'Super Nintendo']);
});
