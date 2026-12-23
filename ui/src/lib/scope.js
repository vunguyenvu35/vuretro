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

/** The entries of "Applies to": all games, the systems, then the game being edited. `offers(system id)` says which systems, and games of which systems, are in it. */
export function scopeOptions(overview, scope, offers = () => true) {
  const game = scopeGame(scope, overview);
  return [
    { value: '', label: 'All games', hint: 'general' },
    ...(overview?.systems ?? []).filter((s) => offers(s.id)).map((s) => ({ value: s.id, label: s.name })),
    ...(game && offers(game.system) ? [{ value: scope, label: game.title, hint: 'this game' }] : []),
  ];
}

/** What the Settings page edits when `scope` is the choice: a Windows system or game has none of these settings, so it reads as all games. */
export function settingsScope(scope, overview) {
  const system = scopeGame(scope, overview)?.system ?? scope;
  return hasGameSettings(system) ? scope : '';
}
