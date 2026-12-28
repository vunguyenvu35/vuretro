// PLAY-LOCK-01, runs 3 and 4: what the controls show while a game is open or starting, drawn on the server side of Vite with
// the real store. Boxes, colours and presses in a real page are measured by the ui-shots scenarios *:play-lock:*.
import test, { after, before, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';
import { gameMenuItems } from './gameMenu.js';
import * as lock from './playLock.js';

const g = (path, title, extra = {}) => ({ path, title, system: 'snes', size: 1, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: true, ...extra });
const A = g('/a.sfc', 'Alpha', { last_played: 10 });
const B = g('/b.sfc', 'Beta');
const W = g('/w.iso', 'Gamma', { system: 'windows' });
const S = g('steam:620', 'Puzzle', { system: 'windows', source: 'steam', steam: { app_id: 620, playable: true } });
const systems = [['snes', 'Super'], ['windows', 'PC (Windows)']].map(([id, name]) => ({ id, name, core: 'c', enabled: true, core_choices: [], bios: [], extensions: [], game_count: 2 }));

let vite, render, app, ui;
const load = (f) => vite.ssrLoadModule(`/src/${f}`);
const draw = async (f, props = {}) => render((await load(`components/${f}.svelte`)).default, { props }).body;
const text = (html) => html.replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+>/g, ' ').replace(/&amp;/g, '&').replace(/\s+/g, ' ').trim();
/** The buttons of the page: their tag and their words. */
const buttons = (html) => [...html.matchAll(/<button([^>]*)>([\s\S]*?)<\/button>/g)].map(([, tag, body]) => ({ tag, text: text(body) }));

before(async () => {
  vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  ({ render } = await vite.ssrLoadModule('svelte/server'));
  ({ app } = await load('lib/store.svelte.js'));
  ui = await load('lib/ui.svelte.js');
});
after(() => vite.close());
beforeEach(() => {
  Object.assign(app, { overview: { systems, games: [A, B, W, S], demo_available: true, runner_found: true, rom_dir: null }, loaded: true, selected: null, layout: 'grid', view: 'library', native: [{ id: 'one', name: 'One', exe: '/x' }] });
  Object.assign(app, { playing: null, playingPath: null, playingNote: '', launching: null, preparing: null, preparingPath: null, quickExit: null });
});
const open = (game) => Object.assign(app, { playing: game.title, playingPath: game.path, playingNote: game.system === 'windows' ? 'wine' : '' });
const DEMO = { title: 'Demo', path: null };

test('playLook: the words and the shape of each case', () => {
  const { playLook, lockNote } = lock;
  const st = (o) => ({ playing: null, playingPath: null, launching: null, preparing: null, preparingPath: null, ...o });
  assert.equal(playLook(st(), '/a'), null);
  const isOpen = st({ playing: 'Alpha', playingPath: '/a' });
  assert.deepEqual(playLook(isOpen, '/a'), { self: true, kind: 'open', label: 'Playing', icon: 'dot' });
  assert.deepEqual(playLook(isOpen, '/b'), { self: false, kind: 'open', label: 'Alpha is open', icon: 'lock' });
  const starts = (o = {}) => st({ launching: { id: 1, path: '/a', title: 'Alpha' }, preparingPath: '/a', ...o });
  assert.deepEqual(playLook(starts(), '/a'), { self: true, kind: 'starting', label: 'Starting…', icon: null });
  assert.equal(playLook(starts({ preparing: 'Installing the fonts' }), '/a').label, 'Setting up…');
  for (const line of ['Starting', 'Starting Steam', 'Waiting for Steam sign-in']) assert.equal(playLook(starts({ preparing: line }), '/a').label, 'Starting…');
  assert.deepEqual(playLook(starts(), '/b'), { self: false, kind: 'starting', label: 'Starting Alpha…', icon: 'lock' });
  assert.equal(playLook(st({ preparing: 'Installing the fonts', preparingPath: '/b' }), '/a'), null, 'a retry or an installer locks nothing (P-03)');
  assert.equal(lockNote(isOpen, '/b'), 'Alpha is open');
  assert.equal(lockNote(isOpen, '/a'), 'This game is open');
  assert.equal(lockNote(starts(), '/b'), 'Starting Alpha…');
  assert.equal(lockNote(st(), '/a'), null);
});

