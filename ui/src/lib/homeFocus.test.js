import test from 'node:test';
import assert from 'node:assert/strict';
import { homeState, homeMove, firstFocus } from './homeFocus.js';

// top bar: 0 Back, 1 Games, 2 Recent, 3 Favorites, 4 Search, 5 Settings; selected tab = 2 (Recent)
const base = (over = {}) => homeState({ shelf: 10, topbar: 6, actions: 2, tabIndex: 2, ...over });

test('UI-09-R16: Home opens on the first tile', () => {
  const s = base();
  assert.equal(s.zone, 'shelf');
  assert.equal(s.index, 0);
  assert.equal(s.tile, 0);
});

test('UI-09-R17: in the shelf Left/Right step one tile, without wrapping', () => {
  let s = base();
  s = homeMove(s, 'right');
  assert.deepEqual([s.zone, s.index, s.tile], ['shelf', 1, 1]);
  s = homeMove(s, 'left');
  assert.equal(s.index, 0);
  assert.equal(homeMove(s, 'left').index, 0);
  const end = base({ tile: 9, index: 9 });
  assert.equal(homeMove(end, 'right').index, 9);
});

test('UI-09-R78: LB/RB jump 10 tiles in the shelf and stop at the ends', () => {
  const s = base({ shelf: 25 });
  assert.equal(homeMove(s, 'rb').index, 10);
  assert.equal(homeMove(homeMove(homeMove(s, 'rb'), 'rb'), 'rb').index, 24);
  assert.equal(homeMove(homeMove(s, 'rb'), 'lb').index, 0);
  assert.equal(homeMove(s, 'end').index, 24);
  assert.equal(homeMove(homeMove(s, 'end'), 'home').index, 0);
  assert.equal(homeMove(s, 'pagedown').index, 10);
});

test('UI-09-R18: Down from the shelf goes to Play, Up from Play returns to the last tile', () => {
  let s = homeMove(homeMove(homeMove(base(), 'right'), 'right'), 'right'); // tile 3
  s = homeMove(s, 'down');
  assert.deepEqual([s.zone, s.index], ['actions', 0]);
  assert.equal(s.tile, 3, 'the tile is remembered');
  s = homeMove(s, 'up');
  assert.deepEqual([s.zone, s.index, s.tile], ['shelf', 3, 3]);
});

test('UI-09-R18: Right/Left in the bottom row move between Play and "...", without wrapping', () => {
  let s = homeMove(base(), 'down');
  s = homeMove(s, 'right');
  assert.deepEqual([s.zone, s.index], ['actions', 1]);
  assert.equal(homeMove(s, 'right').index, 1);
  s = homeMove(s, 'left');
  assert.equal(s.index, 0);
  assert.equal(homeMove(s, 'left').index, 0);
});

test('UI-09-R18: Up from "..." goes to the last tile; Down in the bottom row stays', () => {
  let s = homeMove(homeMove(homeMove(base(), 'right'), 'down'), 'right');
  assert.equal(homeMove(s, 'down'), s);
  s = homeMove(s, 'up');
  assert.deepEqual([s.zone, s.index], ['shelf', 1]);
});

test('UI-09-R18: Up from the shelf goes to the selected tab', () => {
  const s = homeMove(base(), 'up');
  assert.deepEqual([s.zone, s.index], ['topbar', 2]);
});

test('UI-09-R18: in the top bar Left/Right walk the items without wrapping; Down returns to the current tile', () => {
  let s = homeMove(homeMove(homeMove(base(), 'right'), 'right'), 'up'); // tile 2 remembered
  assert.equal(s.zone, 'topbar');
  s = homeMove(s, 'right');
  assert.equal(s.index, 3);
  s = homeMove(homeMove(homeMove(s, 'right'), 'right'), 'right');
  assert.equal(s.index, 5);
  const last = s;
  s = homeMove(s, 'left');
  assert.equal(s.index, 4);
  assert.equal(homeMove(homeMove(homeMove(homeMove(homeMove(homeMove(last, 'left'), 'left'), 'left'), 'left'), 'left'), 'left').index, 0);
  s = homeMove(s, 'down');
  assert.deepEqual([s.zone, s.index, s.tile], ['shelf', 2, 2]);
  assert.equal(homeMove(homeMove(base(), 'up'), 'up').zone, 'topbar', 'nothing above the top bar');
});

test('UI-09-R18: from the top bar Down reaches the tile even after moving through several items', () => {
  let s = homeMove(base(), 'up');
  s = homeMove(s, 'left');
  s = homeMove(s, 'left');
  assert.equal(s.index, 0);
  s = homeMove(s, 'down');
  assert.deepEqual([s.zone, s.index], ['shelf', 0]);
});

test('UI-09-R21-D19: from an empty shelf any key lands on the selected tab, never on Back', () => {
  // the focus was on the shelf and the list became empty (a tab change, a filter): counts shrink, zone is stale
  const stale = { ...base(), counts: { topbar: 6, shelf: 0, actions: 0 }, tile: -1, index: -1 };
  for (const cmd of ['left', 'right', 'up', 'down', 'lb', 'rb']) {
    const s = homeMove(stale, cmd);
    assert.deepEqual([s.zone, s.index], ['topbar', 2], cmd); // tabIndex 2 = the selected tab (Recent), not Back (0)
  }
  assert.equal(homeState({ shelf: 0, topbar: 6, actions: 0, tabIndex: 2 }).zone, 'topbar', 'a fresh state on an empty shelf starts in the top bar');
  assert.equal(homeState({ shelf: 0, topbar: 6, actions: 0, tabIndex: 2 }).index, 2, 'and on the selected tab');
});

