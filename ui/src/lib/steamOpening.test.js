// STEAM-STARTING-1, S6 (tech design section 8): the page's logic of "Steam is opening" and of the notice when Steam runs
// without the fix. Rows of docs/03-design/STEAM-STARTING-1/screen-spec.md sections 3, 5 and 6; the contract is ADR-013.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createSteamOpening, openingCard, noticeText, failureCard, openRowLabel, dialogSign, cardLift } from './steamOpening.js';
import { RAW_MARKERS } from './steam.js';
import { cardText, showQuickExit } from './quickExit.js';

const S1 = 'Opening Steam…';
const S2 = 'This can take a minute or more. Steam’s window opens by itself.';
const S3 = 'This can take a minute or more. Then confirm the uninstall in Steam’s window.';
const S4 = 'This is taking longer than usual. Steam may be updating itself. You can keep using Vuretro.';
const B0 = 'Steam is running without Vuretro’s fix for the Dock and menu bar.';
const B1 = 'To bring the fix back, quit and reopen Vuretro, then open Steam.';
const B2 = 'To bring the fix back, finish your game, then quit and reopen Vuretro.';
const F0 = 'Steam did not open';
const F1 = 'Steam closed before its window appeared. Open Steam to try again.';
const F2 = 'Steam is running, but its window has not appeared. Open Steam to try again.';
const F2B = ' If that does not help, quit and reopen Vuretro.';
const F3 = ' The log below may say more.';
const T2 = 'Confirm the uninstall in Steam’s window.';
const T4 = 'Steam is already being set up.';
const T10 = 'Steam could not be started. Try again; if it keeps failing, remove Steam and set it up again.';
const T13 = 'Steam is not set up any more. Set it up from the Add games menu.';

const status = (o = {}) => ({ available: true, state: 'stopped', games: 0, opening: null, openEnd: null, engineNotice: 'none', ...o });
const opening = (stage = 'opening', o = {}) => status({ state: 'starting', opening: { id: 1, action: 'open', stage, ...o } });
const ended = (result, o = {}, end = {}) => status({ state: 'signedOut', openEnd: { id: 1, result, log: null, logShown: null, ...end }, ...o });

/** A page with its own clock and the calls of `steam_sign_shown` it makes. */
function page(first = status()) {
  const p = { t: 1000, calls: [] };
  p.c = createSteamOpening({ report: (sign, id) => p.calls.push({ sign, id }), now: () => p.t });
  if (first) p.c.status(first);
  p.at = (ms) => ((p.t = 1000 + ms), p.c.tick());
  p.text = () => p.c.view.opening?.text ?? null;
  p.note = () => p.c.view.notice;
  return p;
}
/** A page whose Open Steam ended well, with the notice due. */
const noticed = (kind = 'leftover', ctx = {}) => {
  const p = page(opening());
  p.c.context(ctx);
  p.at(5000);
  p.c.status(ended('window', { engineNotice: kind }));
  return p;
};

// ---- section 3: sign A
test('A0: Steam runs and its window comes within 3 s: no card at all', () => {
  const p = page(status({ state: 'ready' }));
  assert.equal(p.c.press('open').call, true);
  assert.equal(p.text(), null);
  p.c.status(opening('quiet'));
  assert.equal(p.text(), null);
  assert.equal(p.c.view.row, false, 'the menu row still reads Open Steam');
  p.at(2900);
  p.c.status(ended('window'));
  assert.equal(p.text(), null);
});

test('A1: Steam does not run: the card is there at the press, before the backend says anything', () => {
  const p = page();
  assert.equal(p.c.press('open').call, true);
  assert.deepEqual(p.c.view.opening, { title: S1, text: S2, label: 'Opening Steam' });
  assert.equal(p.c.view.row, true);
  p.c.status(opening());
  assert.equal(p.text(), S2);
});

test('A1: a status that is not about the opening leaves the card of the press alone', () => {
  const p = page();
  p.c.press('open');
  p.c.status(status({ games: 2 }));
  assert.equal(p.text(), S2);
  p.c.status(status({ state: 'starting' }));
  assert.equal(p.text(), S2);
});

test('A1: the page draws nothing by itself when Steam runs, is unknown, or is not set up', () => {
  for (const state of ['starting', 'signedOut', 'ready', 'stopping', 'notSetUp', 'incomplete', 'settingUp', 'unavailable']) {
    const p = page(status({ state }));
    p.c.press('open');
    assert.equal(p.text(), null, state);
  }
  const p = page(null);
  p.c.press('open');
  assert.equal(p.text(), null);
});

test('A1: Steam runs and has no window at 3 s, or the backend finds it cold: the card comes with the backend', () => {
  const p = page(status({ state: 'ready' }));
  p.c.press('open');
  p.c.status(opening('quiet'));
  p.at(3000);
  p.c.status(opening('opening'));
  assert.equal(p.text(), S2);
  assert.equal(p.c.view.row, true);
});

test('A1: a card that is drawn is not taken away and drawn again when the backend starts with quiet', () => {
  const p = page();
  p.c.press('open');
  p.c.status(opening('quiet'));
  assert.equal(p.text(), S2);
});

test('A1 after Uninstall in Steam says S3, also when it joins an Open Steam', () => {
  const p = page();
  p.c.press('uninstall');
  assert.equal(p.text(), S3);
  const q = page();
  q.c.press('open');
  q.c.status(opening());
  assert.equal(q.c.press('uninstall').call, true, 'the backend has to hear of it');
  assert.equal(q.text(), S3);
  q.c.status(opening('opening'));
  assert.equal(q.text(), S3, 'a status sent before the press was heard does not bring S2 back');
  q.c.status(opening('opening', { action: 'uninstall' }));
  assert.equal(q.text(), S3);
  assert.equal(q.c.press('open').call, false);
  assert.equal(q.text(), S3, 'Open Steam during an uninstall changes nothing');
});

