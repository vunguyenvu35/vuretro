// UI-PCART: which games to ask the backend for icons, and the mock's three states (icon, null, absent).
import test from 'node:test';
import assert from 'node:assert/strict';
import { iconWanted, iconPaths } from './pcIcons.js';
import { mock } from './mock.js';

const g = (system, path, blocked = null) => ({ system, path, blocked });

test('only Windows games that are not known yet are asked for; null (no icon) is an answer', () => {
  const games = [g('windows', 'a'), g('windows', 'b'), g('windows', 'c'), g('snes', 's')];
  assert.deepEqual(iconWanted(games, { a: 'data:x', b: null }).map((x) => x.path), ['c']);
});

test('a blocked Windows game is asked for too (its tile still shows the art)', () => {
  assert.deepEqual(iconWanted([g('windows', 'a', 'Wine missing')], {}).map((x) => x.path), ['a']);
});

test('iconPaths keeps the Windows games only, in order, once', () => {
  assert.deepEqual(iconPaths([g('windows', 'a'), g('gba', 'x'), g('windows', 'a'), g('windows', 'b')]), ['a', 'b']);
});

test('the mock mimics the three states: an icon, null, and absent', async () => {
  const out = await mock.get_pc_icons({ paths: ['/roms/pc/Sample Runner.zip', '/roms/pc/Sample Tycoon.zip', '/roms/pc/unknown.zip'] });
  assert.match(out['/roms/pc/Sample Runner.zip'], /^data:image\/png;base64,/);
  assert.equal(out['/roms/pc/Sample Tycoon.zip'], null);
  assert.equal('/roms/pc/unknown.zip' in out, false);
  assert.equal(await mock.generate_pc_icons({ games: [] }), undefined);
});

test('STEAM-1: a Steam game is never asked for an exe icon (it has no .pcgame entry)', () => {
  const games = [g('windows', 'steam:620'), g('windows', '/roms/pc/a.pcgame')];
  assert.deepEqual(iconWanted(games, {}).map((x) => x.path), ['/roms/pc/a.pcgame']);
});
