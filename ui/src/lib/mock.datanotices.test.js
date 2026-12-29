// SEC-AUDIT-1.3: the stand-in for the data notices (`#data=<case>` and `globalThis.dataMock`) says what the real app says:
// dataNotices.contract.json is made by src-tauri/src/commands/data.rs, and the same course through the stand-in gives the same.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { DATA_CASES, dataPlayer } from './dataNotices.fixtures.js';

const contract = JSON.parse(readFileSync(new URL('./dataNotices.contract.json', import.meta.url), 'utf8'));

test('the course of the contract through the stand-in gives the same notices', () => {
  const d = dataPlayer();
  const steps = [
    () => {},
    () => (d.found('settings', 'unreadable'), d.found('library', 'part', { games: 2 })),
    () => (d.fail('settings', 'unreadable'), d.fail('settings', 'unreadable')),
    () => d.fail('library', 'cannotWrite'),
    () => d.save('library'),
    () => d.save('settings'),
  ];
  assert.equal(steps.length, contract.told.length);
  contract.told.forEach(({ what, notices }, i) => {
    steps[i]();
    assert.deepEqual(d.now(), notices, what);
  });
});

test('every case holds only what the contract knows, and all kinds and causes have a case', () => {
  const kinds = new Set();
  const whys = new Set();
  for (const [name, play] of Object.entries(DATA_CASES)) {
    const d = dataPlayer();
    play.start?.(d);
    d.now().start.forEach((n) => kinds.add(n.kind));
    play.later?.(d);
    const { start, unsaved } = d.now();
    unsaved.forEach((n) => whys.add(n.why));
    for (const n of [...start, ...unsaved]) assert.ok(contract.files.includes(n.file), name);
    for (const all of [start, unsaved]) assert.equal(new Set(all.map((n) => n.file)).size, all.length, `${name}: one for each file`);
  }
  assert.deepEqual([...kinds].sort(), [...contract.kinds].sort());
  assert.deepEqual([...whys].sort(), [...contract.whys].sort());
});

test('#data=full: the page asks, is told of the failed save, and later that it is saved', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  globalThis.location = { hash: '#library,data=full' };
  t.after(() => (delete globalThis.location, delete globalThis.dataMock));
  const m = await import('./mock.js?data=1');
  const events = [];
  const stop = m.mockDataNoticeListen((n) => events.push(n));
  assert.deepEqual((await m.mock.data_notices()).unsaved, []);
  t.mock.timers.tick(1_000);
  assert.deepEqual(events.map((n) => n.unsaved.map((u) => [u.why, u.tries])), [[['diskFull', 1]]]);
  assert.deepEqual(await m.mock.data_notices(), events[0]);
  globalThis.dataMock.fail('library', 'diskFull');
  globalThis.dataMock.save('library');
  assert.deepEqual(events.map((n) => n.seq), [1, 2, 3]);
  assert.equal(events[1].unsaved[0].id, events[0].unsaved[0].id);
  stop();
  globalThis.dataMock.fail('library', 'diskFull');
  assert.equal(events.length, 3);
});

test('without the hash all is well', async () => {
  const m = await import('./mock.js?data=2');
  assert.deepEqual(await m.mock.data_notices(), { seq: 0, start: [], unsaved: [] });
});
