// BACKUP-SYSTEM-1, B5: the cards about a backup and a restore, their words, their order and what outlives a reload
// (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 3 and 4: VBK-9 to VBK-11, 16, 23 to 28; tech-design 4 and 7: P4 to P7).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createAfterReload, KEY } from './afterReload.js';
import { createBackupNotices } from './backupNotices.js';
import { messagePlace } from './dataNotices.js';

const memory = (data = {}) => ({ data, getItem: (k) => data[k] ?? null, setItem: (k, v) => void (data[k] = String(v)), removeItem: (k) => void delete data[k] });
const refuses = () => ({ getItem: () => { throw new Error('no'); }, setItem: () => { throw new Error('no'); }, removeItem: () => { throw new Error('no'); } });
/** The page as it starts with `storage`. */
const page = (storage) => {
  const p = createBackupNotices(createAfterReload(() => storage));
  p.start();
  return p;
};
const save = (n, why = 'unreadable') => ({ area: 'saves', console: null, file: `saves/${n}.srm`, folder: false, show: `/data/saves/${n}.srm`, place: `Game saves (saves/${n}.srm)`, why });
const saves = (count, why) => Array.from({ length: Math.min(count, 200) }, (_, n) => save(n, why));
const card = (console, file, why, show = `/data/${file ?? console}`) => ({ area: 'card', console, file, folder: !file, show, place: `${console} ${file}`, why });
const dc = (why, file = 'vmu_save_A1.bin') => card('dreamcast', file, why);
const ps2 = (why, file = 'Mcd001.ps2') => card('ps2', file, why);
const made = (left_out, more = {}) => ({ path: '/x/b.zip', files: 7, bytes: 9, older_kept: false, left_out, left_out_more: 0, cards_kept: [], ...more });
const kept = (console, file) => ({ console, file, kept: `before-restore-7-${file}`, show: `/data/backups/before-restore-7-${file}` });
const told = (left_out, more) => {
  const p = page(memory());
  p.made(made(left_out, more));
  return p.cards()[0] ?? null;
};
const restored = (left_out, cards_kept = []) => {
  const s = memory();
  assert.deepEqual(page(s).restored({ ...made(left_out), cards_kept }), []);
  return page(s).cards();
};
const words = (c) => [c.title, c.body, c.label, c.path, c.show];

const SAVED = 'Backup saved, but not everything is in it';
const ELSE = 'Everything else was saved.';

test('VBK-23, T13: one place, by its reason', () => {
  for (const [why, last] of [
    ['unreadable', 'Check that it can be opened, then back up again.'],
    ['away', 'It leads to a place that is not there. If that is a drive, connect it, then back up again.'],
    ['link', 'It is a link, and a backup does not follow it. Put the real file or folder there, then back up again.'],
    ['notFile', 'It is not a normal file or folder. Move it away, then back up again.'],
  ]) {
    assert.deepEqual(words(told([save(0, why)])), [SAVED, `One place is missing from it. ${ELSE} ${last}`, 'Left out', 'Game saves (saves/0.srm)', '/data/saves/0.srm']);
  }
});

test('VBK-23, T13: several and many: every name on a line of its own, then how many more', () => {
  const they = 'Check that they can be opened, then back up again.';
  for (const n of [2, 4, 200]) {
    const c = told(saves(n));
    assert.equal(c.body, `${n} places are missing from it. ${ELSE} ${they}`);
    assert.deepEqual(c.path.split('\n'), saves(n).map((l) => l.place));
  }
  const c = told(saves(250), { left_out_more: 50 });
  assert.equal(c.body, `250 places are missing from it. ${ELSE} ${they}`);
  const lines = c.path.split('\n');
  assert.deepEqual([lines.length, lines.at(-1)], [201, 'and 50 more']);
  const last = (...whys) => told(whys.map((w, n) => save(n, w))).body.split(`${ELSE} `)[1];
  assert.equal(last('away', 'away'), 'They lead to places that are not there. If that is a drive, connect it, then back up again.');
  for (const mix of [['link', 'link'], ['notFile', 'notFile'], ['unreadable', 'away']]) assert.equal(last(...mix), 'Check these places, then back up again.');
});

test('VBK-23: "Show in folder" opens the first that can be shown; without one there is no button', () => {
  assert.equal(told([{ ...save(0), show: undefined }, save(1)]).show, '/data/saves/1.srm');
  assert.equal(told([{ ...save(0), show: undefined }]).show, null);
  assert.equal(told([]), null, 'nothing is missing: no card');
});

