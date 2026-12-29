// SEC-AUDIT-1.3: which data notice the page shows, with which words (docs/03-design/SEC-AUDIT-1.3/screen-spec.md; N42, and N4
// to N9 on the page). Every text is read from the spec's table, so a changed word fails here.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { DATA_CASES, dataPlayer } from './dataNotices.fixtures.js';
import { createDataNotices, listenThenAsk, messagePlace, SAVED } from './dataNotices.js';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const spec = read('../../../docs/03-design/SEC-AUDIT-1.3/screen-spec.md');
const texts = {};
{
  let at = '';
  for (const line of spec.split('## 4. Texts')[1].split('**The row under the text**')[0].split('\n')) {
    const [, id, where, text] = line.split('|').map((s) => s?.trim());
    if (!text || id === '#') continue;
    at = id || at;
    // the first `...` keeps its space at the start
    texts[`${at} ${where}`.trim()] = [...line.split('|').slice(3).join('|').matchAll(/`([^`]*)`/g)].map((m) => m[1]);
  }
}
const T = (key, n = 0) => {
  assert.ok(texts[key]?.[n], `the spec has "${key}"`);
  return texts[key][n];
};
const SAFE = T('SAFE');
const DATA = '/Users/me/Library/Application Support/dev.vuvn.vuretro';
const CTX = { loaded: true, linked: false, dataDir: DATA };

/** A page fed by the stand-in of the backend. */
function open(play, ctx = {}) {
  const d = dataPlayer();
  const page = createDataNotices();
  const toasts = [];
  const take = (n) => page.tell(n) && toasts.push(SAVED);
  play?.start?.(d);
  d.listen(take);
  take(d.now());
  play?.later?.(d);
  const p = { d, page, toasts, ctx: { ...CTX, ...ctx }, all: () => page.cards(p.ctx) };
  /** The card on the screen; drawing it is what tells the person. */
  p.top = () => {
    const c = p.all()[0] ?? null;
    if (c) page.drawn(c);
    return c;
  };
  p.close = () => page.dismiss(p.top());
  return p;
}
const said = (c) => c && { title: c.title, body: c.body, label: c.label, show: c.show };
const card = (title, body, label = '', show = null) => ({ title, body, label, show });
const copy = (file) => `${DATA}/damaged/${file}-1798500000.json`;
const KEPT = 'A copy was kept.';

test('VDN-1: nothing to tell, nothing shown', () => {
  assert.deepEqual(open().all(), []);
  assert.deepEqual(open().toasts, []);
});

test('N4, VDN-2: a damaged file: every text of the spec, for 1, 3 and some games', () => {
  const body = T('N1 L1 body').replace('{n}', '3') + SAFE;
  assert.deepEqual(said(open(DATA_CASES.part).top()), card(T('N1 L1 title'), body, KEPT, copy('library')));
  assert.equal(open(DATA_CASES.part1).top().body, T('N1 L1 body').replace('for {n} games', T('N1 L1 body', 1)) + SAFE);
  assert.equal(open(DATA_CASES.partnull).top().body, T('N1 L1 body').replace('for {n} games', T('N1 L1 body', 3)) + SAFE);
  assert.deepEqual(said(open(DATA_CASES.whole).top()), card(T('N2 L2 title'), T('N2 L2 body') + SAFE, KEPT, copy('library')));
});

test('VDN-3: damaged settings speak of a linked folder only when none is linked now', () => {
  const settings = (link) => card(T('N3 S1 title'), T('N3 S1 body') + link + SAFE, KEPT, copy('settings'));
  assert.deepEqual(said(open(DATA_CASES.settings).top()), settings(T('LINK only when no folder is linked now')));
  assert.deepEqual(said(open(DATA_CASES.settings, { linked: true }).top()), settings(''));
  const both = (link) => card(T('N4 LS title'), T('N4 LS body, library whole') + link + SAFE, 'Copies of both files were kept.', copy('library'));
  assert.deepEqual(said(open(DATA_CASES.both).top()), both(T('LINK only when no folder is linked now')));
  assert.deepEqual(said(open(DATA_CASES.both, { linked: true }).top()), both(''));
  const part = open({ start: (d) => (d.found('library', 'part', { games: 3 }), d.found('settings', 'part')) }, { linked: true });
  assert.equal(part.top().body, T('N4 LS body, library in part').replace('{n}', '3') + SAFE);
  assert.equal(part.all().length, 1, 'one card, not two');
});

test('N5, VDN-4: no copy, no claim of one; when it is made the row comes in the same card', () => {
  const p = open({ start: DATA_CASES.latecopy.start });
  const NOCOPY = 'NOCOPY last, when `copied` is false';
  assert.deepEqual(said(p.top()), card(T('N2 L2 title'), T('N2 L2 body') + SAFE + T(NOCOPY)));
  const { key } = p.top();
  p.d.copied('library');
  assert.deepEqual(said(p.top()), card(T('N2 L2 title'), T('N2 L2 body') + SAFE, KEPT, copy('library')));
  assert.equal(p.top().key, key);
  const both = open(DATA_CASES.bothnocopy, { linked: true });
  assert.deepEqual(said(both.top()), card(T('N4 LS title'), T('N4 LS body, library whole') + SAFE + T(NOCOPY, 1)));
  const one = open(DATA_CASES.onecopy);
  assert.deepEqual(one.all().map((c) => c.title), [T('N3 S1 title'), T('N2 L2 title')], 'one after the other');
  one.close();
  assert.equal(one.top().title, T('N2 L2 title'));
  one.close();
  assert.equal(one.top(), null);
});

test('N8, VDN-2: a file that cannot be opened, or is away', () => {
  const AGAIN = T('AGAIN');
  const at = (file) => `${DATA}/${file}.json`;
  assert.deepEqual(said(open(DATA_CASES.unreadable).top()), card(T('N5 O title, library'), T('N5 body') + T('NOW-L') + AGAIN, 'library.json', at('library')));
  assert.deepEqual(said(open(DATA_CASES.unreadablesettings).top()), card(T('N6 O title, settings'), T('N6 body') + T('NOW-S') + AGAIN, 'settings.json', at('settings')));
  const both = open(DATA_CASES.unreadableboth);
  assert.deepEqual(said(both.top()), card(T('N7 O title, both'), T('N7 body') + T('NOW-B') + AGAIN.replace('the file', 'the files'), 'library.json, settings.json', at('library')));
  assert.equal(both.top().mono, true, 'file names');
  assert.equal(open(DATA_CASES.part).top().mono, false);
  const [, tail] = [T('N10 A title'), T('N10 A title', 1).replace('… ', '')];
  assert.deepEqual(said(open(DATA_CASES.away).top()), card(T('N10 A title'), T('N10 body') + T('SEE-L') + T('DRIVE')));
  assert.deepEqual(said(open(DATA_CASES.awaysettings).top()), card(`Vuretro cannot find ${tail}`, T('N10 body') + T('SEE-S') + T('DRIVE')));
  assert.deepEqual(said(open(DATA_CASES.awayboth).top()), card(T('N11 A title, both'), T('N11 body') + T('SEE-B') + T('DRIVE')));
});

test('N9, VDN-2: changes that are not saved, each cause', () => {
  const F = T('N8 F title');
  const RETRY = T('RETRY');
  assert.deepEqual(said(open(DATA_CASES.full).top()), card(F, T('N8 `diskFull`', 1) + RETRY));
  assert.deepEqual(said(open(DATA_CASES.fullboth).top()), card(F, T('N8 `diskFull`', 1) + RETRY));
  assert.equal(open(DATA_CASES.fullboth).all().length, 1);
  assert.deepEqual(said(open(DATA_CASES.cannotwrite).top()), card(F, T('N8 `cannotWrite`', 1) + RETRY, 'Data folder', DATA));
  assert.deepEqual(said(open(DATA_CASES.notmarked).top()), card(F, T('N8 `notMarked`', 1) + RETRY, 'Folder native/pc in the data folder', DATA));
  assert.equal(open(DATA_CASES.cannotwrite, { dataDir: '' }).top().label, '', 'no folder known: no row');
  const G = T('N12 G title');
  assert.deepEqual(said(open(DATA_CASES.appearedsettings).top()), card(G, T('N12 `appeared`', 1)));
  assert.deepEqual(said(open(DATA_CASES.appeared).top()), card(G, T('N12 `appeared`', 1).replace('A settings file', T('N12 `appeared`', 2))));
});

test('VDN-11: many failures are one card; after X only another cause shows it again', () => {
  const p = open(DATA_CASES.full);
  const { key } = p.top();
  for (let i = 0; i < 5; i++) p.d.fail('library', 'diskFull');
  assert.deepEqual(p.all().map((c) => c.key), [key]);
  p.d.fail('library', 'cannotWrite');
  assert.equal(p.top().key, key, 'the text changes in place');
  assert.equal(p.top().body, T('N8 `cannotWrite`', 1) + T('RETRY'));
  p.close();
  p.d.fail('library', 'cannotWrite');
  assert.equal(p.top(), null);
  p.d.fail('library', 'diskFull');
  assert.notEqual(p.top().key, key, 'a card that was closed comes as a new one');
});

test('VDN-12: saved after all: the card goes and one toast says it, also after X; never without a card, nor in a restore', () => {
  assert.equal(SAVED, T('N9 F0 toast, info'));
  const p = open(DATA_CASES.fullboth);
  p.top();
  p.d.save('library');
  p.d.save('settings');
  assert.equal(p.top(), null);
  assert.ok(p.toasts.length >= 1);
  p.toasts.length = 0;
  p.d.save('library');
  assert.deepEqual(p.toasts, []);
  p.d.fail('library', 'diskFull');
  p.close();
  p.d.save('library');
  assert.deepEqual(p.toasts, [SAVED], 'X had closed it');

  const unseen = open(DATA_CASES.full); // it waited behind another card
  unseen.d.save('library');
  assert.deepEqual(unseen.toasts, []);

  const r = open(DATA_CASES.full);
  r.top();
  r.page.restoring(true);
  r.d.save('library');
  assert.deepEqual(r.toasts, [], 'dropped, not saved');
  r.page.restoring(false);
  r.d.fail('library', 'diskFull');
  assert.ok(r.top());
});

for (const [name, why] of [['unreadable', 'unreadable'], ['away', 'away']]) {
  for (const [file, other] of [['settings', 'library'], ['library', 'settings']]) {
    test(`N42, VDN-13: ${name} ${file}: refused saves are told once, after the start notice was closed`, () => {
      const p = open({ start: (d) => d.found(file, why) });
      const start = p.top().title;
      for (let i = 0; i < 5; i++) p.d.fail(file, why);
      assert.deepEqual(p.all().map((c) => c.title), [start], 'nothing more while it is open');
      p.close();
      assert.equal(p.top(), null);
      p.d.fail(file, why);
      const { title, body } = p.top();
      assert.equal(title, T('N12 G title'));
      const end = why === 'away' ? T('DRIVE') : T('AGAIN');
      const words = T(`N12 \`${why}\``, 1) + end;
      assert.equal(body, file === 'settings' ? words : words.replace('its settings file', 'its library file'));
      assert.doesNotMatch(body, /tries again/);
      p.close();
      for (let i = 0; i < 5; i++) p.d.fail(file, why);
      assert.equal(p.top(), null);

      p.d.fail(other, 'diskFull');
      assert.equal(p.top().title, T('N8 F title'), 'the other file is told at any time');
      p.d.save(other);
      assert.equal(p.top(), null);
      assert.deepEqual(p.toasts, [SAVED], `although the ${file} still waits`);
    });
  }
}

