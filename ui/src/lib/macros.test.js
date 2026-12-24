import test from 'node:test';
import assert from 'node:assert/strict';
import { gameKey, profilesOf } from './macros.js';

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
