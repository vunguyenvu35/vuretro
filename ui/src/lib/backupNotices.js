// BACKUP-SYSTEM-1: the message cards about a backup and a restore (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 3 and 4): what is
// not in a backup (T5, T13), what was not restored (T6), which old memory card was kept (T9). Pure: no DOM, no store.
import { inOrder } from './afterReload.js';
import { lastLine, shortName } from './backupText.js';

const CONSOLES = { dreamcast: { name: 'Dreamcast', folder: 'dc' }, ps2: { name: 'PS2', folder: 'memcards' } };
const SAVED = 'Everything else was saved.';
const RESTORED = 'Everything else was restored.';

/** One line for each console: `Dreamcast: vmu_save_A1.bin, vmu_save_B1.bin`. */
const byConsole = (list, name) =>
  Object.entries(CONSOLES)
    .map(([id, c]) => [c, list.filter((l) => l.console === id)])
    .filter(([, own]) => own.length)
    .map(([c, own]) => `${c.name}: ${own.map((l) => name(l) ?? `folder ${c.folder}`).join(', ')}`)
    .join('\n');
const firstShown = (list) => list.find((l) => l.show)?.show ?? null;

const NO_LINKS = 'and a backup does not follow links.';
const CARD = {
  size: `The file is not a complete memory card. ${SAVED} Put a good copy in its place, then back up again.`,
  link: `It is a link, or behind one, ${NO_LINKS} ${SAVED} Put the real file or folder there, then back up again.`,
  other: `Vuretro could not read it as a memory card. ${SAVED} Check this file, then back up again.`,
};
const CARD_FOLDER = {
  link: `Their folder is a link, or behind one, ${NO_LINKS} ${SAVED} Put the real folder there, then back up again.`,
  other: `Vuretro could not open the folder they are in. ${SAVED} Check that your account can open it, then back up again.`,
};
const CARDS = {
  link: `They are links, or behind one, ${NO_LINKS} ${SAVED} Put the real files or folder there, then back up again.`,
  other: `Vuretro could not read them as memory cards. ${SAVED} Check these files, then back up again.`,
};

/** T5 when only memory cards are missing, else T13. `file`: the name of the new file, when an older backup was kept. */
function backup({ leftOut, more = 0, file = null }) {
  const n = leftOut.length + more;
  const older = file ? ` This backup is saved as “${file}”. Your older backup is unchanged.` : '';
  const card = { label: 'Left out', show: firstShown(leftOut) };
  const [first] = leftOut;
  if (!more && leftOut.every((l) => l.area === 'card')) {
    const texts = n > 1 ? CARDS : first.file ? CARD : CARD_FOLDER;
    const why = leftOut.every((l) => l.why === first.why) ? first.why : 'other';
    return { ...card, title: n === 1 && first.file ? 'A memory card is not in the backup' : 'Some memory cards are not in the backup', body: (texts[why] ?? texts.other) + older, path: byConsole(leftOut, (l) => l.file) };
  }
  return {
    ...card,
    title: 'Backup saved, but not everything is in it',
    body: `${n === 1 ? 'One place is' : `${n} places are`} missing from it. ${SAVED} ${lastLine(leftOut, n)}${older}`,
    path: [...leftOut.map((l) => l.place), ...(more ? [`and ${more} more`] : [])].join('\n'),
  };
}

/** T6. A card with a wrong size in the backup is damaged there. */
function notRestored({ leftOut }) {
  const one = leftOut.length === 1;
  const damaged = leftOut.every((l) => l.why === 'damaged' || l.why === 'size');
  const now = 'What is there now is unchanged.';
  const body = damaged
    ? one ? 'It is damaged in the backup. A card you already had is unchanged.' : 'They are damaged in the backup. Cards you already had are unchanged.'
    : one ? `The card in the backup is good, but Vuretro could not put it in its place. ${now}` : `Vuretro could not put them in their place. ${now}`;
  return {
    title: one && leftOut[0].file ? 'A memory card was not restored' : 'Some memory cards were not restored',
    body: `${body} ${RESTORED}${one && !damaged ? ' Check that place, then restore again.' : ''}`,
    label: 'Not restored',
    path: byConsole(leftOut, (l) => l.file),
    show: damaged ? null : firstShown(leftOut),
  };
}

/** T9 */
function kept({ kept: list }) {
  const one = list.length === 1;
  return {
    title: one ? 'Your old memory card was kept' : 'Your old memory cards were kept',
    body: one
      ? 'Its size or its name is not that of a memory card, so the copy made before the restore could not hold it. It is now in the “backups” folder.'
      : 'Their size or their name is not that of a memory card, so the copy made before the restore could not hold them. They are now in the “backups” folder.',
    label: 'Kept as',
    path: byConsole(list, (k) => k.kept),
    show: firstShown(list),
  };
}

const WORDS = { notRestored, kept, backup };
const toCard = (n) => ({ code: n.code, key: n.key, ...WORDS[n.code](n) });

/** `after`: see `createAfterReload`. */
export function createBackupNotices(after) {
  let now = [];
  let turn = 0; // a new notice is a new card, also with the same words
  const isNew = (n) => ({ ...n, key: `${n.code}:${(turn += 1)}` });
  const others = (list, code) => list.filter((n) => n.code !== code);
  /** The kept cards of a notice that is still open, then the new ones: what it says stays true. */
  const allKept = (cards) => [...(now.find((n) => n.code === 'kept')?.kept ?? []), ...cards];

  return {
    /** The page starts: what was left for it. */
    start: () => (now = after.pending().map(isNew)),
    /** The cards that are due, the first one first. */
    cards: () => now.map(toCard),
    /** A backup was made: its own notice, or none, takes the place of the one before. True: something is missing. */
    made({ left_out, left_out_more, older_kept, path }) {
      const lacks = left_out.length ? [{ code: 'backup', leftOut: left_out, more: left_out_more, file: older_kept ? shortName(path) : null }] : [];
      now = inOrder([...others(now, 'backup'), ...lacks.map(isNew)]);
      after.leave(inOrder([...others(after.pending(), 'backup'), ...lacks]));
      return lacks.length > 0;
    },
    /**
     * A restore is done and the page will reload: nothing is shown before. Gives the cards that the reload would lose, because
     * the storage refused; the open notice about a backup is one of them. An open notice about kept cards goes on with the new ones.
     */
    restored({ left_out, cards_kept }) {
      const said = [];
      if (left_out.length) said.push({ code: 'notRestored', leftOut: left_out });
      const keptNow = allKept(cards_kept);
      if (keptNow.length) said.push({ code: 'kept', kept: keptNow });
      const all = [...said, ...now.filter((n) => n.code === 'backup').map(({ key, ...n }) => n)];
      return after.leave(all) ? [] : all.map(isNew).map(toCard);
    },
    /** A restore stopped after it had put old cards aside: told at once, no reload follows. */
    stopped(cards_kept) {
      if (!cards_kept?.length) return;
      now = inOrder([...others(now, 'kept'), isNew({ code: 'kept', kept: allKept(cards_kept) })]);
    },
    close({ code }) {
      now = others(now, code);
      after.done(code);
    },
  };
}
