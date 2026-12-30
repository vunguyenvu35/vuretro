// STO-18: what the confirmation boxes say when a Windows game is removed and when a folder that a
// removed game left behind is cleaned (docs/01-business-analysis/spec/pc-game-removal.md, REQ-RM-05..07, REQ-LO-05).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { removeCopy, leftoverCopy, isWindowsGame, cleanCopy, askThenClean } from './removal.js';
import { formatBytes } from './layout.js';

const game = (title, system = 'snes') => ({ title, system, path: `/lib/${title}` });

test('a Windows game is recognised by its system', () => {
  assert.equal(isWindowsGame(game('Mega Man X8', 'windows')), true);
  assert.equal(isWindowsGame(game('Zelda')), false);
});

test('removing a Windows game says plainly that its saves are deleted with it', () => {
  const c = removeCopy([game('Mega Man X8', 'windows')]);
  assert.equal(c.title, 'Remove “Mega Man X8”?');
  assert.match(c.warn, /saves/i);
  assert.match(c.warn, /deleted/i);
  assert.match(c.warn, /Windows/);
  assert.match(c.warn, /cannot be undone/i);
  assert.match(c.message, /Windows and game files/);
  assert.equal(c.confirmLabel, 'Remove game');
  assert.equal(c.danger, true);
});

test('removing a game of another system is worded as it always was, with no warning', () => {
  const c = removeCopy([game('Zelda')]);
  assert.equal(c.title, 'Remove “Zelda”?');
  assert.equal(c.message, 'It will be deleted from the vuretro library, along with its play history and preview.');
  assert.equal(c.note, 'Your original file is not touched. You can import it again any time.');
  assert.equal(c.confirmLabel, 'Remove game');
  assert.equal(c.warn, undefined);
});

test('removing several games warns only when a Windows game is among them, and counts them', () => {
  const none = removeCopy([game('a'), game('b')]);
  assert.equal(none.title, 'Remove 2 games?');
  assert.equal(none.warn, undefined);
  assert.equal(none.confirmLabel, 'Remove 2 games');

  const one = removeCopy([game('a'), game('b', 'windows'), game('c')]);
  assert.equal(one.title, 'Remove 3 games?');
  assert.match(one.warn, /1 Windows game/);
  assert.match(one.warn, /saves/i);

  const two = removeCopy([game('a', 'windows'), game('b', 'windows')]);
  assert.match(two.warn, /2 Windows games/);
  assert.match(two.warn, /saves/i);
});

test('cleaning a left behind folder names it, its size, and says its saves go too', () => {
  const c = leftoverCopy({ label: 'megaman-x8', bytes: 1_100_000_000 }, formatBytes);
  assert.equal(c.title, 'Clean “megaman-x8”?');
  assert.match(c.message, /no longer in the library/);
  assert.match(c.message, /1\.1 GB/);
  assert.match(c.message, /close any game that is running/i);
  assert.match(c.warn, /saves/i);
  assert.match(c.warn, /cannot be undone/i);
  assert.equal(c.confirmLabel, 'Clean');
  assert.equal(c.danger, true);
});

// ---- WIZ-ARCHIVE-CRASH: an install that did not finish (docs/03-design/WIZ-ARCHIVE-CRASH/screen-spec.md) ----

const row = (group, clean = 'leftover:road-rash') => ({ group, label: 'road-rash', bytes: 1_100_000_000, clean });

test('C11: the question for an install that did not finish has the words of the screen spec', () => {
  assert.deepEqual(cleanCopy(row('unfinished'), formatBytes), {
    title: 'Clean “road-rash”?',
    message: 'This install did not finish, so the game is not in the library.\n• Gives back about 1.1 GB.\n• Deletes what was installed so far.',
    warn: 'If you already played it from its installer, those saves are deleted too. This cannot be undone.',
    note: 'The file or folder you installed from is not touched.',
    confirmLabel: 'Clean',
    danger: true,
  });
});

test('the question is chosen by the group: both kinds of folder have the same clean name', () => {
  assert.deepEqual(cleanCopy(row('leftover'), formatBytes), leftoverCopy(row('leftover'), formatBytes));
  const again = cleanCopy(row('cleanable', 'logs'), formatBytes);
  assert.match(again.message, /Nothing of yours is lost/);
  assert.equal(again.danger, undefined);
  // no words, no question: such a row cannot be cleaned
  assert.equal(cleanCopy(row('games'), formatBytes), null);
  assert.equal(cleanCopy(row('new-one'), formatBytes), null);
});

/** What was asked and what was cleaned, when the question is answered with `answer`. */
async function run(item, answer) {
  const asked = [];
  const cleaned = [];
  const freed = await askThenClean(item, formatBytes, async (copy) => (asked.push(copy.title), answer), async (name) => (cleaned.push(name), 42));
  return { asked, cleaned, freed };
}

test('E2: only a yes to the question cleans; Cancel, or any other answer, calls nothing', async () => {
  for (const group of ['unfinished', 'leftover', 'cleanable']) {
    assert.deepEqual(await run(row(group), true), { asked: ['Clean “road-rash”?'], cleaned: ['leftover:road-rash'], freed: 42 });
    for (const no of [false, undefined, null, 0, 'yes', {}]) {
      assert.deepEqual(await run(row(group), no), { asked: ['Clean “road-rash”?'], cleaned: [], freed: null }, String(no));
    }
  }
  assert.deepEqual(await run(row('new-one'), true), { asked: [], cleaned: [], freed: null });
});

test('the call waits for the answer, and a refusal reaches the page', async () => {
  let answer;
  const cleaned = [];
  const done = askThenClean(row('unfinished'), formatBytes, () => new Promise((r) => (answer = r)), async (name) => cleaned.push(name));
  await new Promise((r) => setTimeout(r, 5));
  assert.deepEqual(cleaned, []);
  answer(true);
  await done;
  assert.deepEqual(cleaned, ['leftover:road-rash']);
  await assert.rejects(askThenClean(row('unfinished'), formatBytes, async () => true, async () => Promise.reject('no')), (e) => e === 'no');
});

test('Disk space names the group, and has no other way to the call than through the question', () => {
  const page = readFileSync(new URL('../components/Storage.svelte', import.meta.url), 'utf8');
  assert.match(page, /unfinished: 'Installs that did not finish',/);
  assert.match(page, /unfinished: 'Vuretro closed before these installs were finished\. The games are not in the library\.',/);
  assert.match(page, /askThenClean\(item, formatBytes, confirmDialog, \(name\) => \{\s+busy = true;\s+return api\.cleanStorage\(name\);\s+\}\)/);
  assert.equal(page.split('cleanStorage').length, 2, 'one place calls it');
});
