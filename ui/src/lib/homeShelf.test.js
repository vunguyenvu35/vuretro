import test from 'node:test';
import assert from 'node:assert/strict';
import { HOME_TABS, homeTabs, homeShelf, shelfMove, keepFocus, restoreFocus, rememberFocus, emptyFocusMemory, markerFor } from './homeShelf.js';

const DAY = 86400;
const NOW = 2_000_000_000;
const g = (title, extra = {}) => ({ path: `/roms/${title}.rom`, title, system: 'snes', last_played: 0, play_secs: 0, favorite: false, blocked: null, ...extra });
const ov = (games, systems = [{ id: 'snes', name: 'Super Nintendo', enabled: true }, { id: 'gba', name: 'Game Boy Advance', enabled: true }]) => ({ games, systems });
const titles = (list) => list.map((x) => x.title);

test('UI-09-R42: the tabs are Games, Recent, Favorites in that order', () => {
  assert.deepEqual(HOME_TABS.map((t) => t.label), ['Games', 'Recent', 'Favorites']);
  assert.deepEqual(HOME_TABS.map((t) => t.id), ['games', 'recent', 'favorites']);
});

test('UI-09-R79: "Recently added" is a tab only when some game carries added_at', () => {
  assert.deepEqual(homeTabs(ov([g('A'), g('B')])).map((t) => t.id), ['games', 'recent', 'favorites']);
  const withAdded = homeTabs(ov([g('A'), g('B', { added_at: NOW - DAY })]));
  assert.deepEqual(withAdded.map((t) => t.id), ['games', 'recent', 'favorites', 'added']);
  assert.equal(withAdded[3].label, 'Recently added');
  assert.deepEqual(homeTabs(null).map((t) => t.id), ['games', 'recent', 'favorites']);
});

test('UI-09-R10: Games = last played first, then never played A-Z, ties by title', () => {
  const o = ov([
    g('Zelda'),
    g('Mario', { last_played: 100 }),
    g('Alpha'),
    g('Zork', { last_played: 300 }),
    g('Ace', { last_played: 300 }),
  ]);
  assert.deepEqual(titles(homeShelf(o, 'games', '', NOW)), ['Ace', 'Zork', 'Mario', 'Alpha', 'Zelda']);
});

test('UI-09-R10: games of a switched-off system are hidden on every tab', () => {
  const o = ov(
    [g('Hidden', { system: 'gba', last_played: 5, favorite: true }), g('Shown', { last_played: 4, favorite: true })],
    [{ id: 'snes', name: 'S', enabled: true }, { id: 'gba', name: 'G', enabled: false }],
  );
  for (const tab of ['games', 'recent', 'favorites']) assert.deepEqual(titles(homeShelf(o, tab, '', NOW)), ['Shown'], tab);
});

test('UI-09-R10: Recent lists only games with a last played time, newest first', () => {
  const o = ov([g('Never'), g('Old', { last_played: 10 }), g('New', { last_played: 20 }), g('Clear', { play_secs: 500 })]);
  assert.deepEqual(titles(homeShelf(o, 'recent', '', NOW)), ['New', 'Old']);
});

test('UI-09-R10: Favorites keeps the Games order', () => {
  const o = ov([g('B', { favorite: true }), g('A', { favorite: true, last_played: 9 }), g('C', { last_played: 99 })]);
  assert.deepEqual(titles(homeShelf(o, 'favorites', '', NOW)), ['A', 'B']);
});

test('UI-09-R11: blocked games are on Games, Recent and Favorites like any other', () => {
  const o = ov([g('Stuck', { blocked: 'needs a core', last_played: 7, favorite: true })]);
  for (const tab of ['games', 'recent', 'favorites']) assert.deepEqual(titles(homeShelf(o, tab, '', NOW)), ['Stuck'], tab);
});

test('UI-09-R79: Recently added = added in the last 7 days, newest added first, ties by title', () => {
  const o = ov([
    g('Old', { added_at: NOW - 8 * DAY }),
    g('Mid', { added_at: NOW - 2 * DAY }),
    g('Fresh', { added_at: NOW - 60 }),
    g('Twin', { added_at: NOW - 2 * DAY }),
    g('Unknown'),
  ]);
  assert.deepEqual(titles(homeShelf(o, 'added', '', NOW)), ['Fresh', 'Mid', 'Twin']);
  assert.deepEqual(homeShelf(ov([g('A'), g('B')]), 'added', '', NOW), [], 'no field, no list');
});

