// The words for a backup that lacks something (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 3c). `place` comes ready from the
// backend; the refusals come whole from it.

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
function shortName(path) {
  const name = [...path.split(/[\\/]/).at(-1)];
  return name.length > 60 ? [...name.slice(0, 20), '…', ...name.slice(-39)].join('') : name.join('');
}

/** What to say about a new backup that lacks something; null when it has everything. */
export function notAllText(s) {
  if (!s.left_out.length) return null;
  const { n, places, more } = named(s.left_out, s.left_out_more);
  const why = s.left_out[0].why;
  const alike = s.left_out.every((l) => l.why === why);
  return [
    'Backup saved, but not everything is in it',
    ...(n === 1 ? [`Not in it: ${places[0]}`] : ['Not in it:', ...places]),
    more && `and ${more} more`,
    n === 1 ? ONE[why] : (alike && ALIKE[why]) || MIXED,
    s.older_kept && `Saved as “${shortName(s.path)}”`,
    s.older_kept && 'Your older backup is unchanged.',
  ].filter(Boolean).join('\n');
}

/** The line in the question before a restore; null when the backup lacks nothing. */
export function missingLine({ missing, missing_more }) {
  const stays = 'What is not in it stays as it is on this computer.';
  const { n, places, more } = named(missing, missing_more);
  if (!n) return null;
  if (!missing.length) return `• Something is not in this backup, but the list of it cannot be read. ${stays}`;
  return `• Not in this backup: ${[...places, more && `and ${more} more`].filter(Boolean).join('; ')}. ${stays}`;
}
