// PLAY-LOCK-01, run 4: Home. Where a press on another game leads (screen spec 4.2, WP-R1 to WP-R8), the pill, the banner's
// one exception, the question before Stop and the wait card after a reload. Presses and boxes: ui-shots home:play-lock:*.
import test, { after, before, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createServer } from 'vite';
import { homeShelf, shelfHolding } from './homeShelf.js';
import { homePill } from './playLock.js';
import { waitCard } from './steamPlay.js';

const g = (path, title, extra = {}) => ({ path, title, system: 'snes', size: 1, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: true, ...extra });
const A = g('/a.sfc', 'Alpha', { last_played: 10 });
const B = g('/b.sfc', 'Beta', { favorite: true, last_played: 5 });
const N = g('/n.gba', 'Nova', { system: 'gba' });
const off = g('/x.psx', 'Hidden', { system: 'psx' });
const systems = [['snes', 'Super', true], ['gba', 'Advance', true], ['psx', 'PlayStation', false]].map(([id, name, enabled]) => ({ id, name, core: 'c', enabled, core_choices: [], bios: [], extensions: [], game_count: 1 }));
const ov = { systems, games: [A, B, N, off] };
const from = (tab, query = '', system = null) => ({ tab, query, system });

test('shelfHolding: the first shelf that lists the open game, narrowed as little as possible', () => {
  assert.deepEqual(shelfHolding(ov, from('games'), A.path), { ...from('games'), index: 0 }, 'WP-R5');
  assert.deepEqual(shelfHolding(ov, from('recent', 'be', 'snes'), B.path), { ...from('recent', 'be', 'snes'), index: 0 }, 'WP-R5');
  assert.deepEqual(shelfHolding(ov, from('favorites'), A.path), { ...from('games'), index: 0 }, 'WP-R1');
  assert.deepEqual(shelfHolding(ov, from('games', 'zzz'), B.path), { ...from('games'), index: 1 }, 'WP-R2');
  assert.deepEqual(shelfHolding(ov, from('games', 'be', 'snes'), A.path), { ...from('games', '', 'snes'), index: 0 }, 'WP-R2: the system stays');
  assert.deepEqual(shelfHolding(ov, from('favorites', 'AL'), A.path), { ...from('games', 'AL'), index: 0 }, 'WP-R3: the text as it was typed');
  assert.deepEqual(shelfHolding(ov, from('favorites', 'be', 'snes'), N.path), { ...from('games'), index: 2 }, 'WP-R4');
  assert.deepEqual(shelfHolding(ov, from('games', 'nova', 'snes'), N.path), { ...from('games'), index: 2 }, 'WP-R4: the search goes with the system');
});

test('shelfHolding: the index is the place on the shelf it names', () => {
  for (const at of [from('favorites'), from('recent', 'x'), from('games', '', 'gba')]) {
    const to = shelfHolding(ov, at, A.path);
    assert.equal(homeShelf(ov, to.tab, to.query, undefined, to.system)[to.index].path, A.path);
  }
});

test('shelfHolding: nothing for a game on no shelf (WP-R8)', () => {
  assert.equal(shelfHolding(ov, from('games'), null), null, 'the demo');
  assert.equal(shelfHolding(ov, from('games'), off.path), null, 'its system is turned off');
  assert.equal(shelfHolding(ov, from('games'), 'native:abc'), null);
  assert.equal(shelfHolding(null, from('games'), A.path), null);
});

const st = (o = {}) => ({ playing: null, playingPath: null, launching: null, preparing: null, preparingPath: null, ...o });
const free = { label: 'Resume', slot: 1, disabled: false, reason: null };

test('homePill: what the pill says in every case', () => {
  assert.equal(homePill(st(), A, free), null, 'nothing is open: the pill is as before');
  const open = st({ playing: 'Alpha', playingPath: A.path });
  assert.deepEqual(homePill(open, A), { kind: 'stop', words: ['', '', 'Stop game'], name: 'Stop Alpha' });
  assert.deepEqual(homePill(open, B), { kind: 'locked', words: ['', 'Alpha', ' is open'], name: null });
  const starts = st({ launching: { id: 1, path: A.path, title: 'Alpha' }, preparingPath: A.path });
  assert.deepEqual(homePill(starts, A), { kind: 'starting', words: ['', '', 'Starting…'], name: null });
  assert.deepEqual(homePill({ ...starts, preparing: 'Installing the fonts' }, A).words, ['', '', 'Setting up…']);
  assert.deepEqual(homePill(starts, B), { kind: 'locked', words: ['Starting ', 'Alpha', '…'], name: null });
});

test('the wait card after a reload does not guess where Steam is (W2b, WP-W2)', () => {
  assert.deepEqual(waitCard('W2b', 'Puzzle'), {
    title: 'Waiting for Steam…',
    text: 'If Steam’s window asks you to sign in, sign in there with your account name and password, or scan the QR code with the Steam mobile app. Puzzle starts when Steam is ready.',
    body: true, openSteam: true, label: 'Waiting for Steam',
  });
});