test('UI-09-V98: an empty tab, the focus not in the strip: Down, Left, Right, Up each land on the selected tab', () => {
  for (const tabIndex of [1, 2, 3]) {
    const stale = { ...homeState({ shelf: 0, topbar: 6, actions: 0, tabIndex }), zone: 'shelf', index: -1 };
    for (const cmd of ['down', 'left', 'right', 'up']) {
      const s = homeMove(stale, cmd);
      assert.deepEqual([s.zone, s.index], ['topbar', tabIndex], `${cmd} with tab ${tabIndex}`);
    }
  }
  // with the focus already in the strip Left/Right keep walking the strip (the tabs stay focusable)
  const inStrip = homeState({ shelf: 0, topbar: 6, actions: 0, tabIndex: 2, index: 2 });
  assert.equal(homeMove(inStrip, 'left').index, 1);
  assert.equal(homeMove(inStrip, 'right').index, 3);
});

test('UI-09-R35: in the top bar of an empty tab the strip stays walkable', () => {
  let s = homeMove(base({ shelf: 0, actions: 0, tile: -1, index: -1 }), 'down');
  s = homeMove(s, 'right');
  assert.equal(s.index, 1);
  s = homeMove(s, 'down'); // nothing below: it must not lose the focus
  assert.equal(s.zone, 'topbar');
});

test('commands that are not moves (a, b) leave the state as it is', () => {
  const s = base();
  assert.equal(homeMove(s, 'a'), s);
  assert.equal(homeMove(s, 'b'), s);
});

test('homeMove does not change the state it was given', () => {
  const s = base();
  const before = JSON.stringify(s);
  homeMove(s, 'right');
  homeMove(s, 'down');
  assert.equal(JSON.stringify(s), before);
});

test('UI-09-R15: changing the sizes keeps the remembered tile inside the shelf', () => {
  const s = homeState({ shelf: 3, topbar: 6, actions: 2, tabIndex: 1, tile: 9 });
  assert.equal(s.tile, 2);
  assert.equal(homeState({ shelf: 0, topbar: 6, actions: 0, tabIndex: 1 }).tile, -1);
});

test('UI-09-R18: Up from the shelf lands on the selected tab; an out-of-range tab index lands on the first control', () => {
  assert.equal(homeMove(base(), 'up').index, 2);
  assert.equal(homeMove(base({ tabIndex: 6 }), 'up').index, 0, 'tabIndex == topbar count is out of range');
  assert.equal(homeMove(base({ tabIndex: -1 }), 'up').index, 0);
  assert.equal(homeMove(base({ tabIndex: 5 }), 'up').index, 5, 'the last control is in range');
});

test('UI-09-R21: Down does nothing from the buttons, Up from the top bar does nothing, and with no buttons Down from the shelf stays', () => {
  const buttons = homeMove(base(), 'down');
  assert.equal(buttons.zone, 'actions');
  assert.equal(homeMove(buttons, 'down'), buttons);
  const top = homeMove(base(), 'up');
  assert.equal(homeMove(top, 'up'), top);
  const none = base({ actions: 0 });
  assert.equal(homeMove(none, 'down'), none);
});

test('UI-09-R17: top bar and button row step one sideways, never past the ends; defaults make an empty shelf state', () => {
  let s = homeMove(base(), 'up'); // top bar, index 2
  s = homeMove(homeMove(homeMove(homeMove(s, 'right'), 'right'), 'right'), 'right');
  assert.equal(s.index, 5, 'stops at the last control');
  assert.equal(homeMove(s, 'right'), s);
  assert.equal(homeMove(homeMove(s, 'pageup'), 'home').zone, 'topbar', 'shelf-only keys do not move the top bar');
  const empty = homeState();
  assert.equal(empty.zone, 'topbar');
  assert.equal(empty.tile, -1);
});

// UI-31 R16, R80: where the first focus goes once the data is there (cold start opens Home before the overview arrives)
const ff = (over = {}) => firstFocus({ loading: false, noGames: false, hasTile: true, movedByUser: false, ...over });

test('UI-31-R16: with games the first focus is the first tile', () => {
  assert.equal(ff(), 'tile');
});

test('UI-31-R80: with no games the first focus is the first Welcome button', () => {
  assert.equal(ff({ noGames: true, hasTile: false }), 'welcome');
});

test('UI-31-D19: an empty tab (games exist, none shown) lands on the selected tab', () => {
  assert.equal(ff({ hasTile: false }), 'tab');
});

test('UI-31-V124: nothing is focused while the data is loading', () => {
  assert.equal(ff({ loading: true }), 'none');
  assert.equal(ff({ loading: true, noGames: true, hasTile: false }), 'none');
});

test('UI-31-V124: a focus the user already moved is left alone, in every state', () => {
  assert.equal(ff({ movedByUser: true }), 'none');
  assert.equal(ff({ movedByUser: true, noGames: true, hasTile: false }), 'none');
  assert.equal(ff({ movedByUser: true, hasTile: false }), 'none');
});
