// UI-40: the pure rules of Home's system filter (REQ-UI40-01, 02, 03, 05-09, 14-17, 19, 21, 22).
import test from 'node:test';
import assert from 'node:assert/strict';
import { homeShelf, homeTabs, markerFor, keepFocus, restoreFocus, rememberFocus, emptyFocusMemory } from './homeShelf.js';
import { systemChoices, systemMenuRows, showSystemControl, validSystem, systemButton, homeEmptyMessage, menuMove, indexAfterSystemChange } from './homeSystem.js';
import { overlayOpen } from './shellNav.js';

const DAY = 86400;
const NOW = 2_000_000_000;
const g = (title, system, extra = {}) => ({ path: `/roms/${system}/${title}.rom`, title, system, last_played: 0, play_secs: 0, favorite: false, blocked: null, ...extra });
const sys = (id, name, game_count, enabled = true) => ({ id, name, enabled, game_count });
const SYSTEMS = [sys('neogeo', 'Neo Geo', 2), sys('psx', 'PlayStation', 0), sys('windows', 'PC (Windows)', 1), sys('n64', 'Nintendo 64', 3, false), sys('snes', 'Super Nintendo', 1)];
const GAMES = [
  g('Brawler', 'neogeo', { last_played: 50, favorite: true, added_at: NOW - DAY }),
  g('Fighter', 'neogeo', { added_at: NOW - 2 * DAY }),
  g('Tycoon', 'windows', { last_played: 90, favorite: true, added_at: NOW - 3 * DAY }),
  g('Quest', 'snes', { last_played: 10 }),
  g('Hidden', 'n64', { last_played: 99, favorite: true }),
];
const OV = { games: GAMES, systems: SYSTEMS };
const titles = (l) => l.map((x) => x.title);

test('REQ-UI40-02: the choices are the enabled systems that have games, in the order of overview.systems, with their game_count', () => {
  assert.deepEqual(systemChoices(OV), [
    { id: 'neogeo', name: 'Neo Geo', count: 2 },
    { id: 'windows', name: 'PC (Windows)', count: 1 },
    { id: 'snes', name: 'Super Nintendo', count: 1 },
  ]);
  assert.deepEqual(systemChoices(null), []);
  assert.deepEqual(systemChoices({ games: [], systems: [] }), []);
});

test('REQ-UI40-02: the menu is All (with the total) first, then one row per choice', () => {
  const rows = systemMenuRows(OV);
  assert.deepEqual(rows[0], { id: null, name: 'All', count: 4 });
  assert.deepEqual(rows.slice(1).map((r) => r.id), ['neogeo', 'windows', 'snes']);
});

test('REQ-UI40-15: a game added to a new system makes the system appear; a system with its last game removed disappears', () => {
  const before = { games: GAMES, systems: SYSTEMS };
  const after = { games: [...GAMES, g('Racer', 'psx')], systems: SYSTEMS.map((s) => (s.id === 'psx' ? { ...s, game_count: 1 } : s)) };
  assert.deepEqual(systemChoices(before).map((c) => c.id), ['neogeo', 'windows', 'snes']);
  assert.deepEqual(systemChoices(after).map((c) => c.id), ['neogeo', 'psx', 'windows', 'snes']);
  const gone = { ...before, systems: SYSTEMS.map((s) => (s.id === 'snes' ? { ...s, game_count: 0 } : s)) };
  assert.deepEqual(systemChoices(gone).map((c) => c.id), ['neogeo', 'windows']);
});

test('REQ-UI40-19: the control is shown only with two or more systems that have games', () => {
  assert.equal(showSystemControl(OV), true);
  assert.equal(showSystemControl({ games: GAMES, systems: [sys('neogeo', 'Neo Geo', 2), sys('snes', 'S', 0)] }), false);
  assert.equal(showSystemControl({ games: [], systems: SYSTEMS.map((s) => ({ ...s, game_count: 0 })) }), false);
  assert.equal(showSystemControl({ games: GAMES, systems: [sys('neogeo', 'Neo Geo', 2), sys('snes', 'S', 1, false)] }), false);
  assert.equal(showSystemControl(null), false);
});

test('REQ-UI40-14, 19: a choice that is not in the list (no games, switched off, unknown, or fewer than two systems) is All', () => {
  assert.equal(validSystem(OV, 'windows'), 'windows');
  assert.equal(validSystem(OV, null), null);
  assert.equal(validSystem(OV, 'psx'), null, 'no games');
  assert.equal(validSystem(OV, 'n64'), null, 'switched off');
  assert.equal(validSystem(OV, 'nope'), null);
  assert.equal(validSystem(null, 'windows'), null);
  const one = { games: GAMES, systems: [sys('neogeo', 'Neo Geo', 2), sys('snes', 'S', 0)] };
  assert.equal(validSystem(one, 'neogeo'), null, 'the library fell to one system');
});

