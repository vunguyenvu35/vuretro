// SEC-AUDIT-1.3: the scenarios of the data notices are known by name and boot on a case that the stand-in has.
import test from 'node:test';
import assert from 'node:assert/strict';
import { bootUrl, expandScenarios } from './ui-shots.lib.mjs';
import { DATA_SCENARIOS, emptyProblems } from './ui-shots.datanotices.mjs';
import { DATA_CASES } from '../ui/src/lib/dataNotices.fixtures.js';

test('every scenario boots on a case of the mock', () => {
  const { list, error } = expandScenarios(DATA_SCENARIOS);
  assert.equal(error, undefined);
  assert.equal(new Set(list.map((s) => s.id)).size, DATA_SCENARIOS.length);
  for (const s of list) {
    const [, page, name] = /#(library|home|home,empty),data=(\w+)(?:,playing=demo)?$/.exec(bootUrl('', s)) ?? [];
    assert.ok(page && name in DATA_CASES, s.name);
  }
});

test('VDN-7: a card over a button, or nearer than 8 px, is found', () => {
  const button = (bottom) => ({ what: 'Try the demo', left: 400, right: 500, top: bottom - 50, bottom });
  const m = (bottom) => ({ win: { width: 1000, height: 640 }, u: 0.7, card: { left: 50, right: 946, top: 500, bottom: 608, width: 896, height: 108 }, welcome: [button(bottom)] });
  assert.deepEqual(emptyProblems(m(490)), []);
  assert.equal(emptyProblems(m(495)).length, 1);
  assert.equal(emptyProblems(m(520)).length, 1);
});
