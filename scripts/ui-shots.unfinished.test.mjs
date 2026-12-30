// WIZ-ARCHIVE-CRASH: the pure part of scripts/ui-shots.unfinished.mjs, and the mock it runs on (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { GROUP, NAME_TAKEN, NO_MARK, QUESTION, REFUSAL, UNFINISHED_SCENARIOS, placeProblems } from './ui-shots.unfinished.mjs';
import { bootUrl, expandScenarios, listScenarios } from './ui-shots.lib.mjs';
import { cleanCopy } from '../ui/src/lib/removal.js';
import { formatBytes } from '../ui/src/lib/layout.js';

test('the scenarios boot on the mock with an install that did not finish', () => {
  for (const name of UNFINISHED_SCENARIOS) {
    assert.ok(listScenarios().includes(name));
    assert.equal(bootUrl('http://x', expandScenarios([name]).list[0]), 'http://x/#library,unfinished');
  }
});

test('the mock has the row only when it is asked for, and notes what is cleaned', async () => {
  const load = async (hash, n) => {
    globalThis.location = { hash };
    try {
      return (await import(`../ui/src/lib/mock.js?unfinished=${n}`)).mock;
    } finally {
      delete globalThis.location;
    }
  };
  const rows = async (mock) => (await mock.storage_report()).items.filter((i) => i.group === 'unfinished');
  assert.deepEqual(await rows(await load('#library', 1)), []);
  const mock = await load('#library,unfinished', 2);
  const [row] = await rows(mock);
  assert.deepEqual([row.label, formatBytes(row.bytes)], [GROUP.name, GROUP.size]);
  const { buttons, ...words } = QUESTION;
  assert.deepEqual(cleanCopy(row, formatBytes), { ...words, confirmLabel: buttons[1], danger: true });
  globalThis.mockUnfinished.refusal = 'no';
  await assert.rejects(mock.clean_storage({ name: row.clean }), (e) => e === 'no');
  assert.equal((await rows(mock)).length, 1);
  globalThis.mockUnfinished.refusal = null;
  assert.equal(await mock.clean_storage({ name: row.clean }), row.bytes);
  assert.deepEqual(await rows(mock), []);
  assert.deepEqual(globalThis.mockUnfinished.cleaned, [row.clean, row.clean]);
});

test('the messages are those of the backend', () => {
  const rust = (file) => readFileSync(new URL(`../crates/library/src/adapters/${file}`, import.meta.url), 'utf8').replaceAll('\\"', '"');
  assert.ok(rust('storage.rs').includes(REFUSAL));
  assert.ok(rust('wine_installer.rs').includes(NAME_TAKEN.replace('Sample Game', '{name}')));
  assert.ok(rust('wine_installer.rs').includes(NO_MARK.replace('the disk is full', '{reason}')));
});

test('VWC-3: a question out of the window, a button out of it, or a message that scrolls is a problem', () => {
  const r = (top, bottom) => ({ left: 10, right: 90, top, bottom });
  const good = { win: { w: 100, h: 100 }, dialog: r(5, 95), buttons: [r(80, 90), r(80, 90)], longer: 0 };
  assert.deepEqual(placeProblems(good), []);
  assert.equal(placeProblems({ ...good, dialog: r(-1, 95) }).length, 1);
  assert.equal(placeProblems({ ...good, buttons: [r(80, 90), r(95, 105)] }).length, 1);
  assert.equal(placeProblems({ ...good, longer: 1 }).length, 1);
});
