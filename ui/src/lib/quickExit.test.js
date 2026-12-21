// PC-QUICKEXIT-1: what the page says after a Windows game closed right after it started (screen spec 6, strings QX1..QX8),
// when the card comes and goes (2.2), the Esc / pad B rule (5, D-5 = A), and the wiring only the source can prove.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { quickExitFrom, titleFor, cardText, showQuickExit, launchStarts, escapeClosesCard, QX_LOG_LABEL, QX_BUTTON, QX_DISMISS } from './quickExit.js';

const src = (f) => readFileSync(fileURLToPath(new URL(f, import.meta.url)), 'utf8');

const LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/native.log';
const SHOWN = '~/Library/Application Support/dev.vuvn.vuretro/logs/native.log';
const qx = (over = {}) => ({ game: '/roms/pc/BBTAG.iso', runSecs: 4, cause: 'onlineFix', files: ['OnlineFix.dll', 'OnlineFix.ini'], log: LOG, logShown: SHOWN, ...over });

/** REQ-QEXIT-10, VQ-43: none of these may ever be on the card. */
const RAW = ['[mvk-info]', 'warn:seh', 'err:seh', 'c0000409', '[S_API FAIL]', 'SteamAPI_Init', 'http', '://'];

test('the payload: an object gives the quick exit; null, a missing payload and {quickExit: null} give none (INTERFACE-SPEC 2.5)', () => {
  assert.deepEqual(quickExitFrom({ quickExit: qx() }), qx());
  for (const p of [null, undefined, {}, { quickExit: null }, 'x', 3, { quickExit: 'yes' }]) assert.equal(quickExitFrom(p), null, JSON.stringify(p));
});

test('QX1 / QX1b: the library title of the game, else the generic title', () => {
  const games = [{ path: '/roms/pc/BBTAG.iso', title: 'BlazBlue Cross Tag Battle' }];
  assert.equal(titleFor(qx(), games), 'BlazBlue Cross Tag Battle');
  assert.equal(titleFor(qx({ game: '/roms/pc/other.iso' }), games), null);
  assert.equal(titleFor(qx(), undefined), null);
  assert.equal(cardText(qx(), 'BlazBlue Cross Tag Battle').title, 'BlazBlue Cross Tag Battle closed right after it started');
  assert.equal(cardText(qx(), null).title, 'The game closed right after it started');
});

test('QX3 / QX3b: the OnlineFix cause names the files found, and has the emulator sentence', () => {
  assert.equal(
    cardText(qx(), 'T').body,
    'OnlineFix files were found next to the game (OnlineFix.dll, OnlineFix.ini). This copy needs the Windows Steam client running. A release with a built-in Steam emulator runs without it.',
  );
  assert.equal(
    cardText(qx({ files: [] }), 'T').body,
    'OnlineFix files were found next to the game. This copy needs the Windows Steam client running. A release with a built-in Steam emulator runs without it.',
  );
  assert.equal(cardText(qx({ files: ['onlinefix.DLL'] }), 'T').body.slice(0, 59), 'OnlineFix files were found next to the game (onlinefix.DLL)');
});

test('QX4: the Steam-client cause has no emulator sentence and no word "release" (REQ-QEXIT-07 ruling)', () => {
  const body = cardText(qx({ cause: 'steamClient', files: [] }), 'T').body;
  assert.equal(body, 'It could not reach the Steam client. This copy needs the Windows Steam client running.');
  assert.doesNotMatch(body, /emulator|release/i);
});

test('QX2 / QX2b / QX2c: no known cause, by the run time; an unknown cause value reads as no known cause', () => {
  const body = (o) => cardText(qx({ cause: 'unknown', files: [], ...o }), 'T').body;
  assert.equal(body({ runSecs: 4 }), 'It ran for 4 seconds. No known cause was found; the log below may say more.');
  assert.equal(body({ runSecs: 14 }), 'It ran for 14 seconds. No known cause was found; the log below may say more.');
  assert.equal(body({ runSecs: 1 }), 'It ran for 1 second. No known cause was found; the log below may say more.');
  assert.equal(body({ runSecs: 0 }), 'It ran for less than a second. No known cause was found; the log below may say more.');
  assert.equal(body({ cause: 'somethingNew', runSecs: 3 }), 'It ran for 3 seconds. No known cause was found; the log below may say more.');
  assert.match(body({ runSecs: undefined }), /No known cause was found/);
});