test('A2: the text becomes S4 with the stage slow, for both actions', () => {
  for (const action of ['open', 'uninstall']) {
    const p = page(opening('opening', { action }));
    p.at(121_000);
    p.c.status(opening('slow', { action }));
    assert.deepEqual(p.c.view.opening, { title: S1, text: S4, label: 'Opening Steam' });
  }
});

test('A3: the window is there: the card goes, but not before it was visible for 1 s', () => {
  const p = page(opening());
  p.at(10_000);
  p.c.status(ended('window'));
  assert.equal(p.text(), null);
  assert.equal(p.c.view.failure, null);

  const q = page();
  q.c.press('open');
  q.c.status(opening());
  q.at(200);
  q.c.status(ended('window'));
  assert.equal(q.text(), S2);
  assert.equal(q.c.view.row, false, 'the row says Open Steam again');
  assert.equal(q.c.view.waitMs, 800);
  assert.equal(q.at(999).opening?.text, S2);
  assert.equal(q.at(1000).opening, null);
});

test('A3: an end that comes before the page ever saw the opening ends the card of the press', () => {
  const p = page();
  p.c.press('open');
  p.at(1500);
  p.c.status(ended('window'));
  assert.equal(p.text(), null);
});

test('A3b: unknown takes the card away without a failure', () => {
  const p = page(opening());
  p.at(31_000);
  p.c.status(ended('unknown'));
  assert.equal(p.text(), null);
  assert.equal(p.c.view.failure, null);
});

test('A4: closed and noWindow: the card goes at once and the failure shows', () => {
  for (const [result, body] of [['closed', F1], ['noWindow', F2 + F2B]]) {
    const p = page();
    p.c.press('open');
    p.c.status(opening());
    p.at(300);
    p.c.status(ended(result));
    assert.equal(p.text(), null);
    assert.equal(p.c.view.row, false);
    assert.deepEqual(p.c.view.failure, { id: 1, card: { title: F0, body, openSteam: true, log: null, logShown: null } });
    assert.equal(p.at(60_000).failure.id, 1, 'it stays');
  }
});

test('A4c: not set up, or setup running: the card goes at once, also within its first second, with one toast', () => {
  const game = { title: 'Sample Outpost', path: 'steam:220' };
  const T5D = 'Steam is being set up. Uninstall Sample Outpost when the setup has finished.';
  const rows = [['open', 'notSetUp', T13], ['open', 'busy', T4], ['uninstall', 'notSetUp', T13], ['uninstall', 'busy', T5D]];
  for (const [action, kind, text] of rows) {
    for (const heard of [false, true]) {
      const p = page();
      const { token } = p.c.press(action);
      if (heard) p.c.status(opening('opening', { action }));
      p.at(100);
      assert.deepEqual(p.c.answered(token, { kind, log: null, logShown: null }, { game, settingUp: true }), { text, kind: 'info' });
      assert.equal(p.text(), null, `${action} ${kind}`);
      assert.equal(p.c.view.failure, null);
      if (heard) p.c.status(opening('opening', { action }));
      assert.equal(p.text(), null, 'a late status of that opening does not bring it back');
    }
  }
});

test('A4c: a refused Uninstall that joined an Open Steam leaves that opening alone', () => {
  const p = page(opening());
  const { token } = p.c.press('uninstall');
  p.c.answered(token, { kind: 'busy' }, { game: { title: 'G' } });
  assert.equal(p.text(), S2);
});

test('A5: a cancelled opening shows nothing', () => {
  const p = page();
  const { token } = p.c.press('open');
  p.c.status(opening());
  assert.equal(p.c.answered(token, { kind: 'cancelled' }), null);
  p.c.status(status());
  assert.equal(p.text(), null);
  assert.equal(p.c.view.failure, null);
});

test('A6: X hides the card only: the row stays, no call, and a failure and the notice still show', () => {
  const p = page(opening());
  p.c.hide();
  assert.equal(p.text(), null);
  assert.equal(p.c.view.row, true);
  p.c.status(opening('slow'));
  assert.equal(p.text(), null, 'the longer wait does not bring it back');
  assert.deepEqual(p.calls, []);
  p.c.status(ended('closed'));
  assert.ok(p.c.view.failure);
  const q = page(opening());
  q.c.hide();
  q.c.status(ended('window', { engineNotice: 'other' }));
  assert.ok(q.note(), 'at once when A was hidden');
});

test('A6: X before the backend has answered the press holds when it does', () => {
  const p = page();
  p.c.press('open');
  p.c.hide();
  p.c.status(opening());
  assert.equal(p.text(), null);
});

test('the answer of a press: the failures of the backend come from the status, without toast T1 or T10', () => {
  for (const action of ['open', 'uninstall']) {
    for (const e of [{ kind: 'steamDidNotStart' }, { kind: 'other' }, { kind: 'noWindow' }]) {
      const p = page();
      assert.equal(p.c.answered(p.c.press(action).token, e), null);
    }
  }
  const p = page();
  assert.equal(p.c.answered(p.c.press('open').token), null);
});

test('C8: a call that never reached the backend gives one T10, unless an opening is known', () => {
  for (const action of ['open', 'uninstall']) {
    for (const e of ['a plain error', new Error('x')]) {
      const p = page();
      assert.deepEqual(p.c.answered(p.c.press(action).token, e), { text: T10, kind: 'error' });
      p.c.status(status());
      assert.equal(p.text(), null);
      assert.equal(p.c.view.failure, null);
      const q = page();
      const { token } = q.c.press(action);
      q.c.status(opening('opening', { action }));
      assert.equal(q.c.answered(token, e), null);
    }
  }
});

