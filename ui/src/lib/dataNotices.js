// SEC-AUDIT-1.3: which notice about the data files the page shows, with which words, and when it goes. The words are the
// Designer's (docs/03-design/SEC-AUDIT-1.3/screen-spec.md, section 4; dataNotices.test.js reads them from there). The backend
// says what is damaged and what waits (tech-design 14.4, dataNotices.contract.json). Pure: no DOM, no store.

export const SAVED = 'Your changes are saved now.'; // N9

const SAFE = ' Your game files and saves were not touched.';
const LINK = ' If you had linked a folder, link it again to see its games.';
const RELINK = ' If the folder you linked is gone after that, link it again.';
const RETRY = ' Vuretro tries again at your next change and when you close it. Closing it can still lose the changes.';
const DRIVE = ' Changes you make are not kept until you connect the drive, then close Vuretro and start it again.';
const again = (files) => ` Close Vuretro, make sure your account can open the ${files}, then start Vuretro again.`;
const NOT_KEPT = ', and changes you make are not kept.';
const FOR_NOW = {
  library: ' For now, play time, favorites, names and collections do not show',
  settings: ' For now, Vuretro uses standard settings and does not see a linked folder',
  both: ' For now, your library information and settings are not used',
};
const LOST = 'Play time, favorites, names and collections start again from empty';
const STANDARD = 'ome settings are back to their standard values.';

const which = (files) => (files.length > 1 ? 'both' : files[0]);
const games = (n) => (n === null || n === undefined ? 'some games' : n === 1 ? '1 game' : `${n} games`);
const someLost = (n) => `Play time, favorites, names or collections may be missing for ${games(n)}`;

/** The files damaged; `list`: their start notices, library first. */
function damaged(list, { linked }) {
  const files = list.map((n) => n.file);
  const [first] = list;
  const both = files.length > 1;
  const lost = first.kind === 'part' ? someLost(first.games) : LOST;
  const title = both
    ? 'Your library and settings were damaged'
    : files[0] === 'settings' ? 'Your settings file was damaged' : first.kind === 'part' ? 'Some library information was damaged' : 'Your library information could not be read';
  let body = both ? `${lost}, and s${STANDARD}` : files[0] === 'settings' ? `S${STANDARD}` : `${lost}.`;
  if (files.includes('settings') && !linked) body += LINK;
  body += SAFE;
  if (!first.copied) {
    body += both
      ? ' No copies of the files could be made, so they stay as they are, and changes you make are not saved.'
      : ' No copy of the file could be made, so it stays as it is, and changes you make are not saved.';
  }
  const row = first.copied && first.show;
  return { title, body, label: row ? (both ? 'Copies of both files were kept.' : 'A copy was kept.') : '', show: row ? first.show : null };
}

function notOpened(list) {
  const files = list.map((n) => n.file);
  const both = files.length > 1;
  const show = list.find((n) => n.show)?.show ?? null;
  return {
    title: both ? 'Vuretro cannot open two of its files' : `Vuretro cannot open its ${files[0]} file`,
    body: (both ? 'The files were left as they are.' : 'The file was left as it is.') + FOR_NOW[which(files)] + NOT_KEPT + again(both ? 'files' : 'file'),
    label: show ? files.map((f) => `${f}.json`).join(', ') : '',
    mono: true,
    show,
  };
}

function away(list) {
  const files = list.map((n) => n.file);
  const both = files.length > 1;
  const where = 'to a place that is not there, for example on a drive that is not connected.';
  return {
    title: both ? 'Vuretro cannot find two of its files' : `Vuretro cannot find its ${files[0]} file`,
    body: `${both ? 'The library file and the settings file are links' : 'It is a link'} ${where}${FOR_NOW[which(files)]}.${DRIVE}`,
  };
}

/** F: another try can still save it. */
const TRY_AGAIN = {
  diskFull: { body: 'The disk is full, so free some space.' },
  cannotWrite: { body: 'Vuretro could not write to its data folder. Check that your account can write there.', label: 'Data folder' },
  notMarked: {
    body: 'Vuretro could not protect the folders of your Windows games, so your settings are not saved. Check that your account can change that folder.',
    label: 'Folder native/pc in the data folder',
  },
};

function notSavedYet(why, files, { dataDir, relink }) {
  const { body, label } = TRY_AGAIN[why];
  const row = label && dataDir;
  return { title: 'Your last changes are not saved yet', body: body + RETRY + (relink && files.includes('settings') ? RELINK : ''), label: row ? label : '', show: row ? dataDir : null };
}

/** G: nothing can save it in this run. */
function notKept({ why, file }) {
  const body = {
    appeared: `A ${file} file appeared after Vuretro started. It was left as it is, and changes you make now are not kept. To use that file, close Vuretro and start it again.`,
    unreadable: `Vuretro could not open its ${file} file at the start, so changes you make are not kept.${again('file')}`,
    away: `Vuretro could not find its ${file} file at the start.${DRIVE}`,
  }[why];
  return { title: 'Your changes are not being saved', body };
}

const libraryFirst = (a, b) => (a.file === b.file ? 0 : a.file === 'library' ? -1 : 1);
const isDamage = (n) => n.kind === 'part' || n.kind === 'whole';
/** Section 6: what can still be lost first. */
const ORDER = { F: 0, G: 1, O: 2, A: 3 };
const PAST = 4;

