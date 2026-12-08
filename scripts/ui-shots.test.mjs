// Tests of the pure helpers of scripts/ui-shots.mjs (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseArgs, parseSize, pickBrowser, SETTINGS_TABS, listScenarios, expandScenarios, outputPath, contentType, boxesOverlap, foldProblems, railAlignProblems, scrollbarProblems, expectedRailTip, parseRgb, contrastRatio, railCountProblems, expandedCountProblems, tipProblems, tipContrastProblems, tipShiftProblems, tipTimingProblems, railHoverItemProblems, railFillProblems, expandedNudgeProblems, railStuckProblems, railCueProblems, hoverInkProblems, activeHoverProblems, activeSystemHoverProblems, focusRingProblems, distinctStatesProblems, untouchedHoverProblems, countHoverProblems, RAIL_FILL_REF, menuPlacementProblems, homeShellProblems } from './ui-shots.lib.mjs';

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

test('DES-17 r3: foldProblems says what is wrong with the fold button (always visible, never over the brand)', () => {
  const box = (l, t, r, b) => ({ left: l, top: t, right: r, bottom: b });
  const ok = { fold: box(186, 8, 214, 36), name: box(70, 14, 145, 38), tag: box(70, 41, 190, 50), opacity: 1, display: 'grid' };
  assert.deepEqual(foldProblems(ok), []);
  assert.deepEqual(foldProblems({ ...ok, opacity: 0 }), ['the fold button is not visible (opacity 0)']);
  assert.deepEqual(foldProblems({ ...ok, display: 'none' }), ['the fold button is not shown (display none)']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(141, 9, 169, 37) }), ['the fold button covers the brand name']);
  assert.deepEqual(foldProblems({ ...ok, tag: box(150, 30, 200, 50) }), ['the fold button covers the brand tagline']);
});

test('DES-17 r6: foldProblems measures the gap between the button box and the sidebar border (flush, never touching)', () => {
  const box = (l, t, r, b) => ({ left: l, top: t, right: r, bottom: b });
  // sidebar 224 wide with a 1 px border: the inner edge is x 223; the 28 px button ends 4 px before it
  const ok = { fold: box(191, 8, 219, 36), name: box(70, 14, 145, 38), tag: box(70, 41, 190, 50), opacity: 1, display: 'grid', inner: 223 };
  assert.deepEqual(foldProblems(ok), []);
  assert.deepEqual(foldProblems({ ...ok, fold: box(194, 8, 222, 36) }), ['the fold button is 1 px from the sidebar border (wanted 3 to 8)']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(200, 8, 228, 36) }), ['the fold button overlaps the sidebar border by 5 px']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(180, 8, 208, 36) }), ['the fold button is 15 px from the sidebar border (wanted 3 to 8)']);
  assert.deepEqual(foldProblems({ ...ok, fold: box(191, 8, 219, 36), inner: 205 }), ['the fold button overlaps the sidebar border by 14 px']); // a scrollbar or a narrower inner edge
});

test('DES-17 r6: railAlignProblems wants the fold button (hover box and glyph) in the same column as the rail icons', () => {
  const box = (l, t, r, b) => ({ left: l, top: t, right: r, bottom: b });
  // rail 64 wide: the column centre is x 32
  const ok = { fold: box(6, 70, 58, 102), glyph: box(22, 76, 42, 96), icons: [{ what: 'logo', box: box(12, 8, 52, 48) }, { what: 'All', box: box(22, 120, 42, 140) }, { what: 'Settings', box: box(22, 700, 42, 720) }] };
  assert.deepEqual(railAlignProblems(ok), []);
  assert.deepEqual(railAlignProblems({ ...ok, icons: [ok.icons[0], { what: 'All', box: box(18, 120, 38, 140) }] }), ['the rail icon "All" is at x 28, the first rail icon is at x 32']);
  assert.deepEqual(railAlignProblems({ ...ok, glyph: box(26, 76, 46, 96) }), ['the fold button glyph is at x 36, the rail icons are at x 32']);
  assert.deepEqual(railAlignProblems({ ...ok, active: box(6, 112, 58, 148) }), []);
  assert.deepEqual(railAlignProblems({ ...ok, active: box(6, 112, 49, 148) }), ['the active item box is at x 6-49, not symmetric around x 32']);
  assert.deepEqual(railAlignProblems({ ...ok, fold: box(10, 70, 62, 102) }), ['the fold button box is at x 36, the rail icons are at x 32']);
});