test('C3: Uninstall answered notInstalled: no toast, no failure, no card, before and after the status was heard', () => {
  for (const heard of [false, true]) {
    const p = page();
    const { token } = p.c.press('uninstall');
    if (heard) p.c.status(opening('opening', { action: 'uninstall' }));
    assert.equal(p.c.answered(token, { kind: 'notInstalled' }), null);
    p.c.status(status());
    assert.equal(p.text(), null);
    assert.equal(p.c.view.failure, null);
  }
  const joined = page(opening());
  joined.c.answered(joined.c.press('uninstall').token, { kind: 'notInstalled' });
  joined.c.status(opening());
  assert.equal(joined.text(), S2, 'the Open Steam it joined goes on');
});

test('C6: a status with a smaller seq than the last one is dropped', () => {
  const p = page(status({ seq: 1 }));
  p.c.press('open');
  p.c.status({ ...opening(), seq: 3 });
  p.c.status(status({ seq: 2 })); // an answer made before the press
  assert.equal(p.text(), S2);
  p.c.status({ ...opening('slow'), seq: 4 });
  assert.equal(p.text(), S4);

  const q = page(ended('window', { engineNotice: 'other', seq: 5 }));
  assert.ok(q.note());
  q.c.status(ended('window', { engineNotice: 'shown', seq: 7 }));
  q.c.dismissNotice();
  q.c.status(ended('window', { engineNotice: 'other', seq: 6 }));
  assert.equal(q.note(), null, 'the notice does not come a second time');
  assert.equal(q.calls.length, 1);
  q.c.status(status({ seq: 7 }));
  q.c.status(status({ seq: 8, engineNotice: 'other' }));
  assert.ok(q.note(), 'the same or a larger number counts');
});

test('Uninstall in Steam: T2 only when Steam already ran', () => {
  const cold = page();
  assert.equal(cold.c.answered(cold.c.press('uninstall').token), null);
  const warm = page(status({ state: 'ready' }));
  const { token } = warm.c.press('uninstall');
  warm.c.status(opening('quiet', { action: 'uninstall' }));
  assert.deepEqual(warm.c.answered(token), { text: T2, kind: 'info' });
  const found = page(status({ state: 'ready' })); // the page believed that Steam runs; the backend started it
  const late = found.c.press('uninstall').token;
  found.c.status(opening('opening', { action: 'uninstall' }));
  assert.equal(found.c.answered(late), null);
});

test('an answered press without an opening does not leave a card for good', () => {
  const p = page();
  const { token } = p.c.press('open');
  p.c.answered(token);
  assert.equal(p.text(), S2, 'the answer may overtake the status');
  p.c.status(status());
  assert.equal(p.text(), null);
  const q = page();
  q.c.answered(q.c.press('open').token);
  q.c.status(null);
  assert.equal(q.text(), null, 'nor when the status cannot be read');
});

test('a status that cannot be read changes nothing during an opening', () => {
  const p = page(opening());
  p.c.status(null);
  assert.equal(p.text(), S2);
});

test('an old status that arrives after the end does not bring the card or the failure back', () => {
  const p = page(opening());
  p.at(5000);
  p.c.status(ended('window'));
  p.c.status(opening());
  assert.equal(p.text(), null);
  assert.equal(p.c.view.row, false);
  const q = page(ended('noWindow'));
  q.c.status(ended('window'));
  q.c.status(ended('noWindow'));
  assert.equal(q.c.view.failure, null);
});

// ---- section 4: the button meanwhile
test('a second press starts nothing and shows a hidden card again', () => {
  const p = page();
  p.c.press('open');
  assert.equal(p.c.press('open').call, false, 'before the backend answered');
  p.c.status(opening());
  assert.equal(p.c.press('open').call, false);
  p.c.hide();
  assert.equal(p.c.press('open').call, false);
  assert.equal(p.text(), S2);
  p.c.status(opening('slow'));
  p.c.hide();
  p.c.press('open');
  assert.equal(p.text(), S4, 'its time was not started again');
});

test('after the end a press opens Steam again', () => {
  const p = page(opening());
  p.at(5000);
  p.c.status(ended('window'));
  assert.equal(p.c.press('open').call, true);
});

test('the row label', () => {
  const p = page();
  assert.equal(openRowLabel(status(), p.c.view), 'Open Steam');
  p.c.press('open');
  assert.equal(openRowLabel(status(), p.c.view), S1);
  assert.equal(openRowLabel(status({ available: false, state: 'unavailable' }), p.c.view), null);
  assert.equal(openRowLabel(status({ state: 'notSetUp' }), page().c.view), 'Set up Steam…');
});

// ---- the failure card in the place of the message cards
test('the failure texts: the log sentence only with a log, no advice to quit while a game is open', () => {
  const log = { log: '/Users/me/logs/steam.log', logShown: '~/logs/steam.log' };
  const c = (result, o = {}, open = false) => failureCard({ id: 1, result, log: null, logShown: null, ...o }, open);
  assert.equal(c('closed').body, F1);
  assert.equal(c('closed', log).body, F1 + F3);
  assert.equal(c('noWindow').body, F2 + F2B);
  assert.equal(c('noWindow', log).body, F2 + F2B + F3);
  assert.equal(c('noWindow', {}, true).body, F2);
  assert.equal(c('noWindow', log, true).body, F2 + F3);
  assert.equal(c('window'), null);
  assert.equal(c('unknown'), null);
  const t = cardText({ game: null, steamFailure: c('closed', log), log: log.log }, null);
  assert.deepEqual([t.title, t.body, t.path, t.openSteam], [F0, F1 + F3, '~/logs/steam.log', true]);
});

