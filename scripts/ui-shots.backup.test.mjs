// BACKUP-SAVES-SKIPPED-1: the pure part of scripts/ui-shots.backup.mjs (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { BACKUP_SCENARIOS, cardProblems, fitProblems, questionProblems, REFUSALS } from './ui-shots.backup.mjs';
import { expandScenarios, bootUrl, listScenarios } from './ui-shots.lib.mjs';

test('the scenarios boot on the mock that a backup can be told to', () => {
  for (const name of BACKUP_SCENARIOS) {
    assert.ok(listScenarios().includes(name));
    const [sc] = expandScenarios([name]).list;
    assert.equal(bootUrl('http://x', sc), `http://x/#library,backupmock${name.endsWith('-fits') ? ',steam=stopped,steamgames' : ''}`);
  }
});

test('VBK-21: a box too near the edge, or with a text that is too big, is a problem', () => {
  const good = { what: 'it', win: { w: 1000, h: 640 }, box: { left: 600, top: 20, right: 980, bottom: 620 }, over: { a: 0 } };
  assert.deepEqual(fitProblems(good), []);
  for (const change of [{ box: { ...good.box, top: 18 } }, { box: { ...good.box, bottom: 622 } }, { box: { ...good.box, right: 1001 } }, { over: { a: 1 } }]) {
    assert.equal(fitProblems({ ...good, ...change }).length, 1);
  }
});

test('VBK-21: a button out of the question, or over its message, is a problem', () => {
  const r = (top, bottom) => ({ left: 10, right: 90, top, bottom });
  const good = { dialog: r(0, 100), title: r(5, 15), msg: r(20, 60), buttons: [r(70, 90), r(70, 90)] };
  assert.deepEqual(questionProblems(good), []);
  assert.equal(questionProblems({ ...good, buttons: [r(70, 90), r(85, 105)] }).length, 1);
  assert.equal(questionProblems({ ...good, title: r(5, 25) }).length, 1);
});

test('VBK-20: no refusal speaks of permissions, of the raw error or of the backups folder', () => {
  for (const lines of [...REFUSALS.made, ...REFUSALS.restored]) assert.doesNotMatch(lines.join(' ').replaceAll('nothing was changed', ''), /permission denied|cannot create|backups”|"backups"/i);
});

test('what the backend can answer reaches the page of the mock', async () => {
  globalThis.location = { hash: '#library,backupmock' };
  try {
    const { mock } = await import('../ui/src/lib/mock.js?backup=1');
    assert.deepEqual((await mock.create_backup({ dest: '/x/b.zip' })).left_out, []);
    globalThis.mockBackup.made = 'no';
    await assert.rejects(mock.create_backup({ dest: '/x' }), (e) => e === 'no');
    globalThis.mockBackup.holds = { missing_more: 1 };
    assert.equal((await mock.inspect_backup({})).missing_more, 1);
  } finally {
    delete globalThis.location;
    delete globalThis.mockBackup;
  }
});

test('VBK-29: a card out of the window, with its X out of view, or with two names on one line, is a problem', () => {
  const r = (top, bottom) => ({ top, bottom });
  const good = { win: { height: 640 }, card: r(20, 620), parts: { '.x': r(30, 50) }, cards: 1, toasts: 0, names: ['a', 'b'], lineTops: 2 };
  assert.deepEqual(cardProblems(good), []);
  for (const change of [{ card: r(-1, 620) }, { parts: { '.x': r(5, 25) } }, { toasts: 1 }, { lineTops: 1 }]) assert.equal(cardProblems({ ...good, ...change }).length, 1);
});
