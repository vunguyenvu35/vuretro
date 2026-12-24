// DEF-021: a game removed in the sample data leaves the list, as with the real backend, so the pages can be tried without it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mock } from './mock.js';

test('a removed game is not in the next overview, and its system counts one less', async () => {
  const before = await mock.get_overview();
  const count = (o, id) => o.systems.find((s) => s.id === id).game_count;
  const [one, two] = before.games.filter((g) => g.system === 'neogeo');
  await mock.remove_rom({ path: one.path });
  const after = await mock.get_overview();
  assert.deepEqual(after.games.map((g) => g.path), before.games.map((g) => g.path).filter((p) => p !== one.path));
  assert.equal(count(after, 'neogeo'), count(before, 'neogeo') - 1);
  await mock.remove_roms({ paths: [two.path] });
  assert.equal(count(await mock.get_overview(), 'neogeo'), 0);
  assert.equal(count(after, 'snes'), count(before, 'snes'));
});