test('the failure is put in the message place once, and closing it is told to the backend once', () => {
  const p = page(ended('closed'));
  const app = { quickExit: null };
  p.c.syncMessage(app);
  assert.equal(app.quickExit.steamFailure.body, F1);
  const same = app.quickExit;
  p.c.syncMessage(app);
  assert.equal(app.quickExit, same);
  assert.deepEqual(p.calls, []);
  app.quickExit = null; // X, Esc or B
  p.c.syncMessage(app);
  p.c.syncMessage(app);
  assert.equal(app.quickExit, null);
  assert.deepEqual(p.calls, [{ sign: 'failure', id: 1 }]);
  p.c.status(ended('closed')); // sent before the backend heard of it
  p.c.syncMessage(app);
  assert.equal(app.quickExit, null);
  assert.equal(p.calls.length, 1);
});

test('the failure takes the place of an older message, and a newer one replaces it', () => {
  const p = page(opening());
  const app = { quickExit: { game: '/a', runSecs: 1, cause: 'unknown' }, baseNotice: null };
  p.c.syncMessage(app);
  assert.equal(app.quickExit.game, '/a', 'a message of someone else is left alone');
  p.c.status(ended('noWindow'));
  p.c.syncMessage(app);
  assert.ok(app.quickExit.steamFailure);
  showQuickExit(app, { quickExit: { game: '/b', runSecs: 2, cause: 'unknown' } });
  p.c.syncMessage(app);
  assert.equal(app.quickExit.game, '/b');
  assert.deepEqual(p.calls, [{ sign: 'failure', id: 1 }]);
});

test('the failure goes by itself when the window comes, and at the next opening; neither is a report', () => {
  for (const next of [(c) => c.status(ended('window')), (c) => c.press('open'), (c) => c.status(opening('quiet', { id: 2 }))]) {
    const p = page(ended('noWindow'));
    const app = { quickExit: null };
    p.c.syncMessage(app);
    next(p.c);
    p.c.syncMessage(app);
    assert.equal(app.quickExit, null);
    assert.deepEqual(p.calls, []);
  }
});

test('the advice in a failure that shows follows whether a game is open', () => {
  const p = page(ended('noWindow'));
  const app = { quickExit: null };
  p.c.syncMessage(app);
  p.c.context({ playing: true });
  p.c.syncMessage(app);
  assert.equal(app.quickExit.steamFailure.body, F2);
  assert.deepEqual(p.calls, []);
});

// ---- section 5: notice B
test('B: the texts by the cause and by whether a game is open now', () => {
  assert.deepEqual(noticeText('other', false), { text: B0, more: null });
  assert.deepEqual(noticeText('other', true), { text: B0, more: null });
  assert.deepEqual(noticeText('leftover', false), { text: B0, more: B1 });
  assert.deepEqual(noticeText('leftover', true), { text: B0, more: B2 });
});

test('B: the second sentence changes while the notice shows, also after the backend says shown', () => {
  const p = noticed('leftover');
  assert.deepEqual(p.note(), { text: B0, more: B1 });
  p.c.status(ended('window', { engineNotice: 'shown' }));
  p.c.context({ playing: true });
  assert.deepEqual(p.note(), { text: B0, more: B2 });
  p.c.context({ playing: false });
  assert.deepEqual(p.note(), { text: B0, more: B1 });
});

test('B waits for A, and comes at the moment A has gone; it is reported when it is drawn', () => {
  const p = page();
  p.c.press('open');
  p.c.status(opening('opening', {}));
  p.c.status({ ...opening(), engineNotice: 'leftover' });
  assert.equal(p.note(), null);
  assert.deepEqual(p.calls, []);
  p.at(400);
  p.c.status(ended('window', { engineNotice: 'leftover' }));
  assert.ok(p.text(), 'A still has its first second');
  assert.equal(p.note(), null);
  p.at(1000);
  assert.equal(p.text(), null);
  assert.ok(p.note());
  assert.deepEqual(p.calls, [{ sign: 'notice', id: null }]);
});

test('B waits in the quiet stage and while A is hidden or behind another card', () => {
  const quiet = page({ ...opening('quiet'), engineNotice: 'other' });
  assert.equal(quiet.note(), null);
  const hidden = page({ ...opening(), engineNotice: 'other' });
  hidden.c.hide();
  assert.equal(hidden.note(), null);
});

test('B follows unknown; not closed or noWindow, not even when that card is closed; it follows a late window', () => {
  assert.ok(page(ended('unknown', { engineNotice: 'other' })).note());
  for (const result of ['closed', 'noWindow']) {
    const p = page(opening());
    const app = { quickExit: null };
    p.c.status(ended(result, { engineNotice: 'leftover' }));
    p.c.syncMessage(app);
    assert.equal(p.note(), null, result);
    app.quickExit = null;
    p.c.syncMessage(app);
    p.c.status(status({ state: 'signedOut', engineNotice: 'leftover' })); // the backend dropped openEnd
    assert.equal(p.note(), null, `${result}, closed`);
    p.c.status(ended('window', { engineNotice: 'leftover' }));
    assert.ok(p.note(), `${result}, then the window`);
  }
});

test('B after Play: not in the first second before Play’s card is drawn, not beside it, but when it has gone', () => {
  const p = page();
  p.c.context({ playWait: true });
  p.c.status(status({ state: 'starting', engineNotice: 'leftover' }));
  assert.equal(p.note(), null);
  p.c.context({ play: true });
  assert.equal(p.note(), null);
  p.c.context({ playWait: false, play: false, playing: true });
  assert.deepEqual(p.note(), { text: B0, more: B2 }, 'off Home, while the game is open');
  const h = page();
  h.c.context({ home: true, playing: true });
  h.c.status(status({ state: 'ready', engineNotice: 'leftover' }));
  assert.deepEqual(h.note(), { text: B0, more: B2 }, 'on Home too, above the Playing banner (section 6.1)');
  h.c.context({ playing: false });
  assert.deepEqual(h.note(), { text: B0, more: B1 });
});

