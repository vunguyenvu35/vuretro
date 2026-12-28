// The "..." menu of one game, as data (R34): one definition for the Library's right-click menu and
// for Home's "..." button, so the two cannot drift. Pure: the callbacks come in as `actions`.
import { formatAgo } from './systems.js';
import { isSteam } from './steamGames.js';
import { OPENING_TITLE } from './steamOpening.js';

const SEP = { separator: true };

/**
 * PLAY-LOCK-01: while `lock()` gives a reason the Play rows are off and the reason stands under the title. Both are read when
 * drawn: a menu that is open when the game ends is free at once.
 */
function lockPlay(items, lock) {
  if (!lock()) return items;
  const rows = items.map((i) => (/^(Play|Continue from slot)\b/.test(i.label ?? '') ? { ...i, get disabled() { return i.disabled || !!lock(); } } : i));
  return [{ get note() { return lock(); } }, ...rows];
}

/** Tools to look into the Windows of a game that runs under Wine (it must have been played once). */
/** "Retry Windows components": only for a game whose base step has a recorded failure; off while it is set up or a game runs. */
export function retryItem(g, a, busy = false) {
  return { label: 'Retry Windows components', disabled: !!busy, action: () => a.pcRetryBase(g) };
}

/** Put the retry item into a menu that is already open (the status is read after it opened), if it is not there. */
export function insertRetryItem(items, g, a, busy = false) {
  if (items.some((i) => i.label === 'Retry Windows components')) return;
  const at = items.findIndex((i) => i.label === 'Program and Windows settings…');
  if (at >= 0) items.splice(at + 1, 0, retryItem(g, a, busy));
}

function wineTools(g, a, { baseFailed = false, busy = false } = {}) {
  return [
    SEP,
    { label: 'Program and Windows settings…', action: () => a.pcSettings(g) },
    ...(baseFailed ? [retryItem(g, a, busy)] : []),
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
 * A game Steam installed (STEAM-1 screen spec 2.6, VST-58..61): no rows that would act on the shared Steam Windows or the
 * game's files; "Open Steam" (always enabled: it starts no game) and "Uninstall in Steam…" in place of Remove, disabled
 * while this game is starting or open (`open`). While Steam opens (`steamOpening()`) its row says so. Actions: openSteam(g), uninstallSteam(g).
 */
function steamMenuItems(g, a, { home, cover, open, steamOpening }) {
  const blocked = !!g.blocked;
  const fav = { label: g.favorite ? 'Remove from favorites' : 'Add to favorites', action: () => a.favorite(g) };
  const rename = { label: 'Rename…', action: () => a.rename(g) };
  const tail = [
    SEP,
    { label: 'Show in folder', action: () => a.reveal(g) },
    { get label() { return steamOpening() ? OPENING_TITLE : 'Open Steam'; }, disabled: false, action: () => a.openSteam(g) }, // read when drawn: an open menu follows
    SEP,
    { label: 'Uninstall in Steam…', danger: true, disabled: !!open, hint: home ? '' : '⌫', action: () => a.uninstallSteam(g) },
  ];
  if (home) return [...(cover ? [{ label: 'Set a cover…', action: () => a.chooseCover(g) }] : []), fav, rename, ...tail];
  return [{ label: blocked ? 'Play (unavailable)' : 'Play', hint: '⏎', disabled: blocked, action: () => a.play(g) }, { ...fav, hint: 'F' }, rename, ...tail];
}

/**
 * The entries for game `g`. `actions` holds the callbacks: play(g, slot?), favorite(g), rename(g),
 * reveal(g), patch(g), select(g), remove(g), chooseCover(g), pcSettings(g), pcTool(g, tool),
 * pcFolder(g, where), pcRetryBase(g). Without options this is the Library's menu exactly as it was: Play, favorite,
 * Rename…, Show in folder, Apply patch…, Select…, the Wine tools of a Windows game, Remove, with the
 * keyboard hints of the Library.
 *
 * With `{ home: true }` it is Home's menu (screen spec V60): "Play from the start" and one "Continue
 * from slot N" per save slot in `slots` (only when there is one: for a game without save states Play
 * already does it), then `cover` (default true: "Set a cover…" for any game), favorite, Rename…,
 * Show in folder, Apply patch…, the Wine tools, Remove. No Play entry, no Select…, no hints.
 * `lock()` says why no game can be started now, if so (lockNote in playLock.js).
 */
export function gameMenuItems(g, actions, { lock = () => null, ...opts } = {}) {
  return lockPlay(menuItems(g, actions, opts), lock);
}

function menuItems(g, actions, { home = false, slots = [], cover = true, baseFailed = false, busy = false, open = false, steamOpening = () => false }) {
  const a = actions;
  if (isSteam(g)) return steamMenuItems(g, a, { home, cover, open, steamOpening });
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
      ...(windows ? wineTools(g, a, { baseFailed, busy }) : []),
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
  if (windows) items.push(...wineTools(g, a, { baseFailed, busy }));
  items.push(SEP, { label: 'Remove from library…', danger: true, disabled: !g.imported, action: () => a.remove(g) });
  return items;
}
