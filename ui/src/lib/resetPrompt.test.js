// WIN-44: the prompt that offers "Reset game settings" when a listed Windows game closes at once
// or fails to start. It always asks first; Cancel changes nothing.
import test from 'node:test';
import assert from 'node:assert/strict';
import { resetCopy, offerReset } from './resetPrompt.js';

const game = { title: 'KC Utimate Masters', path: '/roms/pc/kc.iso' };

function world({ offer = true, answer = true, reset = async () => 'system.dat.bak' } = {}) {
  const log = { asked: [], reset: [], toasts: [] };
  return {
    log,
    deps: {
      api: {
        pcResetOffer: async () => offer,
        resetGameSettings: async (p) => (log.reset.push(p), reset(p)),
      },
      confirm: async (copy) => (log.asked.push(copy), answer),
      toast: (...a) => log.toasts.push(a),
    },
  };
}

test('the wording is short and the buttons are Reset game settings and Cancel', () => {
  const c = resetCopy(game);
  assert.match(c.title, /KC Utimate Masters/);
  assert.equal(c.confirmLabel, 'Reset game settings');
  assert.equal(c.cancelLabel, 'Cancel');
  assert.match(c.note, /kept/i, 'the old file is kept');
  assert.ok(c.message.length < 160, 'short');
  assert.notEqual(c.danger, true);
});

test('nothing is asked for a game that has no settings to reset', async () => {
  const w = world({ offer: false });
  assert.equal(await offerReset(game, w.deps), false);
  assert.equal(w.log.asked.length, 0);
  assert.equal(w.log.reset.length, 0);
});

test('Cancel changes nothing', async () => {
  const w = world({ answer: false });
  await offerReset(game, w.deps);
  assert.equal(w.log.asked.length, 1);
  assert.equal(w.log.reset.length, 0);
  assert.equal(w.log.toasts.length, 0);
});

test('confirming resets the game by its path and says what to do next', async () => {
  const w = world();
  await offerReset(game, w.deps);
  assert.deepEqual(w.log.reset, ['/roms/pc/kc.iso']);
  assert.match(w.log.toasts[0][0], /Play/);
});

test('a refusal (the game is still open) is shown as an error', async () => {
  const w = world({ reset: async () => Promise.reject('Close the game first') });
  await offerReset(game, w.deps);
  assert.deepEqual(w.log.toasts[0], ['Close the game first', 'error']);
});

test('not knowing whether to offer is not a reason to ask', async () => {
  const w = world();
  w.deps.api.pcResetOffer = async () => Promise.reject('x');
  assert.equal(await offerReset(game, w.deps), false);
  assert.equal(w.log.asked.length, 0);
});