test('N42: refused only after the start notice was closed, and it saw no refusal before', () => {
  const p = open(DATA_CASES.unreadablesettings);
  p.close();
  p.d.fail('settings', 'unreadable');
  assert.equal(p.top().title, T('N12 G title'));
});

test('N42, VDN-10: an older answer is dropped; a closed notice stays closed', () => {
  const p = open(DATA_CASES.part);
  const old = p.d.now();
  p.close();
  p.d.fail('library', 'diskFull');
  assert.equal(p.page.tell(old), false);
  assert.equal(p.top().title, T('N8 F title'));
  p.close();
  assert.equal(p.top(), null);
  for (const nothing of [null, undefined, {}]) assert.equal(p.page.tell(nothing), false);
});

test('VDN-9: what the start found waits for the first list; a failed save does not', () => {
  const p = open(DATA_CASES.twocauses, { loaded: false });
  assert.deepEqual(p.all().map((c) => c.title), [T('N8 F title')]);
  p.ctx.loaded = true;
  assert.deepEqual(p.all().map((c) => c.title), [T('N8 F title'), T('N6 O title, settings')]);
});

test('section 6: F, then G, O and A; then what is past, settings before library', () => {
  const p = open({
    start: (d) => (d.found('library', 'part', { games: 2 }), d.found('settings', 'away')),
    later: (d) => d.fail('library', 'diskFull'),
  });
  assert.deepEqual(p.all().map((c) => c.state), ['F', 'A', 'L1']);
  p.d.fail('library', 'appeared');
  assert.deepEqual(p.all().map((c) => c.state), ['G', 'A', 'L1']);
  const f = open({ later: (d) => (d.fail('library', 'diskFull'), d.fail('settings', 'notMarked')) });
  assert.deepEqual(f.all().map((c) => c.files), [['settings'], ['library']]);
});