test('REQ-UI40-01, 25: the button reads "System: All", or only the name; its accessible name always has the prefix', () => {
  assert.deepEqual(systemButton(OV, null), { text: 'System: All', value: 'All', label: 'System: All', prefix: true });
  assert.deepEqual(systemButton(OV, 'windows'), { text: 'PC (Windows)', value: 'PC (Windows)', label: 'System: PC (Windows)', prefix: false });
  assert.equal(systemButton(OV, 'psx').label, 'System: All', 'a stale choice reads All');
});

test('REQ-UI40-05: with a system chosen every tab holds exactly the unfiltered games of that system, in the same order', () => {
  for (const tab of ['games', 'recent', 'favorites', 'added']) {
    const all = homeShelf(OV, tab, '', NOW);
    for (const s of ['neogeo', 'windows', 'snes']) {
      assert.deepEqual(titles(homeShelf(OV, tab, '', NOW, s)), titles(all.filter((x) => x.system === s)), `${tab} ${s}`);
    }
  }
  assert.deepEqual(titles(homeShelf(OV, 'favorites', '', NOW, 'neogeo')), ['Brawler']);
});

test('REQ-UI40-05: games of a switched-off system stay hidden, also when that system is asked for', () => {
  assert.deepEqual(homeShelf(OV, 'games', '', NOW, 'n64'), []);
});

test('REQ-UI40-07: search and system apply together', () => {
  assert.deepEqual(titles(homeShelf(OV, 'games', 'br', NOW, 'neogeo')), ['Brawler']);
  assert.deepEqual(titles(homeShelf(OV, 'games', 'br', NOW, 'windows')), []);
  assert.deepEqual(titles(homeShelf(OV, 'games', 'e', NOW, 'neogeo')), ['Brawler', 'Fighter']);
});

test('REQ-UI40-09: a null or missing system gives today\'s lists for every tab and query', () => {
  for (const tab of ['games', 'recent', 'favorites', 'added', 'unknown']) {
    for (const q of ['', 'e', 'zzz']) {
      assert.deepEqual(homeShelf(OV, tab, q, NOW, null), homeShelf(OV, tab, q, NOW), `${tab} "${q}"`);
      assert.deepEqual(homeShelf(OV, tab, q, NOW, undefined), homeShelf(OV, tab, q, NOW));
    }
  }
});

test('REQ-UI40-11: the tab set does not depend on the system', () => {
  assert.deepEqual(homeTabs(OV).map((t) => t.id), ['games', 'recent', 'favorites', 'added']);
});

test('REQ-UI40-08: Continue is the most recently played game of the chosen system; none when the system was never played', () => {
  const first = (s) => homeShelf(OV, 'games', '', NOW, s)[0];
  assert.equal(first(null).title, 'Tycoon');
  assert.equal(first('snes').title, 'Quest');
  assert.equal(markerFor(first('snes'), true, NOW), 'Continue');
  assert.equal(first('neogeo').title, 'Brawler', 'played game first in its system');
  const unplayed = { games: GAMES.map((x) => (x.system === 'neogeo' ? { ...x, last_played: 0, added_at: 0 } : x)), systems: SYSTEMS };
  const tile = homeShelf(unplayed, 'games', '', NOW, 'neogeo')[0];
  assert.equal(markerFor(tile, true, NOW), null);
});

test('REQ-UI40-21: after a system change the current game stays when it is listed, else the first tile; -1 for an empty list', () => {
  const list = homeShelf(OV, 'games', '', NOW, 'neogeo');
  assert.equal(indexAfterSystemChange(list, GAMES[1].path), 1);
  assert.equal(indexAfterSystemChange(list, GAMES[2].path), 0);
  assert.equal(indexAfterSystemChange(list, null), 0);
  assert.equal(indexAfterSystemChange([], GAMES[1].path), -1);
});

test('REQ-UI40-21: keepFocus and restoreFocus on filtered lists never leave the list; -1 only when empty', () => {
  const all = homeShelf(OV, 'games', '', NOW);
  const mine = homeShelf(OV, 'games', '', NOW, 'snes');
  for (let old = 0; old < all.length; old++) {
    const at = keepFocus(all, mine, all[old].path, old);
    assert.ok(at >= 0 && at < mine.length, `old ${old} gave ${at}`);
  }
  assert.equal(keepFocus(all, [], all[0].path, 0), -1);
  // the per-tab memory is reset by a system change: an emptied memory restores the first tile
  const memory = rememberFocus(emptyFocusMemory(), 'games', all, 3);
  const reset = { ...memory, at: {} };
  assert.deepEqual(restoreFocus(reset, { games: mine, recent: [], favorites: [] }), { tab: 'games', index: 0 });
  const stale = restoreFocus(memory, { games: mine, recent: [], favorites: [] });
  assert.ok(stale.index >= 0 && stale.index < mine.length);
});

