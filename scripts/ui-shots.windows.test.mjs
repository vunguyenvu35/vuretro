// DEF-019: the pure part of scripts/ui-shots.windows.mjs (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { keptProblems } from './ui-shots.windows.mjs';
import { expandScenarios, bootUrl } from './ui-shots.lib.mjs';

const before = { global: [{ id: 'g' }], systems: { windows: [{ id: 'w' }], snes: [] }, games: { 'steam:620': [{ id: 's' }] }, profiles: { 'steam:620': [{ id: 'p', name: 'P', macros: [] }] }, active: { 'steam:620': 'p' } };

test('T-CWN-19: everything saved for Windows must be in what the page sends, with the same values', () => {
  const after = structuredClone(before);
  after.global.push({ id: 'new' });
  after.systems.snes = [{ id: 'x' }];
  assert.deepEqual(keptProblems(before, after), []);
  for (const [part, key] of [['systems', 'windows'], ['games', 'steam:620'], ['profiles', 'steam:620'], ['active', 'steam:620']]) {
    const gone = structuredClone(after);
    delete gone[part][key];
    assert.equal(keptProblems(before, gone).length, 1, `${part}.${key} dropped`);
    const other = structuredClone(after);
    other[part][key] = part === 'active' ? 'q' : [];
    assert.equal(keptProblems(before, other).length, 1, `${part}.${key} changed`);
  }
  assert.equal(keptProblems(before, null).length, 1, 'nothing was saved');
});

test('the scenario opens the Library with a Steam game and saved Windows macros', () => {
  const [sc] = expandScenarios(['library:windows-macros']).list;
  assert.equal(bootUrl('http://x', sc), 'http://x/#library,steamgames,winmacros');
});