test('VBK-9, 24, T5: only cards are missing: one, by its reason', () => {
  const one = 'A memory card is not in the backup';
  const some = 'Some memory cards are not in the backup';
  const link = 'and a backup does not follow links. Everything else was saved.';
  const cannot = `Vuretro could not read it as a memory card. ${ELSE} Check this file, then back up again.`;
  for (const [l, title, body, names] of [
    [dc('size'), one, `The file is not a complete memory card. ${ELSE} Put a good copy in its place, then back up again.`, 'Dreamcast: vmu_save_A1.bin'],
    [ps2('link'), one, `It is a link, or behind one, ${link} Put the real file or folder there, then back up again.`, 'PS2: Mcd001.ps2'],
    [ps2('link', null), some, `Their folder is a link, or behind one, ${link} Put the real folder there, then back up again.`, 'PS2: folder memcards'],
    [dc('notFile'), one, cannot, 'Dreamcast: vmu_save_A1.bin'],
    [dc('unreadable'), one, cannot, 'Dreamcast: vmu_save_A1.bin'],
    [dc('unreadable', null), some, `Vuretro could not open the folder they are in. ${ELSE} Check that your account can open it, then back up again.`, 'Dreamcast: folder dc'],
  ]) {
    assert.deepEqual(words(told([l])), [title, body, 'Left out', names, l.show]);
    assert.doesNotMatch(body, /drive/);
  }
});

test('VBK-9, 24, T5: several cards, one line for each console', () => {
  const c = told([dc('link'), dc('link', 'vmu_save_B1.bin'), ps2('link', null)]);
  assert.equal(c.title, 'Some memory cards are not in the backup');
  assert.equal(c.body, `They are links, or behind one, and a backup does not follow links. ${ELSE} Put the real files or folder there, then back up again.`);
  assert.equal(c.path, 'Dreamcast: vmu_save_A1.bin, vmu_save_B1.bin\nPS2: folder memcards');
  for (const mix of [[dc('size'), dc('size', 'x')], [dc('link'), ps2('size')]]) {
    assert.equal(told(mix).body, `Vuretro could not read them as memory cards. ${ELSE} Check these files, then back up again.`);
  }
});

test('VBK-24: a card and a save are missing: T13 alone, with the card named by the backend', () => {
  const p = page(memory());
  p.made(made([dc('link'), save(0)]));
  assert.equal(p.cards().length, 1);
  const [c] = p.cards();
  assert.deepEqual([c.title, c.path], [SAVED, 'dreamcast vmu_save_A1.bin\nGame saves (saves/0.srm)']);
});

test('VBK-25: an older backup that was kept: the last two sentences, in T5 and T13', () => {
  const end = ' (not complete).zip';
  const name = (n) => 'é'.repeat(n - end.length) + end;
  const cut = `${'é'.repeat(20)}…${'é'.repeat(20)}${end}`;
  for (const list of [[save(0)], saves(4), [dc('size')], [dc('size'), ps2('size')]]) {
    for (const [path, file] of [['/x/y/b (not complete).zip', 'b (not complete).zip'], ['C:\\me\\b (not complete 2).zip', 'b (not complete 2).zip'], [`/x/${name(60)}`, name(60)], [`/x/${name(61)}`, cut]]) {
      assert.ok(told(list, { older_kept: true, path }).body.endsWith(` This backup is saved as “${file}”. Your older backup is unchanged.`), file);
    }
    assert.doesNotMatch(told(list).body, /older|saved as/);
  }
});

test('VBK-9, T6: a card that was not restored', () => {
  const rest = 'Everything else was restored.';
  const now = 'What is there now is unchanged.';
  const damaged = `It is damaged in the backup. A card you already had is unchanged. ${rest}`;
  const good = `The card in the backup is good, but Vuretro could not put it in its place. ${now} ${rest} Check that place, then restore again.`;
  const one = 'A memory card was not restored';
  for (const [why, body, show] of [['damaged', damaged, null], ['size', damaged, null], ['link', good], ['notFile', good], ['unreadable', good], ['notKept', good]]) {
    const l = dc(why);
    assert.deepEqual(words(restored([l])[0]), [one, body, 'Not restored', 'Dreamcast: vmu_save_A1.bin', show === null ? null : l.show], why);
  }
  const some = 'Some memory cards were not restored';
  const [all] = restored([dc('damaged'), ps2('damaged')]);
  assert.deepEqual(words(all), [some, `They are damaged in the backup. Cards you already had are unchanged. ${rest}`, 'Not restored', 'Dreamcast: vmu_save_A1.bin\nPS2: Mcd001.ps2', null]);
  const [mix] = restored([{ ...dc('damaged'), show: undefined }, ps2('link')]);
  assert.deepEqual([mix.title, mix.body, mix.show], [some, `Vuretro could not put them in their place. ${now} ${rest}`, '/data/Mcd001.ps2']);
});

