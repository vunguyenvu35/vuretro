// Home's system filter (UI-40): which systems the menu offers, what the button says, what an empty shelf says. Pure, no DOM:
// `npm test` covers it. The choice itself is one id or null in the in-memory Home state (homeState.svelte.js); nothing is stored.

/** The systems the menu offers (REQ-UI40-02): enabled, with at least one game, in the order of `overview.systems` (the sidebar's). */
export function systemChoices(overview) {
  return (overview?.systems ?? []).filter((s) => s.enabled !== false && s.game_count > 0).map((s) => ({ id: s.id, name: s.name, count: s.game_count }));
}

/** The rows of the menu: "All" with the total first, then one per choice. */
export function systemMenuRows(overview) {
  const choices = systemChoices(overview);
  return [{ id: null, name: 'All', count: choices.reduce((n, c) => n + c.count, 0) }, ...choices];
}

/** The control is drawn only when there is something to choose between: two or more systems with games (REQ-UI40-19). */
export const showSystemControl = (overview) => systemChoices(overview).length >= 2;

/** `id` when it is still a valid choice, else null = All (REQ-UI40-14, 19). The caller forgets an id that comes back null. */
export function validSystem(overview, id) {
  if (!id) return null;
  const choices = systemChoices(overview);
  return choices.length >= 2 && choices.some((c) => c.id === id) ? id : null;
}

/** The button: visible `text` ("System: All", or only the name), the `value`, and the accessible `label` (always with the prefix, REQ-UI40-01). */
export function systemButton(overview, id) {
  const chosen = validSystem(overview, id);
  const value = chosen ? (systemChoices(overview).find((c) => c.id === chosen)?.name ?? 'All') : 'All';
  return { text: chosen ? value : 'System: All', value, label: `System: ${value}`, prefix: !chosen };
}

/**
 * The words of an empty Home (REQ-UI40-17). With no `systemName` they are today's exactly; with one the title says where it is empty.
 * `line` is '' when there is no second line.
 */
export function homeEmptyMessage({ tab, tabLabel = 'this tab', query = '', systemName = null }) {
  const s = systemName;
  if (query) {
    return { title: 'No games match', line: `Nothing in ${tabLabel}${s ? ` for ${s}` : ''} has “${query.trim()}” in its name. Esc clears the search.` };
  }
  const fav = 'Open the “…” menu on a game and choose Add to favorites.';
  switch (tab) {
    case 'favorites': return { title: s ? `No favorites in ${s}` : 'No favorites yet', line: fav };
    case 'recent': return { title: s ? `Nothing played in ${s} yet` : 'Nothing played yet', line: 'Games you start show up here.' };
    case 'added': return { title: s ? `Nothing new in ${s} in the last 7 days` : 'Nothing new in the last 7 days', line: '' };
    default:
      return s
        ? { title: `No games in ${s}`, line: 'Choose All in the System menu to see every game.' }
        : { title: 'No games to show', line: 'Check which systems are switched on in Settings.' };
  }
}

/** The row after `key` in the open menu: one row Up or Down, Home and End the ends, never wrapping; other keys leave it. Empty gives -1. */
export function menuMove(index, count, key) {
  if (count <= 0) return -1;
  const k = String(key).toLowerCase().replace(/^arrow/, '');
  const clamp = (i) => Math.min(count - 1, Math.max(0, i));
  if (k === 'down') return clamp(index + 1);
  if (k === 'up') return clamp(index - 1);
  if (k === 'home') return 0;
  if (k === 'end') return count - 1;
  return index;
}

/** The tile to focus after the system changed (REQ-UI40-21): the current game when it is still listed, else the first; -1 when empty. */
export function indexAfterSystemChange(newList, path) {
  if (!newList.length) return -1;
  const at = newList.findIndex((g) => g.path === path);
  return at >= 0 ? at : 0;
}
