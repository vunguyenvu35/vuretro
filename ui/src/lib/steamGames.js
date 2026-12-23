// STEAM-1 slice 2: Steam games in the library, as view logic (no Svelte, no API: tested by
// node --test). Every string is the screen spec's (docs/03-design/STEAM-1/screen-spec.md, section 7).

/** SL1: the source words after the system name. */
export const SOURCE_WORDS = ' · Steam';
/** U1: the blocked reason of an installed game Steam is updating. */
export const UPDATING = 'Updating in Steam';
/** T2, T10 and T13. */
export const T = {
  uninstallAsked: 'Confirm the uninstall in Steam’s window.',
  notSetUp: 'Steam is not set up any more. Set it up from the Add games menu.',
  notStarted: 'Steam could not be started. Try again; if it keeps failing, remove Steam and set it up again.',
};

/** Whether a library game is one Steam installed. */
export function isSteam(g) {
  return !!g && (g.source === 'steam' || String(g.path ?? '').startsWith('steam:'));
}

/** ' · Steam' for a Steam game, '' for any other. */
export function sourceWords(g) {
  return isSteam(g) ? SOURCE_WORDS : '';
}

/** The overview with every Steam game that Steam is updating locked with U1 (the existing blocked look). */
export function withSteamLocks(overview) {
  if (!overview?.games) return overview;
  const games = overview.games.map((g) => (isSteam(g) && g.steam?.playable === false && !g.blocked ? { ...g, blocked: UPDATING } : g));
  return { ...overview, games };
}

/** The keys of the Steam games of a list. */
export function steamKeys(games) {
  return new Set((games ?? []).filter(isSteam).map((g) => g.path));
}

/** T3 / T3b for the Steam games in `games` that were not in `before` (a Set of keys); null when none, or when `before` is null (the first load). */
export function addedToast(before, games) {
  if (!before) return null;
  const added = (games ?? []).filter((g) => isSteam(g) && !before.has(g.path));
  if (added.length === 0) return null;
  return added.length === 1 ? `${added[0].title} from Steam is in your library now.` : `${added.length} games from Steam are in your library now.`;
}

/**
 * Whether game `g` is the one starting or open now, by its key (`state` holds the store's `playing`, `playingPath`, `preparing`,
 * `preparingPath`, and `steamWait`: a Steam game Play is waiting for counts from the press, DEF-STEAM3-06).
 */
export function isOpen(state, g) {
  if (!state || !g) return false;
  if (state.steamWait?.path === g.path) return true;
  if (state.playing && state.playingPath === g.path) return true;
  return !!state.preparing && state.preparingPath === g.path;
}

/**
 * The toast after "Uninstall in Steam…": `{text, kind}`; null when nothing is to be said (the game left already, or the person
 * stopped). `notSetUp` is T13 (VST-62f). `busy` (VST-62g) is T5d while the page's Steam state is `settingUp`, else T5c for `game`; never T10.
 */
export function uninstallToast(issue, { game = null, settingUp = false } = {}) {
  if (!issue) return { text: T.uninstallAsked, kind: 'info' };
  if (issue.kind === 'notInstalled' || issue.kind === 'cancelled') return null;
  // VST-62f (F-4): a stale list (Steam was removed meanwhile)
  if (issue.kind === 'notSetUp') return { text: T.notSetUp, kind: 'info' };
  if (issue.kind === 'busy') {
    const title = game?.title ?? '';
    return settingUp ? { text: `Steam is being set up. Uninstall ${title} when the setup has finished.`, kind: 'info' } : { text: closeFirst({ title }), kind: 'info' };
  }
  return { text: T.notStarted, kind: 'error' };
}

/** VST-62d: the details panel's File row is not shown for a Steam game (its key means nothing to a person). */
export function showsFileRow(g) {
  return !isSteam(g);
}

/** VST-62e: "Open Cores & BIOS" only for a blocked game that is not a Steam game (it can do nothing for U1). */
export function showsCoresButton(g) {
  return !!g?.blocked && !isSteam(g);
}

/** The toast when "Uninstall in Steam…" is pressed on the game that is starting or open (screen spec 2.4 rule: a blocked press says why). */
export function closeFirst(g) {
  return `Close ${g.title} first, then uninstall it in Steam.`;
}
