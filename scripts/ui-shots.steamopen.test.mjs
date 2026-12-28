// STEAM-STARTING-1: the scenarios of the card "Opening Steam…" and how their measurements are judged (screen spec 9).
import test from 'node:test';
import assert from 'node:assert/strict';
import { listScenarios, expandScenarios, bootUrl } from './ui-shots.lib.mjs';
import { STEAM_OPENING_SCENARIOS, openingProblems } from './ui-shots.steamopen.mjs';

test('the scenarios are registered, and each boots on its mock route', () => {
  for (const n of STEAM_OPENING_SCENARIOS) assert.ok(listScenarios().includes(n), n);
  const { list } = expandScenarios(['library:steam-opening', 'home:steam-opening', 'library:steam-opening:notice']);
  assert.deepEqual(list.map((s) => bootUrl('http://x', s)), ['http://x/#library,steamopen=cold', 'http://x/#home,steamplay=w1,steamopen=cold', 'http://x/#library,steamopen=cold,leftover']);
});

const box = (left, top, width, height) => ({ left, top, width, height, right: left + width, bottom: top + height });
const win = { width: 1280, height: 800 };
const lib = { home: false, win, side: 224, card: box(244, 670, 350, 110), x: box(555, 683, 24, 24), title: box(259, 685.5, 100, 19), add: [box(12, 720, 150, 40), box(170, 720, 40, 40)], height: 110 };

test('VSS-3, 4, 6: beside the sidebar, its size, its X, nothing of the sidebar covered', () => {
  assert.deepEqual(openingProblems(lib), []);
  assert.equal(openingProblems({ ...lib, card: box(20, 670, 350, 110) }).some((b) => b.includes('left')), true);
  assert.equal(openingProblems({ ...lib, card: box(20, 670, 350, 110) }).some((b) => b.includes('covers the sidebar')), true);
  assert.equal(openingProblems({ ...lib, card: box(244, 660, 350, 120) }).length, 1);
  assert.equal(openingProblems({ ...lib, x: box(560, 683, 24, 24) }).length, 1);
  assert.equal(openingProblems({ ...lib, x: box(555, 690, 24, 24) }).length, 1);
  assert.deepEqual(openingProblems({ ...lib, card: null }), ['the card is not drawn']);
});

test('VSS-5: on Home the slot above Play, over nothing', () => {
  const u = 0.7;
  const play = box(64, 700, 200, 60);
  const card = box(64, 700 - 24 * u - 97, 532, 97);
  const home = { home: true, win, u, slot: 532, play, more: box(280, 700, 60, 60), panel: null, frame: box(64, 100, 400, 300), card, x: box(596 - 16 * u - 28, card.top + 11, 28, 28), title: box(80, card.top + 14.5, 100, 21) };
  assert.deepEqual(openingProblems(home), []);
  assert.ok(openingProblems({ ...home, card: box(64, 640, 532, 97) }).some((b) => b.includes('covers Play')));
});