test('VBK-9, T9: an old card that was kept, with its new name', () => {
  const one = 'Its size or its name is not that of a memory card, so the copy made before the restore could not hold it. It is now in the “backups” folder.';
  const some = 'Their size or their name is not that of a memory card, so the copy made before the restore could not hold them. They are now in the “backups” folder.';
  const a = kept('dreamcast', 'vmu_save_A1.bin');
  const b = kept('ps2', 'Mcd001.ps2');
  assert.deepEqual(words(restored([], [a])[0]), ['Your old memory card was kept', one, 'Kept as', `Dreamcast: ${a.kept}`, a.show]);
  assert.deepEqual(words(restored([], [a, b])[0]), ['Your old memory cards were kept', some, 'Kept as', `Dreamcast: ${a.kept}\nPS2: ${b.kept}`, a.show]);
});

test('P4, VBK-10: a notice outlives every reload until it is closed, and then never comes back', () => {
  const s = memory();
  page(s).restored({ ...made([dc('damaged')]), cards_kept: [kept('ps2', 'Mcd001.ps2')] });
  assert.equal(page(s).cards().length, 2);
  const p = page(s);
  assert.deepEqual(p.cards().map((c) => c.title), ['A memory card was not restored', 'Your old memory card was kept'], 'T6, then T9');
  p.close(p.cards()[0]);
  assert.deepEqual(p.cards().map((c) => c.label), ['Kept as']);
  assert.deepEqual(page(s).cards().map((c) => c.label), ['Kept as'], 'after another reload');
  p.close(p.cards()[0]);
  assert.deepEqual([p.cards(), page(s).cards(), s.data], [[], [], {}]);
});

test('P4: a later restore with nothing to say clears what an earlier one said', () => {
  const s = memory();
  page(s).restored(made([dc('damaged')]));
  assert.deepEqual(page(s).restored(made([])), []);
  assert.deepEqual([page(s).cards(), s.data], [[], {}]);
});

test('P4: nothing is shown before the reload, and only codes and data are kept', () => {
  const s = memory();
  const p = page(s);
  p.restored(made([dc('damaged')]));
  assert.deepEqual(p.cards(), []);
  assert.doesNotMatch(s.data[KEY], /damaged in the backup|not restored/);
});

test('P4, P5: broken content and codes that are not known are skipped', () => {
  const good = { code: 'kept', kept: [kept('ps2', 'Mcd001.ps2')] };
  for (const text of ['{', '5', 'null', '{"code":"kept"}', '[]']) assert.deepEqual(page(memory({ [KEY]: text })).cards(), [], text);
  const odd = [null, 7, { code: 'new' }, { code: 'constructor' }, { code: 'kept' }, { code: 'kept', kept: [] }, { code: 'kept', kept: [null] }, { code: 'notRestored', leftOut: 'x' }, { code: 'backup', leftOut: [{}] }];
  for (const o of odd) assert.equal(page(memory({ [KEY]: JSON.stringify([o, good]) })).cards().length, 1, JSON.stringify(o));
});

test('P4, VBK-16: the storage refuses: all that a reload would lose, in the order of the cards', () => {
  const p = page(refuses());
  assert.deepEqual(p.cards(), []);
  p.made(made([save(0)]));
  assert.equal(p.cards().length, 1, 'told at once also without a storage');
  const all = p.restored({ ...made([dc('damaged')]), cards_kept: [kept('ps2', 'Mcd001.ps2')] });
  assert.deepEqual(all.map((c) => c.label), ['Not restored', 'Kept as', 'Left out']);
  assert.deepEqual(page(refuses()).restored(made([])), [], 'nothing to say: just the reload');
});

test('P6, VBK-26: a backup is told at once, stays over a reload and a restore, and goes with the next backup', () => {
  const s = memory();
  let p = page(s);
  p.made(made([save(0)], { older_kept: true, path: '/x/b (not complete).zip' }));
  const { body } = p.cards()[0];
  p = page(s);
  assert.equal(p.cards()[0].body, body, 'after a reload, with the name of the file');
  p.restored(made([dc('damaged')]));
  p = page(s);
  assert.deepEqual(p.cards().map((c) => c.label), ['Not restored', 'Left out'], 'after the restore');
  p.made(made(saves(250), { left_out_more: 50 }));
  assert.equal(page(s).cards().length, 2);
  assert.match(page(s).cards()[1].path, /and 50 more$/);
  p.made(made([]));
  assert.deepEqual(p.cards().map((c) => c.label), ['Not restored'], 'a whole backup takes the old notice away');
  assert.deepEqual(page(s).cards().map((c) => c.label), ['Not restored']);
});

