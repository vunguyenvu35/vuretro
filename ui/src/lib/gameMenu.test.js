import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gameMenuItems } from './gameMenu.js';

const game = (extra = {}) => ({ path: '/roms/a.sfc', title: 'A Game', system: 'snes', favorite: false, blocked: null, imported: true, ...extra });
const calls = [];
const actions = new Proxy({}, { get: (_, name) => (...args) => calls.push([name, ...args]) });
const labels = (items) => items.map((i) => (i.separator ? '---' : i.label));
const find = (items, label) => items.find((i) => i.label === label);
const slot = (n, saved_at) => ({ slot: n, saved_at, has_thumb: true });

test('the Library menu is exactly today\'s: a libretro game', () => {
  const items = gameMenuItems(game(), actions);
  assert.deepEqual(labels(items), ['Play', 'Add to favorites', 'Rename…', '---', 'Show in folder', 'Apply patch…', 'Select…', '---', 'Remove from library…']);
  assert.equal(items[0].hint, '⏎');
  assert.equal(find(items, 'Add to favorites').hint, 'F');
  assert.equal(find(items, 'Remove from library…').hint, '⌫');
  assert.equal(find(items, 'Remove from library…').danger, true);
});

test('the Library menu: favorite, blocked and linked-folder variants', () => {
  const fav = gameMenuItems(game({ favorite: true }), actions);
  assert.ok(find(fav, 'Remove from favorites'));
  const blocked = gameMenuItems(game({ blocked: 'no core' }), actions);
  assert.equal(blocked[0].label, 'Play (unavailable)');
  assert.equal(blocked[0].disabled, true);
  assert.equal(find(gameMenuItems(game(), actions), 'Play').disabled, false, 'today: disabled is false, not missing');
  const linked = gameMenuItems(game({ imported: false }), actions);
  assert.equal(find(linked, 'Select…').disabled, true);
  assert.equal(find(linked, 'Remove from library…').disabled, true);
  assert.equal(find(linked, 'Remove from library…').hint, '');
});

test('the Library menu: a Windows game gets the Wine tools after Select…', () => {
  const items = gameMenuItems(game({ system: 'windows' }), actions);
  assert.deepEqual(labels(items), ['Play', 'Add to favorites', 'Rename…', '---', 'Show in folder', 'Apply patch…', 'Select…', '---', 'Program and Windows settings…', 'Wine tools', 'Open folder', '---', 'Remove from library…']);
  assert.deepEqual(labels(find(items, 'Wine tools').children), ['Registry editor', 'Configuration', 'Command prompt', 'Task manager']);
  assert.deepEqual(labels(find(items, 'Open folder').children), ['Game files', 'Game data', '---', 'C: drive']);
});

test('the Library menu: every entry calls the Library\'s own action with the game', () => {
  const g = game({ system: 'windows' });
  const items = gameMenuItems(g, actions);
  const run = (label, children) => {
    calls.length = 0;
    (children ? find(find(items, children).children, label) : find(items, label)).action();
    return calls[0];
  };
  assert.deepEqual(run('Play'), ['play', g]);
  assert.deepEqual(run('Add to favorites'), ['favorite', g]);
  assert.deepEqual(run('Rename…'), ['rename', g]);
  assert.deepEqual(run('Show in folder'), ['reveal', g]);
  assert.deepEqual(run('Apply patch…'), ['patch', g]);
  assert.deepEqual(run('Select…'), ['select', g]);
  assert.deepEqual(run('Remove from library…'), ['remove', g]);
  assert.deepEqual(run('Program and Windows settings…'), ['pcSettings', g]);
  assert.deepEqual(run('Registry editor', 'Wine tools'), ['pcTool', g, 'registry']);
  assert.deepEqual(run('Configuration', 'Wine tools'), ['pcTool', g, 'config']);
  assert.deepEqual(run('Command prompt', 'Wine tools'), ['pcTool', g, 'console']);
  assert.deepEqual(run('Task manager', 'Wine tools'), ['pcTool', g, 'tasks']);
  assert.deepEqual(run('Game files', 'Open folder'), ['pcFolder', g, 'game']);
  assert.deepEqual(run('Game data', 'Open folder'), ['pcFolder', g, 'data']);
  assert.deepEqual(run('C: drive', 'Open folder'), ['pcFolder', g, 'c-drive']);
});

