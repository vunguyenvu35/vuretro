// BACKUP-SAVES-SKIPPED-1: the words of a backup that lacks something (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 3c, VBK-17 to VBK-19).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { notAllText, missingLine } from './backupText.js';

const lo = (why = 'unreadable', n = 0) => ({ area: 'saves', file: `saves/${n}.srm`, folder: false, place: `Game saves (saves/${n}.srm)`, why });
const all = (count, why) => Array.from({ length: Math.min(count, 200) }, (_, i) => lo(why, i));
const summary = (count, more = {}) => ({ path: '/x/b.zip', files: 7, bytes: 9, older_kept: false, left_out: all(count), left_out_more: Math.max(0, count - 200), ...more });
const FIRST = 'Backup saved, but not everything is in it';

test('VBK-17: nothing left out has no text of its own', () => {
  assert.equal(notAllText(summary(0)), null);
});

test('VBK-17: one, two and three places are named, four and more are counted', () => {
  const p = (n) => `Game saves (saves/${n}.srm)`;
  const they = 'Check that they can be opened, then back up again.';
  assert.equal(notAllText(summary(1)), `${FIRST}\nNot in it: ${p(0)}\nCheck that it can be opened, then back up again.`);
  assert.equal(notAllText(summary(2)), `${FIRST}\nNot in it:\n${p(0)}\n${p(1)}\n${they}`);
  assert.equal(notAllText(summary(3)), `${FIRST}\nNot in it:\n${p(0)}\n${p(1)}\n${p(2)}\n${they}`);
  assert.equal(notAllText(summary(4)), `${FIRST}\nNot in it:\n${p(0)}\n${p(1)}\nand 2 more\n${they}`);
  assert.equal(notAllText(summary(250)), `${FIRST}\nNot in it:\n${p(0)}\n${p(1)}\nand 248 more\n${they}`);
});

test('VBK-17: an older backup that was kept: the name of the new file, then that the older one is unchanged', () => {
  const last = (path) => notAllText(summary(1, { older_kept: true, path })).split('\n').slice(-2);
  const unchanged = 'Your older backup is unchanged.';
  assert.deepEqual(last('/x/y/b (not complete).zip'), ['Saved as “b (not complete).zip”', unchanged]);
  assert.deepEqual(last('C:\\Users\\me\\b (not complete 2).zip'), ['Saved as “b (not complete 2).zip”', unchanged]);
  const end = ' (not complete).zip';
  const long = (n) => 'é'.repeat(n - end.length) + end;
  assert.equal(last(`/x/${long(60)}`)[0], `Saved as “${long(60)}”`);
  const cut = `${'é'.repeat(20)}…${'é'.repeat(20)}${end}`;
  assert.equal([...cut].length, 60);
  assert.equal(last(`/x/${long(61)}`)[0], `Saved as “${cut}”`);
});

test('VBK-18: the last line follows the reason', () => {
  const last = (...whys) => notAllText(summary(0, { left_out: whys.map(lo) })).split('\n').at(-1);
  assert.equal(last('away'), 'It leads to a place that is not there. If that is a drive, connect it, then back up again.');
  assert.equal(last('link'), 'It is a link, and a backup does not follow it. Put the real file or folder there, then back up again.');
  assert.equal(last('notFile'), 'It is not a normal file or folder. Move it away, then back up again.');
  assert.equal(last('away', 'away'), 'They lead to places that are not there. If that is a drive, connect it, then back up again.');
  for (const mix of [['link', 'link'], ['notFile', 'notFile'], ['unreadable', 'away'], ['link', 'unreadable', 'away']]) {
    assert.equal(last(...mix), 'Check these places, then back up again.');
  }
});

test('VBK-19: the line in the question before a restore', () => {
  const line = (missing, missing_more = 0) => missingLine({ missing, missing_more });
  const stays = 'What is not in it stays as it is on this computer.';
  const p = (n) => `Game saves (saves/${n}.srm)`;
  assert.equal(line([]), null);
  assert.equal(line(all(1)), `• Not in this backup: ${p(0)}. ${stays}`);
  assert.equal(line(all(2)), `• Not in this backup: ${p(0)}; ${p(1)}. ${stays}`);
  assert.equal(line(all(3)), `• Not in this backup: ${p(0)}; ${p(1)}; ${p(2)}. ${stays}`);
  assert.equal(line(all(4)), `• Not in this backup: ${p(0)}; ${p(1)}; and 2 more. ${stays}`);
  assert.equal(line(all(200), 50), `• Not in this backup: ${p(0)}; ${p(1)}; and 248 more. ${stays}`);
  assert.equal(line([], 1), `• Something is not in this backup, but the list of it cannot be read. ${stays}`);
});

test('the page uses them: after "Replaces", 20 s for Back up and Restore, 8 s for Export; a long path breaks in the question', () => {
  const page = readFileSync(new URL('../components/Backup.svelte', import.meta.url), 'utf8');
  assert.match(page, /• Replaces [^\n]*\n\s*missingLine\(m\),/);
  assert.match(page, /notAllText\(s\)/);
  assert.equal(page.match(/LONG_ERROR\)/g)?.length, 3, 'the toast of an incomplete backup, Back up, Restore');
  const dialog = readFileSync(new URL('../components/ConfirmDialog.svelte', import.meta.url), 'utf8');
  assert.match(dialog, /\.msg \{[^}]*overflow-wrap: anywhere/);
});

// BACKUP-SYSTEM-1, B4: the backend answers with an object, and an error of the file window is still a text
test('the page shows the text of a refused or failed backup', () => {
  const page = readFileSync(new URL('../components/Backup.svelte', import.meta.url), 'utf8');
  const shown = page.match(/toast\((.+), 'error', errorMs\)/)[1];
  const say = new Function('e', `return ${shown}`);
  assert.equal(say({ code: 'failed', game: null, text: 'one\ntwo', cards_kept: [], left_out: [] }), 'one\ntwo');
  assert.equal(say('plain'), 'plain');
  assert.equal(say(new Error('broken')), 'Error: broken');
});