test('B stays 12 s, and says when to look again', () => {
  const p = noticed();
  assert.equal(p.c.view.waitMs, 12_000);
  assert.ok(p.at(5000 + 11_999).notice);
  assert.equal(p.c.view.waitMs, 1);
  assert.equal(p.at(5000 + 12_000).notice, null);
  assert.equal(p.c.view.waitMs, null);
});

test('B: the time runs only while vuretro is in front, nothing covers it, and no pointer or focus is in it', () => {
  for (const [still, go, home] of [[{ front: false }, { front: true }], [{ held: true }, { held: false }], [{ covered: true }, { covered: false }], [{ toast: true }, { toast: false }, true]]) {
    const p = noticed('leftover', { home: !!home });
    p.at(5000 + 4000);
    p.c.context(still);
    assert.equal(p.c.view.waitMs, null, 'no timer while it stands still');
    p.at(5000 + 34_000);
    assert.ok(p.note(), JSON.stringify(still));
    p.c.context(go);
    assert.equal(p.c.view.waitMs, 8000, 'its remaining time');
    assert.ok(p.at(5000 + 41_999).notice);
    assert.equal(p.at(5000 + 42_000).notice, null);
  }
});

test('B in the background from the start keeps all of its 12 s; off Home a toast does not stop it', () => {
  const p = noticed('leftover', { front: false });
  p.at(65_000);
  assert.ok(p.note());
  p.c.context({ front: true, toast: true });
  assert.equal(p.c.view.waitMs, 12_000);
});

test('B goes by X, and not again in this run, whatever the status says meanwhile', () => {
  const p = noticed();
  p.c.dismissNotice();
  assert.equal(p.note(), null);
  p.c.status(ended('window', { engineNotice: 'leftover' })); // sent before the backend heard that it was drawn
  assert.equal(p.note(), null);
  p.c.status(ended('window', { engineNotice: 'shown' }));
  assert.equal(p.note(), null);
  assert.equal(p.calls.length, 1);
});

test('B goes when Steam is gone (none), also long after it was drawn, and comes again in the next run', () => {
  const p = noticed('leftover', { front: false });
  p.c.status(ended('window', { engineNotice: 'shown' }));
  p.at(65_000);
  assert.ok(p.note());
  p.c.status(status());
  assert.equal(p.note(), null);
  p.c.status(status({ state: 'starting', engineNotice: 'other' }));
  assert.deepEqual(p.note(), { text: B0, more: null });
  assert.equal(p.calls.length, 2);
});

test('B: a due value after shown is a new run: the old notice goes and the new one waits for A', () => {
  const p = noticed('leftover');
  p.c.status(ended('window', { engineNotice: 'shown' }));
  p.at(5000 + 6000);
  p.c.status({ ...opening('opening', { id: 2 }), engineNotice: 'other' });
  assert.equal(p.note(), null);
  p.at(20_000);
  p.c.status(ended('window', { engineNotice: 'other' }, { id: 2 }));
  assert.deepEqual(p.note(), { text: B0, more: null });
  assert.equal(p.c.view.waitMs, 12_000);
});

test('no B for none, for a backend without the field, or on another system', () => {
  assert.equal(page(ended('window')).note(), null);
  assert.equal(page({ available: true, state: 'ready', games: 0 }).note(), null);
  assert.equal(page(status({ available: false, state: 'unavailable' })).note(), null);
});

test('B is drawn only on what holds now: a new opening or a Play press that arrives late does not let it flash', () => {
  for (const next of [(c) => c.context({ playWait: true }), (c) => c.status({ ...opening('quiet', { id: 2 }), engineNotice: 'other' })]) {
    const p = page();
    p.c.press('open');
    p.at(100);
    p.c.status(ended('window', { engineNotice: 'other' })); // A lingers until 1000 ms
    p.t += 5000; // the page was not ticked
    next(p.c);
    assert.equal(p.note(), null);
    assert.deepEqual(p.calls, []);
  }
});

test('a backend that answers a report at once does not disturb the page', () => {
  const calls = [];
  const c = createSteamOpening({ now: () => 0, report: (sign) => (calls.push(sign), c.status(status())) });
  c.status(ended('window', { engineNotice: 'other' }));
  assert.equal(c.view.notice, null, 'the last status counts');
  c.status(ended('closed', {}, { id: 2 }));
  const app = { quickExit: null };
  c.syncMessage(app);
  app.quickExit = null;
  c.syncMessage(app);
  c.syncMessage(app);
  assert.deepEqual(calls, ['notice', 'failure']);
});

test('a failure does not keep the notice from a later run that Play starts', () => {
  const p = page(opening());
  const app = { quickExit: null };
  p.c.status(ended('closed', { engineNotice: 'leftover' }));
  p.c.syncMessage(app);
  p.c.status(ended('closed')); // that run is over
  p.c.status(ended('closed', { engineNotice: 'leftover' })); // Play started Steam, the card is still there
  assert.equal(p.note(), null);
  app.quickExit = null;
  p.c.syncMessage(app);
  assert.ok(p.note());
});

test('X on one opening does not hide the next one', () => {
  const p = page(opening());
  p.c.hide();
  p.c.status(ended('window'));
  p.c.status(opening('opening', { id: 2 }));
  assert.equal(p.text(), S2);
});