let vite, render, app, ui;
const load = (f) => vite.ssrLoadModule(`/src/${f}`);
const draw = async (f, props = {}) => render((await load(`components/${f}.svelte`)).default, { props }).body;
const text = (html) => html.replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+>/g, '').replace(/\s+/g, ' ').trim();
const pill = (html) => /<button[^>]*data-play[^>]*>[\s\S]*?<\/button>/.exec(html)[0];

before(async () => {
  vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  ({ render } = await vite.ssrLoadModule('svelte/server'));
  ({ app } = await load('lib/store.svelte.js'));
  ui = await load('lib/ui.svelte.js');
});
after(() => vite.close());
beforeEach(() => Object.assign(app, { overview: ov, loaded: true, view: 'home' }, st()));
const play = (game) => Object.assign(app, { playing: game.title, playingPath: game.path });

test('the pill on Home: never `disabled` while a game is open; only Stop is an action', async () => {
  play(A);
  let p = pill(await draw('home/Actions', { game: A, action: free, pill: homePill(app, A) }));
  assert.equal(text(p), 'Stop game');
  assert.match(p, /aria-label="Stop Alpha"/);
  assert.doesNotMatch(p, /disabled/);
  p = pill(await draw('home/Actions', { game: B, action: free, pill: homePill(app, B) }));
  assert.equal(text(p), 'Alpha is open');
  assert.match(p, /aria-disabled="true"/);
  assert.doesNotMatch(p, / disabled/);
  p = pill(await draw('home/Actions', { game: A, action: free, pill: null }));
  assert.equal(text(p), 'Resume');
  assert.doesNotMatch(p, /disabled/);
});

test('Home draws the open game with Stop and no word of playing it again', async () => {
  play(A);
  const html = await draw('Home');
  assert.equal(text(pill(html)), 'Stop game');
  assert.doesNotMatch(text(html), /Play Game|Resume/);
});

test('the banner on Home has a Stop only for a game without a tile (WP-B4, WP-D1 to WP-D3)', async () => {
  const stops = async () => ((await draw('PlayingBanner')).match(/<button/g) ?? []).length;
  play(A);
  assert.equal(await stops(), 0);
  app.view = 'library';
  assert.equal(await stops(), 1);
  app.view = 'home';
  play(off);
  assert.equal(await stops(), 1);
  Object.assign(app, { playing: 'Demo', playingPath: null });
  assert.equal(await stops(), 1);
});

test('a message on Home hides the banner only when the banner has no Stop (WP-D7, WP-D8)', async () => {
  const covered = async () => /class="banner[^"]*covered/.test(await draw('PlayingBanner'));
  ui.toasts.push({ id: 1, text: 'x', kind: 'info', ms: 1 });
  try {
    play(A);
    assert.equal(await covered(), true);
    Object.assign(app, { playing: 'Demo', playingPath: null });
    assert.equal(await covered(), false);
    assert.match(await draw('Toasts', { above: 56 }), /class="stack[^"]*onhome[^"]*over/);
    assert.doesNotMatch(await draw('Toasts', { above: null }), /over/);
  } finally {
    ui.toasts.length = 0;
  }
});

test('the question before Stop shows the warning glyph, a removal still the bin', async () => {
  const icon = async (opts) => {
    Object.assign(ui.dlg, { danger: true, glyph: null, title: 't', message: 'm', ...opts, open: true });
    const html = await draw('ConfirmDialog');
    ui.dlg.open = false;
    return /<div class="icon[\s\S]*?<\/svg>/.exec(html)[0];
  };
  assert.match(await icon({}), /M4\.5 7h15/);
  const warn = await icon({ glyph: 'warn' });
  assert.match(warn, /<circle/);
  assert.doesNotMatch(warn, /M4\.5 7h15/);
});

test('the wait card is there at once after a reload, and then follows the lines', async () => {
  const wait = { path: 'steam:620', title: 'Puzzle', since: 0, restored: true };
  assert.match(text(await draw('SteamWaitCard', { wait, delay: 0 })), /^Waiting for Steam….*Open Steam ?Stop waiting$/);
  assert.match(text(await draw('SteamWaitCard', { wait, delay: 0, line: 'Starting Steam' })), /^Starting Steam…/);
  assert.equal(text(await draw('SteamWaitCard', { wait: { ...wait, restored: undefined }, delay: 0 })), '', 'a press of this page waits for its first line, as before');
});

test('nothing unlocks on a timer from the press of Stop', () => {
  for (const f of ['Home', 'PlayingBanner']) {
    const src = readFileSync(new URL(`../components/${f}.svelte`, import.meta.url), 'utf8');
    const stop = src.slice(src.indexOf('api.stopGame()') - 300, src.indexOf('api.stopGame()') + 200);
    assert.ok(src.includes('api.stopGame()'), f);
    assert.doesNotMatch(stop, /setTimeout|app\.playing = |app\.launching = /, f);
  }
});