test('R34 (guard against drift): every Library entry label is still written in Library.svelte', () => {
  const src = readFileSync(new URL('../components/Library.svelte', import.meta.url), 'utf8');
  const all = [
    ...gameMenuItems(game({ system: 'windows', favorite: false, blocked: 'x' }), actions),
    ...gameMenuItems(game({ favorite: true }), actions),
  ];
  const walk = (items) => items.flatMap((i) => (i.separator ? [] : [i.label, ...(i.children ? walk(i.children) : [])]));
  for (const label of new Set(walk(all))) assert.ok(src.includes(`'${label}'`) || src.includes(`"${label}"`) || src.includes(`label: '${label}`), `Library.svelte has no "${label}"`);
});

test('UI-09-R34: Home without save states (Windows, native, no-savestate cores) has no Play from the start and no slot rows', () => {
  const items = gameMenuItems(game(), actions, { home: true, slots: [], cover: false });
  assert.deepEqual(labels(items), ['Add to favorites', 'Rename…', '---', 'Show in folder', 'Apply patch…', '---', 'Remove from library…']);
});

test('UI-09-R34 and R77: Home offers Set a cover… by default, never Play, Select… or a hint', () => {
  const items = gameMenuItems(game(), actions, { home: true, slots: [] });
  assert.deepEqual(labels(items), ['Set a cover…', 'Add to favorites', 'Rename…', '---', 'Show in folder', 'Apply patch…', '---', 'Remove from library…']);
  assert.ok(!find(items, 'Play') && !find(items, 'Select…'));
  assert.ok(items.every((i) => i.separator || !i.hint), 'no keyboard hints on Home');
  calls.length = 0;
  find(items, 'Set a cover…').action();
  assert.deepEqual(calls[0][0], 'chooseCover');
});

test('UI-09-R77: the cover entry is left out when the caller says the Library has no such entry for the game', () => {
  const items = gameMenuItems(game(), actions, { home: true, slots: [], cover: false });
  assert.ok(!find(items, 'Set a cover…'));
});

test('UI-09-R34 (D6): a game with save states gets Play from the start and one Continue row per slot, with its age', () => {
  const g = game();
  const items = gameMenuItems(g, actions, { home: true, cover: true, slots: [slot(1, Math.floor(Date.now() / 1000) - 3 * 86400), slot(3, Math.floor(Date.now() / 1000) - 7200)] });
  assert.deepEqual(labels(items), ['Play from the start', 'Continue from slot 1', 'Continue from slot 3', '---', 'Set a cover…', 'Add to favorites', 'Rename…', '---', 'Show in folder', 'Apply patch…', '---', 'Remove from library…']);
  assert.equal(find(items, 'Continue from slot 1').hint, '3 d ago');
  assert.equal(find(items, 'Continue from slot 3').hint, '2 h ago');
  calls.length = 0;
  find(items, 'Play from the start').action();
  assert.deepEqual(calls[0], ['play', g]);
  calls.length = 0;
  find(items, 'Continue from slot 3').action();
  assert.deepEqual(calls[0], ['play', g, 3]);
});

test('UI-09-R34: on Home a blocked game cannot be started from any play entry', () => {
  const items = gameMenuItems(game({ blocked: 'no core' }), actions, { home: true, slots: [slot(1, 5)] });
  assert.equal(find(items, 'Play from the start').disabled, true);
  assert.equal(find(items, 'Continue from slot 1').disabled, true);
});

test('UI-09-R34: on Home a Windows game has the Wine tools before the last separator and no slot rows', () => {
  const items = gameMenuItems(game({ system: 'windows' }), actions, { home: true, slots: [], cover: true });
  assert.deepEqual(labels(items), ['Set a cover…', 'Add to favorites', 'Rename…', '---', 'Show in folder', 'Apply patch…', '---', 'Program and Windows settings…', 'Wine tools', 'Open folder', '---', 'Remove from library…']);
});

test('UI-09-R34: Remove stays disabled for a game read from a linked folder, on Home too', () => {
  const items = gameMenuItems(game({ imported: false }), actions, { home: true, slots: [] });
  assert.equal(find(items, 'Remove from library…').disabled, true);
});

test('gameMenuItems gives fresh objects each time (the Library appends drive rows to the open menu)', () => {
  const a = gameMenuItems(game({ system: 'windows' }), actions);
  const b = gameMenuItems(game({ system: 'windows' }), actions);
  find(a, 'Open folder').children.push({ label: 'D: drive' });
  assert.equal(find(b, 'Open folder').children.length, 4);
});

test('the Remove entry is styled as danger, with and without save slots', () => {
  assert.equal(find(gameMenuItems(game(), actions), 'Remove from library…').danger, true);
  assert.equal(find(gameMenuItems(game(), actions, { home: true, slots: [slot(1, 1)] }), 'Remove from library…').danger, true);
});