test('DES-17 r7: rail scenarios with a short window and with a forced 15 px scrollbar', () => {
  const [a, b] = expandScenarios(['sidebar:rail-short', 'sidebar:rail-short-bar15']).list;
  assert.deepEqual([a.folded, a.height, a.bar, a.checkFold, a.id], [true, 400, null, true, 'sidebar-rail-short']);
  assert.deepEqual([b.folded, b.height, b.bar, b.id], [true, 400, 15, 'sidebar-rail-short-bar15']);
  assert.equal(expandScenarios(['sidebar:rail']).list[0].height, null);
  assert.deepEqual([expandScenarios(['sidebar:expanded-short']).list[0].folded, expandScenarios(['sidebar:expanded-short']).list[0].height], [false, 400]);
});

test('DES-17 r7: scrollbarProblems wants an overlay scrollbar (no width, hidden at rest, shown while scrolling, layout neutral)', () => {
  const boxes = [{ what: 'list icon', left: 22, right: 42 }, { what: 'count', left: 180, right: 196 }];
  const ok = { rest: { thumb: 0, barWidth: 0, boxes }, scrolling: { thumb: 1, barWidth: 0, boxes }, idle: { thumb: 0, barWidth: 0, boxes } };
  assert.deepEqual(scrollbarProblems(ok), []);
  assert.deepEqual(scrollbarProblems({ ...ok, rest: { ...ok.rest, thumb: 1 } }), ['the scrollbar thumb is visible at rest (opacity 1)']);
  assert.deepEqual(scrollbarProblems({ ...ok, scrolling: { ...ok.scrolling, thumb: 0 } }), ['the scrollbar thumb does not show while scrolling']);
  assert.deepEqual(scrollbarProblems({ ...ok, idle: { ...ok.idle, thumb: 0.4 } }), ['the scrollbar thumb did not fade out when idle (opacity 0.4)']);
  assert.deepEqual(scrollbarProblems({ ...ok, rest: { ...ok.rest, barWidth: 8 } }), ['the list reserves 8 px for a scrollbar (rest)']);
  assert.deepEqual(scrollbarProblems({ ...ok, scrolling: { thumb: 1, barWidth: 0, boxes: [{ what: 'list icon', left: 18, right: 38 }, boxes[1]] } }), ['"list icon" moved from x 22-42 to x 18-38 (scrolling)']);
});

