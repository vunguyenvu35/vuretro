// STEAM-1 slice 2: Steam games in the library, as view logic (no Svelte, no API: tested by
// node --test). Every string is the screen spec's (docs/03-design/STEAM-1/screen-spec.md, section 7).

/** SL1: the source words after the system name. */
export const SOURCE_WORDS = ' · Steam';
/** U1: the blocked reason of an installed game Steam is updating. */
export const UPDATING = 'Updating in Steam';
/** T2 and T10. */
export const T = {
  uninstallAsked: 'Confirm the uninstall in Steam’s window.',
  notStarted: 'Steam could not be started. Try again; if it keeps failing, remove Steam and set it up again.',
};

/** Whether a library game is one Steam installed. */
export function isSteam(g) {
  void g;
  throw new Error('todo');
}

/** ' · Steam' for a Steam game, '' for any other. */
export function sourceWords(g) {
  void g;
  throw new Error('todo');
}

/** The overview with every Steam game that Steam is updating locked with U1 (the existing blocked look). */
export function withSteamLocks(overview) {
  void overview;
  throw new Error('todo');
}

/** The keys of the Steam games of a list. */
export function steamKeys(games) {
  void games;
  throw new Error('todo');
}

/** T3 / T3b for the Steam games in `games` that were not in `before` (a Set of keys); null when none, or when `before` is null (the first load). */
export function addedToast(before, games) {
  void before, games;
  throw new Error('todo');
}

/** Whether game `g` is the one starting or open now (`state` holds the store's `playing`, `preparing`, `preparingPath`). */
export function isOpen(state, g) {
  void state, g;
  throw new Error('todo');
}

/** The toast after "Uninstall in Steam…": `{text, kind}`; null when nothing is to be said (the game left already, or the person stopped). */
export function uninstallToast(issue) {
  void issue;
  throw new Error('todo');
}
