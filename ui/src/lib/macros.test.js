import test from 'node:test';
import assert from 'node:assert/strict';
import { gameKey, profilesOf, consoleGames, macroScopes, openingScope } from './macros.js';

test('a game is found by its file name without extension, lower case, on any OS', () => {
  assert.equal(gameKey('/roms/neogeo/FSwords.zip'), 'fswords');
  assert.equal(gameKey('C:\\Games\\Neo Geo\\Garou.zip'), 'garou');
  assert.equal(gameKey('plain'), 'plain');
  assert.equal(gameKey('/x/.hidden'), '.hidden');
});

test('profiles of a game and the one in use, with defaults for an old config', () => {
  const cfg = { profiles: { fswords: [{ id: 'h', name: 'Haohmaru', macros: [] }] }, active: { fswords: 'h' } };
  assert.deepEqual(profilesOf(cfg, 'fswords'), { profiles: cfg.profiles.fswords, active: 'h' });
  assert.deepEqual(profilesOf(cfg, 'other'), { profiles: [], active: '' });
  assert.deepEqual(profilesOf({ global: [], games: {} }, 'x'), { profiles: [], active: '' });
  assert.deepEqual(profilesOf(null, 'x'), { profiles: [], active: '' });
});

// DEF-019: only the console runner plays macros (docs/03-design/SET-13/screen-spec.md, section 9.3)
const library = {
  systems: [
    { id: 'snes', name: 'Super Nintendo', game_count: 2 },
    { id: 'windows', name: 'PC (Windows)', game_count: 3 },
    { id: 'psx', name: 'PlayStation', game_count: 0 },
  ],
  games: [
    { system: 'windows', title: 'Twin for Windows', path: '/r/pc/Twin.zip' },
    { system: 'snes', title: 'Twin', path: '/r/snes/twin.sfc' },
    { system: 'windows', title: 'Zed for Windows', path: '/r/pc/other/TWIN.iso' },
    { system: 'snes', title: 'Alpha', path: '/r/snes/alpha.sfc' },
    { system: 'windows', title: 'Steam Game', path: 'steam:1', source: 'steam' },
  ],
};

test('T-CWN-14 / T-CWN-15: "Macros for" offers every game, the console systems that have games, then the console games by title', () => {
  assert.deepEqual(macroScopes(library), [
    { value: '', label: 'Every game', hint: 'global' },
    { value: 'sys:snes', label: 'All Super Nintendo games', hint: 'system' },
    { value: 'alpha', label: 'Alpha' },
    { value: 'twin', label: 'Twin' },
  ]);
});

test('T-CWN-18: a console game and Windows games with the same file name are one entry, the console one', () => {
  const twin = consoleGames(library).filter((g) => g.key === 'twin');
  assert.deepEqual(twin, [{ key: 'twin', title: 'Twin', system: 'snes' }]);
  assert.equal(openingScope(library, '/r/pc/Twin.zip'), '', 'the Windows one selected');
  assert.equal(openingScope(library, '/r/snes/twin.sfc'), 'twin', 'the console one selected');
});

test('T-CWN-16 / T-CWN-17: the page opens on the console game selected in the Library, else on every game', () => {
  assert.equal(openingScope(library, '/r/snes/alpha.sfc'), 'alpha');
  for (const p of ['/r/pc/other/TWIN.iso', 'steam:1', '/r/gone.sfc', null]) assert.equal(openingScope(library, p), '', String(p));
  assert.equal(openingScope(null, '/r/snes/alpha.sfc'), '');
});

test('T-CWN-20: with only Windows games the list is "Every game"', () => {
  const only = { systems: library.systems.filter((s) => s.id === 'windows'), games: library.games.filter((g) => g.system === 'windows') };
  assert.deepEqual(macroScopes(only).map((o) => o.label), ['Every game']);
  assert.deepEqual(macroScopes(null).map((o) => o.label), ['Every game']);
});