test('DES-17 r3/r6: every sidebar scenario, the rail too, is measured', () => {
  for (const s of ['sidebar:expanded', 'sidebar:expanded-narrow', 'sidebar:expanded-hover', 'sidebar:rail', 'sidebar:rail-hover']) assert.equal(expandScenarios([s]).list[0].checkFold, true, s);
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

// ---- UI-03 + UI-05 (docs/work/design/UI-03/screen-spec.md, criteria C1-C4 and T1-T13) ----

test('UI-05: the tooltip scenarios (hover, focus, short window) exist and are measured', () => {
  const l = listScenarios();
  for (const n of ['sidebar:rail-tip-hover', 'sidebar:rail-tip-focus', 'sidebar:rail-short-tip']) assert.ok(l.includes(n), n);
  const [h, f, s] = expandScenarios(['sidebar:rail-tip-hover', 'sidebar:rail-tip-focus', 'sidebar:rail-short-tip']).list;
  assert.deepEqual([h.folded, h.tip, h.hover, h.height, h.id], [true, 'hover', false, null, 'sidebar-rail-tip-hover']);
  assert.deepEqual([f.folded, f.tip, f.hover, f.height, f.id], [true, 'focus', false, null, 'sidebar-rail-tip-focus']);
  assert.deepEqual([s.folded, s.tip, s.hover, s.height, s.id], [true, 'hover', false, 400, 'sidebar-rail-short-tip']);
  assert.equal(expandScenarios(['sidebar:rail-hover']).list[0].tip, null); // the fold-button hover keeps its meaning
  assert.equal(expandScenarios(['sidebar:rail']).list[0].tip, null);
});

test('UI-05 T1: the expected tooltip text follows the screen spec table', () => {
  assert.equal(expectedRailTip({ name: 'Nintendo 64', count: 32 }), 'Nintendo 64 · 32 games');
  assert.equal(expectedRailTip({ name: 'Recent', count: 1 }), 'Recent · 1 game');
  assert.equal(expectedRailTip({ name: 'Programs', count: 0 }), 'Programs · 0 games');
  assert.equal(expectedRailTip({ name: 'Sega Saturn', count: 12, off: true }), 'Sega Saturn · 12 games · no core');
  assert.equal(expectedRailTip({ name: 'Settings, data and backup' }), 'Settings, data and backup');
});

test('UI-05 T7: contrast of the tooltip colours is computed from the real pixels (14.85:1 and 5.81:1 expected)', () => {
  assert.deepEqual(parseRgb('rgb(232, 234, 240)'), [232, 234, 240]);
  assert.deepEqual(parseRgb('rgba(19, 23, 36, 1)'), [19, 23, 36]);
  assert.equal(parseRgb('transparent'), null);
  assert.ok(Math.abs(contrastRatio([232, 234, 240], [19, 23, 36]) - 14.85) < 0.05);
  assert.ok(Math.abs(contrastRatio([139, 147, 167], [19, 23, 36]) - 5.81) < 0.05);
  const ok = { name: { fg: 'rgb(232, 234, 240)', bg: 'rgb(19, 23, 36)' }, count: { fg: 'rgb(139, 147, 167)', bg: 'rgb(19, 23, 36)' } };
  assert.deepEqual(tipContrastProblems(ok), []);
  assert.match(tipContrastProblems({ ...ok, count: { fg: 'rgb(90, 95, 110)', bg: 'rgb(19, 23, 36)' } })[0], /count/);
  assert.match(tipContrastProblems({ ...ok, name: { fg: 'rgb(0, 0, 0)', bg: 'rgba(0, 0, 0, 0)' } })[0], /name/);
});

const box = (left, top, right, bottom) => ({ left, top, right, bottom });
const tipOk = () => ({
  expected: 'Nintendo 64 · 0 games · no core', text: 'Nintendo 64 · 0 games · no core', label: 'Nintendo 64 · 0 games · no core', hasTitle: false,
  box: box(72, 300, 262, 330), item: box(6, 295, 58, 335), railRight: 64, vw: 1280, vh: 800, pointerEvents: 'none', hit: true, clippers: [], fontSize: 12.5,
});

test('UI-05 T1/T3/T4/T6/T7/T11: tipProblems says what is wrong with one shown tooltip', () => {
  assert.deepEqual(tipProblems(tipOk()), []);
  assert.match(tipProblems({ ...tipOk(), text: 'Nintendo 64 (0)' })[0], /text/);
  assert.match(tipProblems({ ...tipOk(), label: 'Nintendo 64' })[0], /aria-label/);
  assert.match(tipProblems({ ...tipOk(), hasTitle: true })[0], /title/);
  assert.match(tipProblems({ ...tipOk(), box: box(80, 300, 270, 330) })[0], /8 px/); // 16 px from the rail
  assert.match(tipProblems({ ...tipOk(), box: box(72, 310, 262, 340) })[0], /centre/); // 10 px below the item centre
  assert.match(tipProblems({ ...tipOk(), hit: false })[0], /clipped|covered/);
  assert.match(tipProblems({ ...tipOk(), clippers: ['nav (overflow-y: auto)'] })[0], /overflow/);
  assert.match(tipProblems({ ...tipOk(), pointerEvents: 'auto' })[0], /pointer-events/);
  assert.match(tipProblems({ ...tipOk(), fontSize: 14 })[0], /font/);
});

test('UI-05 T3: a tooltip may leave the item centre only when it is clamped 8 px inside the window; never outside it', () => {
  // first row at the very top: clamped to top 8
  const top = { ...tipOk(), item: box(6, 0, 58, 20), box: box(72, 8, 262, 38) };
  assert.deepEqual(tipProblems(top), []);
  // clamped but cut off at the top
  assert.match(tipProblems({ ...top, box: box(72, -2, 262, 28) }).join(), /inside the window/);
  // 400 px window, bottom tile: bottom edge exactly 8 px from the bottom
  const bottom = { ...tipOk(), vh: 400, item: box(6, 380, 58, 420), box: box(72, 362, 262, 392) };
  assert.deepEqual(tipProblems(bottom), []);
  assert.match(tipProblems({ ...bottom, box: box(72, 375, 262, 405) }).join(), /inside the window/);
  // not clamped, just off centre near the bottom
  assert.match(tipProblems({ ...bottom, item: box(6, 200, 58, 240) }).join(), /centre/);
  // no room on the right
  assert.match(tipProblems({ ...tipOk(), vw: 260 }).join(), /inside the window/);
});

test('UI-05 T5: tipShiftProblems wants every box and the scroll size identical while the tooltip shows', () => {
  const before = { boxes: [box(6, 100, 58, 140), box(6, 142, 58, 182)], scroll: { w: 1280, h: 800 } };
  assert.deepEqual(tipShiftProblems(before, JSON.parse(JSON.stringify(before))), []);
  assert.match(tipShiftProblems(before, { ...before, boxes: [box(6, 100, 58, 140), box(8, 142, 60, 182)] })[0], /moved/);
  assert.match(tipShiftProblems(before, { ...before, scroll: { w: 1290, h: 800 } })[0], /scroll/);
  assert.match(tipShiftProblems(before, { ...before, boxes: [box(6, 100, 58, 140)] })[0], /number/);
});

test('UI-05 T2/T8/T9/T11: tipTimingProblems', () => {
  const ok = { hidden250: true, shown600: true, neighbour100: true, focus150: true, goneAfterLeave: true, goneAfterClick: true, goneAfterScroll: true, goneAfterEscape: true, focusKept: true, goneAfterBlur: true, maxVisible: 1, expandedVisible: 0 };
  assert.deepEqual(tipTimingProblems(ok), []);
  assert.match(tipTimingProblems({ ...ok, hidden250: false })[0], /250 ms/);
  assert.match(tipTimingProblems({ ...ok, shown600: false })[0], /600 ms/);
  assert.match(tipTimingProblems({ ...ok, neighbour100: false })[0], /neighbour/);
  assert.match(tipTimingProblems({ ...ok, focus150: false })[0], /focus/);
  assert.match(tipTimingProblems({ ...ok, goneAfterLeave: false })[0], /leaving/);
  assert.match(tipTimingProblems({ ...ok, goneAfterClick: false })[0], /click/);
  assert.match(tipTimingProblems({ ...ok, goneAfterScroll: false })[0], /scroll/);
  assert.match(tipTimingProblems({ ...ok, goneAfterEscape: false })[0], /Escape/);
  assert.match(tipTimingProblems({ ...ok, focusKept: false })[0], /focus/);
  assert.match(tipTimingProblems({ ...ok, goneAfterBlur: false })[0], /blur|focus leav/);
  assert.match(tipTimingProblems({ ...ok, maxVisible: 2 })[0], /one/);
  assert.match(tipTimingProblems({ ...ok, expandedVisible: 1 })[0], /expanded/);
  // checks that do not apply to a run are null and are not problems
  assert.deepEqual(tipTimingProblems({ ...ok, neighbour100: null, focus150: null, goneAfterScroll: null }), []);
});

test('UI-03 C1/C2/C3: railCountProblems (no bare number, one column, a 9 px hairline row for the Systems heading)', () => {
  const ok = {
    numbers: [], hidden: { cnt: 'none', small: ['none', 'none'], nm: ['none'] }, rightmostText: 40,
    headrow: { height: 9, rowCy: 500, sep: { height: 1, cy: 500, width: 36 } }, maxGap: 4,
  };
  assert.deepEqual(railCountProblems(ok), []);
  assert.match(railCountProblems({ ...ok, numbers: [{ text: '32', left: 40, top: 380 }] })[0], /32/);
  assert.match(railCountProblems({ ...ok, hidden: { ...ok.hidden, cnt: 'block' } })[0], /\.cnt/);
  assert.match(railCountProblems({ ...ok, hidden: { ...ok.hidden, small: ['none', 'block'] } })[0], /small/);
  assert.match(railCountProblems({ ...ok, hidden: { ...ok.hidden, nm: ['inline'] } })[0], /\.nm/);
  assert.match(railCountProblems({ ...ok, rightmostText: 60 })[0], /right of x 52/);
  assert.match(railCountProblems({ ...ok, headrow: { ...ok.headrow, height: 30 } })[0], /9 px/);
  assert.match(railCountProblems({ ...ok, headrow: { ...ok.headrow, sep: { height: 1, cy: 507, width: 36 } } })[0], /centred/);
  assert.match(railCountProblems({ ...ok, headrow: { ...ok.headrow, sep: { height: 1, cy: 500, width: 52 } } })[0], /36/);
  assert.match(railCountProblems({ ...ok, headrow: { ...ok.headrow, sep: null } })[0], /separator/);
  assert.match(railCountProblems({ ...ok, maxGap: 24 })[0], /gap/);
});

test('UI-03 C4: expandedCountProblems keeps the Systems heading count in the expanded sidebar', () => {
  assert.deepEqual(expandedCountProblems({ display: 'block', text: '7', expected: 7, width: 20 }), []);
  assert.match(expandedCountProblems({ display: 'none', text: '7', expected: 7, width: 0 })[0], /count/);
  assert.match(expandedCountProblems({ display: 'block', text: '5', expected: 7, width: 20 })[0], /7/);
});

// ---- UI-06: the rail without the hover nudge (docs/work/design/UI-06/screen-spec.md, C1-C8) ----

const B = (left, top, right, bottom) => ({ left, top, right, bottom });
const still = (dx = 0) => ({ btn: B(6 + dx, 100, 57 + dx, 140), icon: B(21.5 + dx, 110, 41.5 + dx, 130), transform: 'none' });
const row = (over = {}) => ({ what: 'Neo Geo', rest: still(), hover: still(), focus: still(), prev: { rest: B(6, 60, 58, 98), hover: B(6, 60, 58, 98), focus: B(6, 60, 58, 98) }, next: { rest: B(6, 142, 58, 180), hover: B(6, 142, 58, 180), focus: B(6, 142, 58, 180) }, ...over });

test('UI-06: the rail scenarios of the hover column exist (1280x800 and 1280x400) and are measured', () => {
  const l = listScenarios();
  for (const n of ['sidebar:rail-hover-column', 'sidebar:rail-short-hover-column']) assert.ok(l.includes(n), n);
  const [a, b] = expandScenarios(['sidebar:rail-hover-column', 'sidebar:rail-short-hover-column']).list;
  assert.deepEqual([a.folded, a.hoverColumn, a.hover, a.tip, a.height, a.id], [true, true, false, null, null, 'sidebar-rail-hover-column']);
  assert.deepEqual([b.folded, b.hoverColumn, b.hover, b.tip, b.height, b.id], [true, true, false, null, 400, 'sidebar-rail-short-hover-column']);
  assert.equal(expandScenarios(['sidebar:rail-hover']).list[0].hoverColumn, false);
  assert.equal(expandScenarios(['sidebar:rail']).list[0].hoverColumn, false);
});

test('UI-06 C1/C2/C3: railHoverItemProblems accepts a still row and names every kind of movement', () => {
  assert.deepEqual(railHoverItemProblems(row()), []);
  // the nudge: the hovered row 2 px right, with a transform
  const nudged = railHoverItemProblems(row({ hover: { ...still(2), transform: 'matrix(1, 0, 0, 1, 2, 0)' } }));
  assert.equal(nudged.length, 4, nudged.join('\n'));
  assert.match(nudged[0], /icon is at x 33\.5 at hover, at rest it is at 31\.5/);
  assert.match(nudged.join(), /button box moved at hover \(left 6 -> 8\)/);
  assert.match(nudged.join(), /icon centre moved at hover/);
  assert.match(nudged.join(), /transform matrix\(1, 0, 0, 1, 2, 0\) at hover, wanted none/);
  // a 1 px drift of the icon is allowed for the column (C1) but not for the box (C2)
  assert.deepEqual(railHoverItemProblems(row({ hover: { ...still(), icon: B(21.9, 110, 41.9, 130) } })), []);
  assert.match(railHoverItemProblems(row({ hover: { ...still(), icon: B(22.5, 110, 42.5, 130) } })).join(), /icon centre moved at hover/);
  // an icon that grows around its centre (the system icon effect) is not a movement
  assert.deepEqual(railHoverItemProblems(row({ hover: { ...still(), icon: B(20.3, 108.8, 42.7, 131.2) } })), []);
  // focus is judged the same way; an identity matrix counts as none
  assert.match(railHoverItemProblems(row({ focus: still(2) })).join(), /at focus/);
  assert.deepEqual(railHoverItemProblems(row({ hover: { ...still(), transform: 'matrix(1, 0, 0, 1, 0, 0)' } })), []);
  // the logo's own 1 px lift is waived (only x is judged), a sideways move is not
  const lift = { ...still(), icon: B(21.5, 109, 41.5, 129) };
  assert.match(railHoverItemProblems(row({ hover: lift })).join(), /icon centre moved/);
  assert.deepEqual(railHoverItemProblems(row({ hover: lift, waiveY: true })), []);
  assert.match(railHoverItemProblems(row({ hover: { ...still(2), transform: 'none' }, waiveY: true })).join(), /icon is at x 33\.5/);
  // an icon off the column already at rest
  assert.match(railHoverItemProblems(row({ rest: still(5), hover: still(5), focus: still(5) }))[0], /x 36\.5 at rest, wanted 31\.5/);
});

test('UI-06 C3: a neighbour that moves is named, above or below', () => {
  const moved = B(6, 62, 58, 100);
  const p = railHoverItemProblems(row({ prev: { rest: B(6, 60, 58, 98), hover: moved, focus: B(6, 60, 58, 98) }, next: { rest: B(6, 142, 58, 180), hover: B(6, 142, 58, 180), focus: B(8, 142, 60, 180) } }));
  assert.equal(p.length, 2, p.join('\n'));
  assert.match(p[0], /item above moved at hover \(top 60 -> 62\)/);
  assert.match(p[1], /item below moved at focus \(left 6 -> 8\)/);
  assert.deepEqual(railHoverItemProblems(row({ prev: null, next: null })), []);
});

test('UI-10 C1-C3 (supersedes UI-06 C4): railFillProblems wants rgb(32, 35, 43), 1.19:1 on the sidebar, 1.10:1 off the active fill, the whole row', () => {
  const ok = { what: 'Recent', rest: RAIL_FILL_REF.rest, hover: RAIL_FILL_REF.hover, rail: RAIL_FILL_REF.rail, active: RAIL_FILL_REF.active, width: 51 };
  assert.equal(RAIL_FILL_REF.hover, 'rgb(32, 35, 43)');
  assert.deepEqual(railFillProblems(ok), []);
  assert.deepEqual(railFillProblems({ ...ok, width: 52 }), []);
  assert.deepEqual(railFillProblems({ ...ok, hover: 'rgb(34, 33, 45)' }), []);
  assert.deepEqual(railFillProblems({ ...ok, width: undefined }), []);
  assert.match(railFillProblems({ ...ok, hover: ok.rest }).join(), /same as at rest/);
  // the old fill (1.05:1) is now wrong, and so is a heavier one
  assert.match(railFillProblems({ ...ok, hover: 'rgb(19, 23, 36)' }).join(), /is rgb\(19, 23, 36\), wanted rgb\(32, 35, 43\) \+\/- 2/);
  assert.match(railFillProblems({ ...ok, hover: 'rgb(19, 23, 36)' }).join(), /1\.05:1, wanted 1\.19/);
  assert.match(railFillProblems({ ...ok, hover: 'rgb(45, 48, 56)' }).join(), /1\.42:1, wanted 1\.19/);
  assert.match(railFillProblems({ ...ok, hover: 'rgb(36, 35, 43)' }).join(), /wanted rgb\(32, 35, 43\)/);
  assert.match(railFillProblems({ ...ok, width: 40 }).join(), /40 px wide \(wanted the whole 51 px row\)/);
  assert.match(railFillProblems({ ...ok, hover: 'transparent' }).join(), /cannot be read/);
  // C3: against the active fill (the contrast 1.14 passes, an almost equal one does not)
  assert.deepEqual(railFillProblems({ ...ok, active: 'rgb(19, 23, 36)' }), []);
  assert.match(railFillProblems({ ...ok, active: 'rgb(30, 33, 41)' }).join(), /against the active fill is 1\.0\d:1, wanted at least 1\.1/);
});

test('UI-10: parseRgb reads the color(srgb ...) form of a color-mix() fill', () => {
  assert.deepEqual(parseRgb('color(srgb 0.126902 0.138353 0.169098)'), [32, 35, 43]);
  assert.equal(parseRgb('color(srgb 0.1 0.2 0.3 / 0)'), null);
  assert.deepEqual(railFillProblems({ what: 'Recent', rest: 'rgba(0, 0, 0, 0)', hover: 'color(srgb 0.126902 0.138353 0.169098)', rail: 'rgb(15, 18, 26)', active: 'rgb(19, 23, 36)', width: 51 }), []);
});

test('UI-10 C4: the hovered text is --text and the icon is fully opaque', () => {
  const t = 'rgb(232, 234, 240)';
  assert.deepEqual(hoverInkProblems({ what: 'Recent', color: t, text: t, svgOpacity: '1' }), []);
  assert.match(hoverInkProblems({ what: 'Recent', color: 'rgb(140, 148, 170)', text: t, svgOpacity: '1' }).join(), /hover text colour is rgb\(140, 148, 170\), wanted --text/);
  assert.match(hoverInkProblems({ what: 'Recent', color: t, text: t, svgOpacity: '0.7' }).join(), /icon opacity is 0\.7/);
});

test('UI-10 C5: the active row keeps the accent text and the 3 px bar on hover', () => {
  const a = 'rgb(255, 179, 71)';
  assert.deepEqual(activeHoverProblems({ what: 'All', color: a, accent: a, barColor: a, barWidth: '3px' }), []);
  assert.match(activeHoverProblems({ what: 'All', color: 'rgb(232, 234, 240)', accent: a, barColor: a, barWidth: '3px' }).join(), /text is rgb\(232, 234, 240\) on hover/);
  assert.match(activeHoverProblems({ what: 'All', color: a, accent: a, barColor: 'rgba(0, 0, 0, 0)', barWidth: '3px' }).join(), /bar is rgba/);
  assert.match(activeHoverProblems({ what: 'All', color: a, accent: a, barColor: a, barWidth: '0px' }).join(), /0px wide/);
});

test('UI-10 C5: the rail has no bar to judge, and an active system row keeps its own colours on hover', () => {
  const a = 'rgb(255, 179, 71)';
  assert.deepEqual(activeHoverProblems({ what: 'All', color: a, accent: a, barColor: 'rgba(0, 0, 0, 0)', barWidth: '0px', noBar: true }), []);
  assert.match(activeHoverProblems({ what: 'All', color: 'x', accent: a, noBar: true }).join(), /text is x on hover/);
  const st = { color: 'rgb(232, 234, 240)', bar: { color: 'rgb(1, 2, 3)', width: '3px' } };
  assert.deepEqual(activeSystemHoverProblems({ what: 'SNES', rest: st, hover: st }), []);
  assert.match(activeSystemHoverProblems({ what: 'SNES', rest: st, hover: { ...st, color: 'rgb(255, 179, 71)' } }).join(), /text went from/);
  assert.match(activeSystemHoverProblems({ what: 'SNES', rest: st, hover: { ...st, bar: { color: 'rgb(1, 2, 3)', width: '0px' } } }).join(), /bar went from 3px/);
});

test('UI-10 C6: the focus ring is 2 px solid accent', () => {
  const a = 'rgb(255, 179, 71)';
  assert.deepEqual(focusRingProblems({ what: 'Recent', width: '2px', style: 'solid', color: a, accent: a }), []);
  assert.match(focusRingProblems({ what: 'Recent', width: '0px', style: 'none', color: a, accent: a }).join(), /0px none, wanted 2px solid/);
  assert.match(focusRingProblems({ what: 'Recent', width: '2px', style: 'solid', color: 'red', accent: a }).join(), /colour is red/);
});

test('UI-10 C8: a hover left alone keeps its value', () => {
  const v = { bg: 'rgb(19, 23, 36)', color: 'rgb(255, 179, 71)', transform: 'matrix(1.1, 0, 0, 1.1, 0, 0)' };
  assert.deepEqual(untouchedHoverProblems({ what: 'seek', hover: v, want: v }), []);
  assert.match(untouchedHoverProblems({ what: 'seek', hover: { ...v, bg: 'rgb(32, 35, 43)' }, want: v }).join(), /hover bg is rgb\(32, 35, 43\), wanted rgb\(19, 23, 36\)/);
});

test('UI-10 C9: hover, active and focus must be three distinct looks', () => {
  const states = { hover: { bg: 'rgb(32, 35, 43)', color: 'T', bar: 'none', ring: 'none' }, active: { bg: 'rgb(19, 23, 36)', color: 'A', bar: 'A', ring: 'none' }, focus: { bg: 'none', color: 'M', bar: 'none', ring: 'A' } };
  assert.deepEqual(distinctStatesProblems({ what: 'row', states }), []);
  assert.match(distinctStatesProblems({ what: 'row', states: { ...states, focus: { ...states.hover } } }).join(), /hover and focus look the same/);
});

test('UI-06 C4: tiles change border and text, Add games changes brightness, neither changes the background', () => {
  const t = { what: 'Controls', kind: 'tile', faint: 'rgb(115, 123, 148)', text: 'rgb(232, 234, 240)', rest: { bg: 'rgb(19, 23, 36)', border: 'rgb(28, 33, 48)', color: 'rgb(140, 148, 170)', filter: 'none' }, hover: { bg: 'rgb(19, 23, 36)', border: 'rgb(115, 123, 148)', color: 'rgb(232, 234, 240)', filter: 'none' } };
  assert.deepEqual(railCueProblems(t), []);
  assert.match(railCueProblems({ ...t, hover: { ...t.hover, border: t.rest.border } }).join(), /border is rgb\(28, 33, 48\) on hover, wanted --faint/);
  assert.match(railCueProblems({ ...t, hover: { ...t.hover, bg: 'rgb(31, 36, 52)' } }).join(), /background changed on hover/);
  const a = { what: 'Add games', kind: 'add', rest: { bg: 'rgb(255, 179, 71)', filter: 'none' }, hover: { bg: 'rgb(255, 179, 71)', filter: 'brightness(1.08)' } };
  assert.deepEqual(railCueProblems(a), []);
  assert.match(railCueProblems({ ...a, hover: { ...a.hover, filter: 'none' } }).join(), /wanted brightness\(1\.08\)/);
});

test('UI-06 C6: the expanded sidebar keeps its 2 px hover nudge and returns', () => {
  assert.deepEqual(expandedNudgeProblems({ what: 'All', rest: 10, hover: 12, left: 10 }), []);
  assert.match(expandedNudgeProblems({ what: 'All', rest: 10, hover: 10, left: 10 })[0], /moved 0\.0 px on hover \(wanted 2/);
  assert.match(expandedNudgeProblems({ what: 'All', rest: 10, hover: 12, left: 12 })[0], /did not return/);
});

test('UI-06 C7: no stuck offset after a fold or unfold', () => {
  assert.deepEqual(railStuckProblems({ what: 'Neo Geo', when: 'after the fold', cx: 31.5, transform: 'none' }), []);
  assert.match(railStuckProblems({ what: 'Neo Geo', when: 'after the fold', cx: 34, transform: 'matrix(1, 0, 0, 1, 2, 0)' }).join(), /after the fold, the hovered icon is at x 34\.0.*transform matrix/);
});

test('UI-10 C10: the count of a hovered row is --muted with 4.5:1 on the fill, at rest --faint', () => {
  const m = { what: 'All', rest: 'rgb(115, 123, 148)', hover: 'rgb(139, 147, 167)', bg: 'rgb(32, 35, 43)', muted: 'rgb(139, 147, 167)', faint: 'rgb(115, 123, 148)', ratio: 5.11 };
  assert.deepEqual(countHoverProblems(m), []);
  assert.match(countHoverProblems({ ...m, hover: 'rgb(115, 123, 148)' }).join(), /on hover is rgb\(115, 123, 148\), wanted --muted/);
  assert.match(countHoverProblems({ ...m, hover: 'rgb(115, 123, 148)', muted: 'rgb(115, 123, 148)' }).join(), /contrast 3\.\d+:1 on the row fill/);
  assert.match(countHoverProblems({ ...m, rest: 'rgb(139, 147, 167)' }).join(), /at rest is rgb\(139, 147, 167\), wanted --faint/);
  assert.match(countHoverProblems({ ...m, ratio: 5.8 }).join(), /expected 5\.8/);
});

// ---- UI-09 W3: the game menu scenarios (library:menu:*, home:menu-bottom) ----
test('UI-09 W3 scenarios: library:menu in four states and home:menu-bottom in a short window', () => {
  const l = listScenarios();
  const names = ['library:menu:normal', 'library:menu:blocked', 'library:menu:windows', 'library:menu:wine', 'home:menu-bottom'];
  for (const n of names) assert.ok(l.includes(n), n);
  const list = expandScenarios(names).list;
  assert.deepEqual(list.map((s) => [s.kind, s.id]), [
    ['library', 'library-menu-normal'],
    ['library', 'library-menu-blocked'],
    ['library', 'library-menu-windows'],
    ['library', 'library-menu-wine'],
    ['home', 'home-menu-bottom'],
  ]);
  assert.equal(list[4].height, 480, 'home:menu-bottom needs a short window, so the button is near the bottom');
  assert.equal(list[0].height, undefined);
  assert.equal(outputPath(list[3], { item: 'UI-09', out: 'docs/work/design/UI-09/real/w3a-before' }), 'docs/work/design/UI-09/real/w3a-before/library-menu-wine.png');
});

test('menuPlacementProblems: the menu is inside the window and clear of the button', () => {
  const win = { width: 1000, height: 400 };
  const button = { left: 100, top: 340, right: 140, bottom: 380 };
  assert.deepEqual(menuPlacementProblems({ menu: { left: 100, top: 36, right: 340, bottom: 336 }, button, win }), []);
  assert.match(menuPlacementProblems({ menu: { left: 100, top: 100, right: 340, bottom: 350 }, button, win })[0], /covers the button/);
  assert.match(menuPlacementProblems({ menu: { left: 100, top: 5, right: 340, bottom: 300 }, button, win })[0], /outside the window/);
  assert.match(menuPlacementProblems({ menu: { left: 900, top: 36, right: 1100, bottom: 300 }, button, win })[0], /outside the window/);
  assert.deepEqual(menuPlacementProblems({ menu: { left: 100, top: 36, right: 340, bottom: 339 }, button, win }), [], 'a 1 px gap is enough: touching edges do not overlap');
});

// ---- UI-09 W3 step 4: the Home shell scenarios (home:shell, home:shell:rail) ----
test('UI-09 W3 step 4 scenarios: home:shell and home:shell:rail', () => {
  const l = listScenarios();
  for (const n of ['home:shell', 'home:shell:rail']) assert.ok(l.includes(n), n);
  const list = expandScenarios(['home:shell', 'home:shell:rail']).list;
  assert.deepEqual(list.map((s) => [s.kind, s.id, s.variant]), [['home', 'home-shell', null], ['home', 'home-shell-rail', 'rail']]);
});

test('homeShellProblems: no sidebar, no rail tooltip, one column as wide as the window', () => {
  const ok = { win: { width: 1280, height: 800 }, main: { left: 0, top: 0, right: 1280, bottom: 800 }, asides: 0, tips: 0 };
  assert.deepEqual(homeShellProblems(ok), []);
  assert.match(homeShellProblems({ ...ok, asides: 1 }).join(), /sidebar is still mounted/);
  assert.match(homeShellProblems({ ...ok, tips: 1 }).join(), /rail tooltip/);
  assert.match(homeShellProblems({ ...ok, main: { left: 64, top: 0, right: 1280, bottom: 800 } }).join(), /fill the window/);
  assert.match(homeShellProblems({ ...ok, main: { left: 0, top: 0, right: 1280, bottom: 700 } }).join(), /fill the window/);
});
