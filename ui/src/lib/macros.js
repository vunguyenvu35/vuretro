// Helpers shared by the screens that deal with macros.
import { hasGameSettings } from './settingsTabs.js';
import { WINDOWS_CONTROLS_NOTE } from './scope.js';

/** The key a game's macros are stored under: its file name without extension, lower case. */
export function gameKey(path) {
  const name = path.split(/[\\/]/).pop();
  const i = name.lastIndexOf('.');
  return (i > 0 ? name.slice(0, i) : name).toLowerCase();
}

/** The profiles of a game and the one in use (its id, or '' when only the shared macros play). */
export function profilesOf(cfg, key) {
  return { profiles: cfg?.profiles?.[key] ?? [], active: cfg?.active?.[key] ?? '' };
}

/**
 * The games that can have macros, `{ key, title, system }` by title, one for each key. Windows games are left out before the keys
 * are compared: one with the file name of a console game shares its key, and must not take its title.
 */
export function consoleGames(overview) {
  const seen = new Map();
  for (const g of overview?.games ?? []) if (hasGameSettings(g.system)) seen.set(gameKey(g.path), { key: gameKey(g.path), title: g.title, system: g.system });
  return [...seen.values()].sort((a, b) => a.title.localeCompare(b.title));
}

/** The entries of "Macros for". */
export function macroScopes(overview) {
  return [
    { value: '', label: 'Every game', hint: 'global' },
    ...(overview?.systems ?? []).filter((x) => x.game_count > 0 && hasGameSettings(x.id)).map((x) => ({ value: `sys:${x.id}`, label: `All ${x.name} games`, hint: 'system' })),
    ...consoleGames(overview).map((g) => ({ value: g.key, label: g.title })),
  ];
}

/** What the Macros page opens on: the game selected in the Library when it can have macros, else every game (''). */
export function openingScope(overview, selected) {
  const game = overview?.games.find((g) => g.path === selected);
  return game && hasGameSettings(game.system) ? gameKey(game.path) : '';
}

/** What the Macros page edits when `choice` is the choice: every game when `scopes` (see `macroScopes`) does not have it any more. The choice itself is kept. */
export const editedMacroScope = (scopes, choice) => (scopes.some((o) => o.value === choice) ? choice : '');

/** The text beside "Macros for"; `systemName` is that of a chosen system. */
export function macroHint(scope, systemName) {
  if (scope.startsWith('sys:')) return `Played in every ${systemName} game, together with the macros for every game.`;
  if (scope) return 'Played together with the macros of its system and for every game.';
  return `Available in all console games. ${WINDOWS_CONTROLS_NOTE}`;
}