test('UI-09-R43: the query is a case-insensitive "contains" on the title, within the tab', () => {
  const o = ov([g('Super Mario', { last_played: 1 }), g('Mario Kart'), g('Zelda', { last_played: 2 })]);
  assert.deepEqual(titles(homeShelf(o, 'games', 'MARIO', NOW)), ['Super Mario', 'Mario Kart']);
  assert.deepEqual(titles(homeShelf(o, 'recent', '  mario ', NOW)), ['Super Mario']);
  assert.deepEqual(homeShelf(o, 'games', 'nothing here', NOW), []);
});

test('an unknown tab or no overview gives the Games list or an empty one', () => {
  const o = ov([g('A')]);
  assert.deepEqual(titles(homeShelf(o, 'bogus', '', NOW)), ['A']);
  assert.deepEqual(homeShelf(null, 'games', '', NOW), []);
});

test('UI-09-R14: 1000 games are listed in well under 10 ms', () => {
  const games = Array.from({ length: 1000 }, (_, i) => g(`Game ${String(i).padStart(4, '0')}`, { last_played: i % 3 ? i : 0, favorite: i % 7 === 0 }));
  const o = ov(games);
  homeShelf(o, 'games', '', NOW); // warm up
  let best = Infinity;
  for (let k = 0; k < 5; k++) {
    const t = performance.now();
    homeShelf(o, 'games', '', NOW);
    best = Math.min(best, performance.now() - t);
  }
  assert.ok(best < 10, `took ${best} ms`);
});

test('UI-09-R17 and R78: shelfMove steps one, jumps 10, goes to the ends and never wraps', () => {
  assert.equal(shelfMove(5, 20, 'right'), 6);
  assert.equal(shelfMove(5, 20, 'left'), 4);
  assert.equal(shelfMove(5, 20, 'ArrowRight'), 6);
  assert.equal(shelfMove(5, 20, 'ArrowLeft'), 4);
  assert.equal(shelfMove(0, 20, 'left'), 0);
  assert.equal(shelfMove(19, 20, 'right'), 19);
  assert.equal(shelfMove(5, 20, 'pagedown'), 15);
  assert.equal(shelfMove(5, 20, 'PageDown'), 15);
  assert.equal(shelfMove(5, 20, 'rb'), 15);
  assert.equal(shelfMove(5, 20, 'pageup'), 0);
  assert.equal(shelfMove(15, 20, 'lb'), 5);
  assert.equal(shelfMove(15, 20, 'pagedown'), 19);
  assert.equal(shelfMove(7, 20, 'home'), 0);
  assert.equal(shelfMove(7, 20, 'End'), 19);
  assert.equal(shelfMove(0, 1, 'right'), 0);
});

test('UI-09-R21: shelfMove on an empty shelf gives -1, an unknown key leaves the index', () => {
  for (const k of ['left', 'right', 'home', 'end', 'pageup', 'pagedown']) assert.equal(shelfMove(0, 0, k), -1);
  assert.equal(shelfMove(3, 10, 'x'), 3);
  assert.equal(shelfMove(-1, 10, 'right'), 0, 'no focus yet: lands on the first tile');
});

const list = (...names) => names.map((n) => ({ path: `/p/${n}`, title: n }));

test('UI-09-R15: keepFocus follows the game by path', () => {
  const old = list('a', 'b', 'c', 'd');
  const next = list('c', 'a', 'b', 'd');
  assert.equal(keepFocus(old, next, '/p/b', 1), 2);
  assert.equal(keepFocus(old, next, '/p/d', 3), 3);
});

test('UI-09-R15: keepFocus goes to the neighbour when the game is gone', () => {
  const old = list('a', 'b', 'c', 'd');
  assert.equal(keepFocus(old, list('a', 'c', 'd'), '/p/b', 1), 1, 'the next one slides into its place');
  assert.equal(keepFocus(old, list('a', 'b', 'c'), '/p/d', 3), 2, 'the last one: the previous');
  assert.equal(keepFocus(old, list('d'), '/p/b', 1), 0);
  assert.equal(keepFocus(old, [], '/p/b', 1), -1);
  assert.equal(keepFocus([], list('a'), null, -1), 0, 'nothing was focused: the first');
});

