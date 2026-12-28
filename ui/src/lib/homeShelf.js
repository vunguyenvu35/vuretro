// Which games the Home shelf lists, in what order, and where the focus goes when the list changes.
// Pure, no DOM, no Tauri: `npm test` covers it. The visibility rule is the Library's own
// (`visibleGames`), so the two screens cannot disagree about which games exist.
import { visibleGames } from './library.js';

const DAY = 86400;

/** The tabs of the shelf, in order (R42). */
export const HOME_TABS = [
  { id: 'games', label: 'Games' },
  { id: 'recent', label: 'Recent' },
  { id: 'favorites', label: 'Favorites' },
];
const ADDED_TAB = { id: 'added', label: 'Recently added' };
const NEW_DAYS = 7;

/** The tabs to show: the optional "Recently added" only when some game carries `added_at` (R79). */
export function homeTabs(overview) {
  const has = !!overview?.games?.some((g) => g.added_at);
  return has ? [...HOME_TABS, ADDED_TAB] : HOME_TABS;
}

/**
 * The ordered games of a tab (R10). `now` is unix seconds, like `last_played`. Games: last
 * started first, then never played A-Z; Recent: only those started; Favorites: the Games order;
 * Recently added: added in the last 7 days, newest added first. Ties by title. `query` is the
 * Library's case-insensitive "contains" on the title (R43). An unknown tab is Games. `system` (UI-40) is a system id or
 * null = all: the tab, the query and the system are three narrowings applied together, and the order is the tab's own.
 */
export function homeShelf(overview, tab, query = '', now = Date.now() / 1000, system = null) {
  const filter = tab === 'recent' || tab === 'favorites' ? tab : 'all';
  const list = visibleGames(overview, { filter, query, system: system || null });
  if (tab !== 'added') return list;
  return list
    .filter((g) => g.added_at && now - g.added_at <= NEW_DAYS * DAY)
    .sort((a, b) => b.added_at - a.added_at || a.title.localeCompare(b.title));
}

/**
 * Where Home goes to show the open game `key` (PLAY-LOCK-01, screen spec 4.2): the first of the shelf as it is, Games with the
 * same search and system, Games with no search, Games with no search and no system that lists it, as { tab, query, system,
 * index }. Null when no shelf does: the demo, a native game, a game whose system is turned off.
 */
export function shelfHolding(overview, { tab, query, system }, key, now = Date.now() / 1000) {
  if (!overview || !key) return null;
  const steps = [{ tab, query, system }, { tab: 'games', query, system }, { tab: 'games', query: '', system }, { tab: 'games', query: '', system: null }];
  for (const at of steps) {
    const index = homeShelf(overview, at.tab, at.query, now, at.system).findIndex((g) => g.path === key);
    if (index >= 0) return { ...at, index };
  }
  return null;
}

const STEPS = {
  left: -1,
  arrowleft: -1,
  right: 1,
  arrowright: 1,
  pageup: -10,
  lb: -10,
  pagedown: 10,
  rb: 10,
};

/**
 * The index after `key` on a shelf of `count` tiles (R17, R78): Left/Right one tile, PageUp/PageDown
 * (or LB/RB) ten, Home/End the ends. It stops at the ends and never wraps; an empty shelf gives -1.
 * An unknown key leaves the index where it is.
 */
export function shelfMove(index, count, key) {
  if (count <= 0) return -1;
  const k = String(key).toLowerCase();
  const clamp = (i) => Math.min(count - 1, Math.max(0, i));
  if (k === 'home') return 0;
  if (k === 'end') return count - 1;
  if (!(k in STEPS)) return index;
  return clamp(index + STEPS[k]);
}

/**
 * Where the focus is in `newList` after the list changed (R15, R75): the same game by path; if it
 * is gone, the game now at its old place (the previous one when it was the last); -1 when empty.
 */
export function keepFocus(oldList, newList, path, oldIndex) {
  if (!newList.length) return -1;
  const at = newList.findIndex((g) => g.path === path);
  if (at >= 0) return at;
  let old = oldIndex;
  if (old === undefined || old === null) old = oldList.findIndex((g) => g.path === path);
  return Math.min(newList.length - 1, Math.max(0, old));
}

/** What Home remembers for the session (R78): the last tab and, per tab, the focused game. */
export const emptyFocusMemory = () => ({ tab: null, at: {} });

/** The memory after the focus rests on tile `index` of `list` in `tab`. Gives a new object. */
export function rememberFocus(memory, tab, list, index) {
  const game = list[index];
  const at = game ? { path: game.path, index } : memory.at[tab];
  return { tab, at: { ...memory.at, ...(at ? { [tab]: at } : {}) } };
}

/**
 * Tab and tile to show when Home opens (R16, R78): the first tile of Games on the first opening,
 * afterwards the remembered tab and game (its neighbour if it is gone). `lists` maps tab ids to
 * their current lists; a remembered tab that no longer exists falls back to Games.
 */
export function restoreFocus(memory, lists) {
  const tab = memory?.tab && lists[memory.tab] ? memory.tab : 'games';
  const list = lists[tab] ?? [];
  const seen = memory?.at?.[tab];
  const index = tab === memory?.tab && seen ? keepFocus([], list, seen.path, seen.index) : list.length ? 0 : -1;
  return { tab, index };
}

/**
 * The small text on a tile (R79): "Continue" on the first tile of Games when that game was played
 * and can run; "New" for a game added in the last 7 days (only when `added_at` exists). The first
 * tile's Continue wins over New: one chip per tile. `isFirst` is true only for the first tile of
 * the Games tab.
 */
export function markerFor(game, isFirst, now = Date.now() / 1000) {
  if (isFirst && game.last_played > 0 && !game.blocked) return 'Continue';
  if (game.added_at && now - game.added_at <= NEW_DAYS * DAY) return 'New';
  return null;
}