const menu = (game, why, opts = {}) => gameMenuItems(game, new Proxy({}, { get: () => () => {} }), { lock: why, ...opts });
const rows = (items) => items.filter((i) => !i.separator).map((i) => [i.label, !!i.disabled]);

test('the game menu: a note under the title, the Play rows off, everything else as before, no Stop', () => {
  const slots = [{ slot: 2, saved_at: 1 }];
  for (const [game, opts, plays] of [[B, {}, ['Play']], [W, {}, ['Play']], [S, {}, ['Play']], [B, { home: true, slots }, ['Play from the start', 'Continue from slot 2']]]) {
    let why = 'Alpha is open';
    const items = menu(game, () => why, opts);
    const free = menu(game, undefined, opts);
    assert.equal(items[0].note, 'Alpha is open');
    assert.deepEqual(rows(items.slice(1)), rows(free).map(([l, off]) => [l, plays.includes(l) || off]));
    assert.ok(!items.some((i) => /^Stop/.test(i.label ?? '')));
    why = null; // the game ends while the menu is open
    assert.equal(items[0].note, null);
    assert.deepEqual(rows(items.slice(1)), rows(free));
  }
  assert.deepEqual(rows(menu(B, () => null)), rows(menu(B)), 'nothing is open: the menu as it was');
});

test('the note is drawn as text under the title, not as a row of the menu', async () => {
  Object.assign(ui.ctx, { open: true, title: 'Beta', items: menu(B, () => 'Alpha is open') });
  try {
    const html = await draw('ContextMenu');
    assert.match(html.replace(/<!--[\s\S]*?-->/g, ''), /<div class="mtitle[^"]*">Beta<\/div>\s*<div class="mnote[^"]*" role="presentation">Alpha is open<\/div>/);
    assert.ok(!buttons(html).some((b) => b.text.includes('is open')));
  } finally {
    ui.ctx.open = false;
  }
});

test('the Library: the buttons, the badge and the row Play of each game', async () => {
  app.selected = B.path;
  const free = await draw('Library');
  assert.ok(buttons(free).some((b) => b.text === '▶ Play') && buttons(free).some((b) => b.text === '▶ Resume'));
  assert.doesNotMatch(free, /is open|class="playing/);

  open(A);
  for (const layout of ['grid', 'list']) {
    app.layout = layout;
    const html = await draw('Library');
    const all = buttons(html);
    const other = all.find((b) => b.text === 'Alpha is open');
    assert.ok(other, 'the details button says why');
    assert.match(other.tag, /aria-disabled="true"/);
    assert.match(other.tag, /title="Alpha is open"/);
    assert.doesNotMatch(other.tag, /\sdisabled/, 'it can still be reached');
    const own = all.find((b) => b.text === 'Playing');
    assert.ok(own, 'the Continue card is of the open game');
    assert.match(own.tag, /aria-disabled="true"/);
    assert.ok(!all.some((b) => /▶/.test(b.text)), 'no button reads Play or Resume');
    assert.equal((html.match(/class="playing/g) ?? []).length, 1, 'one badge');
    if (layout === 'list') assert.equal((html.match(/class="rplay[^"]*\boff\b/g) ?? []).length, 4, 'no row has its Play button');
  }
  app.layout = 'grid';
  app.overview.games = [A, { ...B, blocked: 'BIOS missing' }];
  assert.ok(buttons(await draw('Library')).some((b) => b.text === '🔒 BIOS missing'), 'a game that cannot run keeps its own reason');
});

test('native games and the demo say why they cannot be started', async () => {
  for (const [f, was] of [['NativeGames', 'Play'], ['Welcome', 'Try the demo'], ['home/HomeEmpty', 'Try the demo']]) {
    app.playing = null;
    assert.ok(buttons(await draw(f)).some((b) => b.text === was), f);
    open(A);
    const b = buttons(await draw(f)).find((x) => x.text === 'Alpha is open');
    assert.ok(b, f);
    assert.match(b.tag, /aria-disabled="true"/);
  }
  open(DEMO);
  assert.ok(buttons(await draw('Welcome')).some((b) => b.text === 'Playing'));
});

test('the banner: the stop keys only, for every kind of game', async () => {
  for (const game of [A, W, S, DEMO]) {
    open(game);
    const html = await draw('PlayingBanner');
    assert.match(text(html), new RegExp(`^Playing ${game.title} (⌘⌥Q|Ctrl\\+Alt\\+Q) stops it from anywhere Stop$`));
    assert.doesNotMatch(html, /dock|wine/i);
  }
});
