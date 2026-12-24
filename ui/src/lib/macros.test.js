import test from 'node:test';
import assert from 'node:assert/strict';
import { gameKey, profilesOf, consoleGames, macroScopes, openingScope, editedMacroScope, macroHint } from './macros.js';

test('a game is found by its file name without extension, lower case, on any OS', () => {
  assert.equal(gameKey('/roms/neogeo/FSwords.zip'), 'fswords');
  assert.equal(gameKey('C:\\Games\\Neo Geo\\Garou.zip'), 'garou');
  assert.equal(gameKey('plain'), 'plain');
  assert.equal(gameKey('/x/.hidden'), '.hidden');
});

// the same names as KEYS in crates/controls/src/macros.rs: the page and the app agree (DEF-024)
test('the extension is cut once, whatever dots the name has', () => {
  for (const [path, key] of [
    ['/roms/Dr. Mario (U).nes', 'dr. mario (u)'],
    ['/roms/Super Mario Bros. 3 (U).nes', 'super mario bros. 3 (u)'],
    ['/roms/S.T.U.N. Runner (U) (v1.1).lnx', 's.t.u.n. runner (u) (v1.1)'],
    ['C:\\Games\\Mr. Do!.zip', 'mr. do!'],
    ['/roms/v1.2/FSwords.zip', 'fswords'],
    ['mslug2.zip', 'mslug2'],
    ['plain', 'plain'],
    ['/roms/.hidden', '.hidden'],
    ['/roms/game.', 'game'],
    ['/roms/POKÉMON.gb', 'pokémon'],
    ['/roms/ΑΓΩΝΑΣ Ñ.gb', 'αγωνας ñ'],
  ]) assert.equal(gameKey(path), key, path);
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

test('T-GONE-12: a chosen game, or a chosen system without games, that is no longer in the list reads as every game', () => {
  const choice = (overview, c) => editedMacroScope(macroScopes(overview), c);
  for (const c of ['', 'sys:snes', 'alpha', 'twin']) assert.equal(choice(library, c), c, `"${c}" is listed`);
  const gone = { systems: library.systems.map((s) => ({ ...s, game_count: s.id === 'snes' ? 0 : s.game_count })), games: library.games.filter((g) => g.system !== 'snes') };
  for (const c of ['sys:snes', 'alpha', 'twin']) assert.equal(choice(gone, c), '', c);
});

test('T-GONE-13: another console game with the same file name keeps the entry, with its own title', () => {
  const two = { ...library, games: [...library.games, { system: 'psx', title: 'Alpha Again', path: '/r/psx/alpha.chd' }] };
  const one = { ...two, games: two.games.filter((g) => g.path !== '/r/snes/alpha.sfc') };
  assert.equal(editedMacroScope(macroScopes(one), 'alpha'), 'alpha');
  assert.equal(macroScopes(one).find((o) => o.value === 'alpha').label, 'Alpha Again');
});

test('T-CWN-25 / T-CWN-26: the hint says what the choice covers, and speaks of Windows games with every game only', () => {
  assert.equal(macroHint('', ''), 'Available in all console games. Windows games use the controls set inside the game.');
  assert.equal(macroHint('sys:snes', 'Super Nintendo'), 'Played in every Super Nintendo game, together with the macros for every game.');
  assert.equal(macroHint('alpha', ''), 'Played together with the macros of its system and for every game.');
});
