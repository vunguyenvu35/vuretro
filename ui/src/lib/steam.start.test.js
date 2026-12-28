// STEAM-STARTING-1, R2 of page test r3: when the page starts it listens to Steam's state first and reads it then, so that no
// change falls between the two (a lost end would leave "Opening Steam…" standing).
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';

const status = (seq, o) => ({ available: true, state: 'starting', games: 0, seq, opening: null, openEnd: null, engineNotice: 'none', ...o });
const OPENING = status(1, { opening: { id: 1, action: 'open', stage: 'opening' } });
const WINDOW = status(2, { state: 'signedOut', openEnd: { id: 1, result: 'window', log: null, logShown: null } });
const turn = () => new Promise((r) => setTimeout(r, 0));

/** The page's own modules, new for each test, with a stand-in for the calls. */
async function start(t, listen) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  t.after(() => vite.close());
  const { api } = await vite.ssrLoadModule('/src/lib/api.js');
  const { steam, initSteam } = await vite.ssrLoadModule('/src/lib/steam.svelte.js');
  const { steamView } = await vite.ssrLoadModule('/src/lib/steamOpening.svelte.js');
  const backend = { now: OPENING, reads: 0, hears: null };
  api.steamStatus = async () => (backend.reads++, backend.now);
  api.onSteamSetupProgress = listen.progress ?? (async () => () => {});
  api.onSteamState = (fn) => listen.state(() => (backend.hears = fn));
  return { backend, steam, steamView, initSteam };
}

test('a change while the listener is being registered is not lost', async (t) => {
  let registered;
  const p = await start(t, { state: (hear) => new Promise((r) => (registered = () => (hear(), r(() => {})))) });
  const done = p.initSteam();
  await turn();
  p.backend.now = WINDOW; // sent to nobody: the page does not listen yet
  p.backend.hears?.(WINDOW);
  registered();
  await done;
  assert.equal(p.steam.status.seq, 2);
  assert.equal(p.steamView.now.opening, null);
  assert.equal(p.steamView.now.row, false);
  assert.equal(p.backend.reads, 1);
});

test('when a listener cannot be registered the status is read all the same', async (t) => {
  const fails = async () => {
    throw new Error('no listener');
  };
  const p = await start(t, { state: fails, progress: fails });
  await p.initSteam();
  assert.equal(p.steam.status.seq, 1);
  assert.ok(p.steamView.now.opening);
});
