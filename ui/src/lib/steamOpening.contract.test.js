// STEAM-STARTING-1: the page and the app speak the same contract (ADR-013). steamOpening.contract.json is what the real Rust
// `App` says in the course of four openings (src-tauri/src/commands/steam_contract.rs makes it and fails when it differs); here
// the page's module gets it, and the calls the page makes in return must be the ones the Rust test takes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createSteamOpening } from './steamOpening.js';
import { issueOf } from './steamPlay.js';
import { rowLabel } from './steam.js';

const contract = JSON.parse(readFileSync(new URL('./steamOpening.contract.json', import.meta.url), 'utf8'));

/** The page's own way to the backend, with a stand-in for Tauri: what `invoke` is really given. */
async function tauri() {
  const sent = [];
  globalThis.window = { __TAURI_INTERNALS__: { invoke: async (cmd, args) => void sent.push({ cmd, args }) } };
  const { api } = await import('./api.js?contract');
  return { sent, api };
}

/** What a person sees after each status; the X of the failure card is pressed as soon as it has been seen. */
const SEEN = {
  stopped: {},
  opening: { opening: /opens by itself/ },
  slow: { opening: /longer than usual/ },
  noWindow: { failure: /is running, but its window has not appeared.*log below/ },
  'the failure was closed': {},
  'late window, the notice is due': { notice: /quit and reopen Vuretro, then open Steam/ },
  'the notice was shown': { notice: /quit and reopen Vuretro/ },
  'Steam is gone': {},
  'quiet, uninstall': {},
  'opening, uninstall': { opening: /confirm the uninstall/ },
  window: {},
  closed: { failure: /closed before its window appeared.*log below/ },
  'opening again': { opening: /opens by itself/ },
  'unknown, the notice is due': { notice: null }, // the text without a second sentence
};

test('every status the app sends is understood by the page, and the page’s calls are the ones the app takes', async () => {
  const { sent, api } = await tauri();
  let now = 0;
  const page = createSteamOpening({ now: () => now, report: (sign, id) => void api.steamSignShown(sign, id) });
  const place = { quickExit: null };
  assert.deepEqual(contract.told.map((t) => t.what), Object.keys(SEEN));
  for (const { what, ms, status } of contract.told) {
    now = ms;
    page.status(status);
    page.syncMessage(place);
    const { opening, notice, failure } = page.view;
    const want = SEEN[what];
    for (const [name, got, text] of [['opening', opening, opening?.text], ['failure', failure, failure?.card.body], ['notice', notice, notice?.more]]) {
      assert.equal(!!got, name in want, `${what}: ${name}`);
      if (want[name]) assert.match(text, want[name], what);
      else if (got) assert.equal(text, null, what);
    }
    assert.equal(rowLabel(status), 'Open Steam', what);
    if (failure) {
      assert.equal(place.quickExit.log, '/Users/me/logs/steam.log');
      assert.equal(place.quickExit.steamFailure.logShown, '~/logs/steam.log');
    }
    if (what === 'noWindow') {
      place.quickExit = null; // its X
      page.syncMessage(place);
    }
  }
  assert.deepEqual(sent, contract.calls);
});

test('every field of a status has the type of the contract', () => {
  const all = [...contract.told.map((t) => t.status), contract.noSteam];
  for (const st of all) {
    assert.deepEqual(Object.keys(st).sort(), ['available', 'engineNotice', 'games', 'openEnd', 'opening', 'seq', 'state']);
    assert.ok(Number.isSafeInteger(st.seq));
    if (st.opening) assert.deepEqual(Object.keys(st.opening).sort(), ['action', 'id', 'stage']);
    if (st.openEnd) assert.deepEqual(Object.keys(st.openEnd).sort(), ['id', 'log', 'logShown', 'result']);
  }
  const seqs = contract.told.map((t) => t.status.seq);
  assert.deepEqual(seqs, [...new Set(seqs)].sort((a, b) => a - b), 'it grows');
  const values = (f) => new Set(all.map(f).filter((v) => v !== undefined));
  assert.deepEqual(values((s) => s.opening?.stage), new Set(['opening', 'slow', 'quiet']));
  assert.deepEqual(values((s) => s.opening?.action), new Set(['open', 'uninstall']));
  assert.deepEqual(values((s) => s.openEnd?.result), new Set(['noWindow', 'window', 'closed', 'unknown']));
  assert.deepEqual(values((s) => s.engineNotice), new Set(['none', 'leftover', 'shown', 'other']));
});

test('a build without Steam says so, and a rejected press is one of our issues', () => {
  const page = createSteamOpening({ now: () => 0 });
  const view = page.status(contract.noSteam);
  assert.deepEqual([view.opening, view.notice, view.failure], [null, null, null]);
  assert.equal(contract.noSteam.available, false);
  assert.equal(issueOf(contract.rejected)?.kind, 'steamDidNotStart');
  const { token } = page.press('open');
  assert.equal(page.answered(token, contract.rejected), null, 'the status tells it, no toast');
});
