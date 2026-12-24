// DEF-021: the pure part of scripts/ui-shots.gone.mjs (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { goneProblems } from './ui-shots.gone.mjs';
import { expandScenarios, bootUrl } from './ui-shots.lib.mjs';

test('the three scenarios boot on the mock whose games can go', () => {
  for (const page of ['settings', 'controls', 'macros']) {
    const [sc] = expandScenarios([`library:gone-${page}`]).list;
    assert.equal(bootUrl('http://x', sc), 'http://x/#library,gonegames');
  }
});

test('T-GONE-3: what the card showed at any moment is checked, not only the last text', () => {
  const names = ['All games', 'Sample'];
  assert.deepEqual(goneProblems(['Sample', 'All games'], names), []);
  for (const bad of ['Choose…', '/roms/snes/adventure.sfc', 'adventure', 'steam:620']) assert.equal(goneProblems(['Sample', bad, 'All games'], names).length, 1, bad);
});