test('UI-09-R75: keepFocus works out the old index from the old list when it is not given', () => {
  const old = list('a', 'b', 'c');
  assert.equal(keepFocus(old, list('a', 'c'), '/p/b'), 1);
});

test('UI-09-R16 and R78: restoreFocus starts on the first tile of Games, then restores tab and game', () => {
  const lists = { games: list('a', 'b', 'c'), recent: list('b'), favorites: [] };
  assert.deepEqual(restoreFocus(emptyFocusMemory(), lists), { tab: 'games', index: 0 });
  assert.deepEqual(restoreFocus(emptyFocusMemory(), { games: [], recent: [], favorites: [] }), { tab: 'games', index: -1 });
  let m = rememberFocus(emptyFocusMemory(), 'games', lists.games, 2);
  m = rememberFocus(m, 'recent', lists.recent, 0);
  assert.deepEqual(restoreFocus(m, lists), { tab: 'recent', index: 0 }, 'the last tab wins');
  assert.deepEqual(restoreFocus({ ...m, tab: 'games' }, lists), { tab: 'games', index: 2 });
});

test('UI-09-R78: restoreFocus uses the neighbour when the remembered game is gone, and the Games tab when the tab is gone', () => {
  const m = rememberFocus(emptyFocusMemory(), 'games', list('a', 'b', 'c', 'd'), 3);
  assert.deepEqual(restoreFocus(m, { games: list('a', 'b', 'c') }), { tab: 'games', index: 2 });
  const m2 = rememberFocus(emptyFocusMemory(), 'added', list('x'), 0);
  assert.deepEqual(restoreFocus(m2, { games: list('a', 'b') }), { tab: 'games', index: 0 });
});

test('rememberFocus does not change the memory it was given', () => {
  const m = emptyFocusMemory();
  const m2 = rememberFocus(m, 'games', list('a'), 0);
  assert.notEqual(m, m2);
  assert.deepEqual(m, emptyFocusMemory());
});

test('UI-09-R79: markerFor gives Continue to the first Games tile when it was played and is not blocked', () => {
  assert.equal(markerFor(g('A', { last_played: 5 }), true, NOW), 'Continue');
  assert.equal(markerFor(g('A', { last_played: 5 }), false, NOW), null);
  assert.equal(markerFor(g('A'), true, NOW), null, 'never played: no Continue');
  assert.equal(markerFor(g('A', { last_played: 5, blocked: 'x' }), true, NOW), null);
});

test('UI-09-R79: markerFor gives New for games added in the last 7 days; Continue wins on the first tile', () => {
  assert.equal(markerFor(g('A', { added_at: NOW - DAY }), false, NOW), 'New');
  assert.equal(markerFor(g('A', { added_at: NOW - 7 * DAY }), false, NOW), 'New');
  assert.equal(markerFor(g('A', { added_at: NOW - 7 * DAY - 1 }), false, NOW), null);
  assert.equal(markerFor(g('A', { added_at: 0 }), false, NOW), null);
  assert.equal(markerFor(g('A'), false, NOW), null, 'no field: never New');
  assert.equal(markerFor(g('A', { added_at: NOW - DAY, last_played: 3 }), true, NOW), 'Continue');
  assert.equal(markerFor(g('A', { added_at: NOW - DAY }), true, NOW), 'New', 'never played, first tile: New is still true');
});

test('UI-09-R78: PageUp and LB jump back 10 tiles and stop at the start', () => {
  for (const key of ['pageup', 'PageUp', 'lb']) {
    assert.equal(shelfMove(15, 30, key), 5, key);
    assert.equal(shelfMove(5, 30, key), 0, `${key} clamps at 0`);
  }
});

test('UI-09-R79: the 7-day edge is inclusive for the Recently added tab and for the New marker', () => {
  const o = ov([g('Edge', { added_at: NOW - 7 * DAY }), g('Over', { added_at: NOW - 7 * DAY - 1 })]);
  assert.deepEqual(titles(homeShelf(o, 'added', '', NOW)), ['Edge']);
  assert.equal(markerFor(g('Edge', { added_at: NOW - 7 * DAY }), false, NOW), 'New');
  assert.equal(markerFor(g('Over', { added_at: NOW - 7 * DAY - 1 }), false, NOW), null);
});