test('VDN-16b: the folder just linked is spoken of only while those settings wait', () => {
  const RELINK = T('RELINK [17] only when the settings wait, and the person linked a folder in this run and those settings were not saved since');
  const has = (p) => p.top()?.body.endsWith(RELINK) ?? false;
  for (const why of ['diskFull', 'cannotWrite', 'notMarked']) {
    const p = open();
    p.page.linking();
    p.d.fail('settings', why);
    p.page.linkAnswered();
    assert.equal(has(p), true, why);
    p.d.save('settings');
    p.d.fail('settings', why);
    assert.equal(has(p), false, 'saved since');
  }
  const good = open();
  good.page.linking();
  good.page.linkAnswered(); // it was saved
  good.d.fail('settings', 'diskFull');
  assert.equal(has(good), false);
  const none = open({ later: (d) => d.fail('settings', 'diskFull') });
  assert.equal(has(none), false);
  const library = open();
  library.page.linking();
  library.d.fail('library', 'diskFull');
  assert.equal(has(library), false, 'only the library waits');
  const g = open();
  g.page.linking();
  g.d.fail('settings', 'appeared');
  assert.equal(has(g), false, 'not in G');
  const unlinked = open();
  unlinked.page.linking();
  unlinked.d.fail('settings', 'diskFull');
  unlinked.page.unlinked();
  assert.equal(has(unlinked), false);
});

