// What Home remembers while the app is open (R78) and the small bridge the pad needs. Session only: nothing here is
// stored (R7, R8). `home` survives Home being closed and opened again (Settings, the Library), the component does not.
import { emptyFocusMemory } from './homeShelf.js';

export const home = $state({
  tab: 'games',
  query: '', // Home's own filter (R43); never the Library's `app.query`
  searchOpen: false, // the filter field replaces the tab strip
  starting: null, // path of the game whose Play was pressed and whose window is not up yet (R75)
  renaming: null, // path of the game being renamed in the small dialog
  memory: emptyFocusMemory(), // { tab, at: { <tab>: { path, index } } }
});

/**
 * The gamepad hook: Home sets `handle(cmd) -> boolean` while it is mounted; App.svelte passes it to `startGamepadNav`
 * so Home takes the directions (and LB/RB) in its own zones. `find` opens Home's filter field (Cmd+F). Both are null without Home and nothing changes.
 */
export const homeInput = { handle: null, find: null };
