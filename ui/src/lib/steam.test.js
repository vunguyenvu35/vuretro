// STEAM-1 slice 1: the page's view logic of Steam (screen spec docs/03-design/STEAM-1/screen-spec.md 2.1-2.4, 7, 10).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  rowLabel,
  rowTitle,
  rowAction,
  STEPS,
  stepIndex,
  stepRows,
  stepDetail,
  failure,
  failedStepOf,
  phaseAfterSetup,
  phaseOnState,
  storageLabel,
  removeConfirm,
  T,
  NEED_TEXT,
  RAW_MARKERS,
} from './steam.js';
import { formatBytes } from './layout.js';

const st = (state, available = true) => ({ available, state, games: 0 });

test('the Add games row follows the state, and there is none without Steam (SM1-SM3, 2.1, VST-5, VST-7)', () => {
  assert.equal(rowLabel(null), null);
  assert.equal(rowLabel(st('unavailable', false)), null);
  assert.equal(rowLabel(st('notSetUp')), 'Set up Steam…');
  assert.equal(rowLabel(st('incomplete')), 'Set up Steam…');
  assert.equal(rowLabel(st('settingUp')), 'Setting up Steam…');
  for (const s of ['stopped', 'starting', 'signedOut', 'ready', 'stopping']) assert.equal(rowLabel(st(s)), 'Open Steam', s);
  assert.equal(rowTitle(st('notSetUp')), 'Play your Windows Steam games here. You sign in and install them in Steam’s own window.');
  assert.equal(rowTitle(st('stopped')), 'Install, update and uninstall games in Steam’s window. Installed games appear in your library by themselves.');
  assert.equal(rowAction(st('notSetUp')), 'dialog');
  assert.equal(rowAction(st('incomplete')), 'dialog');
  assert.equal(rowAction(st('settingUp')), 'dialog');
  assert.equal(rowAction(st('ready')), 'open');
});

test('the five steps are the person’s view of the backend steps (SS1-SS5, section 10)', () => {
  assert.deepEqual(STEPS, ['Preparing a Windows for Steam', 'Downloading Steam from Valve', 'Installing Steam', 'Starting Steam for the first time', 'Sign in in Steam’s window']);
  for (const s of ['space', 'engine', 'prefix', 'windows10']) assert.equal(stepIndex(s), 0, s);
  assert.equal(stepIndex('download'), 1);
  assert.equal(stepIndex('install'), 2);
  assert.equal(stepIndex('firstStart'), 3);
  assert.equal(stepIndex(null), 0);
});

test('the step details only say a percentage the backend sent (SD8-SD10, VST-22, VST-23)', () => {
  assert.equal(stepDetail('engine', 40), 'Getting the Windows engine: 40 %');
  assert.equal(stepDetail('engine', null), 'Getting the Windows engine');
  assert.equal(stepDetail('download', 7), '7 %');
  assert.equal(stepDetail('download', null), null);
  assert.equal(stepDetail('firstStart', null), 'Steam updates itself first. This can take a few minutes.');
  assert.equal(stepDetail('space', null), null);
  assert.equal(stepDetail('prefix', null), null);
  assert.equal(stepDetail('install', null), null);
});

test('the rows of each dialog state (VST-19, VST-20, VST-21, VST-25)', () => {
  const working = stepRows({ phase: 'working', step: 'firstStart', percent: null });
  assert.deepEqual(working.map((r) => r.state), ['done', 'done', 'done', 'now', 'todo']);
  assert.equal(working[3].detail, 'Steam updates itself first. This can take a few minutes.');
  assert.equal(working[3].percent, null);
  const engine = stepRows({ phase: 'working', step: 'engine', percent: 40 });
  assert.deepEqual(engine.map((r) => r.state), ['now', 'todo', 'todo', 'todo', 'todo']);
  assert.equal(engine[0].percent, 40);
  assert.deepEqual(stepRows({ phase: 'signin' }).map((r) => r.state), ['done', 'done', 'done', 'done', 'now']);
  assert.deepEqual(stepRows({ phase: 'ready' }).map((r) => r.state), ['done', 'done', 'done', 'done', 'done']);
  const failed = stepRows({ phase: 'failed', failedAt: 3 });
  assert.deepEqual(failed.map((r) => r.state), ['done', 'done', 'done', 'fail', 'todo']);
  assert.ok(failed.every((r) => r.label));
  assert.ok(stepRows({ phase: 'working', step: 'space' }).every((r, i) => (i === 0 ? r.state === 'now' : r.state === 'todo')));
});