test('QX5..QX8: the label, the path (logShown, else log), the button and the X', () => {
  const t = cardText(qx(), 'T');
  assert.equal(t.label, 'Log (the next launch replaces it)');
  assert.equal(t.path, SHOWN);
  assert.equal(cardText(qx({ logShown: undefined }), 'T').path, LOG);
  assert.equal(QX_LOG_LABEL, 'Log (the next launch replaces it)');
  assert.equal(QX_BUTTON, 'Show in folder');
  assert.equal(QX_DISMISS, 'Dismiss');
});

test('REQ-QEXIT-10 / -12: no raw tool output, no link, in any text of any cause', () => {
  for (const cause of ['onlineFix', 'steamClient', 'unknown']) {
    for (const files of [[], ['OnlineFix.dll']]) {
      const t = cardText(qx({ cause, files }), 'BlazBlue');
      const all = [t.title, t.body, t.label, t.path].join(' ');
      for (const bad of RAW) assert.ok(!all.includes(bad), `${bad} in ${cause}`);
    }
  }
});

test('one card at a time: a quick exit shows it and closes the BASE-RETRY notice, a second replaces it, a null payload keeps it', () => {
  const state = { quickExit: null, baseNotice: { reason: 'component' } };
  assert.equal(showQuickExit(state, { quickExit: null }), false);
  assert.deepEqual(state.baseNotice, { reason: 'component' }, 'no quick exit: the notice stays');
  assert.equal(showQuickExit(state, { quickExit: qx() }), true);
  assert.deepEqual(state.quickExit, qx());
  assert.equal(state.baseNotice, null, 'VQ-45');
  const second = qx({ cause: 'unknown', files: [], runSecs: 2 });
  showQuickExit(state, { quickExit: second });
  assert.deepEqual(state.quickExit, second, 'VQ-37: replaced in place');
  showQuickExit(state, null);
  assert.deepEqual(state.quickExit, second);
});

test('any launch removes the card (VQ-36)', () => {
  const state = { quickExit: qx() };
  launchStarts(state);
  assert.equal(state.quickExit, null);
});

test('Esc / B closes the card only when it is shown and nothing else takes the key (D-5 = A, VQ-38)', () => {
  const free = { key: 'Escape', defaultPrevented: false, overlayOpen: false, inField: false, shown: true };
  assert.equal(escapeClosesCard(free), true);
  assert.equal(escapeClosesCard({ ...free, shown: false }), false);
  assert.equal(escapeClosesCard({ ...free, overlayOpen: true }), false);
  assert.equal(escapeClosesCard({ ...free, inField: true }), false);
  assert.equal(escapeClosesCard({ ...free, defaultPrevented: true }), false);
  assert.equal(escapeClosesCard({ ...free, key: 'Enter' }), false);
});

// ---- wiring (the source) ----

test('App.svelte: the one game-exited listener reads the payload, keeps what it did, and mounts the card with reveal', () => {
  const a = src('../App.svelte');
  assert.match(a, /api\.onGameExited\(\(payload\) => \{\s*app\.playing = null;\s*app\.playingNote = '';\s*refresh\(\);\s*showQuickExit\(app, payload\);/);
  assert.match(a, /import QuickExitCard from '\.\/components\/QuickExitCard\.svelte'/);
  assert.equal((a.match(/<QuickExitCard /g) ?? []).length, 1);
  assert.match(a, /onreveal=\{\(\) => api\.reveal\(app\.quickExit\.log\)\}/);
});

test('the store: every launch clears the card before it asks the backend; Esc closes it first; it starts empty', () => {
  const s = src('./store.svelte.js');
  assert.match(s, /quickExit: null,/);
  for (const [fn, call] of [['play', 'api.launchGame('], ['playNative', 'api.launchNative('], ['runDemo', 'api.launchDemo(']]) {
    const body = s.slice(s.indexOf(`export async function ${fn}(`));
    const end = body.indexOf('\n}');
    const at = body.indexOf('launchStarts(app)');
    assert.ok(at > 0 && at < end, `${fn} calls launchStarts`);
    assert.ok(at < body.indexOf(call), `${fn}: before ${call}`);
  }
  const esc = s.slice(s.indexOf('export function escapeBack('));
  assert.ok(esc.indexOf('escapeClosesCard(') > 0 && esc.indexOf('escapeClosesCard(') < esc.indexOf('const to = escapeTarget('), 'the card is closed before the view moves');
});

test('Play is never disabled by the card (REQ-QEXIT-11, VQ-46)', () => {
  for (const f of ['../components/Library.svelte', '../components/home/Actions.svelte', '../components/Home.svelte']) assert.doesNotMatch(src(f), /quickExit/);
});

test('api.js documents the payload of game-exited', () => {
  const api = src('./api.js');
  assert.match(api, /quickExit/);
  assert.match(api, /onGameExited: /);
});
