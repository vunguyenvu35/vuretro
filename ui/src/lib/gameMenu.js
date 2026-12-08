// The "..." menu of one game, as data (R34): one definition for the Library's right-click menu and
// for Home's "..." button, so the two cannot drift. Pure: the callbacks come in as `actions`.
import { formatAgo } from './systems.js';

const SEP = { separator: true };

/** Tools to look into the Windows of a game that runs under Wine (it must have been played once). */
function wineTools(g, a) {
  return [
    SEP,
    { label: 'Program and Windows settings…', action: () => a.pcSettings(g) },
    {
      label: 'Wine tools',
      children: [
        { label: 'Registry editor', action: () => a.pcTool(g, 'registry') },
        { label: 'Configuration', action: () => a.pcTool(g, 'config') },
        { label: 'Command prompt', action: () => a.pcTool(g, 'console') },
        { label: 'Task manager', action: () => a.pcTool(g, 'tasks') },
      ],
    },
    {
      label: 'Open folder',
      children: [
        { label: 'Game files', action: () => a.pcFolder(g, 'game') },
        { label: 'Game data', action: () => a.pcFolder(g, 'data') },
        SEP,
        { label: 'C: drive', action: () => a.pcFolder(g, 'c-drive') },
      ],
    },
  ];
}

/**
 * The entries for game `g`. `actions` holds the callbacks: play(g, slot?), favorite(g), rename(g),
 * reveal(g), patch(g), select(g), remove(g), chooseCover(g), pcSettings(g), pcTool(g, tool),
 * pcFolder(g, where). Without options this is the Library's menu exactly as it was: Play, favorite,
 * Rename…, Show in folder, Apply patch…, Select…, the Wine tools of a Windows game, Remove, with the
 * keyboard hints of the Library.
 *
 * With `{ home: true }` it is Home's menu (screen spec V60): "Play from the start" and one "Continue
 * from slot N" per save slot in `slots` (only when there is one: for a game without save states Play
 * already does it), then `cover` (default true: "Set a cover…" for any game), favorite, Rename…,
 * Show in folder, Apply patch…, the Wine tools, Remove. No Play entry, no Select…, no hints.
 */
export function gameMenuItems(g, actions, { home = false, slots = [], cover = true } = {}) {
  const a = actions;
  const blocked = !!g.blocked;
  const fav = { label: g.favorite ? 'Remove from favorites' : 'Add to favorites', action: () => a.favorite(g) };
  const rename = { label: 'Rename…', action: () => a.rename(g) };
  const reveal = { label: 'Show in folder', action: () => a.reveal(g) };
  const patch = { label: 'Apply patch…', action: () => a.patch(g) };
  const windows = g.system === 'windows';

  if (!home) {
    return [
      { label: blocked ? 'Play (unavailable)' : 'Play', hint: '⏎', disabled: blocked, action: () => a.play(g) },
      { ...fav, hint: 'F' },
      rename,
      SEP,
      reveal,
      patch,
      { label: 'Select…', disabled: !g.imported, action: () => a.select(g) },
      ...(windows ? wineTools(g, a) : []),
      SEP,
      { label: 'Remove from library…', danger: true, disabled: !g.imported, hint: g.imported ? '⌫' : '', action: () => a.remove(g) },
    ];
  }

  const items = [];
  if (slots.length) {
    items.push({ label: 'Play from the start', disabled: blocked, action: () => a.play(g) });
    for (const s of slots) {
      items.push({ label: `Continue from slot ${s.slot}`, hint: formatAgo(s.saved_at), disabled: blocked, action: () => a.play(g, s.slot) });
    }
    items.push(SEP);
  }
  if (cover) items.push({ label: 'Set a cover…', action: () => a.chooseCover(g) });
  items.push(fav, rename, SEP, reveal, patch);
  if (windows) items.push(...wineTools(g, a));
  items.push(SEP, { label: 'Remove from library…', danger: true, disabled: !g.imported, action: () => a.remove(g) });
  return items;
}
