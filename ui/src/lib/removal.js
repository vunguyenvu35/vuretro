// What the confirmation boxes say when a Windows game is removed from the library and when something is cleaned in Disk
// space (docs/01-business-analysis/spec/pc-game-removal.md), and that nothing is cleaned without a yes to them. The
// components show the words, the backend does the deleting.

/** A game of the system "PC (Windows)": it has a Windows of its own, with its saves inside. */
export const isWindowsGame = (g) => g.system === 'windows';

const SAVES_GONE = 'This cannot be undone.';

/** The box asked before one or more games are removed from the library. */
export function removeCopy(games) {
  const n = games.length;
  const windows = games.filter(isWindowsGame).length;
  if (n === 1) {
    const g = games[0];
    if (windows) {
      return {
        title: `Remove “${g.title}”?`,
        message: 'It will be deleted from the vuretro library, along with its play history, preview, and its Windows and game files.',
        warn: `The game's saves are kept inside its Windows, so they are deleted too. ${SAVES_GONE}`,
        note: 'The installer, archive or disc image you added it from is not touched.',
        confirmLabel: 'Remove game',
        danger: true,
      };
    }
    return {
      title: `Remove “${g.title}”?`,
      message: 'It will be deleted from the vuretro library, along with its play history and preview.',
      note: 'Your original file is not touched. You can import it again any time.',
      confirmLabel: 'Remove game',
      danger: true,
    };
  }
  const copy = {
    title: `Remove ${n} games?`,
    message: 'They will be deleted from the vuretro library, along with their play history and preview.',
    note: 'Your original files are not touched. You can import them again any time.',
    confirmLabel: `Remove ${n} games`,
    danger: true,
  };
  if (windows) {
    const which = windows === 1 ? '1 Windows game' : `${windows} Windows games`;
    copy.message = 'They will be deleted from the vuretro library, along with their play history, previews, and the Windows and game files of the Windows games.';
    copy.warn = `The saves of ${which} among them are kept inside their Windows, so they are deleted too. ${SAVES_GONE}`;
    copy.note = 'Your original files are not touched.';
  }
  return copy;
}

/** The box asked before the folder of a removed game is cleaned (`item` is a row of the disk report). */
export function leftoverCopy(item, formatBytes) {
  return {
    title: `Clean “${item.label}”?`,
    message: [
      'It belongs to a game that is no longer in the library.',
      `• Gives back about ${formatBytes(item.bytes)}.`,
      "• Deletes the game's files and its Windows.",
      '• Close any game that is running first.',
    ].join('\n'),
    warn: `Its saves, kept inside that Windows, are deleted too. ${SAVES_GONE}`,
    confirmLabel: 'Clean',
    danger: true,
  };
}

/** The box asked before an install that did not finish is cleaned (docs/03-design/WIZ-ARCHIVE-CRASH/screen-spec.md). */
function unfinishedCopy(item, formatBytes) {
  return {
    title: `Clean “${item.label}”?`,
    message: [
      'This install did not finish, so the game is not in the library.',
      `• Gives back about ${formatBytes(item.bytes)}.`,
      '• Deletes what was installed so far.',
    ].join('\n'),
    warn: `If you already played it from its installer, those saves are deleted too. ${SAVES_GONE}`,
    note: 'The file or folder you installed from is not touched.',
    confirmLabel: 'Clean',
    danger: true,
  };
}

/** The box asked before something that the app makes again is cleaned. */
function madeAgainCopy(item, formatBytes) {
  return {
    title: `Clean “${item.label}”?`,
    message: [
      `• Gives back about ${formatBytes(item.bytes)}.`,
      '• Nothing of yours is lost: the app makes it again when a game needs it, which takes a moment.',
      '• Close any game that is running first.',
    ].join('\n'),
    confirmLabel: 'Clean',
  };
}

const CLEAN_COPY = { leftover: leftoverCopy, unfinished: unfinishedCopy, cleanable: madeAgainCopy };

/** The box for a row of the disk report, by its group (the clean names of two groups are alike); null: no such box. */
export const cleanCopy = (item, formatBytes) => CLEAN_COPY[item.group]?.(item, formatBytes) ?? null;

/**
 * Ask, and clean only after a yes: `ask(copy)` resolves to true for it, `clean(name)` to the room given back.
 * Resolves to that room, or to null when nothing was cleaned.
 */
export async function askThenClean(item, formatBytes, ask, clean) {
  const copy = cleanCopy(item, formatBytes);
  if (!copy || (await ask(copy)) !== true) return null;
  return clean(item.clean);
}
