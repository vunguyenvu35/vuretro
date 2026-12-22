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
} from './steamPlay.js';
import { cardText } from './quickExit.js';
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
  assert.deepEqual(playFailure(issue('busy'), t), { toast: 'Steam is being set up. Play Mega Man X8 when the setup has finished.', tone: 'info' });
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

test('the store: a Steam failure becomes its card or toast, never the raw error; the wait is known to the card', () => {
  const store = src('./store.svelte.js');
  assert.match(store, /const issue = issueOf\(e\);/);
  assert.match(store, /app\.steamWait = isSteamKey\(game\.path\) \? \{ path: game\.path, title: game\.title, since: Date\.now\(\) \} : null;/);
  assert.match(store, /app\.steamWait = null;/);
  const appSrc = src('../App.svelte');
  assert.match(appSrc, /<SteamWaitCard wait=\{app.steamWait\} line=\{app.preparing\}/);
  assert.match(appSrc, /onopensteam=/);
});
