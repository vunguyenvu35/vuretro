// What the Settings and Controls screens are editing: every game, one system or one game.
// The scope is kept as one string: '' (all), a system id, or 'game:' + a game's path.

import { hasGameSettings } from './settingsTabs.js';

const GAME = 'game:';

export const gameScope = (path) => GAME + path;

/** `{ kind: 'all' | 'system' | 'game', id }`: `id` is the system id or the game's path. */
export function parseScope(scope) {
  if (!scope) return { kind: 'all', id: '' };
  if (scope.startsWith(GAME)) return { kind: 'game', id: scope.slice(GAME.length) };
  return { kind: 'system', id: scope };
}

/** The game a scope is about, when the library has it. */
const scopeGame = (scope, overview) => {
  const p = parseScope(scope);
  return p.kind === 'game' ? overview?.games.find((g) => g.path === p.id) : undefined;
};

/** The entries of "Applies to": all games, the systems the console runner plays, then the game being edited if it is of one of them. */
export function scopeOptions(overview, scope) {
  const game = scopeGame(scope, overview);
  return [
    { value: '', label: 'All games', hint: 'general' },
    ...(overview?.systems ?? []).filter((s) => hasGameSettings(s.id)).map((s) => ({ value: s.id, label: s.name })),
    ...(game && hasGameSettings(game.system) ? [{ value: scope, label: game.title, hint: 'this game' }] : []),
  ];
}

/**
 * What the page edits when `scope` is the choice. Two choices read as all games: a Windows system or game, which nothing here
 * reaches, and a game the library does not list. The choice itself is kept, so a game that is listed again is the choice again.
 */
export function editedScope(scope, overview) {
  const system = parseScope(scope).kind === 'game' ? scopeGame(scope, overview)?.system : scope;
  return system !== undefined && hasGameSettings(system) ? scope : '';
}

/** Said where a person sets keys or macros for all games. */
export const WINDOWS_CONTROLS_NOTE = 'Windows games use the controls set inside the game.';