// ---- a reload in every stage
test('a reload: every stage comes back in its true state', () => {
  const rows = [
    ['nothing', status(), {}],
    ['quiet', opening('quiet'), {}],
    ['opening', opening(), { text: S2, row: true }],
    ['uninstall', opening('opening', { action: 'uninstall' }), { text: S3, row: true }],
    ['slow', opening('slow'), { text: S4, row: true }],
    ['window', ended('window'), {}],
    ['unknown', ended('unknown'), {}],
    ['closed', ended('closed'), { failure: F1 }],
    ['noWindow', ended('noWindow'), { failure: F2 + F2B }],
    ['closed or replaced by the person', status(), {}],
    ['notice due', ended('window', { engineNotice: 'leftover' }), { notice: B1 }],
    ['notice shown', ended('window', { engineNotice: 'shown' }), {}],
    ['notice due, opening', { ...opening(), engineNotice: 'leftover' }, { text: S2, row: true }],
    ['notice due, failed', ended('noWindow', { engineNotice: 'leftover' }), { failure: F2 + F2B }],
  ];
  for (const [name, st, want] of rows) {
    const { opening: a, notice, failure, row } = page(st).c.view;
    assert.deepEqual(
      { text: a?.text ?? null, row, notice: notice?.more ?? null, failure: failure?.card.body ?? null },
      { text: null, row: false, notice: null, failure: null, ...want },
      name,
    );
  }
});

test('a reload in the quiet stage: the card comes at 3 s; in the slow stage a press starts nothing', () => {
  const p = page(opening('quiet'));
  p.c.status(opening('opening'));
  assert.equal(p.text(), S2);
  assert.equal(page(opening('slow')).c.press('open').call, false);
});

// ---- section 6: one card at a time
test('A and Play’s card: A stays until Play’s card is drawn, and comes back with its true text', () => {
  const p = page(opening());
  p.c.context({ playWait: true });
  assert.equal(p.text(), S2);
  p.c.context({ play: true });
  assert.equal(p.text(), null);
  assert.equal(p.c.view.row, true);
  p.c.status(opening('slow'));
  p.c.context({ play: false, playWait: false });
  assert.equal(p.text(), S4);
});

test('Q-05: A shows beside the setup or download card; Steam’s own setup wins over it; B waits for both', () => {
  for (const other of ['setup', 'steamSetup']) {
    const a = page(opening());
    a.c.context({ [other]: true });
    assert.equal(a.text(), other === 'setup' ? S2 : null, other);
    const b = noticed();
    b.c.context({ [other]: true });
    assert.equal(b.note(), null, other);
    b.c.context({ [other]: false });
    assert.ok(b.note());
  }
});

test('the components notice: A wins over it, B waits for it', () => {
  const a = page(opening());
  a.c.context({ components: true });
  assert.ok(a.text());
  assert.equal(a.c.view.hideComponents, true);
  a.at(5000);
  a.c.status(ended('window', { engineNotice: 'other' }));
  assert.equal(a.c.view.hideComponents, false);
  assert.equal(a.note(), null);
  a.c.context({ components: false });
  assert.ok(a.note());
});

test('a message card: off Home A shows beside it, on Home A takes the place and gives it back; B waits', () => {
  for (const home of [false, true]) {
    const p = page(opening());
    p.c.context({ home, message: true });
    assert.ok(p.text());
    assert.equal(p.c.view.hideMessage, home);
    p.at(5000);
    p.c.status(ended('window', { engineNotice: 'other' }));
    assert.equal(p.c.view.hideMessage, false);
    assert.equal(p.note(), null);
    p.c.context({ message: false });
    assert.ok(p.note());
  }
});

test('R1: a failure on Home waits behind Play’s card and comes back after it; off Home both have their own place', () => {
  for (const home of [false, true]) {
    const p = page(opening());
    p.c.context({ home, playWait: true, play: true });
    p.at(5000);
    p.c.status(ended('closed', {}, { log: '/Users/me/logs/steam.log', logShown: '~/logs/steam.log' }));
    p.c.context({ message: true });
    assert.ok(p.c.view.failure);
    assert.equal(p.c.view.hideMessage, home);
    p.c.context({ playWait: false, play: false });
    assert.ok(p.c.view.failure, 'kept');
    assert.equal(p.c.view.hideMessage, false);
    assert.deepEqual(p.calls, []);
  }
});

test('T6: Steam closes after its window was seen, and the press that still waits starts it again: the card is there again, then the notice', () => {
  const p = page(status({ state: 'ready' }));
  p.c.press('open');
  const { token } = p.c.press('open');
  p.c.status(opening('quiet'));
  p.at(1000);
  p.c.status(ended('window'));
  assert.equal(p.text(), null);
  p.c.status(opening('opening', { id: 2 }));
  assert.equal(p.text(), S2);
  assert.equal(p.c.answered(token), null);
  assert.equal(p.text(), S2, 'the answer of the press ends nothing');
  p.at(20_000);
  p.c.status(ended('window', { engineNotice: 'leftover' }, { id: 2 }));
  assert.equal(p.text(), null);
  assert.ok(p.note());
});

test('H: with a game open A and B show on Home too (they stand above its banner), and a toast hides neither nor stops B', () => {
  const p = page(status());
  p.c.context({ home: true, playing: true, toast: true });
  p.c.press('open');
  assert.ok(p.text());
  p.c.status(opening());
  p.at(5000);
  p.c.status(ended('window', { engineNotice: 'leftover' }));
  assert.equal(p.note().more, B2);
  assert.equal(p.c.view.waitMs, 12_000);
  p.c.context({ playing: false });
  assert.equal(p.c.view.waitMs, null, 'without a game the toast lies over it, as before');
});

