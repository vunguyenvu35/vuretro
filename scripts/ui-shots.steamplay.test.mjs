// STEAM-1 slice 3: the Play-through-Steam scenarios of ui-shots (screen spec docs/03-design/STEAM-1/screen-spec.md 9).
import test from 'node:test';
import assert from 'node:assert/strict';
import { listScenarios, expandScenarios, bootUrl, quickExitHash } from './ui-shots.lib.mjs';
import { steamPlayHash, steamWaitProblems, STEAM_PLAY_SCENARIOS, STEAM_OPEN_SCENARIOS } from './ui-shots.steamplay.mjs';

const NAMES = ['library:steam-wait:w1', 'library:steam-wait:w2', 'library:steam-wait:w3', 'home:steam-wait', 'library:steam-failed', 'library:quick-exit:steam-game'];

test('the Steam Play scenarios are registered with their ids', () => {
  assert.deepEqual(STEAM_PLAY_SCENARIOS, NAMES.slice(0, 5));
  for (const n of NAMES) assert.ok(listScenarios().includes(n), n);
  const { list } = expandScenarios(NAMES);
  assert.deepEqual(list.map((s) => s.id), ['library-steam-wait-w1', 'library-steam-wait-w2', 'library-steam-wait-w3', 'home-steam-wait', 'library-steam-failed', 'library-quick-exit-steam-game']);
});

test('each boots on its mock route', () => {
  const { list } = expandScenarios(NAMES);
  assert.deepEqual(list.map(steamPlayHash), ['steamplay=w1', 'steamplay=w2', 'steamplay=w3', 'steamplay=w2', 'steamplay=issue-notSignedIn', null]);
  assert.deepEqual(list.map((s) => bootUrl('http://x', s)), [
    'http://x/#library,steamplay=w1',
    'http://x/#library,steamplay=w2',
    'http://x/#library,steamplay=w3',
    'http://x/#home,steamplay=w2',
    'http://x/#library,steamplay=issue-notSignedIn',
    'http://x/#library,quickexit=steamgame',
  ]);
  assert.equal(quickExitHash(list[5]), 'quickexit=steamgame');
  assert.equal(steamPlayHash({ kind: 'library', tab: 'menu' }), null);
});

const box = (left, top, width, height) => ({ left, top, width, height, right: left + width, bottom: top + height });

test('VST-34 / VST-35: off Home the card is 20 px from the left and the bottom, min(350, window - 40) wide', () => {
  const win = { width: 1280, height: 800 };
  assert.deepEqual(steamWaitProblems({ home: false, win, card: box(20, 800 - 20 - 181, 350, 181), focusKept: true }), []);
  const bad = steamWaitProblems({ home: false, win, card: box(30, 500, 320, 181), focusKept: false });
  assert.equal(bad.length, 4, bad.join('; '));
  assert.deepEqual(steamWaitProblems({ home: false, win: { width: 300, height: 800 }, card: box(20, 600, 260, 180), focusKept: true }), []);
});

test('VST-42 / VST-43: on Home the card is in the slot and covers nothing', () => {
  const win = { width: 1280, height: 800 };
  const u = 0.7;
  const play = box(64, 700, 200, 60);
  const card = box(64, play.top - 24 * u - 163.7, 532, 163.7);
  const ok = { home: true, win, u, slot: 532, play, more: box(280, 700, 60, 60), panel: null, frame: box(64, 100, 400, 300), bar: box(0, 0, 1280, 40), card, focusKept: true };
  assert.deepEqual(steamWaitProblems(ok), []);
  const bad = steamWaitProblems({ ...ok, card: box(64, 600, 532, 163.7) });
  assert.ok(bad.some((b) => b.includes('Play')), bad.join('; '));
});

// DEF-STEAM3-06: VST-61/61b on a Steam game started through Play (not a hand-set state)
test('the open-game scenarios are registered and boot on the Play routes', () => {
  const names = ['library:steam-open:wait', 'library:steam-open:playing', 'home:steam-open:wait'];
  assert.deepEqual(STEAM_OPEN_SCENARIOS, names);
  for (const n of names) assert.ok(listScenarios().includes(n), n);
  const { list } = expandScenarios(names);
  assert.deepEqual(list.map(steamPlayHash), ['steamplay=w1', 'steamplay=fast', 'steamplay=w1']);
  assert.deepEqual(list.map((s) => bootUrl('http://x', s)), [
    'http://x/#library,steamplay=w1',
    'http://x/#library,steamplay=fast',
    'http://x/#home,steamplay=w1',
  ]);
});