test('REQ-UI40-17: the empty messages with a system carry its name; with All they are exactly today\'s', () => {
  const m = (o) => homeEmptyMessage({ tabLabel: 'Games', query: '', systemName: null, ...o });
  // today's strings (All)
  assert.deepEqual(m({ tab: 'favorites' }), { title: 'No favorites yet', line: 'Open the “…” menu on a game and choose Add to favorites.' });
  assert.deepEqual(m({ tab: 'recent' }), { title: 'Nothing played yet', line: 'Games you start show up here.' });
  assert.deepEqual(m({ tab: 'added' }), { title: 'Nothing new in the last 7 days', line: '' });
  assert.deepEqual(m({ tab: 'games' }), { title: 'No games to show', line: 'Check which systems are switched on in Settings.' });
  assert.deepEqual(m({ tab: 'games', tabLabel: 'Games', query: ' mar ' }), { title: 'No games match', line: 'Nothing in Games has “mar” in its name. Esc clears the search.' });
  // with a system
  const S = 'Neo Geo';
  assert.deepEqual(m({ tab: 'favorites', systemName: S }), { title: 'No favorites in Neo Geo', line: 'Open the “…” menu on a game and choose Add to favorites.' });
  assert.deepEqual(m({ tab: 'recent', systemName: S }), { title: 'Nothing played in Neo Geo yet', line: 'Games you start show up here.' });
  assert.deepEqual(m({ tab: 'added', systemName: S }), { title: 'Nothing new in Neo Geo in the last 7 days', line: '' });
  assert.deepEqual(m({ tab: 'games', systemName: S }), { title: 'No games in Neo Geo', line: 'Choose All in the System menu to see every game.' });
  assert.deepEqual(m({ tab: 'favorites', tabLabel: 'Favorites', query: 'mar', systemName: S }), { title: 'No games match', line: 'Nothing in Favorites for Neo Geo has “mar” in its name. Esc clears the search.' });
});

test('REQ-UI40-22: in the menu Up and Down move one row without wrapping, Home and End go to the ends, other keys stay', () => {
  assert.equal(menuMove(0, 4, 'down'), 1);
  assert.equal(menuMove(3, 4, 'down'), 3);
  assert.equal(menuMove(0, 4, 'up'), 0);
  assert.equal(menuMove(2, 4, 'up'), 1);
  assert.equal(menuMove(2, 4, 'home'), 0);
  assert.equal(menuMove(1, 4, 'end'), 3);
  assert.equal(menuMove(1, 4, 'left'), 1);
  assert.equal(menuMove(1, 4, 'right'), 1);
  assert.equal(menuMove(0, 0, 'down'), -1);
});

test('REQ-UI40-22: while the system menu is open Escape belongs to it, on Home only', () => {
  const none = { menu: false, confirm: false, dialog: false, wizard: false, capturing: false, view: 'home', homeSearch: false, homeRename: false, homeSystem: false };
  assert.equal(overlayOpen({ ...none, homeSystem: true }), true);
  assert.equal(overlayOpen({ ...none, view: 'library', homeSystem: true }), false);
  assert.equal(overlayOpen(none), false);
});

// Open question after UI-40: the menu's "All" count must equal the games on the All shelf, and a switched-off system is never offered.
test('"All" count equals the All shelf and a disabled system never appears in the menu', () => {
  const sys = (id, enabled, game_count) => ({ id, name: id.toUpperCase(), enabled, game_count });
  const game = (system, n) => ({ path: `/${system}/${n}`, title: `${system}${n}`, system });
  const overview = {
    systems: [sys('nes', true, 2), sys('psx', false, 3), sys('snes', true, 1), sys('gba', true, 0)],
    games: [game('nes', 1), game('nes', 2), game('psx', 1), game('psx', 2), game('psx', 3), game('snes', 1)],
  };
  const rows = systemMenuRows(overview);
  assert.equal(rows[0].count, homeShelf(overview, 'games').length);
  assert.equal(rows[0].count, 3);
  assert.ok(!rows.some((r) => r.id === 'psx'));
  assert.ok(!homeShelf(overview, 'games').some((g) => g.system === 'psx'));
  assert.equal(validSystem(overview, 'psx'), null);
  for (const r of rows.slice(1)) assert.equal(r.count, homeShelf(overview, 'games', '', 0, r.id).length, r.id);
});
