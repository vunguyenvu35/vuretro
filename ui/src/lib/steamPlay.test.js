// STEAM-1 slice 3: the page's view logic of Play through Steam (screen spec docs/03-design/STEAM-1/screen-spec.md 2.7-2.9,
// 7 W*/PF*/QXS*/L*/T12-T14, 9.1 VST-40/41, VST-52, VST-54, VST-62c, VST-69/70).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  isSteamKey,
  launchCall,
  isSteamLine,
  waitState,
  waitCard,
  WAIT_DELAY_MS,
  issueOf,
  playFailure,
  steamQuickExitBody,
  busyToast,
  createSteamPlays,
  pressSteamPlay,
  steamOpened,
} from './steamPlay.js';
import { cardText } from './quickExit.js';
import { isOpen } from './steamGames.js';
import { gameMenuItems } from './gameMenu.js';
import { stepText } from './launchcard.js';

const src = (p) => readFileSync(new URL(p, import.meta.url), 'utf8');
const LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam.log';
const SHOWN = '~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log';
const issue = (kind, log = null) => ({ kind, log, logShown: log ? SHOWN : null });

test('only a key steam:<appid> is a Steam game, and Play routes it to play_steam_game (INTERFACE-SPEC 2.8)', () => {
  assert.equal(isSteamKey('steam:570'), true);
  for (const p of ['steam:', 'steam:abc', 'steam:0x1', '/roms/pc/steam:1.iso', 'native:x', '', null, undefined, 570]) assert.equal(isSteamKey(p), false, String(p));
  assert.deepEqual(launchCall('steam:570', null), { cmd: 'play_steam_game', args: { key: 'steam:570' } });
  assert.deepEqual(launchCall('steam:570', 2), { cmd: 'play_steam_game', args: { key: 'steam:570' } });
  assert.deepEqual(launchCall('/roms/snes/a.sfc', 2), { cmd: 'launch_game', args: { path: '/roms/snes/a.sfc', slot: 2 } });
  assert.deepEqual(launchCall('/roms/snes/a.sfc'), { cmd: 'launch_game', args: { path: '/roms/snes/a.sfc', slot: null } });
});

test('api.launchGame goes through launchCall, so every Play button works unchanged', () => {
  const api = src('./api.js');
  assert.match(api, /launchGame: \(path, slot = null\) => \{ const c = launchCall\(path, slot\); return call\(c\.cmd, c\.args\); \}/);
  assert.match(api, /import \{ launchCall \} from '\.\/steamPlay\.js';/);
});

test('VST-62c: the lines L1 / L2 / L3 are the wait states W1 / W2 / W3, before stepText could read them', () => {
  assert.equal(waitState('Starting Steam'), 'W1');
  assert.equal(waitState('Waiting for Steam sign-in'), 'W2');
  assert.equal(waitState('Starting the game through Steam'), 'W3');
  for (const l of ['Starting', 'Starting the game', 'Running the game', 'Installing corefonts (winetricks)', '', null]) {
    assert.equal(waitState(l), null, String(l));
    assert.equal(isSteamLine(l), false, String(l));
  }
  assert.equal(isSteamLine('Starting Steam'), true);
  // the generic setup card would read them as "Starting the game": the Steam card takes them instead
  assert.equal(stepText('Starting Steam'), 'Starting the game');
  const banner = src('../components/DownloadBanner.svelte');
  assert.match(banner, /isSteamLine\(app\.preparing\)/, 'the generic setup card leaves the Steam lines to the wait card');
});

test('W1-W5: the wait card says the screen spec strings, with the game title, and the right buttons', () => {
  const t = 'Mega Man X8';
  assert.deepEqual(waitCard('W1', t), {
    title: 'Starting Steam…',
    text: 'Steam may update itself first. Mega Man X8 starts when Steam is ready.',
    body: false,
    openSteam: false,
    label: 'Starting Steam',
  });
  assert.deepEqual(waitCard('W2', t), {
    title: 'Waiting for Steam sign-in…',
    text: 'Steam’s window is open. Sign in there with your account name and password, or scan the QR code with the Steam mobile app. Mega Man X8 starts when you are signed in.',
    body: true,
    openSteam: true,
    label: 'Waiting for Steam sign-in',
  });
  assert.deepEqual(waitCard('W3', t), {
    title: 'Starting Mega Man X8…',
    text: 'Steam is starting the game. If it installs or updates something first, Steam shows it in its own window.',
    body: false,
    openSteam: true,
    label: 'Starting Mega Man X8',
  });
  assert.equal(waitCard(null, t), null);
  assert.equal(waitCard('W1', null).text, 'Steam may update itself first. The game starts when Steam is ready.');
});

