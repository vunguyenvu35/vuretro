// The measured part of the rail hover scenarios of scripts/ui-shots.mjs: UI-06 (the rail has no hover nudge, C1-C8),
// criteria in docs/work/design/UI-06/screen-spec.md. It drives the page like a person (real mouse and key events over the
// DevTools protocol); the pure judgements are in ui-shots.lib.mjs and are unit-tested there.
import { expectedRailTip, tipProblems, railHoverItemProblems, railFillProblems, railCueProblems, expandedNudgeProblems, railStuckProblems } from './ui-shots.lib.mjs';
import { PROBE, makeDriver } from './ui-shots.tip.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Readers for this scenario, next to the tooltip probe (window.__probe) that is installed first.
const HPROBE = `(() => {
  const box = (r) => ({ left: r.left, top: r.top, right: r.right, bottom: r.bottom });
  const sel = 'aside .brand, aside .fold, aside nav button:not(.label), aside .tiles .tile, aside .addbtn';
  const vis = (e) => { const r = e.getBoundingClientRect(); const cs = getComputedStyle(e); return r.width > 0 && r.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden'; };
  const items = () => [...document.querySelectorAll(sel)].filter(vis);
  const iconOf = (el) => el.matches('.brand') ? el.querySelector('.mark') : el.querySelector('svg');
  const state = (i) => { const el = items()[i]; const cs = getComputedStyle(el); return { btn: box(el.getBoundingClientRect()), icon: box(iconOf(el).getBoundingClientRect()), transform: cs.transform, bg: cs.backgroundColor, border: cs.borderTopColor, color: cs.color, filter: cs.filter, width: el.getBoundingClientRect().width, kind: el.matches('.brand') ? 'logo' : el.matches('.tile') ? 'tile' : el.matches('.addbtn') ? 'add' : 'fill' }; };
  const token = (name) => { const e = document.createElement('i'); e.style.color = 'var(' + name + ')'; document.body.append(e); const c = getComputedStyle(e).color; e.remove(); return c; };
  const boxes = () => items().map((el) => box(el.getBoundingClientRect()));
  const railBg = () => { for (let e = document.querySelector('aside'); e; e = e.parentElement) { const c = getComputedStyle(e).backgroundColor; if (!/rgba\\(\\s*\\d+,\\s*\\d+,\\s*\\d+,\\s*0\\s*\\)|transparent/.test(c)) return c; } return 'transparent'; };
  const focusIt = (i) => { items()[i].focus(); return items()[i].matches(':focus-visible'); };
  const blur = () => { document.activeElement && document.activeElement.blur(); return true; };
  // the item under a point, as an index of items()
  const under = (x, y) => { const e = document.elementFromPoint(x, y); const b = e && e.closest(sel); return b ? items().indexOf(b) : -1; };
  const findNav = (name) => items().findIndex((e) => e.matches('nav button') && e.querySelector('.nm')?.textContent.trim() === name);
  const firstSystem = () => items().findIndex((e) => e.matches('nav button[style*="--c"]') && !e.classList.contains('off'));
  const left = (i) => items()[i].getBoundingClientRect().left;
  window.__hp = { token, state, boxes, railBg, focusIt, blur, under, findNav, firstSystem, left };
  return true;
})()`;

