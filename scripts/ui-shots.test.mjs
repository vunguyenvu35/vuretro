// Tests of the pure helpers of scripts/ui-shots.mjs (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseArgs, parseSize, pickBrowser, SETTINGS_TABS, listScenarios, expandScenarios, outputPath, contentType, boxesOverlap, foldProblems } from './ui-shots.lib.mjs';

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

test('DES-17: sidebar scenarios cover expanded and rail, with and without the pointer on the fold button', () => {
  const l = listScenarios();
  for (const s of ['sidebar:expanded', 'sidebar:expanded-hover', 'sidebar:rail', 'sidebar:rail-hover']) assert.ok(l.includes(s), s);
  const [r] = expandScenarios(['sidebar:rail-hover']).list;
  assert.deepEqual([r.kind, r.folded, r.hover, r.id], ['sidebar', true, true, 'sidebar-rail-hover']);
  const [e] = expandScenarios(['sidebar:expanded']).list;
  assert.deepEqual([e.kind, e.folded, e.hover], ['sidebar', false, false]);
  assert.equal(outputPath(e, { item: 'DES-17', out: null }), 'docs/work/design/DES-17/real/sidebar-expanded.png');
  assert.match(expandScenarios(['sidebar:nope']).error, /sidebar:nope/);
});

test('DEF-013: narrow (180 px) sidebar scenarios and the overlap helper', () => {
  const [n] = expandScenarios(['sidebar:expanded-narrow-hover']).list;
  assert.deepEqual([n.kind, n.folded, n.hover, n.width, n.id], ['sidebar', false, true, 180, 'sidebar-expanded-narrow-hover']);
  assert.equal(expandScenarios(['sidebar:expanded-hover']).list[0].width, null);
  assert.ok(listScenarios().includes('sidebar:expanded-narrow'));
  const box = (x, y, w, h) => ({ left: x, top: y, right: x + w, bottom: y + h });
  assert.equal(boxesOverlap(box(147, 8, 28, 28), box(62, 20, 75, 22)), false); // clear (the fixed 180 px layout)
  assert.equal(boxesOverlap(box(141, 9, 28, 28), box(70, 20, 75, 22)), true); // the DEF-013 geometry: covers the end of the name
  assert.equal(boxesOverlap(box(0, 0, 10, 10), box(10, 0, 10, 10)), false); // touching is not covering
});

test('DES-17 r4: foldProblems for the edge tab (visible, big enough, at mid-height, over no text of the sidebar or the page)', () => {
  const box = (l, t, r, b) => ({ left: l, top: t, right: r, bottom: b });
  // sidebar 224 x 800: the tab straddles the edge at x 224, centred at y 400, 24 x 40
  const ok = {
    fold: box(214, 380, 238, 420), opacity: 1, display: 'grid', side: box(0, 0, 224, 800), strip: 56,
    texts: [{ what: 'Recent', box: box(49, 150, 92, 166) }, { what: 'All games', box: box(244, 215, 312, 230) }],
  };
  assert.deepEqual(foldProblems(ok), []);
  assert.deepEqual(foldProblems({ ...ok, opacity: 0 }), ['the fold button is not visible (opacity 0)']);
  assert.deepEqual(foldProblems({ ...ok, display: 'none' }), ['the fold button is not shown (display none)']);
  assert.deepEqual(foldProblems({ ...ok, texts: [...ok.texts, { what: 'Programs', box: box(190, 395, 212, 410) }] }), ['the fold button covers the text "Programs"']);
  assert.deepEqual(foldProblems({ ...ok, texts: [{ what: 'Sample', box: box(236, 385, 300, 400) }] }), ['the fold button covers the text "Sample"']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(214, 40, 238, 80) }), ['the fold button is too near the top corner of the page', 'the fold button is not at the middle of the sidebar']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(214, 590, 238, 630) }), ['the fold button is not at the middle of the sidebar']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(214, 382, 234, 418) }), ['the fold button hit area is under 24 px']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(100, 380, 124, 420) }), ['the fold button is not on the sidebar edge']);
});

test('DES-17 r4: every sidebar scenario, the rail too, is measured', () => {
  for (const s of ['sidebar:expanded', 'sidebar:expanded-narrow', 'sidebar:rail', 'sidebar:rail-hover']) assert.equal(expandScenarios([s]).list[0].checkFold, true, s);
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