export function createDataNotices() {
  let now = { seq: -1, start: [], unsaved: [] };
  const closed = new Set(); // ids
  const told = { library: false, settings: false }; // a card said that this file is not saved
  const seen = { library: 0, settings: 0 }; // its `tries` when the notice of its start was closed
  let restore = false;
  let linkWaits = false; // the folder linked in this run is not saved, as far as we know
  let turn = 0; // a card that comes after one was closed is a new card, also with the same words

  const waits = (file) => now.unsaved.find((n) => n.file === file);
  const startOf = (file) => now.start.find((n) => n.file === file && !isDamage(n));

  /** `ctx`: `{loaded, linked, dataDir}`: the first list of games is there, a folder is linked now, and where the data is. */
  function cards({ loaded, linked, dataDir }) {
    const all = [];
    const add = (state, files, list, words) =>
      all.push({ state, files, ids: list.map((n) => n.id), key: `${state}:${state === 'F' ? '' : files.join()}:${turn}`, urgent: state in ORDER, label: '', show: null, mono: false, ...words });

    const open = now.unsaved.filter((n) => !closed.has(n.id));
    for (const why of Object.keys(TRY_AGAIN)) {
      const list = open.filter((n) => n.why === why && mayTell(n)).sort(libraryFirst);
      const files = list.map((n) => n.file);
      if (list.length) add('F', files, list, notSavedYet(why, files, { dataDir, relink: linkWaits }));
    }
    for (const n of open) if (!(n.why in TRY_AGAIN) && mayTell(n)) add('G', [n.file], [n], notKept(n));

    if (loaded) {
      const start = now.start.filter((n) => !closed.has(n.id)).sort(libraryFirst);
      const groups = [
        ['O', start.filter((n) => n.kind === 'unreadable'), notOpened],
        ['A', start.filter((n) => n.kind === 'away'), away],
      ];
      for (const [state, list, words] of groups) if (list.length) add(state, list.map((n) => n.file), list, words(list));
      const past = start.filter(isDamage);
      const together = past.length === 2 && past[0].copied === past[1].copied;
      for (const list of together ? [past] : past.map((n) => [n])) {
        const state = together ? 'LS' : list[0].file === 'settings' ? 'S1' : list[0].kind === 'part' ? 'L1' : 'L2';
        if (list.length) add(state, list.map((n) => n.file), list, damaged(list, { linked }));
      }
    }
    const settingsFirst = (c) => (c.files.includes('settings') ? 0 : 1);
    return all.sort((a, b) => (ORDER[a.state] ?? PAST) - (ORDER[b.state] ?? PAST) || settingsFirst(a) - settingsFirst(b));
  }

  /** One file, one card: while the notice of its start is open a refused save is not told; then the next one is. */
  function mayTell(n) {
    const start = startOf(n.file);
    return !start || (closed.has(start.id) && n.tries > seen[n.file]);
  }

  return {
    cards,
    /** The state the backend sent, whole. True: a change that a card told about is saved now, and that has to be said. */
    tell(notices) {
      if (!notices || !(notices.seq > now.seq)) return false;
      const before = now.unsaved.map((n) => n.file);
      now = notices;
      const gone = before.filter((file) => !waits(file));
      if (gone.includes('settings')) linkWaits = false;
      const say = !restore && gone.some((file) => told[file]);
      for (const file of gone) told[file] = false;
      return say;
    },
    /** The card is on the screen. */
    drawn(card) {
      if (card.state === 'F' || card.state === 'G') for (const file of card.files) told[file] = true;
    },
    dismiss(card) {
      for (const id of card.ids) closed.add(id);
      if (card.state === 'O' || card.state === 'A') for (const file of card.files) seen[file] = waits(file)?.tries ?? 0;
      turn += 1;
    },
    /** A folder is being linked; `linkAnswered`: that is done, and what waits was asked for again. */
    linking: () => (linkWaits = true),
    linkAnswered() {
      if (!waits('settings')) linkWaits = false;
    },
    unlinked: () => (linkWaits = false),
    /** A restore drops what waits: that is no save. */
    restoring: (on) => (restore = on),
  };
}

/**
 * What has the place of the message card: a card of `cards`, 'message' (quick exit, a failed Play or opening), or null. `hidden`: a
 * Steam card of Home has the place. `own`: the card about a backup or a restore that is due (BACKUP-SYSTEM-1). `demoOnEmptyHome`: Home without games has no place for a data notice while the demo is open.
 */
export function messagePlace({ cards, message, hidden, demoOnEmptyHome = false, own = null }) {
  if (hidden) return null;
  const card = demoOnEmptyHome ? null : (cards[0] ?? null);
  if (card?.urgent) return card;
  if (own && !demoOnEmptyHome) return own;
  return message ? 'message' : card;
}

/** Subscribe, then ask: nothing can fall between. An answer that is older than an event is dropped by its `seq`. */
export async function listenThenAsk(api, take) {
  const stop = await api.onDataNotice(take);
  try {
    take(await api.dataNotices());
  } catch {
    // the events still come
  }
  return stop;
}
