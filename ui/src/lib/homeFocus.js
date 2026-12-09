// Where the focus goes on Home when a direction is pressed (R17, R18, R21, R78). Index based, not
// geometry: the shelf slides and the focused tile scales, so rectangles are mid-transition at the
// key-repeat rate, and "Up goes back to the last tile" is memory, not geometry. The Up/Down
// mapping is the table `GO` (data), so a change of layout is a change of that table.
//
// Zones, top to bottom: the top bar, the shelf, the buttons (Play, "...").
import { shelfMove } from './homeShelf.js';

/**
 * A focus state. `zone` is 'topbar' | 'shelf' | 'actions'; `index` is the place inside that zone;
 * `tile` is the last tile focused on the shelf (-1 when empty); `tabIndex` is the top bar's
 * position of the selected tab; `counts` are the sizes of the three zones.
 */
export function homeState({ shelf = 0, topbar = 0, actions = 0, tabIndex = 0, tile = 0, zone = 'shelf', index } = {}) {
  const t = shelf ? Math.min(shelf - 1, Math.max(0, tile)) : -1;
  const z = zone === 'shelf' && !shelf ? 'topbar' : zone;
  // an empty tab starts on the selected tab, not on Back (D19)
  const first = z === 'topbar' && !shelf && tabIndex >= 0 && tabIndex < topbar ? tabIndex : 0;
  return { zone: z, index: z === 'shelf' ? t : Math.max(0, index ?? first), tile: t, tabIndex, counts: { topbar, shelf, actions } };
}

/** Up and Down between zones. A zone not listed does nothing for that key. */
const GO = {
  up: { actions: 'shelf', shelf: 'topbar' },
  down: { topbar: 'shelf', shelf: 'actions' },
};

/** The place to land on when a zone is entered from another. */
function enter(s, zone) {
  if (zone === 'shelf') return s.tile;
  if (zone === 'topbar') return s.tabIndex >= 0 && s.tabIndex < s.counts.topbar ? s.tabIndex : 0;
  return 0; // Play
}

const SHELF_KEYS = new Set(['left', 'right', 'lb', 'rb', 'home', 'end', 'pageup', 'pagedown']);

/**
 * The state after `cmd` ('up' | 'down' | 'left' | 'right' | 'lb' | 'rb' | 'home' | 'end' |
 * 'pageup' | 'pagedown'). Returns the same object when nothing moves (and for 'a' and 'b', which
 * the screen handles itself). From an empty shelf any move lands on the selected tab (D19: a console
 * user is "in" the tab whose message is on screen; Back is a leave action), so the focus is never lost (R21).
 */
export function homeMove(s, cmd) {
  const moves = cmd === 'up' || cmd === 'down' || SHELF_KEYS.has(cmd);
  if (!moves) return s;
  if (s.zone === 'shelf' && s.counts.shelf === 0) return { ...s, zone: 'topbar', index: enter(s, 'topbar') };

  if (cmd === 'up' || cmd === 'down') {
    let to = GO[cmd][s.zone];
    if (cmd === 'down' && s.zone === 'topbar' && !s.counts.shelf) to = undefined; // an empty tab: nothing below the strip
    if (to === 'actions' && !s.counts.actions) to = undefined;
    if (!to) return s;
    return { ...s, zone: to, index: enter(s, to) };
  }

  if (s.zone === 'shelf') {
    const i = shelfMove(s.index, s.counts.shelf, cmd);
    return i === s.index ? s : { ...s, index: i, tile: i };
  }
  // the top bar and the button row: one step sideways, no wrap, never past the ends
  const step = cmd === 'left' ? -1 : cmd === 'right' ? 1 : 0;
  const size = s.counts[s.zone];
  const i = Math.min(size - 1, Math.max(0, s.index + step));
  return step && i !== s.index ? { ...s, index: i } : s;
}

/**
 * Where the first focus of a Home goes once its data is there (R16, R80, V124): 'welcome' = the first Welcome button,
 * 'tile' = the current tile, 'tab' = the selected tab (an empty tab, D19), 'none' = leave it (still loading, or the
 * user has already moved the focus in Home: the data arriving never steals it).
 */
export function firstFocus({ loading, noGames, hasTile, movedByUser }) {
  if (loading || movedByUser) return 'none';
  if (noGames) return 'welcome';
  return hasTile ? 'tile' : 'tab';
}