test('VST-40 / VST-41: the card waits 1 s after Play, so a fast start never flashes it', () => {
  assert.equal(WAIT_DELAY_MS, 1000);
});

test('a SteamIssue is told from a plain error, whatever the transport did to it', () => {
  assert.deepEqual(issueOf(issue('notReady', LOG)), issue('notReady', LOG));
  assert.deepEqual(issueOf(JSON.stringify(issue('notSignedIn'))), issue('notSignedIn'));
  for (const e of ['Dota 2 is already open. Close it before you open another game.', new Error('x'), null, undefined, { message: 'x' }, '{"kind":3}']) assert.equal(issueOf(e), null, String(e));
});

test('PF1-PF5: Play failures are message cards with their strings, Open Steam and the log row as the spec says', () => {
  const t = 'Mega Man X8';
  const pf1 = playFailure(issue('notSignedIn', LOG), t);
  assert.deepEqual(pf1, {
    card: { title: 'Steam was not signed in', body: 'Mega Man X8 did not start. Sign in in Steam’s window, then press Play again.', openSteam: true, log: null, logShown: null },
  }, 'VST-52: PF1 has no log row, even when a log is sent');
  assert.deepEqual(playFailure(issue('steamDidNotStart', LOG), t), {
    card: { title: 'Steam did not start', body: 'Mega Man X8 could not start because Steam closed or showed no window. Press Play to try again. The log below may say more.', openSteam: false, log: LOG, logShown: SHOWN },
  });
  assert.equal(playFailure(issue('steamDidNotStart'), t).card.body, 'Mega Man X8 could not start because Steam closed or showed no window. Press Play to try again.');
  assert.deepEqual(playFailure(issue('noWindow', LOG), t), playFailure(issue('steamDidNotStart', LOG), t), 'noWindow on Play reads as PF2');
  assert.deepEqual(playFailure(issue('gameDidNotStart', LOG), t), {
    card: { title: 'Mega Man X8 did not start', body: 'Steam did not start the game in time. Steam’s window may say why, for example a download still running or a question for you.', openSteam: true, log: null, logShown: null },
  });
  assert.deepEqual(playFailure(issue('notReady', LOG), t), {
    card: { title: 'Steam was not ready', body: 'Mega Man X8 did not start because Steam did not get ready in time. Open Steam to see what it is doing, then press Play again.', openSteam: true, log: LOG, logShown: SHOWN },
  });
  assert.equal(playFailure(issue('notReady'), t).card.log, null);
  assert.deepEqual(playFailure(issue('other', LOG), t), {
    card: { title: 'Mega Man X8 did not start', body: 'Something went wrong while starting it through Steam. Press Play to try again. The log below may say more.', openSteam: false, log: LOG, logShown: SHOWN },
  });
  for (const k of ['other', 'installFailed', 'notMac', 'somethingNew']) {
    assert.deepEqual(playFailure(issue(k), t), { card: { title: 'Mega Man X8 did not start', body: 'Something went wrong while starting it through Steam. Press Play to try again.', openSteam: false, log: null, logShown: null } }, k);
  }
});

