// BACKUP-SAVES-SKIPPED-1: the words of a backup that lacks something, and BACKUP-SYSTEM-1, B5: the row, the question and
// the answers (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 2, 3, 3c; VBK-1 to VBK-8, 15, 19, 28).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { missingLine, question, refused, beforeGame } from './backupText.js';
import { refusal, waitLine } from './playLock.js';

const all = (count) => Array.from({ length: Math.min(count, 200) }, (_, i) => ({ place: `Game saves (saves/${i}.srm)` }));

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

const read = (f) => readFileSync(new URL(f, import.meta.url), 'utf8');
const plain = (html) => html.replace(/<[^>]*>/g, '').replace(/\s+/g, ' ');

test('VBK-1, P3: the words of the row', () => {
  const page = plain(read('../components/Backup.svelte'));
  assert.ok(page.includes('Saves your settings, favorites, collections, controls, cheats and game names in one file. Not in it: games, BIOS files, and the saves of Windows, Steam and native games.'));
  assert.ok(page.includes('Saves and save states of console games (and Dreamcast and PS2 memory cards, if you have any)'));
  assert.doesNotMatch(page, /all (console )?saves/i);
});

const file = (over) => ({ format: 2, app_version: '0.1.7', created: 0, includes: ['settings.json', 'saves'], cards: [], missing: [], missing_more: 0, ...over });

test('VBK-3, P2: the question names what is replaced and what is not', () => {
  const lines = (over) => question(file(over), 'today').message.split('\n');
  const never = '• Not changed, and never in a backup: your games, BIOS files, cores, and the saves of Windows, Steam and native games.';
  const first = '• Made on today by Vuretro 0.1.7.';
  const saves = '• Replaces your settings, favorites, collections, controls, cheats and the saves of console games.';
  const copied = '• What you have now is copied to the “backups” folder first.';
  assert.deepEqual(lines({}), [first, saves, never, copied]);
  const none = '• Replaces your settings, favorites, collections, controls and cheats. This backup has no game saves.';
  assert.deepEqual(lines({ includes: ['settings.json'] }), [first, none, never, copied]);
  assert.deepEqual(lines({ cards: ['ps2'] }), [first, saves, never, '• What you have now, memory cards too, is copied to the “backups” folder first.']);
  const lacks = lines({ missing: all(1) });
  assert.match(lacks[2], /^• Not in this backup: /);
  assert.equal(lacks[3], never);
});

test('VBK-3, T3: the warning names exactly the consoles whose good cards are in the file', () => {
  const warn = (cards) => question(file({ cards }), 'today').warn;
  const text = (c) => `Each ${c} memory card in this backup replaces your whole card. The saves of all games on it are replaced, also those made after the backup.`;
  assert.equal(warn([]), '');
  assert.equal(warn(['dreamcast']), text('Dreamcast'));
  assert.equal(warn(['ps2']), text('PS2'));
  assert.equal(warn(['dreamcast', 'ps2']), text('Dreamcast and PS2'));
  assert.match(read('../components/ConfirmDialog.svelte'), /aria-describedby=\{dlg\.warn \? 'dlg-m dlg-w' : 'dlg-m'\}/, 'VBK-5');
});

test('VBK-6, P1: a game that is open or starting stops both before a file window opens; Export goes on', () => {
  const free = { playing: null, launching: null };
  assert.equal(beforeGame(free, 'backup'), null);
  assert.equal(beforeGame({ ...free, playing: 'Mega Man X8', playingPath: '/x' }, 'backup'), 'Close Mega Man X8 first, then back up.');
  assert.equal(beforeGame({ ...free, launching: { path: '/x', title: 'Zelda' } }, 'restore'), 'Close Zelda first, then restore.');
  const page = read('../components/Backup.svelte');
  assert.ok(page.indexOf('beforeGame(app') < page.indexOf('api.pickSavePath'));
  assert.equal(page.match(/beforeGame\(/g).length, 1, 'in the one start of Back up and Restore');
  assert.doesNotMatch(page.split('const exportCsv')[1].split('</script>')[0], /beforeGame|working\(/);
});

test('VBK-7, 15, 28: each answer of the backend, with its kind', () => {
  const e = (code, text, cards_kept = []) => refused({ code, game: null, text, cards_kept, left_out: [] });
  assert.deepEqual(e('gameOpen', 'Close a first, then restore.'), { text: 'Close a first, then restore.', kind: 'info' });
  assert.deepEqual(e('working', 'A backup or a restore is still running. Wait until it is done, then try again.').kind, 'info');
  assert.deepEqual(e('failed', 'one\ntwo'), { text: 'one\ntwo', kind: 'error' });
  assert.deepEqual(e('failed', 'one\ntwo', [{}]), { text: 'The restore stopped before it was done\none\ntwo', kind: 'error' });
  assert.deepEqual(refused('plain'), { text: 'plain', kind: 'error' });
  assert.deepEqual(refused(new Error('broken')), { text: 'Error: broken', kind: 'error' });
  const page = read('../components/Backup.svelte');
  // VBK-17c: 20 s for the errors of Back up and Restore, which begin in `start`, 8 s for Export
  assert.match(page, /const LONG_ERROR = 20000;/);
  assert.match(page.split('function start(')[1].split('\n  }')[0], /run\(job, LONG_ERROR\)/);
  assert.deepEqual([page.match(/start\('/g).length, page.match(/LONG_ERROR\)/g).length], [2, 1]);
});

test('VBK-8, T8: no game is played during a backup or a restore, a Steam game neither', () => {
  assert.equal(waitLine('backup'), 'Wait until the backup is done, then play.');
  assert.equal(waitLine('restore'), 'Wait until the restore is done, then play.');
  const free = { playing: null, launching: null };
  for (const key of ['/x.sfc', 'steam:570', 'native:one', null]) {
    assert.deepEqual(refusal({ ...free, dataWork: 'backup' }, key), { line: waitLine('backup') });
    assert.equal(refusal({ ...free, dataWork: null }, key), null);
  }
  const store = read('./store.svelte.js');
  for (const fn of ['play', 'playNative', 'runDemo']) assert.match(store.split(`export async function ${fn}(`)[1].slice(0, 160), /mayPlay\(/, fn);
  assert.match(store, /isWaitLine\(e\)/, 'the same words from the backend, after a reload of the page, are no raw error');
});

test('a long path breaks in the question and the names of a card in the card', () => {
  assert.match(read('../components/ConfirmDialog.svelte'), /\.msg \{[^}]*overflow-wrap: anywhere/);
});
