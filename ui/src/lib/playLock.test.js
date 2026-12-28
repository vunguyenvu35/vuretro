// PLAY-LOCK-01: while a game is open or starting no other can be started. The rules (playLock.js), and the store with a
// backend of the test behind `api`, loaded on the server side of Vite. What each control shows is tested with the control.
import test, { after, before, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';

const A = { path: '/roms/a.sfc', title: 'My name for A', system: 'snes', blocked: null };
const B = { path: '/roms/b.iso', title: 'B', system: 'windows', blocked: null };
const S = { path: 'steam:620', title: 'Puzzle Lab', system: 'windows', blocked: null, steam: { app_id: 620, playable: true } };
const NATIVE = { id: 'one', name: 'One' };
const open = (key, title = 'a file name') => ({ title, key, open: true });
const starting = (key, title = 'a file name') => ({ title, key, open: false });

let vite, lock, store, ui, api, app;
let calls, backend, waiting;

before(async () => {
  vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  lock = await vite.ssrLoadModule('/src/lib/playLock.js');
  store = await vite.ssrLoadModule('/src/lib/store.svelte.js');
  ui = await vite.ssrLoadModule('/src/lib/ui.svelte.js');
  ({ api } = await vite.ssrLoadModule('/src/lib/api.js'));
  app = store.app;
  const overview = await api.overview();
  const launch = (name) => (key) => {
    calls.push([name, key ?? null]);
    return new Promise((ok, no) => (waiting = { ok, no }));
  };
  Object.assign(api, {
    overview: async () => ({ ...overview, games: [A, B, S], playing: backend }),
    launchGame: launch('game'),
    launchNative: launch('native'),
    launchDemo: launch('demo'),
  });
});
after(() => vite.close());
beforeEach(() => {
  [calls, backend, waiting] = [[], null, null];
  Object.assign(app, { launching: null, steamWait: null, playing: null, playingPath: null, playingNote: '', overview: null });
  ui.toasts.length = 0;
});

const said = () => ui.toasts.map((t) => [t.text, t.kind]);
const settle = () => new Promise((r) => setImmediate(() => setImmediate(r)));
/** Press Play and let the backend say that the game is open. */
async function opened(press, key, name) {
  const done = press();
  backend = open(key, name);
  waiting.ok();
  await done;
  await settle();
  ui.toasts.length = 0;
}

test('nothing is locked at the start; a press locks at once, before the backend answers', async () => {
  await store.refresh();
  assert.equal(lock.busy(app), null);
  const done = store.play(A);
  assert.deepEqual(lock.busy(app), { kind: 'starting', key: A.path, title: A.title });
  await store.play(B);
  await store.playNative(NATIVE);
  await store.runDemo();
  assert.deepEqual(calls, [['game', A.path]], 'only the first press reached the backend');
  assert.deepEqual(said(), [[`${A.title} is still starting. Only one game can be open.`, 'info']], 'one plain line, not three');
  waiting.ok();
  await done;
});

for (const [what, press, key, title] of [
  ['a console game', () => store.play(A), A.path, A.title],
  ['a Windows game', () => store.play(B), B.path, B.title],
  ['a Steam game', () => store.play(S), S.path, S.title],
  ['a native game', () => store.playNative(NATIVE), 'native:one', NATIVE.name],
  ['the demo', () => store.runDemo(), null, 'Demo'],
]) {
  test(`${what} that is open locks every other way to play, and its own press does nothing`, async () => {
    // the program added as a native game is named once: the backend has the name the person sees
    await opened(press, key, key === 'native:one' ? NATIVE.name : undefined);
    assert.deepEqual(lock.busy(app), { kind: 'open', key, title }, 'with the name the page shows, also after the reload of the list');
    assert.equal(app.launching, null);
    calls = [];
    await press();
    assert.deepEqual([calls, said()], [[], []], 'its own press: no call, no line');
    const others = [[A.path, () => store.play(A)], [S.path, () => store.play(S)], ['native:one', () => store.playNative(NATIVE)], [null, () => store.runDemo()]];
    for (const [k, other] of others) if (k !== key) await other();
    assert.deepEqual(calls, []);
    assert.deepEqual(said(), [[`${title} is open. Close it to play another game.`, 'info']], 'the same line is not said twice');
    // it ends: `game-exited` clears the game and reloads
    backend = null;
    app.playing = null;
    await store.refresh();
    assert.equal(lock.busy(app), null);
  });
}

test('a start that fails unlocks, and says why as before', async () => {
  for (const press of [() => store.play(A), () => store.playNative(NATIVE), () => store.runDemo()]) {
    ui.toasts.length = 0;
    const done = press();
    waiting.no('bad rom');
    await done;
    await settle();
    assert.equal(lock.busy(app), null);
    assert.deepEqual(said(), [['bad rom', 'error']]);
  }
});

test('a race that the backend refuses is one plain line, and the page then knows which game is open', async () => {
  const done = store.play(B);
  backend = open(A.path, 'a');
  waiting.no('a is already open. Close it before you open another game.');
  await done;
  await settle();
  assert.deepEqual(said(), [['A game is already open. Close it to play another one.', 'info']]);
  assert.deepEqual(lock.busy(app), { kind: 'open', key: A.path, title: A.title });
  assert.equal(lock.alreadyOpen('this game is already being set up'), false);
});

test('after a reload the page knows the open game, by the name the person sees', async () => {
  for (const [slot, title] of [
    [open(A.path, 'a'), A.title],
    [open('/roms/off.sfc', 'off'), 'off'], // not in the list: its system is turned off
    [open('native:one', 'One'), 'One'],
    [open(null, 'demo'), 'Demo'],
  ]) {
    backend = slot;
    await store.refresh();
    assert.deepEqual(lock.busy(app), { kind: 'open', key: slot.key, title });
  }
});

test('after a reload during a start the lock is back, for Steam with its card, until the start ends', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  backend = starting(S.path, 'Steam says');
  await store.refresh();
  assert.deepEqual(lock.busy(app), { kind: 'starting', key: S.path, title: S.title });
  assert.equal(app.steamWait.path, S.path);
  assert.equal(app.steamWait.since, 0, 'the card is there at once');
  await store.play(A);
  assert.deepEqual(calls, []);
  // no answer will come to this page: it asks again
  backend = open(S.path, 'Steam says');
  t.mock.timers.tick(5000);
  await settle();
  assert.deepEqual(lock.busy(app), { kind: 'open', key: S.path, title: S.title });
  assert.deepEqual([app.launching, app.steamWait], [null, null]);

  backend = starting(A.path);
  app.playing = null;
  await store.refresh();
  assert.equal(lock.busy(app).kind, 'starting');
  assert.equal(app.steamWait, null, 'the wait card is for Steam only');
  backend = null; // it failed
  t.mock.timers.tick(5000);
  await settle();
  assert.equal(lock.busy(app), null);
});