test('T12-T14 are toasts, and cancelled (Stop waiting) shows nothing', () => {
  const t = 'Mega Man X8';
  assert.deepEqual(playFailure(issue('notInstalled'), t), { toast: 'Mega Man X8 is no longer installed in Steam, so it left your library. Its play time is kept.', tone: 'info' });
  assert.deepEqual(playFailure(issue('notSetUp'), t), { toast: 'Steam is not set up any more. Set it up from the Add games menu.', tone: 'info' });
  // revision 2026-12-22 (2.8 busy routing): with nothing known about the cause, T14u and a library reload
  assert.deepEqual(playFailure(issue('busy'), t), { toast: 'Steam is updating Mega Man X8. Play it when the update has finished.', tone: 'info', reload: true });
  assert.deepEqual(playFailure(issue('busy'), t, { settingUp: true }), { toast: 'Steam is being set up. Play Mega Man X8 when the setup has finished.', tone: 'info' });
  assert.equal(playFailure(issue('cancelled'), t), null);
});

test('QXS1 / QXS1b / QXS1c: a Steam game’s quick exit reads the Steam body whatever the cause, with Open Steam (VST-54)', () => {
  assert.equal(steamQuickExitBody(4), 'It ran for 4 seconds. Steam’s window may say why, for example an update to finish or an agreement to accept.');
  assert.equal(steamQuickExitBody(1), 'It ran for 1 second. Steam’s window may say why, for example an update to finish or an agreement to accept.');
  assert.equal(steamQuickExitBody(0), 'It ran for less than a second. Steam’s window may say why, for example an update to finish or an agreement to accept.');
  const LOGN = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/native.log';
  for (const cause of ['onlineFix', 'steamClient', 'unknown', 'other']) {
    const c = cardText({ game: 'steam:570', runSecs: 4, cause, files: ['OnlineFix.dll'], log: LOGN, logShown: '~/x/native.log' }, 'Dota 2');
    assert.equal(c.title, 'Dota 2 closed right after it started');
    assert.equal(c.body, steamQuickExitBody(4));
    assert.equal(c.openSteam, true);
    assert.equal(c.label, 'Log (the next launch replaces it)');
    assert.equal(c.path, '~/x/native.log');
    for (const bad of ['start the Steam client', 'Steam client running', 'OnlineFix', 'emulator']) assert.ok(!c.body.includes(bad), `${cause}: ${bad}`);
  }
  // any other game keeps its PC-QUICKEXIT-1 wording and has no Open Steam row
  const other = cardText({ game: '/roms/pc/a.iso', runSecs: 4, cause: 'unknown', files: [], log: LOGN }, 'A');
  assert.equal(other.openSteam, false);
});

test('a Play failure shows in the same card, with "Log" and the path only when there is a log', () => {
  const withLog = cardText({ game: 'steam:570', steamFailure: playFailure(issue('notReady', LOG), 'Dota 2').card, log: LOG }, 'Dota 2');
  assert.deepEqual(withLog, {
    title: 'Steam was not ready',
    body: 'Dota 2 did not start because Steam did not get ready in time. Open Steam to see what it is doing, then press Play again.',
    label: 'Log',
    path: SHOWN,
    button: 'Show in folder',
    openSteam: true,
  });
  const noLog = cardText({ game: 'steam:570', steamFailure: playFailure(issue('notSignedIn'), 'Dota 2').card, log: null }, 'Dota 2');
  assert.equal(noLog.path, '');
});