// ---- after the page test: P1 to P6
const signIn = { steamSetup: true, signIn: true };
const DT0 = 'Sign in in Steam’s window with your Steam account name and password, or scan the QR code with the Steam mobile app. The window can take a minute to appear. If you do not see it, press Open Steam.';
const DT1 = 'This can take a minute or more. Then sign in in Steam’s window.';
const DT2 = 'This is taking longer than usual. Steam may be updating itself. You can close this and keep using Vuretro.';
const DT4 = 'Steam is running, but its window has not appeared.';

test('P1: the texts of the sign-in dialog (DT0 to DT6); none says that a window is open', () => {
  const log = { log: '/l/steam.log', logShown: '~/steam.log' };
  const end = (result, o = {}) => ({ id: 1, result, log: null, logShown: null, ...o });
  assert.deepEqual(dialogSign('idle'), { state: 'idle', title: null, text: DT0, label: null, button: 'Open Steam', log: null, logShown: null });
  assert.deepEqual(dialogSign('opening'), { state: 'opening', title: S1, text: DT1, label: 'Opening Steam', button: S1, log: null, logShown: null });
  assert.equal(dialogSign('opening', { slow: true }).text, DT2);
  const f = (e, o) => dialogSign('failed', { end: e, ...o });
  assert.deepEqual(f(end('closed', log)), { state: 'failed', title: F0, text: `Steam closed before its window appeared.${F3}`, label: null, button: 'Try again', ...log });
  assert.equal(f(end('closed')).text, 'Steam closed before its window appeared.');
  assert.equal(f(end('noWindow')).text, `${DT4} If trying again does not help, quit and reopen Vuretro.`);
  assert.equal(f(end('noWindow', log), { gameOpen: true }).text, DT4 + F3);
  assert.equal(f(end('noWindow'), { stopped: true }).text, 'Steam’s window did not appear, and Steam is closed now.');
});

test('P1: a press in the dialog shows the opening there at once, whether Steam runs or not, and for at least 1 s; no card', () => {
  for (const state of ['stopped', 'signedOut']) {
    const p = page(status({ state }));
    p.c.context(signIn);
    assert.equal(p.c.view.dialog.state, 'idle');
    p.t = 1000;
    const { token } = p.c.press('open');
    assert.deepEqual([p.c.view.dialog.state, p.text(), p.c.view.row], ['opening', null, true]);
    p.c.status(opening('quiet'));
    assert.equal(p.c.view.dialog.state, 'opening');
    assert.equal(p.c.press('open').call, false, 'a second press starts nothing');
    p.at(200);
    p.c.status(ended('window'));
    p.c.answered(token);
    p.at(999);
    assert.equal(p.c.view.dialog.state, 'opening');
    p.at(1000);
    assert.equal(p.c.view.dialog.state, 'idle');
  }
});

test('P1: the dialog says longer than usual, a failure, and starts again; an opening that was going on is shown', () => {
  const p = page(opening('quiet'));
  p.c.context(signIn);
  assert.equal(p.c.view.dialog.state, 'opening');
  p.c.status(opening('slow'));
  assert.equal(p.c.view.dialog.text, DT2);
  p.c.status(ended('noWindow'));
  assert.equal(p.c.view.dialog.state, 'failed');
  p.c.status(status({ state: 'stopped', openEnd: { id: 1, result: 'noWindow', log: null, logShown: null } }));
  assert.match(p.c.view.dialog.text, /Steam is closed now/);
  const app = { quickExit: null };
  p.c.syncMessage(app);
  assert.equal(app.quickExit, null, 'no message card while the dialog says it');
  p.c.press('open');
  assert.equal(p.c.view.dialog.state, 'opening');
  p.c.status(opening('opening', { id: 2 }));
  p.c.status(ended('noWindow', {}, { id: 2 }));
  p.c.status(ended('window', {}, { id: 2 }));
  assert.equal(p.c.view.dialog.state, 'idle', 'the window came late');
});

test('P1: the dialog closed during the opening: the card takes over at once; closed on a failure: it was read', () => {
  const closed = { steamSetup: false, signIn: false };
  const p = page(status({ state: 'signedOut' }));
  p.c.context(signIn);
  p.c.press('open');
  p.c.context(closed);
  assert.equal(p.text(), S2);
  p.c.status(opening('quiet'));
  assert.equal(p.text(), S2);
  p.c.status(ended('closed'));
  assert.equal(p.c.view.failure.card.body, F1, 'a failure after the dialog is a message card');

  const q = page(ended('closed'));
  q.c.context(signIn);
  q.c.context(closed);
  const app = { quickExit: null };
  q.c.syncMessage(app);
  assert.deepEqual([q.c.view.failure, app.quickExit, q.calls], [null, null, [{ sign: 'failure', id: 1 }]]);
});

test('P1: refused or not reached in the dialog: the toast, and the dialog as before at once', () => {
  for (const [error, text] of [[{ kind: 'notSetUp' }, T13], [{ kind: 'busy' }, T4], ['no answer', T10]]) {
    const p = page(status({ state: 'signedOut' }));
    p.c.context(signIn);
    const { token } = p.c.press('open');
    assert.equal(p.c.answered(token, error).text, text);
    p.c.status(status({ state: 'signedOut' }));
    assert.equal(p.c.view.dialog.state, 'idle', text);
  }
});

test('P1: an answer without any opening still leaves the sign its first second', () => {
  const p = page(status({ state: 'signedOut' }));
  p.c.context(signIn);
  const { token } = p.c.press('open');
  p.at(100);
  p.c.answered(token);
  p.c.status(status({ state: 'signedOut' }));
  assert.equal(p.c.view.dialog.state, 'opening');
  p.at(1000);
  assert.equal(p.c.view.dialog.state, 'idle');
});

