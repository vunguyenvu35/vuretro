// STO-18: what the confirmation boxes say when a Windows game is removed and when a folder that a
// removed game left behind is cleaned (docs/01-business-analysis/spec/pc-game-removal.md, REQ-RM-05..07, REQ-LO-05).
import test from 'node:test';
import assert from 'node:assert/strict';
import { removeCopy, leftoverCopy, isWindowsGame } from './removal.js';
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