test('VDN-14, VDN-15: one card in the place: F before the message, the message before what is past', () => {
  const [f] = open(DATA_CASES.full).all();
  const [l] = open(DATA_CASES.part).all();
  const place = (over) => messagePlace({ cards: [], message: false, hidden: false, ...over });
  assert.equal(place({}), null);
  assert.equal(place({ message: true }), 'message');
  assert.equal(place({ cards: [f], message: true }), f);
  assert.equal(place({ cards: [l], message: true }), 'message');
  assert.equal(place({ cards: [l] }), l);
  assert.equal(place({ cards: [f], message: true, hidden: true }), null, 'behind the Steam card of Home');
  assert.equal(place({ cards: [f], message: true, demoOnEmptyHome: true }), 'message', 'the card waits for the demo');
});

test('N42: the page subscribes before it asks', async () => {
  const calls = [];
  const api = {
    onDataNotice: async (fn) => (calls.push('listen'), fn({ seq: 2 }), () => calls.push('stop')),
    dataNotices: async () => (calls.push('ask'), { seq: 1 }),
  };
  const got = [];
  const stop = await listenThenAsk(api, (n) => got.push(n.seq));
  assert.deepEqual([calls, got], [['listen', 'ask'], [2, 1]]);
  stop();
  assert.deepEqual(calls, ['listen', 'ask', 'stop']);
  const broken = { onDataNotice: api.onDataNotice, dataNotices: async () => Promise.reject(new Error('no answer')) };
  await listenThenAsk(broken, () => {});
});

test('VDN-19: no text holds a path, a reason code or "JSON"', () => {
  for (const [name, play] of Object.entries(DATA_CASES)) {
    for (const c of open(play).all()) {
      assert.doesNotMatch(`${c.title} ${c.body}`, /[/\\]|JSON|diskFull|cannotWrite|notMarked|unreadable/i, name);
      assert.doesNotMatch(c.label, /Users/);
    }
  }
});

test('the page uses it: App, Escape, a restore, and linking a folder', () => {
  const app = read('../App.svelte');
  assert.match(app, /startDataNotices\(\)/);
  assert.match(app, /messageNow\(\)/);
  const store = read('./store.svelte.js');
  const link = store.split('export async function linkFolder')[1].split('\n}')[0];
  assert.ok(link.indexOf('linkingFolder()') > 0 && link.indexOf('linkingFolder()') < link.indexOf('setRomDir'));
  assert.ok(link.indexOf('folderLinkAnswered()') > link.indexOf('setRomDir'));
  assert.match(store.split('export async function unlinkFolder')[1].split('\n}')[0], /folderUnlinked\(\)/);
  assert.match(store.split('export function escapeBack')[1].split('\n}')[0], /closeMessage\(\)/);
  const backup = read('../components/Backup.svelte');
  assert.ok(backup.indexOf('restoringData(true)') < backup.indexOf('api.restoreBackup('));
  assert.match(backup, /restoringData\(false\)/);
});
