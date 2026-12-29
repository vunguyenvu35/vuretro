// Tests of the pure helpers of scripts/ui-shots.mjs (the browser part is not run here).
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { parseArgs, parseSize, pickBrowser, SETTINGS_TABS, listScenarios, expandScenarios, outputPath, contentType, boxesOverlap, foldProblems, railAlignProblems, scrollbarProblems, expectedRailTip, parseRgb, contrastRatio, railCountProblems, expandedCountProblems, tipProblems, tipContrastProblems, tipShiftProblems, tipTimingProblems, railHoverItemProblems, railFillProblems, expandedNudgeProblems, railStuckProblems, railCueProblems, hoverInkProblems, activeHoverProblems, activeSystemHoverProblems, focusRingProblems, distinctStatesProblems, untouchedHoverProblems, countHoverProblems, RAIL_FILL_REF, menuPlacementProblems, homeShellProblems, homeOpenProblems, homeNavProblems, escapeLadder, homeBarProblems, homeMenuProblems, homeSlotProblems, homeTileMenuProblems, contrastBoxProblems, bootUrl, homeDragProblems, layoutsSettled, moveLayouts, homeSystemBarProblems, homeSystemMenuProblems } from './ui-shots.lib.mjs';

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
  const all = expandScenarios(['mockup:docs/03-design/SET-13/mockup.html']).list;
  assert.deepEqual(all.map((s) => s.tab), SETTINGS_TABS);
  assert.ok(all.every((s) => s.kind === 'mockup' && s.file === 'docs/03-design/SET-13/mockup.html'));
  const one = expandScenarios(['mockup:m.html#help']).list;
  assert.equal(one.length, 1);
  assert.equal(one[0].tab, 'help');
  assert.match(expandScenarios(['mockup:m.html#nope']).error, /nope/);
  assert.match(expandScenarios(['mockup:']).error, /mockup/);
});

test('outputPath: default folders per kind, --out wins, file name is the state', () => {
  const [s] = expandScenarios(['settings:data:system-scope']).list;
  const [m] = expandScenarios(['mockup:m.html#data']).list;
  assert.equal(outputPath(s, { item: 'SET-13', out: null }), 'docs/03-design/SET-13/real/data-system-scope.png');
  assert.equal(outputPath(m, { item: 'SET-13', out: null }), 'docs/03-design/SET-13/mockup/data.png');
  assert.equal(outputPath(s, { item: 'SET-13', out: 'tmp/o' }), 'tmp/o/data-system-scope.png');
  assert.equal(outputPath(s, { item: null, out: null }), 'docs/03-design/_unsorted/real/data-system-scope.png');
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
  assert.equal(outputPath(list[2], { item: 'STO-18', out: null }), 'docs/03-design/STO-18/real/library-confirm-remove.png');
});