/** The rail hover scenarios (C1-C8). Returns { problems, notes }. */
export async function runHoverColumnChecks(page, sc, size) {
  const bad = [];
  const notes = [];
  const d = makeDriver(page, size);
  const { P, mouse, park } = d;
  const H = (call) => page.evaluate(`window.__hp.${call}`);
  await page.evaluate(PROBE);
  await page.evaluate(HPROBE);
  await page.evaluate(`(() => { document.querySelector('aside nav').scrollTop = 0; return true; })()`);
  await park();
  await sleep(450);
  const n = await P('items()');
  if (n < 10) bad.push(`only ${n} rail items were found (expected the logo, the fold button, the rows, the tiles and Add games)`);
  const railBg = await H('railBg()');
  const fills = [];
  const faint = await H(`token('--faint')`);
  const text = await H(`token('--text')`);
  let focusVisible = 0;
  let tipsJudged = 0;

  const ctrlB = async () => {
    for (const type of ['rawKeyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type, key: 'b', code: 'KeyB', windowsVirtualKeyCode: 66, nativeVirtualKeyCode: 66, modifiers: 2 });
    await sleep(700);
  };

  for (let i = 0; i < n; i++) {
    const info = await P(`describe(${i})`);
    const what = info.name;
    await park();
    await sleep(350);
    await P(`reveal(${i})`);
    await mouse('mouseMoved', size.w - 41, size.h - 41);
    await sleep(350);
    const restBoxes = await H('boxes()');
    const rest = await H(`state(${i})`);
    const pt = await P(`point(${i})`);
    if (!pt.ok) { bad.push(`"${what}": no part of the item can be reached by the pointer`); continue; }
    await mouse('mouseMoved', pt.x, pt.y);
    await sleep(300);
    const hover = await H(`state(${i})`);
    const hoverBoxes = await H('boxes()');
    // C5: the tooltip beside the item (judged after the 400 ms delay)
    await sleep(350);
    const expected = expectedRailTip(info);
    const tm = await P(`measure(${i})`);
    if (!tm) bad.push(`"${what}": there is no tooltip after 650 ms of hover`);
    else { tipProblems({ ...tm, expected }).forEach((p) => bad.push(`"${what}": ${p}`)); tipsJudged++; }
    await park();
    await sleep(350);
    const fv = await H(`focusIt(${i})`);
    if (fv) focusVisible++;
    await sleep(300);
    const focus = await H(`state(${i})`);
    const focusBoxes = await H('boxes()');
    await H('blur()');
    const nb = (j) => (j >= 0 && j < restBoxes.length ? { rest: restBoxes[j], hover: hoverBoxes[j], focus: focusBoxes[j] } : null);
    railHoverItemProblems({ what, rest, hover, focus, prev: nb(i - 1), next: nb(i + 1), waiveY: rest.kind === 'logo' }).forEach((p) => bad.push(p));
    if (process.env.HOVER_DEBUG) console.error(`  ${what}: rest icon cx ${((rest.icon.left + rest.icon.right) / 2).toFixed(2)} btn ${rest.btn.left}-${rest.btn.right} w ${rest.width}; hover icon cx ${((hover.icon.left + hover.icon.right) / 2).toFixed(2)} btn ${hover.btn.left}-${hover.btn.right}; bg ${rest.bg} -> ${hover.bg}`);
    if (rest.kind === 'fill' && /^rgba\(0, 0, 0, 0\)$/.test(rest.bg)) fills.push({ what, rest: rest.bg, hover: hover.bg, rail: railBg, width: hover.width });
    else if (rest.kind === 'tile' || rest.kind === 'add') railCueProblems({ what, kind: rest.kind, rest, hover, faint, text }).forEach((p) => bad.push(p));
  }
  if (focusVisible < n) notes.push(`focus-visible matched on ${focusVisible} of ${n} items`);
  for (const f of fills) railFillProblems(f).forEach((p) => bad.push(p));
  if (fills.length) notes.push(`C4 colours: rest ${fills[0].rest}, hover ${fills[0].hover}, rail ${railBg} (${fills.length} rows with a fill)`);
  notes.push(`${n} items hovered and focused, ${tipsJudged} tooltips judged`);

  // scrolling the list while a row is hovered leaves no offset
  if (sc.height) {
    const k = await P('systemIndex(false)');
    await P(`reveal(${k})`);
    await sleep(100);
    const pt = await P(`point(${k})`);
    await mouse('mouseMoved', pt.x, pt.y);
    await sleep(300);
    await P('scrollList()');
    await sleep(400);
    const j = await H(`under(${pt.x}, ${pt.y})`);
    if (j >= 0) {
      const s = await H(`state(${j})`);
      railStuckProblems({ what: (await P(`describe(${j})`)).name, when: 'after the list scrolled under the pointer', cx: (s.icon.left + s.icon.right) / 2, transform: s.transform }).forEach((p) => bad.push(p));
    }
    await park();
    await sleep(350);
  }

  // C8: a click on a hovered item still activates it
  await park();
  await sleep(350);
  const sys = await P('systemIndex(false)');
  await P(`reveal(${sys})`);
  await sleep(100);
  const sp = await P(`point(${sys})`);
  await mouse('mouseMoved', sp.x, sp.y);
  await sleep(300);
  await d.click(sp.x, sp.y);
  await sleep(200);
  if (!(await P(`isActiveRow(${sys})`))) bad.push('click test: a click on a hovered rail row did not open the system');
  await park();
  await sleep(350);

  // C6 and C7: unfold, measure the nudge, then fold and unfold with the pointer resting on a row
  // (x 32 is on a row in the rail and in the expanded sidebar)
  await P('setScroll(0)');
  await ctrlB();
  if (await P('railOn()')) bad.push('fold test: Ctrl+B did not open the sidebar');
  else {
    notes.push('expanded sidebar measured after Ctrl+B');
    const rows = [['All', 'All'], ['a system row', null], ['a collection (Co-op)', 'Co-op']];
    for (const [label, name] of rows) {
      const i = name === null ? await H('firstSystem()') : await H(`findNav(${JSON.stringify(name)})`);
      if (i < 0) { bad.push(`expanded: "${label}" was not found`); continue; }
      await park();
      await sleep(350);
      await P(`reveal(${i})`);
      await sleep(100);
      const rest = await H(`left(${i})`);
      const pt = await P(`point(${i})`);
      await mouse('mouseMoved', pt.x, pt.y);
      await sleep(300);
      const hover = await H(`left(${i})`);
      await park();
      await sleep(300);
      expandedNudgeProblems({ what: label, rest, hover, left: await H(`left(${i})`) }).forEach((p) => bad.push(p));
    }
    await park();
    await sleep(300);
    const i0 = await H('firstSystem()');
    await P(`reveal(${i0})`);
    await sleep(100);
    const y = (await P(`point(${i0})`)).y;
    await mouse('mouseMoved', 32, y);
    await sleep(300);
    for (const when of ['after the fold', 'after the unfold and a second fold']) {
      if (when !== 'after the fold') await ctrlB();
      await ctrlB();
      if (!(await P('railOn()'))) { bad.push(`fold test: Ctrl+B did not fold the sidebar (${when})`); break; }
      await sleep(300);
      const j = await H(`under(32, ${y})`);
      if (j < 0) { bad.push(`fold test: nothing under the pointer ${when}`); continue; }
      const s = await H(`state(${j})`);
      railStuckProblems({ what: (await P(`describe(${j})`)).name, when, cx: (s.icon.left + s.icon.right) / 2, transform: s.transform }).forEach((p) => bad.push(p));
    }
  }
  // the picture: the pointer rests on a system row of the rail
  await park();
  await sleep(350);
  if (!(await P('railOn()'))) await ctrlB();
  await P('setScroll(0)');
  const k2 = await P('systemIndex(false)');
  await P(`reveal(${k2})`);
  await sleep(100);
  const p2 = await P(`point(${k2})`);
  await mouse('mouseMoved', p2.x, p2.y);
  await sleep(700);
  notes.push(`pointer rests on "${(await P(`describe(${k2})`)).name}"`);
  return { problems: bad, notes };
}