test('P7, VBK-28: a restore that stopped shows the kept cards at once; an earlier one that is still open is not lost', () => {
  const s = memory();
  const p = page(s);
  p.stopped([]);
  assert.deepEqual(p.cards(), []);
  p.stopped([kept('dreamcast', 'vmu_save_A1.bin')]);
  p.stopped([kept('ps2', 'Mcd001.ps2')]);
  assert.deepEqual(p.cards().map((c) => c.title), ['Your old memory cards were kept']);
  assert.deepEqual(s.data, {}, 'no reload follows');
  p.close(p.cards()[0]);
  assert.deepEqual(p.cards(), []);
});

test('P4, 03e: a restore that works after one that stopped: T9 still names every kept card, each once', () => {
  const [a, b, c] = [kept('dreamcast', 'vmu_save_A1.bin'), kept('ps2', 'Mcd001.ps2'), kept('ps2', 'Mcd002.ps2')];
  const both = `Dreamcast: ${a.kept}\nPS2: ${b.kept}`;
  for (const [second, title, names] of [
    [[], 'Your old memory card was kept', `Dreamcast: ${a.kept}`],
    [[b], 'Your old memory cards were kept', both],
  ]) {
    const s = memory();
    const p = page(s);
    p.stopped([a]);
    assert.deepEqual(p.restored({ ...made([]), cards_kept: second }), []);
    assert.deepEqual(page(s).cards().map((n) => [n.title, n.path, n.show]), [[title, names, a.show]], 'after the reload');
    page(s).restored({ ...made([]), cards_kept: [c] });
    const again = page(s);
    assert.deepEqual(again.cards().map((n) => n.path), [second.length ? `${both}, ${c.kept}` : `${names}\nPS2: ${c.kept}`], 'also over the next restore');
    again.close(again.cards()[0]);
    again.restored(made([]));
    assert.deepEqual([page(s).cards(), s.data], [[], {}], 'closed: never again');
  }
});

test('P4, 03e: the storage refuses after a restore that stopped: the dialog names the open kept cards too', () => {
  const p = page(refuses());
  p.stopped([kept('dreamcast', 'vmu_save_A1.bin')]);
  assert.deepEqual(p.restored(made([])).map((n) => n.path), ['Dreamcast: before-restore-7-vmu_save_A1.bin']);
});

test('a new notice is a new card, also with the same words; the same one stays the same', () => {
  const p = page(memory());
  p.made(made([save(0)]));
  const { key } = p.cards()[0];
  assert.equal(p.cards()[0].key, key);
  p.made(made([save(0)]));
  assert.notEqual(p.cards()[0].key, key);
});

test('VBK-27, section 4: what can still be lost, then the restore, the backup, a game that closed, and what is past', () => {
  const urgent = { state: 'F', urgent: true };
  const past = { state: 'L1', urgent: false };
  const own = { code: 'backup' };
  const at = (over) => messagePlace({ cards: [], message: false, hidden: false, own: null, ...over });
  assert.equal(at({ cards: [urgent, past], own, message: true }), urgent);
  assert.equal(at({ cards: [past], own, message: true }), own);
  assert.equal(at({ cards: [past], message: true }), 'message');
  assert.equal(at({ cards: [past] }), past);
  assert.equal(at({ own }), own);
  assert.equal(at({ own, hidden: true }), null);
  assert.equal(at({ own, message: true, demoOnEmptyHome: true }), 'message');
  assert.equal(at({ own, demoOnEmptyHome: true }), null);
});

test('the card: names on lines of their own; a label without a button; the page asks once, after its listeners', () => {
  const read = (f) => readFileSync(new URL(f, import.meta.url), 'utf8');
  const qx = read('../components/QuickExitCard.svelte');
  assert.match(qx, /\.path\.lines \{[^}]*white-space: pre-wrap/);
  assert.match(qx, /\{#if !data \|\| t\.show\}/);
  const app = read('../App.svelte');
  assert.ok(app.indexOf('startBackupNotices()') > app.indexOf('onNativeInstallLog'));
});