test('DES-17: sidebar scenarios cover expanded and rail, with and without the pointer on the fold button', () => {
  const l = listScenarios();
  for (const s of ['sidebar:expanded', 'sidebar:expanded-hover', 'sidebar:rail', 'sidebar:rail-hover']) assert.ok(l.includes(s), s);
  const [r] = expandScenarios(['sidebar:rail-hover']).list;
  assert.deepEqual([r.kind, r.folded, r.hover, r.id], ['sidebar', true, true, 'sidebar-rail-hover']);
  const [e] = expandScenarios(['sidebar:expanded']).list;
  assert.deepEqual([e.kind, e.folded, e.hover], ['sidebar', false, false]);
  assert.equal(outputPath(e, { item: 'DES-17', out: null }), 'docs/03-design/DES-17/real/sidebar-expanded.png');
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

// ---- UI-03 + UI-05 (docs/03-design/UI-03/screen-spec.md, criteria C1-C4 and T1-T13) ----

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

// ---- UI-06: the rail without the hover nudge (docs/03-design/UI-06/screen-spec.md, C1-C8) ----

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
  assert.equal(outputPath(list[3], { item: 'UI-09', out: 'docs/03-design/UI-09/real/w3a-before' }), 'docs/03-design/UI-09/real/w3a-before/library-menu-wine.png');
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

// ---- UI-09 W3 step 5: the Home scenarios ----
test('UI-09 W3 step 5 scenarios: home:open, keys, settings, states, pad, reduced are in the list, the shell ones keep their ids', () => {
  const l = listScenarios();
  for (const n of ['home:open', 'home:keys', 'home:settings', 'home:states', 'home:pad', 'home:reduced', 'home:many', 'home:contrast', 'home:shell', 'home:shell:rail', 'home:menu-bottom']) assert.ok(l.includes(n), n);
  const list = expandScenarios(['home:open', 'home:keys', 'home:settings', 'home:states', 'home:pad', 'home:reduced', 'home:menu-bottom']).list;
  assert.deepEqual(list.map((s) => [s.kind, s.tab, s.id]), [['home', 'open', 'home-open'], ['home', 'keys', 'home-keys'], ['home', 'settings', 'home-settings'], ['home', 'states', 'home-states'], ['home', 'pad', 'home-pad'], ['home', 'reduced', 'home-reduced'], ['home', 'menu-bottom', 'home-menu-bottom']]);
  assert.equal(list[6].height, 480);
});

// what the real page measures at 1280x800 (u 0.70, safe x 64, safe y 40): UI-39 section 6, the recomputed screen-spec table
const OPEN = {
  win: { width: 1280, height: 800 }, u: 0.7,
  hero: { left: 0, top: 0, right: 1280, bottom: 800 },
  bar: { left: 64, top: 40, right: 1216, bottom: 79.2 },
  tiles: [{ w: 128.8, h: 128.8, scale: 1 }, { w: 128.8, h: 128.8, scale: 1.12 }, { w: 128.8, h: 128.8, scale: 1 }, { w: 128.8, h: 128.8, scale: 1 }],
  pitches: [148.4, 148.4],
  current: { left: 70.3, top: 102.3, right: 214.6, bottom: 246.6 },
  caption: { left: 64, top: 264 },
  play: { left: 64, top: 670.4, right: 260, bottom: 720.8, width: 196, height: 50.4 },
  more: { left: 271.2, top: 670.4, right: 321.6, bottom: 720.8, width: 50.4, height: 50.4 },
  atEdge: 'hero',
};

test('homeOpenProblems: the real page of the spec table at 1280x800 has none', () => {
  assert.deepEqual(homeOpenProblems(OPEN), []);
});

test('homeOpenProblems: each wrong number is named (V1 V3 V5 V6 V14 V15 V16 V17 V30 V33 V34)', () => {
  const bad = (patch) => homeOpenProblems({ ...OPEN, ...patch }).join('; ');
  assert.match(bad({ u: 1 }), /--u is 1, wanted 0\.70/);
  assert.match(bad({ hero: { left: 0, top: 0, right: 1200, bottom: 800 } }), /hero/);
  assert.match(bad({ atEdge: 'aside' }), /sidebar/);
  assert.match(bad({ bar: { ...OPEN.bar, top: 20 } }), /top bar top/);
  assert.match(bad({ tiles: [{ w: 200, h: 128.8, scale: 1.12 }] }), /tile is 200 x 128\.8, wanted 128\.8/);
  assert.match(bad({ tiles: OPEN.tiles.map((t) => ({ ...t, scale: 1.12 })) }), /4 tiles are enlarged/);
  assert.match(bad({ tiles: OPEN.tiles.map((t) => ({ ...t, scale: 1 })) }), /0 tiles are enlarged/);
  assert.match(bad({ pitches: [148.4, 230] }), /pitch 230/);
  assert.match(bad({ current: { ...OPEN.current, left: 90 } }), /current tile left/);
  assert.match(bad({ current: { ...OPEN.current, top: 130 } }), /current tile top/);
  assert.match(bad({ caption: { left: 64, top: 360 } }), /caption top/);
  assert.match(bad({ play: { ...OPEN.play, height: 60 } }), /Play is .* high/);
  assert.match(bad({ play: { ...OPEN.play, bottom: 700 } }), /Play bottom/);
  assert.match(bad({ more: { ...OPEN.more, left: 340 } }), /"\.\.\." left/);
  assert.match(bad({ more: { ...OPEN.more, width: 70, height: 70 } }), /"\.\.\." is 70\.0 x 70\.0/);
});

test('escapeLadder: the number of Escapes that each layer needs, from the open layers (menu, search text, search field, Home)', () => {
  assert.deepEqual(escapeLadder({ menu: false, query: '', search: false }), ['leave']);
  assert.deepEqual(escapeLadder({ menu: true, query: '', search: false }), ['menu', 'leave']);
  assert.deepEqual(escapeLadder({ menu: false, query: 'st', search: true }), ['clear', 'close', 'leave']);
  assert.deepEqual(escapeLadder({ menu: false, query: '', search: true }), ['close', 'leave']);
  assert.deepEqual(escapeLadder({ menu: true, query: 'st', search: true }), ['menu', 'clear', 'close', 'leave']);
});

test('homeNavProblems: the tile moved, the zone is right, nothing else moved', () => {
  const ok = { step: 'Right', before: { tile: 0, zone: 'shelf' }, after: { tile: 1, zone: 'shelf' }, want: { tile: 1, zone: 'shelf' } };
  assert.deepEqual(homeNavProblems(ok), []);
  assert.match(homeNavProblems({ ...ok, after: { tile: 0, zone: 'shelf' } }).join(), /Right: tile 0, wanted 1/);
  assert.match(homeNavProblems({ ...ok, after: { tile: 1, zone: 'actions' } }).join(), /Right: focus is in the actions, wanted the shelf/);
  assert.deepEqual(homeNavProblems({ ...ok, want: { tile: 0, zone: 'actions' }, after: { tile: 0, zone: 'actions' } }), []);
});

// ---- Designer rulings 15 (after the Tester's FAIL of step 5): the judges of the extra checks ----------------------------
const mkbox = (left, top, width, height) => ({ left, top, right: left + width, bottom: top + height, width, height });

/** A bar as the real page draws it: the tab padding is 28u from 1280 css px wide and 16u below, separator margin 16u / 8u. */
function barFixture(W, H, { tabs = ['Games', 'Recent', 'Favorites', 'Recently added'] } = {}) {
  const u = W >= 1000 && H >= 640 ? Math.max(0.70, Math.min(H / 1080, W / 1920)) : Math.max(0.5, Math.min(H / 1080, W / 1920));
  const narrow = W < 1280;
  const pad = (narrow ? 16 : 28) * u;
  const sx = W * 0.05, sy = H * 0.05, h = 56 * u, centre = sy + h / 2;
  const tw = { Games: 70, Recent: 79, Favorites: 119, 'Recently added': 178 };
  let x = sx;
  const back = mkbox(x, sy, 152 * u, h);
  x = back.right;
  const sepMargin = (narrow ? 8 : 16) * u;
  x += sepMargin + 1 + sepMargin;
  const tabBoxes = tabs.map((t) => {
    const b = mkbox(x, sy, tw[t] * u + 2 * pad, h);
    x = b.right + 8 * u;
    return { box: b, textWidth: tw[t] * u, textHeight: 29 * u };
  });
  const clockW = (narrow ? 115 : 120) * u;
  const clock = mkbox(W - sx - clockW, centre - 15 * u, clockW, 30 * u);
  const settings = mkbox(clock.left - 16 * u - 56 * u, sy, 56 * u, h);
  const search = mkbox(settings.left - 8 * u - 56 * u, sy, 56 * u, h);
  return {
    win: { width: W, height: H }, u,
    bar: { left: sx, right: W - sx, top: sy, bottom: sy + h, scrollWidth: W - 2 * sx, clientWidth: W - 2 * sx },
    back: { box: back }, sep: { width: 1, height: 28 * u, marginLeft: sepMargin, marginRight: sepMargin },
    tabs: tabBoxes, strip: { scrollWidth: 500, clientWidth: 500 },
    search: { box: search }, settings: { box: settings }, clock: { box: clock, textHeight: 29 * u, text: '11:18 PM' },
    underline: { tab: 0, width: tw.Games * u },
  };
}

test('homeBarProblems: four tabs at the four windows of the spec are right (V9 V10 V11 V12 V99 V100)', () => {
  for (const [W, H] of [[1920, 1080], [1280, 800], [1000, 640], [640, 400]]) {
    const m = barFixture(W, H);
    assert.deepEqual(homeBarProblems(m), [], `${W}x${H}`);
  }
});

test('homeBarProblems: a wrapped tab, a wrapped clock, a squeezed icon, and no room are each named (V99, V100)', () => {
  const ok = barFixture(1000, 640);
  const bad = (patch) => homeBarProblems({ ...ok, ...patch }).join('; ');
  const t = ok.tabs.map((x) => ({ ...x }));
  t[3] = { box: mkbox(t[3].box.left, 32, 156.9, 47.6), textWidth: 151, textHeight: 2 * 24.5 };
  assert.match(bad({ tabs: t }), /tab 4 .*one line/);
  assert.match(bad({ tabs: t }), /tab 4 is 156\.9 wide/);
  assert.match(bad({ clock: { ...ok.clock, box: mkbox(ok.clock.box.left, 32, 87.7, 59.2), textHeight: 59.2 } }), /clock .*one line/);
  assert.match(bad({ search: { box: mkbox(ok.search.box.left, 32, 43.7, 47.6) } }), /Search is 43\.7 x 47\.6/);
  assert.match(bad({ settings: { box: mkbox(ok.settings.box.left, 32, 47.6, 40) } }), /Settings is 47\.6 x 40\.0/);
  assert.match(bad({ bar: { ...ok.bar, scrollWidth: 966 } }), /the bar scrolls/);
  assert.match(bad({ strip: { scrollWidth: 560, clientWidth: 500 } }), /tab strip is scrolled or scrollable/);
  const tight = barFixture(1000, 640);
  tight.search = { box: mkbox(tight.tabs[3].box.right + 5, 32, 39.2, 39.2) };
  assert.match(homeBarProblems(tight).join('; '), /only 5\.0 px between the last tab and Search, wanted 11\.2/);
});

test('homeBarProblems: padding is 28u from 1280 css px wide and 16u below; the separator margin follows (V9, V10)', () => {
  const narrowBar = barFixture(1000, 640);
  const wideAtNarrow = { ...narrowBar, tabs: narrowBar.tabs.map((x) => ({ ...x, box: mkbox(x.box.left, 32, x.textWidth + 2 * 28 * 0.7, 47.6) })) };
  assert.match(homeBarProblems(wideAtNarrow).join('; '), /tab 1 is .* wide, wanted .* text .* padding/);
  assert.match(homeBarProblems({ ...narrowBar, sep: { ...narrowBar.sep, marginLeft: 13.6, marginRight: 13.6 } }).join('; '), /separator margin/);
  const w = barFixture(1280, 800);
  assert.match(homeBarProblems({ ...w, clock: { ...w.clock, box: mkbox(w.clock.box.left, 40, 40, 29) } }).join('; '), /clock .* at least 72u/);
});

test('homeBarProblems: the selected tab underline is as wide as its label, +/- 1, at every window (V10, DEF-W3C-08)', () => {
  const ok = barFixture(1000, 640);
  assert.deepEqual(homeBarProblems(ok), []);
  // the r2 bug: the inset stays 28u while the padding is 16u, so the line is 2 x 12u = 20.4 px shorter than the label (48.95 under 69.4 at 1000x640)
  const short = { ...ok, underline: { tab: 0, width: ok.tabs[0].textWidth - 2 * 12 * 0.7 } };
  assert.match(homeBarProblems(short).join('; '), /underline is .* wide, wanted the label width/);
  assert.deepEqual(homeBarProblems({ ...ok, underline: { tab: 0, width: ok.tabs[0].textWidth + 0.9 } }), [], 'within 1 px');
});

test('homeBarProblems: every item must sit on the bar centre (V12)', () => {
  const ok = barFixture(1280, 800);
  const moved = { ...ok, settings: { box: mkbox(ok.settings.box.left, ok.settings.box.top + 4, 39.2, 39.2) } };
  assert.match(homeBarProblems(moved).join('; '), /Settings is 4\.0 px off the bar centre/);
});

// V102 / V103: the menu cap
function menuFixture(win, over = {}) {
  const [W, H] = win;
  const u = W >= 1000 && H >= 640 ? Math.max(0.70, Math.min(H / 1080, W / 1920)) : Math.max(0.5, Math.min(H / 1080, W / 1920));
  const barBottom = H * 0.05 + 56 * u;
  const playTop = H - H * 0.05 - 56 * u - 72 * u;
  const cap = playTop - 16 * u - (barBottom + 24 * u);
  const natural = 644 * u; // 3 slots: 11 rows of 56u + header 44u
  const h = Math.min(natural, cap);
  const top = playTop - 16 * u - h;
  return {
    win: { width: W, height: H }, u, bar: { bottom: barBottom }, play: { top: playTop },
    menu: mkbox(W * 0.05, top, 480 * u, h), natural, scrolls: natural > cap + 1, overflowY: natural > cap + 1 ? 'auto' : 'visible',
    headerTop: top + 8 * u, lastRowInside: true, ...over,
  };
}

test('homeMenuProblems: the capped menu and the one that fits are right at the four windows (V102, V103)', () => {
  for (const win of [[1920, 1080], [1280, 800], [1000, 640], [640, 400]]) assert.deepEqual(homeMenuProblems(menuFixture(win)), [], win.join('x'));
});

test('homeMenuProblems: above the bar + 24u, off the Play line, taller than the cap, no scrolling, header lost, last row hidden are named (V102, V103)', () => {
  const ok = menuFixture([1000, 640]);
  const bad = (patch) => homeMenuProblems({ ...ok, ...patch }).join('; ');
  assert.match(bad({ menu: mkbox(ok.menu.left, 20, ok.menu.width, ok.menu.height + (ok.menu.top - 20)) }), /menu top 20\.0 is above the bar bottom \+ 24u/);
  assert.match(bad({ menu: mkbox(ok.menu.left, ok.menu.top - 10, ok.menu.width, ok.menu.height) }), /menu bottom .* wanted Play top - 16u/);
  assert.match(bad({ menu: mkbox(ok.menu.left, ok.menu.top - 40, ok.menu.width, ok.menu.height + 40) }), /taller than the cap/);
  assert.match(bad({ overflowY: 'visible' }), /overflow-y is visible/);
  assert.match(bad({ scrolls: false }), /does not scroll/);
  assert.match(bad({ headerTop: ok.menu.top + 100 }), /header row top/);
  assert.match(bad({ lastRowInside: false }), /last row .* not fully inside/);
  const fit = menuFixture([1920, 1080]);
  assert.match(homeMenuProblems({ ...fit, scrolls: true }).join('; '), /scrolls although its content fits/);
});

// V104 to V106: the banner and the toast share one slot
function slotFixture(win, panelW = 560) {
  const [W, H] = win;
  const u = W >= 1000 && H >= 640 ? Math.max(0.70, Math.min(H / 1080, W / 1920)) : Math.max(0.5, Math.min(H / 1080, W / 1920));
  const sx = W * 0.05, sy = H * 0.05;
  const playTop = H - sy - 56 * u - 72 * u;
  const slotW = Math.max(0, Math.min(760 * u, W - 2 * sx - panelW * u - 24 * u));
  const bottom = playTop - 24 * u;
  const infoBottom = sy + 352 * u + 48 * u + 4 * u + 32 * u;
  return {
    win: { width: W, height: H }, u,
    banner: mkbox(sx, bottom - 80 * u, slotW, 80 * u),
    toast: mkbox(sx, bottom - 50 * u, slotW, 50 * u),
    others: {
      shelf: mkbox(sx, sy + 80 * u, W - 2 * sx, 256 * u), caption: mkbox(sx, sy + 352 * u, W - 2 * sx - 584 * u, 84 * u), play: mkbox(sx, playTop, 238, 72 * u),
      more: mkbox(sx + 238 + 16 * u, playTop, 72 * u, 72 * u), panel: mkbox(W - sx - panelW * u, H - sy - 56 * u - 196 * u, panelW * u, 196 * u),
    },
    infoBottom, bannerAfterToast: mkbox(sx, bottom - 80 * u, slotW, 80 * u),
    stopHit: 'stop', toastPointerEvents: 'none', toastTitle: 'Started Sample Shooter', bannerTitle: 'Playing Sample Shooter', bannerOpacityUnderToast: 0,
  };
}

test('homeSlotProblems: banner and toast in the slot clear everything at the four windows (V104, V105, V106)', () => {
  for (const win of [[1920, 1080], [1280, 800], [1000, 640], [640, 400]]) assert.deepEqual(homeSlotProblems(slotFixture(win, win[0] === 640 ? 400 : 560)), [], win.join('x'));
});

test('homeSlotProblems: a banner that is too tall, on the info line, too wide, a toast off the slot or hiding the banner for good are named', () => {
  const ok = slotFixture([1000, 640]);
  const bad = (patch) => homeSlotProblems({ ...ok, ...patch }).join('; ');
  assert.match(bad({ banner: mkbox(ok.banner.left, ok.banner.top - 32, ok.banner.width, ok.banner.height + 32) }), /banner is .* high, wanted at most 80u/);
  assert.match(bad({ banner: mkbox(ok.banner.left, ok.infoBottom - 12, ok.banner.width, ok.banner.height) }), /banner top .* info line/);
  assert.match(bad({ banner: mkbox(ok.banner.left, ok.banner.top, ok.banner.width + 60, ok.banner.height) }), /banner right .* panel left - 24u/);
  assert.match(bad({ banner: mkbox(ok.banner.left, ok.banner.top + 20, ok.banner.width, ok.banner.height) }), /banner bottom .* Play top - 24u/);
  assert.match(bad({ banner: mkbox(ok.banner.left, ok.banner.top, ok.banner.width, ok.banner.height + 60), }), /banner/);
  assert.match(bad({ toast: mkbox(ok.toast.left + 40, ok.toast.top, ok.toast.width - 40, ok.toast.height) }), /toast left/);
  assert.match(bad({ toast: mkbox(ok.toast.left, ok.toast.top - 40, ok.toast.width, ok.toast.height + 40) }), /toast is .* high, wanted at most 56u/);
  assert.match(bad({ toast: mkbox(ok.toast.left, ok.others.shelf.bottom - 20, ok.toast.width, ok.toast.height) }), /toast .*shelf/);
  assert.match(bad({ bannerAfterToast: mkbox(ok.banner.left, ok.banner.top - 30, ok.banner.width, ok.banner.height) }), /banner did not return/);
});

test('homeSlotProblems: the toast never takes the pointer, has its full text in a title, and leaves no part of the banner text above it (15.3 a b c, DEF-W3C-09)', () => {
  const ok = slotFixture([1000, 640]);
  const bad = (patch) => homeSlotProblems({ ...ok, ...patch }).join('; ');
  assert.match(bad({ stopHit: 'toast' }), /at the centre of Stop is the toast/);
  assert.match(bad({ toastPointerEvents: 'auto' }), /toast has pointer-events auto/);
  assert.match(bad({ toastTitle: '' }), /toast has no title/);
  assert.match(bad({ bannerTitle: '' }), /banner has no title/);
  // a toast 44.5 px high over a 68 px banner: 23.5 px of the banner show above it; allowed only when the banner is not drawn
  const lowToast = { toast: mkbox(ok.toast.left, ok.banner.bottom - 44.5, ok.toast.width, 44.5), banner: mkbox(ok.banner.left, ok.banner.bottom - 68, ok.banner.width, 68), bannerAfterToast: mkbox(ok.banner.left, ok.banner.bottom - 68, ok.banner.width, 68) };
  assert.match(bad({ ...lowToast, bannerOpacityUnderToast: 1 }), /part of the banner shows above the toast/);
  assert.doesNotMatch(bad({ ...lowToast, bannerOpacityUnderToast: 0 }), /part of the banner/);
});

test('homeSlotProblems: a 40-character title keeps the banner on two lines inside the slot (V104, DEF-W3C-11)', () => {
  const ok = slotFixture([1000, 640]);
  assert.deepEqual(homeSlotProblems({ ...ok, bannerLines: { title: 25.5, small: 22 } }), []);
  assert.match(homeSlotProblems({ ...ok, bannerLines: { title: 51, small: 22 } }).join('; '), /title line wraps/);
});

// V102b: the right-click menu on a tile
function tileMenuFixture(win, over = {}) {
  const [W, H] = win;
  const u = W >= 1000 && H >= 640 ? Math.max(0.70, Math.min(H / 1080, W / 1920)) : Math.max(0.5, Math.min(H / 1080, W / 1920));
  const barBottom = H * 0.05 + 56 * u;
  const floor = barBottom + 24 * u, ceil = H - H * 0.05;
  const natural = 644 * u;
  const h = Math.min(natural, ceil - floor);
  const top = Math.max(floor, Math.min(300, ceil - h));
  return { win: { width: W, height: H }, u, bar: { bottom: barBottom }, menu: mkbox(W * 0.3, top, 480 * u, h), natural, scrolls: natural > ceil - floor + 1, overflowY: natural > ceil - floor + 1 ? 'auto' : 'visible', headerTop: top + 8 * u, lastRowInside: true, ...over };
}

test('homeTileMenuProblems: a right-click menu inside the safe area and below the bar + 24u is right at the four windows (V102b)', () => {
  for (const win of [[1920, 1080], [1280, 800], [1000, 640], [640, 400]]) assert.deepEqual(homeTileMenuProblems(tileMenuFixture(win)), [], win.join('x'));
});

test('homeTileMenuProblems: over the bar, past the bottom safe margin, taller than the room and not scrolling, header lost are named (V102b, DEF-W3C-07)', () => {
  const ok = tileMenuFixture([1000, 640]);
  const bad = (patch) => homeTileMenuProblems({ ...ok, ...patch }).join('; ');
  // the r2 numbers: top 62.6 at 1000x640 (needs 88 at u 0.70), 557.4 high, content 600 high (taller than the 520 of room), no scrolling
  assert.match(bad({ menu: mkbox(ok.menu.left, 62.6, 408, 557.4), natural: 600, scrolls: false }), /menu top 62\.6 is above the bar bottom \+ 24u \(88\.0\)/);
  assert.match(bad({ menu: mkbox(ok.menu.left, 62.6, 408, 557.4), natural: 600, scrolls: false }), /does not scroll/);
  assert.match(bad({ menu: mkbox(ok.menu.left, 300, 408, 330) }), /bottom safe margin/);
  // at u 0.70 a 3-slot menu (450 px) fits the room (520), so the scrolling checks need the taller content of a menu with many slots
  assert.match(bad({ natural: 600, scrolls: true, overflowY: 'auto', headerTop: ok.menu.top + 30 }), /header row top/);
  assert.match(bad({ natural: 600, scrolls: true, overflowY: 'auto', lastRowInside: false }), /last row/);
});

test('homeOpenProblems: the progress panel with a thumbnail is 196u high, its border inside (V37, DEF-W3C-05)', () => {
  const panel = { left: 824, top: 583.6, right: 1216, bottom: 720.8, width: 392, height: 137.2, thumb: true };
  assert.deepEqual(homeOpenProblems({ ...OPEN, panel }), []);
  assert.match(homeOpenProblems({ ...OPEN, panel: { ...panel, height: 139.2, top: 581.6 } }).join(), /panel is 139\.2 high, wanted 137\.2/);
  assert.match(homeOpenProblems({ ...OPEN, panel: { ...panel, bottom: 718, top: 580.8 } }).join(), /panel bottom/);
  assert.deepEqual(homeOpenProblems({ ...OPEN, panel: { ...panel, height: 100, top: 620.8, thumb: false, width: 280, left: 936 } }), [], 'only the thumbnail panel has a fixed height');
});

test('contrastBoxProblems: a 40 x 20 box of background next to a text must give 4.5:1 (V45b)', () => {
  const text = '#c4cad8';
  assert.deepEqual(contrastBoxProblems([{ name: 'info line', color: text, bg: [60, 62, 70] }], 4.5), []);
  const r = contrastBoxProblems([{ name: 'info line', color: text, bg: [200, 200, 200] }, { name: 'title', color: '#e8eaf0', bg: [10, 10, 10] }], 4.5);
  assert.equal(r.length, 1);
  assert.match(r[0], /info line .* 1\.\d+:1, wanted at least 4\.5/);
});

// ---- UI-31: Home is the start screen; the cold-start and update-toast scenarios ----
test('UI-31 scenarios: home:cold and home:update-toast are registered, with their ids and no special height', () => {
  const l = listScenarios();
  for (const n of ['home:cold', 'home:update-toast']) assert.ok(l.includes(n), n);
  const list = expandScenarios(['home:cold', 'home:update-toast']).list;
  assert.deepEqual(list.map((s) => [s.kind, s.tab, s.id, s.variant, s.height]), [['home', 'cold', 'home-cold', null, undefined], ['home', 'update-toast', 'home-update-toast', null, undefined]]);
});

test('UI-31: the real-page scenarios that need the Library open it with #library (the app starts on Home)', () => {
  assert.equal(bootUrl('http://x', { kind: 'sidebar' }), 'http://x/#library');
  assert.equal(bootUrl('http://x', { kind: 'sidebar', hoverColumn: true }), 'http://x/#library,collections');
  for (const kind of ['library', 'settings', 'home']) assert.equal(bootUrl('http://x', { kind }), 'http://x/#library', kind);
  // DEF-RESHOOT-01: only the blocked game's menu asks the mock for a missing BIOS
  assert.equal(bootUrl('http://x', { kind: 'library', tab: 'menu', variant: 'blocked' }), 'http://x/#library,nobios');
  assert.equal(bootUrl('http://x', { kind: 'library', tab: 'menu', variant: 'normal' }), 'http://x/#library');
});

// ---- UI-32: dragging the Home shelf; the scenario home:drag and its judge ----
test('UI-32: home:drag is registered with its id and no special height', () => {
  assert.ok(listScenarios().includes('home:drag'));
  const list = expandScenarios(['home:drag']).list;
  assert.deepEqual(list.map((s) => [s.kind, s.tab, s.id, s.variant, s.height]), [['home', 'drag', 'home-drag', null, undefined]]);
});

// what the real page measures at 1280x800 (u 0.70, pitch 148.4): a drag of 3.2 pitches from tile 101 (UI-39: the caption follows the tile under the frame, no tile is enlarged, one is lit, the frame stays)
const DRAG = {
  u: 0.7,
  click: { rest: -14840, after3: -14840, cursor: 'grab', tileCursor: 'grab', current: 101, expect: 101 },
  follow: [{ dx: -10, shown: -10 }, { dx: -100, shown: -100.3 }, { dx: -400, shown: -399.6 }],
  during: { current: 101, start: 101, title: 'Game 104', viewTitle: 'Game 104', changes: 0, attr: true, rootCursor: 'grabbing', belowCursor: 'grabbing', played: false },
  release: { current: 104, expect: 104, title: 'Game 104', tileTitle: 'Game 104', changes: 1, attr: false, cursor: 'grab', relLeft: 14, played: false },
  swallow: { immediate: 104, late: 106, key: 105 },
  band: [{ o: 148.4, shown: 49.5 }, { o: 742, shown: 67.5 }],
  end: { current: 0, off: 0.2 },
  window: { samples: [{ tiles: 39, anchor: true }, { tiles: 41, anchor: true }], frames: [16.7, 16.6, 16.8, 17, 16.5, 16.7, 20], layouts: 1, restTiles: 41, covered: true },
  frame: { rest: { left: 61.8, top: 93.8, width: 144.2, height: 144.2 }, during: { left: 61.8, top: 93.8, width: 144.2, height: 144.2 } },
  area: [{ what: 'above the shelf', inside: false, off: 0 }, { what: 'on a tab', inside: false, off: 0.2 }, { what: 'corner', inside: true, off: -40 }, { what: 'gap', inside: true, off: -40.5 }],
  select: { selection: '', ghost: false, scroll: 0 },
  look: { enlarged: 0, lit: [103], nearest: 103, others: 0, hover: 1.04, pressed: 1.0088, released: 1, chip: { found: true, tile: '0', rest: { dx: 13.4, dy: 13.4 }, during: { dx: 13.6, dy: 13.2 } }, tabCursor: 'grabbing' },
  after: { belowCursor: 'auto', tabCursor: 'pointer' },
  rightButton: { attr: true, current: 101, final: 102 },
  refocus: { onCurrent: true },
  inputs: { start: 50, during: 50, shown: -250, dx: -250, after59: 51, target: 51, after60: 52 },
  enter: { played: true },
  esc: { current: 50, start: 50, view: 'home', attr: false, off: 0, afterRelease: 50, second: 'library' },
  cancels: [{ what: 'blur', attr: false, current: 50, start: 50, off: 0, next: 51, expectNext: 51 }, { what: 'menu', attr: false, current: 50, start: 50, off: 0, next: 51, expectNext: 51 }, { what: 'tab', attr: false, current: 50, start: 50, off: 0, keyMoved: true, next: 51, expectNext: 51 }],
  reduced: { relLeft: 14.2 },
  play: { afterDrag: false, afterClick: true },
};
const dragBad = (over) => homeDragProblems({ ...DRAG, ...over });
const clone = (o) => JSON.parse(JSON.stringify(o));
const dragWith = (path, v) => { const m = clone(DRAG); const k = path.split('.'); let o = m; for (const p of k.slice(0, -1)) o = o[p]; o[k.at(-1)] = v; return homeDragProblems(m); };

test('homeDragProblems: a good run has no problem', () => {
  assert.deepEqual(homeDragProblems(DRAG), []);
});

test('homeDragProblems: a press and a 3 px move must not move the strip, and the cursor is grab (VD4, VD35)', () => {
  assert.match(dragWith('click.after3', -20730).join(), /3 px/);
  assert.match(dragWith('click.cursor', 'auto').join(), /cursor of the shelf/);
  assert.match(dragWith('click.tileCursor', 'pointer').join(), /cursor of a tile/);
  assert.match(dragWith('click.current', 102).join(), /click/);
});

test('homeDragProblems: the strip follows the pointer within 1 px (VD8)', () => {
  assert.match(dragWith('follow', [{ dx: -100, shown: -90 }]).join(), /dx -100/);
  assert.deepEqual(dragWith('follow', [{ dx: -100, shown: -100.9 }]), []);
});

test('homeDragProblems: during the drag nothing that is current changes, the root cursor is grabbing everywhere (DRG3, VD14, VD36)', () => {
  assert.match(dragWith('during.current', 102).join(), /current tile/);
  assert.match(dragWith('during.title', 'Game 101').join(), /caption .* under the frame/);
  assert.match(dragWith('during.changes', 2).join(), /data-current/);
  assert.match(dragWith('during.attr', false).join(), /data-dragging/);
  assert.match(dragWith('during.rootCursor', 'grab').join(), /grabbing/);
  assert.match(dragWith('during.belowCursor', 'pointer').join(), /below the shelf/);
  assert.match(dragWith('during.played', true).join(), /started a game/);
});

test('homeDragProblems: the release lands on the target, once, with the hero of that game (DRG6, DRG14, DRG15)', () => {
  assert.match(dragWith('release.current', 103).join(), /target 104/);
  assert.match(dragWith('release.title', 'Game 103').join(), /caption/);
  assert.match(dragWith('release.changes', 3).join(), /changed 3 times/);
  assert.match(dragWith('release.attr', true).join(), /data-dragging/);
  assert.match(dragWith('release.cursor', 'grabbing').join(), /back to grab/);
  assert.match(dragWith('release.relLeft', 90).join(), /anchor/);
  assert.match(dragWith('release.played', true).join(), /started a game/);
});

test('homeDragProblems: the click after a drag is swallowed for 250 ms and not later; a key goes on from the target (DRG13, DRG14)', () => {
  assert.match(dragWith('swallow.immediate', 106).join(), /swallow/);
  assert.match(dragWith('swallow.late', 104).join(), /after 250 ms/);
  assert.match(dragWith('swallow.key', 104).join(), /Right key/);
});

test('homeDragProblems: past the first tile the strip bends by 106u*o/(o+106u), never 106u (DRG10, VD26, VD27)', () => {
  assert.match(dragWith('band', [{ o: 207.4, shown: 207.4 }]).join(), /rubber band/);
  assert.match(dragWith('band', [{ o: 100000, shown: 104 }]).join(), /106u|never/);
  assert.match(dragWith('end.current', 1).join(), /first tile/);
  assert.match(dragWith('end.off', 5).join(), /back/);
});

test('homeDragProblems: at most 60 tiles, the tile under the anchor exists, frames loose at 25 ms p95, few layouts (DRG20, DRG21)', () => {
  assert.match(dragWith('window.samples', [{ tiles: 61, anchor: true }]).join(), /61 tiles/);
  assert.match(dragWith('window.samples', [{ tiles: 31, anchor: false }]).join(), /blank/);
  assert.match(dragWith('window.frames', Array(100).fill(40)).join(), /frame/);
  assert.deepEqual(dragWith('window.frames', [16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 90]), [], 'one hitch of a hundred is not the 95th percentile');
  assert.match(dragWith('window.layouts', 9).join(), /layout/);
  assert.match(dragWith('window.layouts', 3).join(), /3 layouts.*at most 2/);
  assert.deepEqual(dragWith('window.layouts', 2), []);
});

test('homeDragProblems: Esc cancels and is used up; the second Esc goes back as before (DRG23, VD31)', () => {
  assert.match(dragWith('esc.current', 51).join(), /Esc/);
  assert.match(dragWith('esc.view', 'library').join(), /Library/);
  assert.match(dragWith('esc.attr', true).join(), /data-dragging/);
  assert.match(dragWith('esc.afterRelease', 51).join(), /release after/);
  assert.match(dragWith('esc.second', 'home').join(), /second Esc/);
});

test('homeDragProblems: every lost drag is a cancel, with no stuck mark and the next drag working (DRG24, DRG27, VD33)', () => {
  assert.match(dragWith('cancels', [{ what: 'blur', attr: true, current: 50, start: 50, off: 0, next: 51, expectNext: 51 }]).join(), /blur.*data-dragging/);
  assert.match(dragWith('cancels', [{ what: 'menu', attr: false, current: 52, start: 50, off: 0, next: 51, expectNext: 51 }]).join(), /menu.*start tile/);
  assert.match(dragWith('cancels', [{ what: 'tab', attr: false, current: 50, start: 50, off: 0, next: 50, expectNext: 51 }]).join(), /tab.*next drag/);
});

test('homeDragProblems: a press outside the shelf band does not drag, one inside does, 40 px for 40 px (VD1-VD3)', () => {
  assert.match(dragWith('area', [{ what: 'on Play', inside: false, off: -40 }]).join(), /on Play.*not a drag/);
  assert.match(dragWith('area', [{ what: 'corner', inside: true, off: 0 }]).join(), /corner.*wanted -40/);
  assert.match(dragWith('area', []).join(), /area/);
});

test('homeDragProblems: no selection, no ghost image, no scroll (VD10)', () => {
  assert.match(dragWith('select.selection', 'Game 1').join(), /selected/);
  assert.match(dragWith('select.ghost', true).join(), /ghost/);
  assert.match(dragWith('select.scroll', 4).join(), /scroll/);
});

test('homeDragProblems: no enlarged tile while dragging, exactly the tile nearest the frame is lit, the frame stays, no hover or pressed look, the chip travels (VF13, VF14, VF12, VD12, VD15)', () => {
  assert.match(dragWith('look.enlarged', 1).join(), /1 enlarged tiles during the drag, wanted none/);
  assert.match(dragWith('look.lit', [101]).join(), /lit tile/);
  assert.match(dragWith('look.lit', [103, 104]).join(), /lit tile/);
  assert.match(dragWith('look.lit', []).join(), /lit tile/);
  assert.match(dragWith('frame.during.left', 80).join(), /frame moved/);
  assert.match(dragWith('frame.during.width', 128.8).join(), /frame is .* wide, wanted 206u/);
  assert.match(dragWith('frame', undefined).join(), /frame/);
  assert.match(dragWith('look.others', 1).join(), /hover or pressed/);
  assert.match(dragWith('look.pressed', 1.04).join(), /pressed/);
  assert.match(dragWith('look.released', 0.97).join(), /dimmed/);
  assert.match(dragWith('look.chip.during', { dx: 60, dy: 13 }).join(), /chip/);
  assert.match(dragWith('look.chip.found', false).join(), /chip/);
  assert.match(dragWith('look.tabCursor', 'pointer').join(), /tabs/);
});

test('homeDragProblems: after the release the cursor is the normal one of the place (VD36)', () => {
  assert.match(dragWith('after.belowCursor', 'grabbing').join(), /below/);
  assert.match(dragWith('after.tabCursor', 'grabbing').join(), /tab/);
});

test('homeDragProblems: a right button does not end the drag; focus returns; Enter right after a drag plays', () => {
  assert.match(dragWith('rightButton.attr', false).join(), /right button/);
  assert.match(dragWith('rightButton.final', 105).join(), /right button/);
  assert.match(dragWith('refocus.onCurrent', false).join(), /focus/);
  assert.match(dragWith('enter.played', false).join(), /Enter/);
});

test('homeDragProblems: wheel, keys and pad are dropped during a drag and leave no half step after it (DRG17, VD30)', () => {
  assert.match(dragWith('inputs.during', 51).join(), /during the drag/);
  assert.match(dragWith('inputs.shown', -200).join(), /strip/);
  assert.match(dragWith('inputs.after59', 52).join(), /59/);
  assert.match(dragWith('inputs.after60', 51).join(), /60/);
});

test('homeDragProblems: a key still works after a teardown (Home does not stay blocked)', () => {
  const m = clone(DRAG);
  m.cancels[2].keyMoved = false;
  assert.match(homeDragProblems(m).join(), /tab.*key/);
});

test('homeDragProblems: leaving Home during a drag leaves nothing behind (DRG24)', () => {
  const leave = { what: 'leave', attr: false, view: 'library' };
  assert.deepEqual(dragWith('cancels', [leave]), []);
  assert.match(dragWith('cancels', [{ ...leave, attr: true }]).join(), /leave.*data-dragging/);
  assert.match(dragWith('cancels', [{ ...leave, view: 'home' }]).join(), /leave.*Library/);
});

test('homeDragProblems: reduced motion puts the target at the anchor at once; Play still works after a drag (DRG11, DRG13)', () => {
  assert.match(dragWith('reduced.relLeft', 60).join(), /reduced motion/);
  assert.match(dragWith('play.afterDrag', true).join(), /drag started a game/);
  assert.match(dragWith('play.afterClick', false).join(), /click.*did not start/);
});

test('homeDragProblems: a missing measurement is a problem, not a pass', () => {
  assert.ok(homeDragProblems({}).length > 0);
  assert.ok(homeDragProblems(null).length > 0);
});

test('homeDragProblems: 41 tiles at rest (20 on each side), and the covers of the tiles a long drag shows are asked for (buffer, cover effect on view)', () => {
  assert.match(dragWith('window.restTiles', 31).join(), /31 tiles at rest, wanted 41/);
  assert.match(dragWith('window.restTiles', 35).join(), /35 tiles at rest/);
  assert.match(dragWith('window.covered', false).join(), /cover/);
});

test('layoutsSettled: the layout counter is quiet when the last two readings are equal (count only the drag, not a late cover)', () => {
  assert.equal(layoutsSettled([10, 12, 12]), true);
  assert.equal(layoutsSettled([10, 12, 13]), false);
  assert.equal(layoutsSettled([12]), false);
  assert.equal(layoutsSettled([]), false);
});

test('moveLayouts: only the layouts of frames where nothing arrived count (a tile mounted, a cover loaded and the frame after are the drag asking for content, not the strip moving)', () => {
  const f = (delta, dirty = false) => ({ delta, dirty });
  assert.equal(moveLayouts([f(0), f(0), f(0)]), 0);
  assert.equal(moveLayouts([f(0), f(1, true), f(1), f(0)]), 0, 'the frame of the arrival and the next one are excluded');
  assert.equal(moveLayouts([f(0), f(1, true), f(0), f(0), f(1)]), 1, 'a layout in a quiet frame counts');
  assert.equal(moveLayouts([f(1), f(1), f(1)]), 3, 'three layouts with nothing arriving is the strip laying out');
  assert.equal(moveLayouts([f(2, true), f(0)]), 0);
  assert.equal(moveLayouts([]), 0);
});

// ---- UI-40: the home:system scenario's judges (VS1-VS9, VS14) ----
const sb = (left, top, w, h) => ({ left, top, right: left + w, bottom: top + h, width: w, height: h });
/** A bar with the System button at a window: `text` is the visible value, `textWidth` its width in design px times u. */
function sysBarFixture(W, H, { text = 'System: All', value = 'All', textWidth = 127.4, avail = null } = {}) {
  const u = Math.max(0.7, Math.min(W / 1920, H / 1080));
  const sx = W * 0.05, sy = H * 0.05, h = 56 * u;
  const search = sb(W - sx - 16 * u - 120 * u - 8 * u - 112 * u - 8 * u - 56 * u + 56 * u, sy, 56 * u, h);
  const sysW = Math.min(340 * u, 64 * u + textWidth * u, avail ?? Infinity);
  const system = sb(search.left - 8 * u - sysW, sy, sysW, h);
  const cut = 64 * u + textWidth * u > sysW + 0.5;
  return {
    win: { width: W, height: H }, u, bar: sb(sx, sy, W - 2 * sx, h),
    back: sb(sx, sy, 150 * u, h), tabs: [sb(sx + 200 * u, sy, 100 * u, h), sb(sx + 308 * u, sy, 100 * u, h)],
    system: { box: system, text, label: `System: ${value}`, aria: `System: ${value}`, textWidth: textWidth * u, valScroll: cut ? (textWidth + 20) * u : textWidth * u, valClient: cut ? textWidth * u : textWidth * u, title: cut ? value : null, radius: 28 * u },
    search: { box: search }, settings: { box: sb(search.right + 8 * u, sy, 56 * u, h) }, clock: { box: sb(search.right + 8 * u + 56 * u + 16 * u, sy, 100 * u, h) },
  };
}

test('homeSystemBarProblems: All and a short name are right at the three windows (VS1 VS2 VS3 VS5)', () => {
  for (const [W, H] of [[1920, 1080], [1280, 800], [1000, 640]]) {
    assert.deepEqual(homeSystemBarProblems(sysBarFixture(W, H)), [], `All ${W}x${H}`);
    assert.deepEqual(homeSystemBarProblems(sysBarFixture(W, H, { text: 'Neo Geo', value: 'Neo Geo', textWidth: 71 })), [], `Neo Geo ${W}x${H}`);
  }
});

test('homeSystemBarProblems: a cut value has an ellipsis and a title; an uncut one has no title; the limits are 96u and 340u', () => {
  const tight = sysBarFixture(1000, 640, { text: 'PC (Windows)', value: 'PC (Windows)', textWidth: 163, avail: 150 });
  assert.deepEqual(homeSystemBarProblems(tight), []);
  const noTitle = structuredClone(tight);
  noTitle.system.title = null;
  assert.match(homeSystemBarProblems(noTitle).join(';'), /title/);
  const spurious = sysBarFixture(1280, 800);
  spurious.system.title = 'All';
  assert.match(homeSystemBarProblems(spurious).join(';'), /title/);
  const wide = sysBarFixture(1280, 800);
  wide.system.box = sb(wide.system.box.right - 260, wide.system.box.top, 260, wide.system.box.height);
  assert.match(homeSystemBarProblems(wide).join(';'), /340u|wide/);
});

test('homeSystemBarProblems: wrong order, collision, a visible prefix on a system, a wrong accessible name are each named', () => {
  const swap = sysBarFixture(1280, 800);
  swap.system.box = sb(swap.search.box.right + 10, swap.system.box.top, swap.system.box.width, swap.system.box.height);
  assert.match(homeSystemBarProblems(swap).join(';'), /order|before Search/);
  const hit = sysBarFixture(1280, 800);
  hit.tabs[1] = sb(hit.system.box.left - 20, hit.tabs[1].top, 100, hit.tabs[1].height);
  assert.match(homeSystemBarProblems(hit).join(';'), /tab/);
  const prefix = sysBarFixture(1280, 800, { text: 'System: Neo Geo', value: 'Neo Geo', textWidth: 120 });
  assert.match(homeSystemBarProblems(prefix).join(';'), /prefix|text/);
  const name = sysBarFixture(1280, 800);
  name.system.aria = 'All';
  assert.match(homeSystemBarProblems(name).join(';'), /accessible name/);
  const gap = sysBarFixture(1280, 800);
  gap.system.box = sb(gap.system.box.left - 12, gap.system.box.top, gap.system.box.width, gap.system.box.height);
  assert.match(homeSystemBarProblems(gap).join(';'), /Search/);
});

function sysMenuFixture(W, H, rows = [['All', 12], ['Neo Geo', 3], ['PlayStation', 2]], value = null) {
  const u = Math.max(0.7, Math.min(W / 1920, H / 1080));
  const sx = W * 0.05, sy = H * 0.05;
  const barBottom = sy + 56 * u;
  const right = W - sx - 400 * u;
  const top = barBottom + 8 * u;
  const rowBoxes = [];
  let y = top + 8 * u;
  rows.forEach(([name, count], i) => {
    rowBoxes.push({ name, count: String(count), checked: (value ?? 'All') === name, box: sb(right - 400 * u + 8 * u, y, 384 * u, 56 * u), cntRight: right - 8 * u - 16 * u - 24 * u - 12 * u, tickLeft: right - 8 * u - 16 * u - 24 * u });
    y += 56 * u + (i === 0 ? 13 * u : 0);
  });
  return {
    win: { width: W, height: H }, u, sx, sy, bar: { bottom: barBottom }, button: { right }, value: value ?? 'All',
    menu: { box: sb(right - 400 * u, top, 400 * u, y - top + 8 * u), radius: 20 * u, padding: 8 * u }, rows: rowBoxes, seps: [{ height: 1, marginTop: 6 * u, marginBottom: 6 * u }],
    veil: sb(0, barBottom, W, H - barBottom), expected: rows.map(([name, count]) => ({ name, count: String(count) })), role: 'menu', focusName: value ?? 'All',
  };
}

test('homeSystemMenuProblems: a right menu at the three windows has no problem (VS6 VS7 VS8 VS9)', () => {
  for (const [W, H] of [[1920, 1080], [1280, 800], [1000, 640]]) {
    assert.deepEqual(homeSystemMenuProblems(sysMenuFixture(W, H)), [], `${W}x${H}`);
    assert.deepEqual(homeSystemMenuProblems(sysMenuFixture(W, H, undefined, 'Neo Geo')), [], `chosen ${W}x${H}`);
  }
});

test('homeSystemMenuProblems: wrong rows, a missing check, two checks, a misplaced box, a veil over the bar, the wrong focus are each named', () => {
  const rows = sysMenuFixture(1280, 800);
  rows.rows[1].name = 'Genesis';
  assert.match(homeSystemMenuProblems(rows).join(';'), /Genesis|rows/);
  const none = sysMenuFixture(1280, 800);
  none.rows[0].checked = false;
  assert.match(homeSystemMenuProblems(none).join(';'), /checked/);
  const two = sysMenuFixture(1280, 800);
  two.rows[1].checked = true;
  assert.match(homeSystemMenuProblems(two).join(';'), /checked/);
  const place = sysMenuFixture(1280, 800);
  place.menu.box = sb(place.menu.box.left + 30, place.menu.box.top, place.menu.box.width, place.menu.box.height);
  assert.match(homeSystemMenuProblems(place).join(';'), /right edge/);
  const veil = sysMenuFixture(1280, 800);
  veil.veil = sb(0, 0, 1280, 800);
  assert.match(homeSystemMenuProblems(veil).join(';'), /veil/);
  const focus = sysMenuFixture(1280, 800);
  focus.focusName = 'PlayStation';
  assert.match(homeSystemMenuProblems(focus).join(';'), /focus/);
  const count = sysMenuFixture(1280, 800);
  count.rows[2].count = '9';
  assert.match(homeSystemMenuProblems(count).join(';'), /count|rows/);
  const col = sysMenuFixture(1280, 800);
  col.rows[2].cntRight += 5;
  assert.match(homeSystemMenuProblems(col).join(';'), /column|aligned/);
});

test('UI-40: home:system is a scenario, with the id home-system', () => {
  assert.ok(listScenarios().includes('home:system'));
  assert.equal(expandScenarios(['home:system']).list[0].id, 'home-system');
});

// ---- PC-QUICKEXIT-1: the quick-exit card on the real page (screen spec 8) ----
import { quickExitHash, quickExitProblems } from './ui-shots.lib.mjs';

test('PC-QUICKEXIT-1: the quick-exit scenarios are registered with their ids and boot on the mock payload', () => {
  const names = ['library:quick-exit', 'library:quick-exit:generic', 'library:quick-exit:steam', 'library:quick-exit:long', 'home:quick-exit', 'home:quick-exit:long'];
  for (const n of names) assert.ok(listScenarios().includes(n), n);
  const list = expandScenarios(names).list;
  assert.deepEqual(list.map((s) => s.id), ['library-quick-exit', 'library-quick-exit-generic', 'library-quick-exit-steam', 'library-quick-exit-long', 'home-quick-exit', 'home-quick-exit-long']);
  assert.deepEqual(list.map(quickExitHash), ['quickexit=onlinefix', 'quickexit=unknown', 'quickexit=steam', 'quickexit=long', 'quickexit=onlinefix', 'quickexit=long']);
  assert.equal(bootUrl('http://x', list[0]), 'http://x/#library,quickexit=onlinefix');
  assert.equal(bootUrl('http://x', list[4]), 'http://x/#home,quickexit=onlinefix');
  // the other scenarios boot as before
  assert.equal(quickExitHash({ kind: 'home', tab: 'open' }), null);
  assert.equal(bootUrl('http://x', { kind: 'home', tab: 'open' }), 'http://x/#library');
});

const qxBox = (left, top, width, height) => ({ left, top, right: left + width, bottom: top + height, width, height });
const a11y = { role: 'status', ariaLive: 'polite', dismiss: 'Dismiss', focusKept: true, overflowX: [0, 0, 0, 0] };

test('PC-QUICKEXIT-1: the judge of the corner card (VQ-1, VQ-2, VQ-3, VQ-26, VQ-34, VQ-35)', () => {
  const win = { width: 1280, height: 800 };
  assert.deepEqual(quickExitProblems({ home: false, win, card: qxBox(880, 551, 380, 229), ...a11y }), []);
  assert.deepEqual(quickExitProblems({ home: false, win: { width: 720, height: 800 }, card: qxBox(320, 551, 380, 229), ...a11y }), []);
  assert.deepEqual(quickExitProblems({ home: false, win: { width: 400, height: 800 }, card: qxBox(20, 400, 360, 380), ...a11y }), []);
  const bad = quickExitProblems({ home: false, win, card: qxBox(860, 540, 390, 229), role: 'alert', ariaLive: 'assertive', dismiss: 'Close', focusKept: false, overflowX: [0, 3, 0, 0] });
  for (const re of [/right/, /bottom/, /width/, /role/, /aria-live/, /Dismiss/, /focus/, /scrolls sideways/]) assert.ok(bad.some((p) => re.test(p)), String(re));
});

test('PC-QUICKEXIT-1: the judge of the Home card (VQ-15, VQ-16, VQ-18, VQ-19)', () => {
  const u = 0.7;
  const win = { width: 1280, height: 800 };
  const play = qxBox(64, 625.6, 200, 70);
  const card = qxBox(64, 625.6 - 16.8 - 194.5, 532, 194.5);
  const others = { more: qxBox(280, 625.6, 70, 70), panel: qxBox(820, 300, 400, 400), frame: qxBox(64, 104, 144, 143), bar: qxBox(0, 0, 1280, 60) };
  const ok = { home: true, win, u, card, play, slot: 532, ...others, ...a11y };
  assert.deepEqual(quickExitProblems(ok), []);
  const moved = quickExitProblems({ ...ok, card: qxBox(100, 300, 600, 340) });
  for (const re of [/left/, /bottom/, /width/, /Play/]) assert.ok(moved.some((p) => re.test(p)), String(re));
  const high = quickExitProblems({ ...ok, card: qxBox(64, 200, 532, 625.6 - 16.8 - 200) });
  assert.ok(high.some((p) => /frame/.test(p)), 'over the selection frame');
});

// ---- PC-QUICKEXIT-1 r2 (DEF-QEXIT-01): a toast over the corner card (screen spec 2.3, VQ-13, VQ-14) ----
import { quickExitToastProblems } from './ui-shots.lib.mjs';

test('PC-QUICKEXIT-1: library:quick-exit:toast is a scenario, with its id, booting on the OnlineFix payload', () => {
  assert.ok(listScenarios().includes('library:quick-exit:toast'));
  const [sc] = expandScenarios(['library:quick-exit:toast']).list;
  assert.equal(sc.id, 'library-quick-exit-toast');
  assert.equal(bootUrl('http://x', sc), 'http://x/#library,quickexit=onlinefix');
});

test('PC-QUICKEXIT-1: the judge of a toast over the corner card (VQ-13, VQ-14)', () => {
  const card = qxBox(880, 564, 380, 216);
  assert.deepEqual(quickExitToastProblems({ card, toast: qxBox(880, 564 - 10 - 60, 380, 60) }), []);
  assert.deepEqual(quickExitToastProblems({ card, toast: qxBox(880.5, 564 - 10.8 - 60, 379.5, 60) }), []);
  // DEF-QEXIT-01 as found: the toast lies on the card's last 60 px
  const found = quickExitToastProblems({ card, toast: qxBox(880, 720, 380, 60) });
  assert.ok(found.some((p) => /VQ-13/.test(p)), found.join('; '));
  const shifted = quickExitToastProblems({ card, toast: qxBox(870, 494, 380, 60) });
  assert.ok(shifted.some((p) => /VQ-14/.test(p)), shifted.join('; '));
  assert.ok(quickExitToastProblems({ card, toast: null }).some((p) => /no toast/.test(p)));
});

// ---- STEAM-1 slice 2: Steam games in the library (screen spec docs/03-design/STEAM-1/screen-spec.md 9) ----

test('STEAM-1 slice 2: the Steam game menu scenarios are registered and boot on the mock with Steam games', () => {
  const names = ['library:menu:steam-game', 'library:menu:steam-updating'];
  for (const n of names) assert.ok(listScenarios().includes(n), n);
  const list = expandScenarios(names).list;
  assert.deepEqual(list.map((s) => s.id), ['library-menu-steam-game', 'library-menu-steam-updating']);
  for (const sc of list) assert.equal(bootUrl('http://x', sc), 'http://x/#library,steamgames');
  // every other scenario boots without Steam games (VST-1: no Steam text without a Steam setup)
  const [plain] = expandScenarios(['library:menu:normal']).list;
  assert.equal(bootUrl('http://x', plain), 'http://x/#library');
});

test('STEAM-1 slice 2 review: the Home and details scenarios of Steam games are registered and boot on the Steam games mock', () => {
  const names = ['home:steam-game', 'home:steam-updating', 'library:details:steam-game', 'library:details:steam-updating'];
  for (const n of names) assert.ok(listScenarios().includes(n), n);
  const list = expandScenarios(names).list;
  assert.deepEqual(list.map((s) => s.id), ['home-steam-game', 'home-steam-updating', 'library-details-steam-game', 'library-details-steam-updating']);
  assert.deepEqual(list.map((s) => bootUrl('http://x', s)), ['http://x/#home,steamgames', 'http://x/#home,steamgames', 'http://x/#library,steamgames', 'http://x/#library,steamgames']);
});

// ---- STEAM-1 slice 1 (screen spec docs/03-design/STEAM-1/screen-spec.md 9, 9.1) ----
import { steamHash, steamMenuProblems, steamDialogProblems, steamGroupProblems } from './ui-shots.lib.mjs';

test('STEAM-1: the slice-1 scenarios exist, boot on the mock state they need, and are saved by name', () => {
  const names = ['library:menu:steam-setup', 'library:menu:steam-open', 'steam:intro', 'steam:working', 'steam:engine', 'steam:signin', 'steam:ready', 'steam:failed', 'settings:data:steam', 'settings:data:steam-confirm'];
  for (const n of names) assert.ok(listScenarios().includes(n), n);
  const plan = expandScenarios(names);
  assert.equal(plan.error, undefined);
  const by = Object.fromEntries(plan.list.map((s) => [s.name, s]));
  assert.equal(by['steam:intro'].kind, 'steam');
  assert.equal(by['steam:intro'].id, 'steam-intro');
  assert.equal(outputPath(by['steam:failed'], { item: 'STEAM-1', out: null }), 'docs/03-design/STEAM-1/real/steam-failed.png');
  assert.equal(outputPath(by['library:menu:steam-open'], { item: 'STEAM-1', out: null }), 'docs/03-design/STEAM-1/real/library-menu-steam-open.png');
  assert.equal(steamHash(by['library:menu:steam-setup']), 'steam=notSetUp');
  assert.equal(steamHash(by['library:menu:steam-open']), 'steam=stopped');
  assert.equal(steamHash(by['steam:intro']), 'steam=notSetUp');
  assert.equal(steamHash(by['steam:working']), 'steam=working');
  assert.equal(steamHash(by['steam:engine']), 'steam=engine40');
  assert.equal(steamHash(by['steam:signin']), 'steam=signedOut');
  assert.equal(steamHash(by['steam:ready']), 'steam=ready');
  assert.equal(steamHash(by['steam:failed']), 'steam=failed-noWindow');
  assert.equal(steamHash(by['settings:data:steam']), 'steam=stopped');
  assert.equal(steamHash({ kind: 'settings', tab: 'data', variant: null }), null);
  assert.equal(bootUrl('http://x', by['steam:intro']), 'http://x/#library,steam=notSetUp');
  assert.equal(bootUrl('http://x', by['settings:data:steam-confirm']), 'http://x/#library,steam=stopped');
});

test('STEAM-1 VST-2/VST-3/VST-5: steamMenuProblems wants the 4th row after the Windows row, its text and the same anatomy', () => {
  const row = { height: 37, paddingTop: 9, paddingLeft: 10, fontSize: 13, gap: 10, icon: 16 };
  const ok = { index: 3, prev: 'Install a Windows game…', text: 'Set up Steam…', wanted: 'Set up Steam…', steam: row, windows: row };
  assert.deepEqual(steamMenuProblems(ok), []);
  assert.equal(steamMenuProblems({ ...ok, index: 4 }).length, 1);
  assert.equal(steamMenuProblems({ ...ok, prev: 'Link a folder…' }).length, 1);
  assert.equal(steamMenuProblems({ ...ok, text: 'Open Steam' }).length, 1);
  assert.equal(steamMenuProblems({ ...ok, steam: { ...row, height: 40 } }).length, 1);
  assert.equal(steamMenuProblems({ ...ok, steam: { ...row, fontSize: 13.4 } }).length, 0, '+/- 0.5');
  assert.deepEqual(steamMenuProblems({ ...ok, index: -1 }), ['the Steam row is missing from the Add games menu']);
});

test('STEAM-1 VST-8..VST-17, VST-19, VST-28: steamDialogProblems', () => {
  const win = { width: 1280, height: 800 };
  const box = { left: 400, right: 880, top: 200, bottom: 600, width: 480, height: 400 };
  const ok = {
    win, box, padding: '24px', radius: '14px', blur: 'none', scrollX: 0,
    chip: { left: 425, top: 225, width: 36, height: 36, right: 461 }, title: { left: 473, font: '600 18px' },
    lefts: [425, 425], rights: [855, 840],
    buttons: [{ height: 36, radius: 10, right: 855, left: 700, font: '600 13px' }, { height: 36, radius: 10, right: 690, left: 600, font: '600 13px' }],
    focus: 'Set up Steam', wantedFocus: 'Set up Steam', steps: null, wantedSteps: null,
  };
  assert.deepEqual(steamDialogProblems(ok), []);
  assert.equal(steamDialogProblems({ ...ok, box: { ...box, width: 500, right: 900 } }).length >= 1, true, 'width');
  assert.ok(steamDialogProblems({ ...ok, box: { ...box, top: 100, bottom: 500 } }).some((p) => p.includes('centre')));
  assert.ok(steamDialogProblems({ ...ok, padding: '22px' }).some((p) => p.includes('padding')));
  assert.ok(steamDialogProblems({ ...ok, blur: 'blur(4px)' }).some((p) => p.includes('blur')));
  assert.ok(steamDialogProblems({ ...ok, focus: 'Cancel' }).some((p) => p.includes('focus')));
  assert.ok(steamDialogProblems({ ...ok, lefts: [425, 430] }).some((p) => p.includes('left')));
  assert.ok(steamDialogProblems({ ...ok, buttons: [{ ...ok.buttons[0], right: 850 }, ok.buttons[1]] }).some((p) => p.includes('last button')));
  assert.ok(steamDialogProblems({ ...ok, buttons: [{ ...ok.buttons[0], height: 40 }, ok.buttons[1]] }).some((p) => p.includes('36')));
  assert.ok(steamDialogProblems({ ...ok, scrollX: 3 }).some((p) => p.includes('sideways')));
  assert.ok(steamDialogProblems({ ...ok, chip: { ...ok.chip, left: 430 } }).some((p) => p.includes('chip')));
  // DEF-STEAM1-02 (VST-20, VST-25): the current and the failed step label are drawn in --text
  const text = 'rgb(232, 234, 240)';
  assert.deepEqual(steamDialogProblems({ ...ok, textColor: text, stepColors: [text] }), []);
  assert.ok(steamDialogProblems({ ...ok, textColor: text, stepColors: ['rgb(139, 147, 167)'] }).some((p) => p.includes('--text')));
  const steps = ['a', 'b', 'c', 'd', 'e'];
  assert.deepEqual(steamDialogProblems({ ...ok, steps, wantedSteps: steps }), []);
  assert.ok(steamDialogProblems({ ...ok, steps: steps.slice(0, 4), wantedSteps: steps }).some((p) => p.includes('steps')));
  // narrow: 720 -> 480, 400 -> 360
  assert.deepEqual(steamDialogProblems({ ...ok, win: { width: 400, height: 800 }, box: { left: 20, right: 380, top: 200, bottom: 600, width: 360, height: 400 }, chip: { ...ok.chip, left: 45, right: 81 }, title: { left: 93, font: '600 18px' }, lefts: [45], rights: [355], buttons: [{ ...ok.buttons[0], right: 355 }] }), []);
});

test('STEAM-1 VST-63/VST-64: steamGroupProblems wants the title, the hint, the row label and a button like Clean', () => {
  const btn = { height: 30, padding: '0px 14px', radius: '9px', font: '600 12px' };
  const ok = { header: 'Steam', hint: 'Steam for Windows and the games it installed. To remove one game, use “Uninstall in Steam…” in the game’s menu.', label: 'Steam', wantedLabel: 'Steam', button: 'Remove Steam…', remove: btn, clean: btn };
  assert.deepEqual(steamGroupProblems(ok), []);
  assert.equal(steamGroupProblems({ ...ok, header: 'STEAM (WITH ITS GAMES)' }).length, 1);
  assert.equal(steamGroupProblems({ ...ok, button: 'Clean' }).length, 1);
  assert.equal(steamGroupProblems({ ...ok, remove: { ...btn, height: 34 } }).length, 1);
  assert.deepEqual(steamGroupProblems({ ...ok, clean: null }), [], 'no Clean button to compare with: not judged');
  assert.deepEqual(steamGroupProblems({ ...ok, header: null }), ['the Steam group is missing from Disk space']);
});

// APP-IMPORTS-1: a real-page scenario fails when the page threw an uncaught error (Runtime.exceptionThrown)
test('pageErrorProblems: none for no events; one line per uncaught error, with the message and where it was thrown', async () => {
  const { pageErrorProblems } = await import('./ui-shots.lib.mjs');
  assert.deepEqual(pageErrorProblems([]), []);
  assert.deepEqual(pageErrorProblems(undefined), []);
  const ref = { exceptionDetails: { text: 'Uncaught', url: 'http://127.0.0.1:5/assets/index-abc.js', lineNumber: 11, columnNumber: 40, exception: { description: 'ReferenceError: onPreparing is not defined\n    at http://127.0.0.1:5/assets/index-abc.js:12:41' } } };
  const got = pageErrorProblems([ref]);
  assert.equal(got.length, 1);
  assert.match(got[0], /uncaught page error/);
  assert.match(got[0], /ReferenceError: onPreparing is not defined/);
  assert.match(got[0], /index-abc\.js:12:41/);
  assert.doesNotMatch(got[0], /\n/, 'one line per error (only the first line of the stack)');
  // a rejected promise nobody handled, with no exception object: the text is used
  const rej = pageErrorProblems([{ exceptionDetails: { text: 'Uncaught (in promise) boom', url: '', lineNumber: 0, columnNumber: 0 } }]);
  assert.match(rej[0], /Uncaught \(in promise\) boom/);
  assert.equal(pageErrorProblems([ref, ref]).length, 2);
});

// ---- DOCREF-RESHOOT-1: the three pictures of docs/03-design/UI.md that had no scenario ----

test('DOCREF-RESHOOT-1: home:empty, cores and controls exist, boot on their own page and are saved by name', () => {
  const names = ['home:empty', 'cores', 'controls'];
  for (const n of names) assert.ok(listScenarios().includes(n), n);
  const { list, error } = expandScenarios(names);
  assert.equal(error, undefined);
  assert.deepEqual(list.map((s) => [s.kind, s.id]), [['home', 'home-empty'], ['page', 'cores'], ['page', 'controls']]);
  assert.deepEqual(list.map((s) => bootUrl('http://x', s)), ['http://x/#home,empty', 'http://x/#cores', 'http://x/#controls']);
  assert.equal(outputPath(list[1], { item: null, out: 'docs/assets/images' }), 'docs/assets/images/cores.png');
  assert.match(expandScenarios(['cores:nope']).error, /cores:nope/);
});

test('DOCREF-RESHOOT-1: homeEmptyProblems wants the Welcome alone on the window, its first button focused, nothing cut or overlapping', async () => {
  const { homeEmptyProblems } = await import('./ui-shots.screens.mjs');
  const box = (what, l, t, r, b) => ({ what, left: l, top: t, right: r, bottom: b });
  const ok = { win: { width: 1280, height: 800 }, title: 'Welcome to vuretro', asides: 0, focusFirst: true, boxes: [box('title', 400, 300, 880, 345), box('Import ROMs…', 200, 450, 400, 500), box('Import a folder…', 411, 450, 620, 500)] };
  assert.deepEqual(homeEmptyProblems(ok), []);
  assert.deepEqual(homeEmptyProblems({ ...ok, title: 'No games yet' }), ['the title is "No games yet" (wanted "Welcome to vuretro")']);
  assert.deepEqual(homeEmptyProblems({ ...ok, asides: 1 }), ['the sidebar is on screen with the Welcome']);
  assert.deepEqual(homeEmptyProblems({ ...ok, focusFirst: false }), ['the focus is not on the first Welcome button']);
  assert.deepEqual(homeEmptyProblems({ ...ok, boxes: [ok.boxes[0]] }), ['the Welcome has no buttons']);
  assert.deepEqual(homeEmptyProblems({ ...ok, boxes: [...ok.boxes, box('Try the demo', 1200, 450, 1300, 500)] }), ['"Try the demo" is cut by the window']);
  assert.deepEqual(homeEmptyProblems({ ...ok, boxes: [...ok.boxes, box('Try the demo', 600, 450, 700, 500)] }), ['"Import a folder…" and "Try the demo" overlap']);
});

test('DOCREF-RESHOOT-1: pageProblems wants the heading, the current sidebar with its Home row and lit tile, content, and no sideways scroll', async () => {
  const { pageProblems } = await import('./ui-shots.screens.mjs');
  const ok = { heading: 'Controls', wanted: 'Controls', homeRow: 'Home screen', activeTile: 'Controls', tile: 'Controls', blocks: 4, overflowX: 0 };
  assert.deepEqual(pageProblems(ok), []);
  assert.deepEqual(pageProblems({ ...ok, heading: null }), ['the page heading is "null" (wanted "Controls")']);
  assert.deepEqual(pageProblems({ ...ok, homeRow: null }), ['the sidebar has no "Home screen" row']);
  assert.deepEqual(pageProblems({ ...ok, activeTile: 'Cores' }), ['the lit sidebar tile is "Cores" (wanted "Controls")']);
  assert.deepEqual(pageProblems({ ...ok, blocks: 0 }), ['the page has no content cards']);
  assert.deepEqual(pageProblems({ ...ok, overflowX: 12 }), ['the page scrolls sideways by 12 px']);
  // the backend sends renderer_ready true for every 2D system (crates/core/src/model.rs), and so does the mock (DEF-RESHOOT-01)
  assert.deepEqual(pageProblems({ ...ok, statuses: ['Ready', 'BIOS missing', 'Off'] }), []);
  assert.deepEqual(pageProblems({ ...ok, statuses: ['Ready', '3D not supported yet'] }), ['a 2D system reads "3D not supported yet"']);
});

test('DEF-RESHOOT-01: the page scenarios show the mock as it is, with no renderer_ready workaround', async () => {
  assert.equal('RENDERER_DEFAULT' in (await import('./ui-shots.screens.mjs')), false);
});

// ---- REN-04: the card about the graphics parts (screen spec docs/03-design/REN-04/screen-spec.md 3) ----
import { graphicsCardProblems } from './ui-shots.lib.mjs';

test('REN-04: the three scenarios are registered and boot on the Play of the mock', () => {
  const names = ['library:quick-exit:dxvk', 'library:quick-exit:parts', 'home:quick-exit:dxvk'];
  for (const n of names) assert.ok(listScenarios().includes(n), n);
  const list = expandScenarios(names).list;
  assert.deepEqual(list.map((s) => s.id), ['library-quick-exit-dxvk', 'library-quick-exit-parts', 'home-quick-exit-dxvk']);
  assert.deepEqual(list.map((s) => bootUrl('http://x', s)), ['http://x/#library,quickexit=dxvk', 'http://x/#library,quickexit=parts', 'http://x/#home,quickexit=dxvk']);
});

test('REN-04: graphicsCardProblems names each rule that is broken (V2, V5, V6)', () => {
  const want = { title: 'T: a', body: 'b' };
  const ok = { ...want, cards: 1, after: 200, buttons: ['Dismiss'], rows: 0, cut: [0, 0], sameFocus: true };
  assert.deepEqual(graphicsCardProblems(ok, want), []);
  const bad = graphicsCardProblems({ title: 'T', body: 'c', cards: 2, after: 1200, buttons: ['Show in folder', 'Dismiss'], rows: 1, cut: [0, 4], sameFocus: false }, want);
  for (const p of [/2 cards/, /1200 ms/, /title/, /body/, /buttons/, /log row/, /cut/, /focus/]) assert.ok(bad.some((b) => p.test(b)), String(p));
  assert.equal(bad.length, 8);
});

test('no script of ours starts Chrome with the keychain of the person', () => {
  const root = new URL('../', import.meta.url);
  const designs = readdirSync(new URL('docs/03-design/', root)).map((d) => `docs/03-design/${d}/render-mockup.sh`);
  for (const f of ['scripts/ui-shots.mjs', ...designs.filter((d) => existsSync(new URL(d, root)))]) {
    const starts = readFileSync(new URL(f, root), 'utf8').split('--headless=new').slice(1);
    assert.ok(starts.length > 0, f);
    for (const s of starts) assert.ok(s.slice(0, 200).includes('--use-mock-keychain'), f);
  }
});
