// The words of Back up and Restore (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 2 and 3c); those of the cards are in backupNotices.js. `place` comes ready from the
// backend; the refusals come whole from it.

import { busy } from './playLock.js';

/** The places a text names: all of up to three, else the first two; `more` is the number of the others. */
function named(list, beyond) {
  const n = list.length + beyond;
  const places = list.slice(0, n > 3 ? 2 : 3).map((l) => l.place);
  return { n, places, more: n - places.length };
}

const ONE = {
  unreadable: 'Check that it can be opened, then back up again.',
  away: 'It leads to a place that is not there. If that is a drive, connect it, then back up again.',
  link: 'It is a link, and a backup does not follow it. Put the real file or folder there, then back up again.',
  notFile: 'It is not a normal file or folder. Move it away, then back up again.',
};
const ALIKE = {
  unreadable: 'Check that they can be opened, then back up again.',
  away: 'They lead to places that are not there. If that is a drive, connect it, then back up again.',
};
const MIXED = 'Check these places, then back up again.';

/** The file name at the end of `path`, at most 60 characters: the end has "(not complete).zip". */
export function shortName(path) {
  const name = [...path.split(/[\\/]/).at(-1)];
  return name.length > 60 ? [...name.slice(0, 20), '…', ...name.slice(-39)].join('') : name.join('');
}

/** What to do about what is missing from a new backup: `n` places, of which `list` is known. */
export function lastLine(list, n) {
  const { why } = list[0];
  if (n === 1) return ONE[why];
  return (list.every((l) => l.why === why) && ALIKE[why]) || MIXED;
}

/** The line in the question before a restore; null when the backup lacks nothing. */
export function missingLine({ missing, missing_more }) {
  const stays = 'What is not in it stays as it is on this computer.';
  const { n, places, more } = named(missing, missing_more);
  if (!n) return null;
  if (!missing.length) return `• Something is not in this backup, but the list of it cannot be read. ${stays}`;
  return `• Not in this backup: ${[...places, more && `and ${more} more`].filter(Boolean).join('; ')}. ${stays}`;
}

const NAMES = { dreamcast: 'Dreamcast', ps2: 'PS2' };

/** The question before a restore: T4, and T3 when whole memory cards would be replaced. `m`: what the file says, see `inspect_backup`. */
export function question(m, when) {
  const consoles = (m.cards ?? []).map((c) => NAMES[c]).join(' and ');
  const saves = m.includes.includes('saves');
  return {
    message: [
      `• Made on ${when} by Vuretro ${m.app_version}.`,
      saves
        ? '• Replaces your settings, favorites, collections, controls, cheats and the saves of console games.'
        : '• Replaces your settings, favorites, collections, controls and cheats. This backup has no game saves.',
      missingLine(m),
      '• Not changed, and never in a backup: your games, BIOS files, cores, and the saves of Windows, Steam and native games.',
      `• What you have now${consoles ? ', memory cards too,' : ''} is copied to the “backups” folder first.`,
    ].filter(Boolean).join('\n'),
    warn: consoles ? `Each ${consoles} memory card in this backup replaces your whole card. The saves of all games on it are replaced, also those made after the backup.` : '',
  };
}

/** T7: why a backup or a restore (`work`) does not begin during a game, or null. `state`: the store's `app`. */
export function beforeGame(state, work) {
  const game = busy(state);
  return game && `Close ${game.title || 'the game'} first, then ${work === 'backup' ? 'back up' : 'restore'}.`;
}

/** The answer of the backend to Back up or Restore as a toast: a game or other work in the way is no error (T7, T14, T15). */
export function refused(e) {
  if (e?.code === 'gameOpen' || e?.code === 'working') return { text: e.text, kind: 'info' };
  const text = e?.text ?? String(e);
  return { text: e?.cards_kept?.length ? `The restore stopped before it was done\n${text}` : text, kind: 'error' };
}
