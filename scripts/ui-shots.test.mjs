// Tests of the pure helpers of scripts/ui-shots.mjs (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseArgs, parseSize, pickBrowser, SETTINGS_TABS, listScenarios, expandScenarios, outputPath, contentType } from './ui-shots.lib.mjs';

test('parseSize reads WxH and rejects nonsense', () => {
  assert.deepEqual(parseSize('1280x800'), { w: 1280, h: 800 });
  assert.deepEqual(parseSize('720X600'), { w: 720, h: 600 });
  for (const bad of ['', 'x', '1280', '0x800', '1280x0', '-1x5', 'axb', '99999x800', undefined]) assert.equal(parseSize(bad), null, String(bad));
});

test('parseArgs: defaults', () => {
  const a = parseArgs([]);
  assert.equal(a.error, undefined);
  assert.deepEqual(a.size, { w: 1280, h: 800 });
  assert.deepEqual(a.scenarios, []);
  assert.equal(a.item, null);
  assert.equal(a.out, null);
  assert.equal(a.help, false);
});

test('parseArgs: options in both forms, scenarios positional or repeated', () => {
  const a = parseArgs(['--item', 'SET-13', '--size=720x600', '--out', 'x/y', 'settings:data', '--scenario', 'settings:help']);
  assert.equal(a.item, 'SET-13');
  assert.deepEqual(a.size, { w: 720, h: 600 });
  assert.equal(a.out, 'x/y');
  assert.deepEqual(a.scenarios, ['settings:data', 'settings:help']);
});

test('parseArgs: errors', () => {
  assert.match(parseArgs(['--size', 'big']).error, /size/);
  assert.match(parseArgs(['--item']).error, /item/);
  assert.match(parseArgs(['--item', '../etc']).error, /item/);
  assert.match(parseArgs(['--item', 'a/b']).error, /item/);
  assert.match(parseArgs(['--nope']).error, /--nope/);
  assert.equal(parseArgs(['--help']).help, true);
});

test('the six Settings tabs, in the order of the page', () => {
  assert.deepEqual(SETTINGS_TABS, ['display', 'gameplay', 'sound', 'data', 'shortcuts', 'help']);
});

test('listScenarios holds one scenario per tab and the system-scope case', () => {
  const l = listScenarios();
  for (const t of SETTINGS_TABS) assert.ok(l.includes(`settings:${t}`), t);
  assert.ok(l.includes('settings:data:system-scope'));
});

test('expandScenarios: none or "all" means every settings scenario; unknown names are an error', () => {
  assert.equal(expandScenarios([]).list.length, listScenarios().length);
  assert.equal(expandScenarios(['all']).list.length, listScenarios().length);
  const one = expandScenarios(['settings:sound']).list;
  assert.deepEqual(one.map((s) => [s.kind, s.tab, s.name]), [['settings', 'sound', 'settings:sound']]);
  assert.match(expandScenarios(['settings:nope']).error, /settings:nope/);
  assert.match(expandScenarios(['bogus']).error, /bogus/);
});

test('expandScenarios: mockup:<file> gives one scenario per tab, #state picks one', () => {
  const all = expandScenarios(['mockup:docs/work/design/SET-13/mockup.html']).list;
  assert.deepEqual(all.map((s) => s.tab), SETTINGS_TABS);
  assert.ok(all.every((s) => s.kind === 'mockup' && s.file === 'docs/work/design/SET-13/mockup.html'));
  const one = expandScenarios(['mockup:m.html#help']).list;
  assert.equal(one.length, 1);
  assert.equal(one[0].tab, 'help');
  assert.match(expandScenarios(['mockup:m.html#nope']).error, /nope/);
  assert.match(expandScenarios(['mockup:']).error, /mockup/);
});

test('outputPath: default folders per kind, --out wins, file name is the state', () => {
  const [s] = expandScenarios(['settings:data:system-scope']).list;
  const [m] = expandScenarios(['mockup:m.html#data']).list;
  assert.equal(outputPath(s, { item: 'SET-13', out: null }), 'docs/work/design/SET-13/real/data-system-scope.png');
  assert.equal(outputPath(m, { item: 'SET-13', out: null }), 'docs/work/design/SET-13/mockup/data.png');
  assert.equal(outputPath(s, { item: 'SET-13', out: 'tmp/o' }), 'tmp/o/data-system-scope.png');
  assert.equal(outputPath(s, { item: null, out: null }), 'docs/work/design/_unsorted/real/data-system-scope.png');
});

test('STO-18 scenarios: the leftover list, the two confirmation boxes, and mockup states of the same names', () => {
  const l = listScenarios();
  for (const n of ['settings:data:leftover', 'settings:data:confirm-clean', 'library:confirm-remove']) assert.ok(l.includes(n), n);
  const list = expandScenarios(['settings:data:leftover', 'settings:data:confirm-clean', 'library:confirm-remove']).list;
  assert.deepEqual(list.map((s) => [s.kind, s.id]), [
    ['settings', 'data-leftover'],
    ['settings', 'data-confirm-clean'],
    ['library', 'library-confirm-remove'],
  ]);
  // a mockup of the same states; the default of a mockup file stays the six tabs
  for (const st of ['data-leftover', 'data-confirm-clean', 'library-confirm-remove']) {
    const [m] = expandScenarios([`mockup:m.html#${st}`]).list;
    assert.deepEqual([m.kind, m.id], ['mockup', st]);
  }
  assert.equal(expandScenarios(['mockup:m.html']).list.length, SETTINGS_TABS.length);
  assert.equal(outputPath(list[2], { item: 'STO-18', out: null }), 'docs/work/design/STO-18/real/library-confirm-remove.png');
});

test('pickBrowser: CHROME env first, then Chrome, then Brave, else null', () => {
  const CH = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
  const BR = '/Applications/Brave Browser.app/Contents/MacOS/Brave Browser';
  const has = (...ps) => (p) => ps.includes(p);
  assert.equal(pickBrowser({ env: { CHROME: '/x/chrome' }, exists: has('/x/chrome', CH) }), '/x/chrome');
  assert.equal(pickBrowser({ env: {}, exists: has(CH, BR) }), CH);
  assert.equal(pickBrowser({ env: {}, exists: has(BR) }), BR);
  assert.equal(pickBrowser({ env: {}, exists: has() }), null);
  // a CHROME that does not exist is not silently replaced: the caller says so
  assert.equal(pickBrowser({ env: { CHROME: '/nope' }, exists: has(CH) }), null);
});

test('contentType knows what a built UI holds', () => {
  assert.match(contentType('a.html'), /text\/html/);
  assert.match(contentType('a.js'), /javascript/);
  assert.match(contentType('a.css'), /text\/css/);
  assert.match(contentType('a.woff2'), /font\/woff2/);
  assert.equal(contentType('a.unknown'), 'application/octet-stream');
});
