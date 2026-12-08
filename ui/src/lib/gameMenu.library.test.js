// UI-09 W3 step 1: the Library's right-click menu, before and after it is built by gameMenu.js.
// The snapshots below are DATA taken from the inline `gameMenu(e, g)` / `wineTools(g)` of Library.svelte as
// they were on main before the swap (d280c2f): labels, hints, disabled, danger, separators, children, order.
// They are the frozen definition of "the Library menu is unchanged"; they must never be edited to fit new code.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gameMenuItems } from './gameMenu.js';

const game = (extra = {}) => ({ path: '/roms/a.sfc', title: 'A Game', system: 'snes', favorite: false, blocked: null, imported: true, ...extra });

// The shape of the actions object Library.svelte passes in. Any other name throws, so a new
// callback cannot slip in without this test (and the Library) being updated.
const NAMES = ['play', 'favorite', 'rename', 'reveal', 'patch', 'select', 'remove', 'pcSettings', 'pcTool', 'pcFolder'];
function actionsLike(log) {
  return Object.fromEntries(NAMES.map((n) => [n, (...args) => log.push([n, ...args])]));
}

/** Items as plain data: functions dropped, children kept, key order irrelevant. */
function data(items) {
  return items.map((i) => {
    const { action, children, ...rest } = i;
    return children ? { ...rest, children: data(children) } : rest;
  });
}

const SEP = { separator: true };
const WINE = [
  SEP,
  { label: 'Program and Windows settings…' },
  { label: 'Wine tools', children: [{ label: 'Registry editor' }, { label: 'Configuration' }, { label: 'Command prompt' }, { label: 'Task manager' }] },
  { label: 'Open folder', children: [{ label: 'Game files' }, { label: 'Game data' }, SEP, { label: 'C: drive' }] },
];
const FROZEN = {
  normal: [
    { label: 'Play', hint: '⏎', disabled: false },
    { label: 'Add to favorites', hint: 'F' },
    { label: 'Rename…' },
    SEP,
    { label: 'Show in folder' },
    { label: 'Apply patch…' },
    { label: 'Select…', disabled: false },
    SEP,
    { label: 'Remove from library…', danger: true, disabled: false, hint: '⌫' },
  ],
  blockedLinkedFavorite: [
    { label: 'Play (unavailable)', hint: '⏎', disabled: true },
    { label: 'Remove from favorites', hint: 'F' },
    { label: 'Rename…' },
    SEP,
    { label: 'Show in folder' },
    { label: 'Apply patch…' },
    { label: 'Select…', disabled: true },
    SEP,
    { label: 'Remove from library…', danger: true, disabled: true, hint: '' },
  ],
  windows: [
    { label: 'Play', hint: '⏎', disabled: false },
    { label: 'Add to favorites', hint: 'F' },
    { label: 'Rename…' },
    SEP,
    { label: 'Show in folder' },
    { label: 'Apply patch…' },
    { label: 'Select…', disabled: false },
    ...WINE,
    SEP,
    { label: 'Remove from library…', danger: true, disabled: false, hint: '⌫' },
  ],
  windowsBlockedLinked: [
    { label: 'Play (unavailable)', hint: '⏎', disabled: true },
    { label: 'Add to favorites', hint: 'F' },
    { label: 'Rename…' },
    SEP,
    { label: 'Show in folder' },
    { label: 'Apply patch…' },
    { label: 'Select…', disabled: true },
    ...WINE,
    SEP,
    { label: 'Remove from library…', danger: true, disabled: true, hint: '' },
  ],
};

const CASES = {
  normal: game(),
  blockedLinkedFavorite: game({ blocked: 'no core', imported: false, favorite: true }),
  windows: game({ system: 'windows' }),
  windowsBlockedLinked: game({ system: 'windows', blocked: 'Wine missing', imported: false }),
};

for (const [name, g] of Object.entries(CASES)) {
  test(`the Library menu equals the frozen snapshot of today's entries: ${name}`, () => {
    assert.deepEqual(data(gameMenuItems(g, actionsLike([]))), FROZEN[name]);
  });
}

test('every Library entry runs the callback of the Library actions shape with the game (and its arguments)', () => {
  const log = [];
  const g = game({ system: 'windows' });
  const run = (items) => items.forEach((i) => (i.children ? run(i.children) : i.action?.()));
  run(gameMenuItems(g, actionsLike(log)));
  assert.deepEqual(log.map((c) => c[0]).sort(), ['favorite', 'patch', 'pcFolder', 'pcFolder', 'pcFolder', 'pcSettings', 'pcTool', 'pcTool', 'pcTool', 'pcTool', 'play', 'remove', 'rename', 'reveal', 'select'].sort());
  for (const c of log) assert.equal(c[1], g);
});

test('R34 (replaces the label drift guard): Library.svelte no longer writes any game-menu label itself', () => {
  const src = readFileSync(new URL('../components/Library.svelte', import.meta.url), 'utf8');
  assert.ok(src.includes("from '../lib/gameMenu.js'") || src.includes('from "../lib/gameMenu.js"'), 'Library.svelte imports gameMenu.js');
  assert.ok(!/function\s+wineTools\b/.test(src), 'the inline wineTools is gone');
  assert.ok(!/function\s+gameMenu\s*\(/.test(src) || /gameMenuItems\(/.test(src), 'the inline gameMenu builds its list with gameMenuItems');
  const walk = (items) => items.flatMap((i) => (i.separator ? [] : [i.label, ...(i.children ? walk(i.children) : [])]));
  const labels = new Set([...walk(FROZEN.windows), ...walk(FROZEN.blockedLinkedFavorite), 'Play', 'Remove from favorites']);
  for (const label of labels) {
    assert.ok(!src.includes(`label: '${label}'`) && !src.includes(`label: "${label}"`), `Library.svelte still writes the label "${label}"`);
  }
});