test('a failed setup marks the step it stopped at', () => {
  assert.equal(failedStepOf({ kind: 'engineDownload' }, null), 0);
  assert.equal(failedStepOf({ kind: 'noSpace' }, null), 0);
  assert.equal(failedStepOf({ kind: 'installerDownload' }, null), 1);
  assert.equal(failedStepOf({ kind: 'installerUnverified' }, null), 1);
  assert.equal(failedStepOf({ kind: 'steamDidNotStart' }, null), 3);
  assert.equal(failedStepOf({ kind: 'noWindow' }, null), 3);
  assert.equal(failedStepOf({ kind: 'installFailed' }, 'windows10'), 0);
  assert.equal(failedStepOf({ kind: 'installFailed' }, 'install'), 2);
  assert.equal(failedStepOf({ kind: 'other' }, 'download'), 1);
});

test('every setup failure has its plain title and line, with the log sentence only with a log (SF1-SF7, 2.8)', () => {
  const log = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam-setup.log';
  assert.deepEqual(failure({ kind: 'installerDownload', log }, formatBytes), { title: 'Steam could not be downloaded', line: 'Check the internet connection, then try again.' });
  assert.deepEqual(failure({ kind: 'installerUnverified', log }, formatBytes), {
    title: 'The Steam installer did not pass the safety check',
    line: 'It was not run, and it was deleted. Try again later. If this keeps happening, Vuretro may need an update.',
  });
  assert.deepEqual(failure({ kind: 'engineDownload', log: null }, formatBytes), { title: 'The Windows engine could not be downloaded', line: 'Check the internet connection, then try again.' });
  assert.deepEqual(failure({ kind: 'steamDidNotStart', log }, formatBytes), { title: 'Steam closed right after it started', line: 'Try again; setup picks up where it stopped. The log below may say more.' });
  assert.deepEqual(failure({ kind: 'steamDidNotStart', log: null }, formatBytes), { title: 'Steam closed right after it started', line: 'Try again; setup picks up where it stopped.' });
  assert.deepEqual(failure({ kind: 'noWindow', log }, formatBytes), { title: 'Steam’s window did not appear', line: 'Steam started but showed no window in time. Try again; the log below may say more.' });
  assert.deepEqual(failure({ kind: 'noWindow', log: null }, formatBytes), { title: 'Steam’s window did not appear', line: 'Steam started but showed no window in time. Try again.' });
  assert.deepEqual(failure({ kind: 'noSpace', needed: 5_000_000_000, free: 2_000_000_000, log: null }, formatBytes), {
    title: 'Not enough free space',
    line: `Steam needs about ${formatBytes(5_000_000_000)} and ${formatBytes(2_000_000_000)} is free. Free some space, then try again.`,
  });
  assert.deepEqual(failure({ kind: 'noSpace', log: null }, formatBytes), { title: 'Not enough free space', line: 'Free some space, then try again.' });
  const sf7 = { title: 'Steam could not be installed', line: 'Try again; setup picks up where it stopped. The log below may say more.' };
  for (const kind of ['installFailed', 'other', 'notReady', 'notSignedIn', 'notInstalled', 'gameDidNotStart', 'notSetUp', 'somethingNew']) {
    assert.deepEqual(failure({ kind, log }, formatBytes), sf7, kind);
  }
});