test('a press that waits for its answer is not touched by a reload of the list', async () => {
  const done = store.play(S);
  const [press, wait] = [app.launching.id, app.steamWait.id];
  for (const slot of [null, starting(S.path)]) {
    backend = slot;
    await store.refresh();
    assert.deepEqual([app.launching.id, app.steamWait.id], [press, wait]);
  }
  waiting.ok();
  await done;
});

test('an old answer about the open game never beats a newer one', async () => {
  const real = api.overview;
  const answers = [];
  api.overview = () => new Promise((ok) => answers.push((playing) => ok({ games: [A, B], systems: [], playing })));
  try {
    app.playing = A.title;
    app.playingPath = A.path;
    const old = store.refresh();
    app.playing = null; // `game-exited`
    const now = store.refresh();
    answers[1](null);
    await now;
    answers[0](open(A.path));
    await old;
    assert.equal(lock.busy(app), null, 'the game that ended does not come back');
    assert.equal(app.overview.games.length, 2, 'the rest of the answer is used as before');

    const before = store.refresh();
    const done = store.play(B);
    answers[2](open(A.path));
    await before;
    assert.equal(lock.busy(app).key, B.path, 'asked before the press');
    waiting.no('bad disc');
    await done;
    answers[3](null);
    await settle();
  } finally {
    api.overview = real;
  }
});

test('the end of a set-up that this page did not ask for makes it look again', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  await store.onPrepared({ baseStep: false }); // the page was reloaded while a Windows game was set up
  await settle();
  assert.equal(lock.busy(app), null, 'the game is not started yet');
  backend = open(B.path);
  t.mock.timers.tick(5000);
  await settle();
  assert.deepEqual(lock.busy(app), { kind: 'open', key: B.path, title: B.title });
});

test('a Windows game that is set up shows as starting after a reload, and its start is found a second after the set-up', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  backend = starting(B.path);
  await store.refresh();
  assert.deepEqual(lock.busy(app), { kind: 'starting', key: B.path, title: B.title });
  backend = null; // the set-up is over, the game is not started yet
  await store.onPrepared({ baseStep: false });
  await settle();
  assert.equal(lock.busy(app), null);
  backend = open(B.path);
  t.mock.timers.tick(1000);
  await settle();
  assert.deepEqual(lock.busy(app), { kind: 'open', key: B.path, title: B.title });
});

test('the mock keeps the open game as the app does, and "#playing=" is a reload during a game', async () => {
  const at = async (hash) => {
    globalThis.location = { hash };
    try {
      return await import(`./mock.js?lock=${encodeURIComponent(hash)}`);
    } finally {
      delete globalThis.location;
    }
  };
  const { mock, mockGameExitedListen } = await at('#library');
  let exits = 0;
  mockGameExitedListen(() => exits++);
  const playing = async () => (await mock.get_overview()).playing;
  assert.equal(await playing(), null);
  const { path, title } = (await mock.get_overview()).games[0];
  await mock.launch_game({ path });
  assert.deepEqual(await playing(), { title, key: path, open: true });
  await mock.stop_game();
  assert.deepEqual([await playing(), exits], [null, 1]);
  await mock.launch_demo();
  assert.deepEqual(await playing(), { title: 'demo', key: null, open: true });

  const of = async (route) => (await (await at(route)).mock.get_overview()).playing;
  assert.deepEqual(await of(`#library,playing=${encodeURIComponent(path)}`), { title, key: path, open: true });
  assert.deepEqual(await of('#library,playing=demo'), { title: 'demo', key: null, open: true });
  assert.equal((await of('#home,playing=starting-steam:620')).open, false);
});
