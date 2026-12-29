// What Home remembers while the app is open (R78) and the small bridge the pad needs. Session only: nothing here is
// stored (R7, R8). `home` survives Home being closed and opened again (Settings, the Library), the component does not.
import { emptyFocusMemory } from './homeShelf.js';

export const home = $state({
  tab: 'games',
  query: '', // Home's own filter (R43); never the Library's `app.query`
  searchOpen: false, // the filter field replaces the tab strip
  system: null, // UI-40: the chosen system id, null = All. Session only, stored nowhere; not the Library's `app.system`
  systemOpen: false, // the System menu is open (the shell reads it so Escape is the menu's first)
  renaming: null, // path of the game being renamed in the small dialog
  memory: emptyFocusMemory(), // { tab, at: { <tab>: { path, index } } }
});

/**
 * What Home tells the rest of the app (UI-31): its data-state ('loading' | 'empty' | 'shelf' | 'empty-tab', null when Home
 * is not open) and when its first tile got the focus (performance.now(), 0 = not yet). The update toast reads it (R89).
 * `emptyFloor`: without games, the bottom of its lowest button in px; a data notice stays under it (SEC-AUDIT-1.3).
 */
export const homeStatus = $state({ state: null, firstFocusAt: 0, emptyFloor: 0 });

/**
 * The gamepad hook: Home sets `handle(cmd) -> boolean` while it is mounted; App.svelte passes it to `startGamepadNav`
 * so Home takes the directions (and LB/RB) in its own zones. `find` opens Home's filter field (Cmd+F). Both are null without Home and nothing changes.
 */
export const homeInput = { handle: null, find: null };