test('no shown string carries a URL, a raw line, an exit code or a hash (REQ-STEAM-24, VST-70)', () => {
  const raw = '0024:err:module:import_dll Library steamclient64.dll not found; [S_API FAIL] exit code 3 c0000135 https://x 7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb';
  const kinds = ['installerDownload', 'installerUnverified', 'engineDownload', 'installFailed', 'steamDidNotStart', 'noWindow', 'noSpace', 'other'];
  const texts = [];
  for (const kind of kinds) {
    const f = failure({ kind, log: '/l', detail: raw, message: raw }, formatBytes);
    texts.push(f.title, f.line);
  }
  texts.push(...Object.values(T).map((t) => (typeof t === 'function' ? t('Mega Man X8', '1.0 GB') : t)), ...STEPS, NEED_TEXT);
  for (const t of texts) {
    for (const m of RAW_MARKERS) assert.ok(!t.toLowerCase().includes(m), `${t} has ${m}`);
    assert.doesNotMatch(t, /[0-9a-f]{32,}/i, t);
  }
});

test('the dialog after the setup: signed out is the sign-in state, ready is ready (2.2, section 10)', () => {
  assert.equal(phaseAfterSetup({ state: 'signedOut' }), 'signin');
  assert.equal(phaseAfterSetup({ state: 'starting' }), 'signin');
  assert.equal(phaseAfterSetup({ state: 'ready' }), 'ready');
});

test('the fact about space in slice 1 is the page constant of the backend’s worst case (SD4s)', () => {
  assert.equal(NEED_TEXT, 'Needs about 5 GB of free space, and more for games.');
});

test('the Disk space row and the Remove Steam confirmation by number of games (SR3, RC1-RC5, VST-63, VST-67)', () => {
  assert.equal(storageLabel(0), 'Steam');
  assert.equal(storageLabel(1), 'Steam and 1 game');
  assert.equal(storageLabel(3), 'Steam and 3 games');
  const c = removeConfirm(2_300_000_000, 3, formatBytes);
  assert.equal(c.title, 'Remove Steam?');
  assert.equal(c.message, `Steam for Windows and everything Vuretro set up for it will be deleted.\n• Gives back about ${formatBytes(2_300_000_000)}.\n• Steam is closed first.`);
  assert.equal(c.warn, 'The 3 games Steam installed here are deleted too, with the saves they keep on this Mac. Saves in Steam Cloud stay online. This cannot be undone.');
  assert.equal(c.note, 'Your Steam account and the games you own are not touched. You can set up Steam again at any time.');
  assert.equal(c.confirmLabel, 'Remove Steam');
  assert.equal(c.cancelLabel, 'Cancel');
  assert.equal(c.danger, true);
  assert.equal(removeConfirm(1, 1, formatBytes).warn, 'The game Steam installed here is deleted too, with the saves it keeps on this Mac. Saves in Steam Cloud stay online. This cannot be undone.');
  assert.equal(removeConfirm(1, 0, formatBytes).warn, '');
});

test('the toasts are the screen spec’s strings (T1, T4-T11)', () => {
  assert.equal(T.started, 'Starting Steam. Its window opens in a moment.');
  assert.equal(T.busy, 'Steam is already being set up.');
  assert.equal(T.removeWhileSetup, 'Steam is being set up. Stop the setup first, then remove Steam.');
  assert.equal(T.removed('2.3 GB'), 'Steam was removed. Gave back 2.3 GB.');
  assert.equal(T.signIn, 'Steam is set up. Sign in in Steam’s window.');
  assert.equal(T.failed, 'Steam could not be set up. Open “Set up Steam…” in the Add games menu to see why.');
  assert.equal(T.stopped, 'Steam setup stopped. Set it up again at any time; it picks up where it stopped.');
  assert.equal(T.notStarted, 'Steam could not be started. Try again; if it keeps failing, remove Steam and set it up again.');
  assert.equal(T.notRemoved, 'Steam could not be removed completely. Try again.');
});

test('the dialog moves from sign in to ready when steam-state says ready, and nothing else moves it (tech design 4.4, revision 2026-12-22)', () => {
  assert.equal(phaseOnState('signin', { state: 'ready' }), 'ready');
  assert.equal(phaseOnState('signin', { state: 'signedOut' }), 'signin');
  assert.equal(phaseOnState('signin', { state: 'stopped' }), 'signin');
  for (const p of ['intro', 'working', 'failed', 'ready', null]) assert.equal(phaseOnState(p, { state: 'ready' }), p, String(p));
  assert.equal(phaseOnState('signin', null), 'signin');
});
