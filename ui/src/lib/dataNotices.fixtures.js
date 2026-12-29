// SEC-AUDIT-1.3: the data notices of the mock backend (`#data=<case>`, see mock.js). `dataPlayer` follows the rules of the real
// one (tech-design 14.4; crates/library/src/adapters/data_health.rs); mock.datanotices.test.js holds both to the contract file.
const DATA = '/Users/me/Library/Application Support/dev.vuvn.vuretro';

export function dataPlayer() {
  let notices = { seq: 0, start: [], unsaved: [] };
  let lastId = 0;
  const tries = { library: 0, settings: 0 };
  const fns = new Set();
  const now = () => structuredClone(notices);
  const set = (change) => {
    const next = { ...notices, ...change };
    if (JSON.stringify(next) === JSON.stringify(notices)) return;
    notices = { ...next, seq: notices.seq + 1 };
    fns.forEach((fn) => fn(now()));
  };
  const others = (list, file) => list.filter((n) => n.file !== file);
  const copyOf = (file) => `${DATA}/damaged/${file}-1798500000.json`;
  return {
    now,
    listen: (fn) => (fns.add(fn), () => fns.delete(fn)),
    /** A load found the file like this. */
    found(file, kind, { games = null, copied = kind === 'part' || kind === 'whole' } = {}) {
      const show = copied ? copyOf(file) : kind === 'unreadable' ? `${DATA}/${file}.json` : null;
      set({ start: [...others(notices.start, file), { id: ++lastId, file, kind, games, copied, show }], unsaved: others(notices.unsaved, file) });
    },
    /** The copy that could not be made at the load is there now. */
    copied: (file) => set({ start: notices.start.map((n) => (n.file === file ? { ...n, copied: true, show: copyOf(file) } : n)) }),
    /** A save that the app asked for failed. */
    fail(file, why) {
      const known = notices.unsaved.find((n) => n.file === file && n.why === why);
      const next = { id: known?.id ?? ++lastId, file, tries: ++tries[file], why };
      set({ unsaved: known ? notices.unsaved.map((n) => (n === known ? next : n)) : [...others(notices.unsaved, file), next] });
    },
    save(file) {
      const gone = (n) => n.file === file && (n.kind === 'unreadable' || n.kind === 'away');
      set({ start: notices.start.filter((n) => !gone(n)), unsaved: others(notices.unsaved, file) });
    },
  };
}

const both = (f) => (d) => ['library', 'settings'].forEach((file) => f(d, file));

/** `start`: what the loads found; `later`: 0.6 s after the page listens. The states are those of the screen spec, section 3. */
export const DATA_CASES = {
  hold: {}, // all is well: go on with dataMock
  part: { start: (d) => d.found('library', 'part', { games: 3 }) },
  part1: { start: (d) => d.found('library', 'part', { games: 1 }) },
  partnull: { start: (d) => d.found('library', 'part') },
  whole: { start: (d) => d.found('library', 'whole') },
  settings: { start: (d) => d.found('settings', 'part') },
  both: { start: both((d, file) => d.found(file, 'whole')) },
  nocopy: { start: (d) => d.found('library', 'whole', { copied: false }) },
  bothnocopy: { start: both((d, file) => d.found(file, 'whole', { copied: false })) },
  onecopy: { start: both((d, file) => d.found(file, 'whole', { copied: file === 'library' })) },
  latecopy: { start: (d) => d.found('library', 'whole', { copied: false }), later: (d) => d.copied('library') },
  unreadable: { start: (d) => d.found('library', 'unreadable') },
  unreadablesettings: { start: (d) => d.found('settings', 'unreadable') },
  unreadableboth: { start: both((d, file) => d.found(file, 'unreadable')) },
  away: { start: (d) => d.found('library', 'away') },
  awaysettings: { start: (d) => d.found('settings', 'away') },
  awayboth: { start: both((d, file) => d.found(file, 'away')) },
  full: { later: (d) => d.fail('library', 'diskFull') },
  fullboth: { later: both((d, file) => d.fail(file, 'diskFull')) },
  cannotwrite: { later: (d) => d.fail('library', 'cannotWrite') },
  notmarked: { later: (d) => d.fail('settings', 'notMarked') },
  appeared: { later: (d) => d.fail('library', 'appeared') },
  appearedsettings: { later: (d) => d.fail('settings', 'appeared') },
  // refused while its start notice is open (VDN-13): go on with dataMock.fail('settings', ...)
  refused: { start: (d) => d.found('settings', 'unreadable'), later: (d) => d.fail('settings', 'unreadable') },
  refusedaway: { start: (d) => d.found('settings', 'away'), later: (d) => d.fail('settings', 'away') },
  // each file its own cause: the full disk of the library must show
  twocauses: { start: (d) => d.found('settings', 'unreadable'), later: (d) => (d.fail('settings', 'unreadable'), d.fail('library', 'diskFull')) },
};
