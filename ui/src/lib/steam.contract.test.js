// STEAM-1 slice 4: the page knows every name the app sends about Steam. steam.contract.json is made by the Rust test
// (src-tauri/src/commands/steam_contract.rs, which fails when it differs). A name the page does not know shows no error: it
// gets the general text, the first step or no wait card. So the names themselves are compared here, not only what they give.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { rowLabel, stepIndex, failure } from './steam.js';
import { waitState, playFailure } from './steamPlay.js';

const contract = JSON.parse(readFileSync(new URL('./steam.contract.json', import.meta.url), 'utf8'));
const sameNames = (got, want, what) => assert.deepEqual([...got].sort(), [...want].sort(), what);

test('each wait line of the app has its own card', () => {
  assert.deepEqual(contract.waitLines.map(waitState), ['W1', 'W2', 'W3']);
});

test('each setup step of the app is at its row', () => {
  const ROWS = { space: 0, engine: 0, prefix: 0, windows10: 0, download: 1, install: 2, firstStart: 3 };
  sameNames(contract.steps, Object.keys(ROWS), 'steps');
  for (const step of contract.steps) assert.equal(stepIndex(step), ROWS[step], step);
});

test('each state of the app gives its label in the Add games menu', () => {
  const LABELS = {
    unavailable: null,
    notSetUp: 'Set up Steam…',
    incomplete: 'Set up Steam…',
    settingUp: 'Setting up Steam…',
    stopped: 'Open Steam',
    starting: 'Open Steam',
    signedOut: 'Open Steam',
    ready: 'Open Steam',
    stopping: 'Open Steam',
  };
  sameNames(contract.states, Object.keys(LABELS), 'states');
  for (const state of contract.states) assert.equal(rowLabel({ available: true, state }), LABELS[state], state);
});

/** `own`: the kinds with a text of their own; `general`: the kinds that get the general one. No kind is in neither. */
function checkKinds(say, own, general) {
  sameNames(contract.kinds, [...own, ...general], 'kinds');
  const other = say({ kind: 'no such kind' });
  for (const kind of own) assert.notDeepEqual(say({ kind }), other, `${kind} has its own text`);
  for (const kind of general) assert.deepEqual(say({ kind }), other, `${kind} gets the general text`);
}

test('each failure kind of the app has its text in the setup', () => {
  checkKinds(
    (issue) => failure(issue, String),
    ['noSpace', 'engineDownload', 'installerDownload', 'installerUnverified', 'steamDidNotStart', 'noWindow'],
    // `cancelled` and `busy` never get here: the page takes them before (steam.svelte.js)
    ['notMac', 'busy', 'notSetUp', 'installFailed', 'notReady', 'notSignedIn', 'notInstalled', 'gameDidNotStart', 'cancelled', 'other'],
  );
});

test('each failure kind of the app has its text at Play', () => {
  checkKinds(
    (issue) => playFailure(issue, 'Dota 2'),
    ['busy', 'notSetUp', 'steamDidNotStart', 'noWindow', 'notReady', 'notSignedIn', 'notInstalled', 'gameDidNotStart', 'cancelled'],
    ['notMac', 'noSpace', 'engineDownload', 'installerDownload', 'installerUnverified', 'installFailed', 'other'],
  );
});