test('VST-70: no Steam string holds a link, a tool line, an exit code or a hash', () => {
  const texts = [];
  for (const s of ['W1', 'W2', 'W3']) texts.push(...Object.values(waitCard(s, 'Dota 2')).filter((v) => typeof v === 'string'));
  for (const k of ['notSignedIn', 'steamDidNotStart', 'gameDidNotStart', 'notReady', 'other', 'notInstalled', 'notSetUp', 'busy']) {
    const f = playFailure(issue(k, LOG), 'Dota 2');
    texts.push(f.toast ?? `${f.card.title} ${f.card.body}`);
  }
  texts.push(steamQuickExitBody(4));
  for (const t of texts) {
    assert.doesNotMatch(t, /http|:\/\/|wine|err:|fixme:|\[S_API|c0000|exit code|[0-9a-f]{32}/i, t);
  }
});

test('the store: a Steam press goes through pressSteamPlay; the card is mounted with the wait and the line', () => {
  const store = src('./store.svelte.js');
  assert.match(store, /pressSteamPlay\(game, \{/);
  assert.doesNotMatch(store, /app\.steamWait = null;/, 'only pressSteamPlay ends a wait, and only its own');
  const appSrc = src('../App.svelte');
  assert.match(appSrc, /<SteamWaitCard wait=\{app.steamWait\} line=\{app.preparing\}/);
  assert.match(appSrc, /onopensteam=/);
});

// ---- revision 2026-12-22 (designer review F-1; screen spec 2.7, 2.8; VST-47b, 47c, 47d, 52b) ----

const T14 = 'Steam is being set up. Play Portal 2 when the setup has finished.';
const T14U = 'Steam is updating Portal 2. Play it when the update has finished.';
const T14B = 'Another game is open or starting. Close it, then play Portal 2.';

test('VST-47b: busy is worded from the page state in the backend order of checks', () => {
  assert.deepEqual(busyToast({ settingUp: true, updating: true, otherOpen: true }, 'Portal 2'), { toast: T14, tone: 'info' });
  assert.deepEqual(busyToast({ updating: true, otherOpen: true }, 'Portal 2'), { toast: T14U, tone: 'info' });
  assert.deepEqual(busyToast({ otherOpen: true }, 'Portal 2'), { toast: T14B, tone: 'info' });
  assert.deepEqual(busyToast({}, 'Portal 2'), { toast: T14U, tone: 'info', reload: true });
  for (const f of [busyToast({ settingUp: true }, 'Portal 2'), busyToast({}, 'Portal 2')]) assert.doesNotMatch(f.toast, /busy|could not be started/i);
});

/** A scripted page: a state object, a launch answered by the test, and what was shown. */
function page({ playing = null } = {}) {
  const state = { steamWait: null, playing };
  const plays = createSteamPlays();
  const shown = [];
  const calls = [];
  const answers = new Map();
  const launch = (g) => {
    calls.push(g.path);
    return new Promise((resolve, reject) => answers.set(g.path, { resolve, reject }));
  };
  const press = (g, settingUp = false) => pressSteamPlay(g, { state, plays, launch: () => launch(g), settingUp: () => settingUp, now: () => 5 });
  return { state, plays, shown, calls, answers, press };
}
const G = { path: 'steam:570', title: 'Dota 2', steam: { app_id: 570, playable: true } };
const H = { path: 'steam:620', title: 'Portal 2', steam: { app_id: 620, playable: true } };

test('VST-47c: a second press on the game being waited for does nothing: no call, no toast, the card as it is', async () => {
  const p = page();
  const first = p.press(G);
  const card = { ...p.state.steamWait };
  assert.equal(card.path, 'steam:570');
  assert.equal(card.title, 'Dota 2');
  const again = await p.press(G);
  assert.deepEqual(again, { ignored: true });
  assert.deepEqual(p.calls, ['steam:570'], 'one backend call');
  assert.deepEqual({ ...p.state.steamWait }, card, 'the same card, the same since');
  p.answers.get('steam:570').resolve();
  assert.deepEqual(await first, { ok: true });
  assert.equal(p.state.steamWait, null, 'its own answer ends it');
});

test('VST-47d: another game refused with busy leaves the waited card alone and reads T14b', async () => {
  const p = page();
  const first = p.press(G);
  const card = { ...p.state.steamWait };
  const second = p.press(H);
  assert.deepEqual({ ...p.state.steamWait }, card, 'the other press does not take the card');
  p.answers.get('steam:620').reject({ kind: 'busy', log: null, logShown: null });
  const r = await second;
  assert.deepEqual(r.failure, { toast: T14B, tone: 'info' });
  assert.deepEqual({ ...p.state.steamWait }, card, 'its answer never clears the card');
  p.answers.get('steam:570').reject({ kind: 'cancelled', log: null, logShown: null });
  const f = await first;
  assert.equal(f.failure, null, 'Stop waiting shows nothing');
  assert.equal(p.state.steamWait, null);
});

test('VST-47b in the flow: updating, another game open, setup running, nothing known', async () => {
  const busy = { kind: 'busy', log: null, logShown: null };
  let p = page();
  let r = p.press({ ...H, steam: { app_id: 620, playable: false } });
  p.answers.get('steam:620').reject(busy);
  assert.deepEqual((await r).failure, { toast: T14U, tone: 'info' });
  p = page({ playing: 'Dota 2' });
  r = p.press(H);
  p.answers.get('steam:620').reject(busy);
  assert.deepEqual((await r).failure, { toast: T14B, tone: 'info' });
  p = page();
  r = p.press(H, true);
  p.answers.get('steam:620').reject(busy);
  assert.deepEqual((await r).failure, { toast: T14, tone: 'info' });
  p = page();
  r = p.press(H);
  p.answers.get('steam:620').reject(busy);
  assert.deepEqual((await r).failure, { toast: T14U, tone: 'info', reload: true });
  // a plain error (not a SteamIssue) is handed back as it is, for the page's own error toast
  p = page();
  r = p.press(H);
  p.answers.get('steam:620').reject('boom');
  assert.deepEqual(await r, { ok: false, failure: null, raw: 'boom' });
});

test('VST-52b: PF2, PF4, PF5 read "Log" with a log, and have no log row (and no "may say more") without one', () => {
  for (const k of ['steamDidNotStart', 'notReady', 'other']) {
    const withLog = cardText({ game: 'steam:570', steamFailure: playFailure(issue(k, LOG), 'Dota 2').card, log: LOG }, 'Dota 2');
    assert.equal(withLog.label, 'Log', k);
    assert.equal(withLog.path, SHOWN, k);
    const without = cardText({ game: 'steam:570', steamFailure: playFailure(issue(k), 'Dota 2').card, log: null }, 'Dota 2');
    assert.equal(without.path, '', k);
    assert.ok(!without.body.includes('The log below may say more.'), k);
  }
});

// ---- DEF-STEAM3-06 (screen spec 2.6, VST-61, VST-61b): the game Play started is open while it waits and while it runs ----

const uninstallRow = (state, g) => gameMenuItems(g, { uninstallSteam: () => {} }, { open: isOpen(state, g) }).find((i) => /Uninstall in Steam/.test(i.label ?? ''));

test('DEF-STEAM3-06: a Steam game started by Play is open while it waits and once it runs, and only that one', async () => {
  const p = page();
  const r = p.press(G);
  assert.equal(isOpen(p.state, G), true, 'waiting (W1-W3): open');
  assert.equal(isOpen(p.state, H), false);
  assert.equal(uninstallRow(p.state, G).disabled, true, 'Uninstall in Steam… is disabled while it waits');
  assert.equal(uninstallRow(p.state, H).disabled, false);
  p.answers.get('steam:570').resolve();
  assert.deepEqual(await r, { ok: true });
  steamOpened(p.state, G);
  assert.equal(p.state.playing, 'Dota 2');
  assert.equal(p.state.playingPath, 'steam:570');
  assert.equal(isOpen(p.state, G), true, 'playing: open');
  assert.equal(uninstallRow(p.state, G).disabled, true, 'Uninstall in Steam… is disabled while it runs');
  assert.equal(isOpen(p.state, H), false);
  // a Play that failed leaves nothing open
  const q = page();
  const f = q.press(G);
  q.answers.get('steam:570').reject({ kind: 'notReady', log: null, logShown: null });
  await f;
  assert.equal(isOpen(q.state, G), false);
});

test('DEF-STEAM3-06: the store marks the game open by its key when Play succeeds; Library (button, menu, Delete) and Home ask isOpen', () => {
  const store = src('./store.svelte.js');
  assert.match(store, /if \(r\.ok\) \{\s*steamOpened\(app, game\);/);
  const lib = src('../components/Library.svelte');
  assert.match(lib, /disabled=\{isOpen\(app, selected\)\} onclick=\{\(\) => uninstallSteam\(selected\)\}>Uninstall in Steam…/);
  assert.match(lib, /if \(isOpen\(app, selected\)\) toast\(closeFirst\(selected\)\); else uninstallSteam\(selected\)/);
  assert.match(lib, /open: isOpen\(app, g\)/);
  assert.match(src('../components/Home.svelte'), /open: isOpen\(app, g\)/);
});