test('P3: a press while the failure shows draws the card at once, also when Steam runs, and for at least 1 s', () => {
  for (const state of ['signedOut', 'stopped']) {
    const p = page(ended('noWindow', { state }));
    p.t = 1000;
    assert.equal(p.c.press('open').call, true);
    assert.deepEqual([p.text(), p.c.view.failure, p.c.view.row], [S2, null, true]);
    p.c.status(opening('quiet', { id: 2 }));
    assert.equal(p.text(), S2);
    p.at(200);
    p.c.status(ended('window', {}, { id: 2 }));
    p.at(999);
    assert.equal(p.text(), S2);
    p.at(1000);
    assert.equal(p.text(), null);
  }
});

test('P4: F2 says that Steam is closed as soon as it is, and that it runs when it runs again', () => {
  const F4 = 'Steam’s window did not appear, and Steam is closed now. Open Steam to try again.';
  const p = page(ended('noWindow'));
  const app = { quickExit: null };
  const body = () => (p.c.syncMessage(app), app.quickExit.steamFailure.body);
  assert.equal(body(), F2 + F2B);
  p.c.status(ended('noWindow', { state: 'stopped' }));
  assert.equal(body(), F4);
  p.c.status(ended('noWindow', { state: 'signedOut' }));
  assert.equal(body(), F2 + F2B);
  p.c.status(ended('noWindow', { state: 'stopped' }, { log: '/l', logShown: '~/l' }));
  assert.equal(body(), F4 + F3);
  assert.deepEqual(p.calls, []);
});

test('P6: off Home the card stands above what its right edge would reach, 10 px over the higher one', () => {
  const lift = (side, message, playing, winW = 1000) => cardLift({ winW, side, message, playing });
  const m = { width: 380, height: 150 };
  const g = { width: 360, height: 60 };
  assert.equal(lift(224, m, null), 0);
  assert.equal(lift(224, null, g), 0);
  assert.equal(lift(300, m, null), 160);
  assert.equal(lift(300, null, g), 70);
  assert.equal(lift(440, m, g), 230, 'the message card stands on the banner');
  assert.equal(lift(260, m, g), 230, 'right 630, the banner begins at 620');
  assert.equal(lift(440, null, { width: 150, height: 60 }), 0, 'a short banner is not reached');
  assert.equal(lift(440, null, null), 0);
  // Q-05: over the setup or download card (left 20), when its left edge is left of that card's right edge
  const s = { width: 350, height: 100 };
  const up = (side, o = {}) => cardLift({ winW: 1000, side, setup: s, ...o });
  assert.equal(up(224), 110);
  assert.equal(up(64), 110);
  assert.equal(up(440), 0);
  assert.equal(up(300, { message: m }), 160, 'the higher of the two places');
  assert.equal(up(300, { playing: { width: 360, height: 40 } }), 110);
  assert.equal(lift(440, m, g, 1280), 0);
});

test('a notice that another card covers keeps its remaining time, and a pointer that was in it is forgotten', () => {
  const p = noticed();
  p.at(5000 + 5000);
  p.c.context({ held: true });
  p.c.context({ message: true });
  assert.equal(p.note(), null);
  p.at(5000 + 60_000);
  p.c.context({ message: false });
  assert.ok(p.note());
  assert.equal(p.c.view.waitMs, 7000);
  assert.equal(p.calls.length, 1);
});

test('at most one card is in the place, in the order of the spec, for every combination', () => {
  const flags = ['play', 'setup', 'opening', 'message', 'components', 'notice', 'playing', 'home'];
  for (let bits = 0; bits < 1 << flags.length; bits++) {
    const on = Object.fromEntries(flags.map((f, i) => [f, !!(bits & (1 << i))]));
    const p = page(null);
    p.c.context({ play: on.play, setup: on.setup, message: on.message, components: on.components, playing: on.playing, home: on.home });
    p.c.status({ ...(on.opening ? opening() : status({ state: 'ready' })), engineNotice: on.notice ? 'other' : 'none' });
    const v = p.c.view;
    const a = on.opening && !on.play;
    assert.equal(!!v.opening, a, JSON.stringify(on));
    assert.equal(!!v.notice, on.notice && !on.opening && !on.play && !on.setup && !on.message && !on.components, JSON.stringify(on));
    assert.equal(v.hideMessage, (a || on.play) && on.home, JSON.stringify(on));
    assert.equal(v.hideComponents, a || (on.home && on.message), JSON.stringify(on));
  }
});

test('changing the page neither ends the card nor restarts its first second', () => {
  const p = page();
  p.c.press('open');
  p.at(600);
  p.c.context({ home: true });
  p.c.status(opening());
  p.at(700);
  p.c.status(ended('window'));
  assert.equal(p.c.view.waitMs, 300);
});

test('no text carries a program name, a path or a reason code', () => {
  const texts = [
    ...['open', 'uninstall'].flatMap((a) => ['opening', 'slow'].flatMap((s) => Object.values(openingCard(a, s)))),
    ...['leftover', 'other'].flatMap((k) => [true, false].flatMap((g) => Object.values(noticeText(k, g)))),
    ...['closed', 'noWindow'].flatMap((r) => [true, false].flatMap((g) => [true, false].map((s) => failureCard({ id: 1, result: r, log: '/x/steam.log', logShown: '~/x' }, g, s).body))),
  ].filter(Boolean);
  for (const t of texts) {
    for (const m of [...RAW_MARKERS, '/', 'nowindow', 'leftover']) assert.ok(!t.toLowerCase().includes(m), `${t}: ${m}`);
  }
});
