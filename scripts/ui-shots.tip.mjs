// The measured part of the rail scenarios of scripts/ui-shots.mjs: UI-03 (no bare count, C1-C4) and UI-05 (tooltips, T1-T13),
// criteria in docs/work/design/UI-03/screen-spec.md. It drives the page like a person (real mouse and key events over the
// DevTools protocol); the pure judgements are in ui-shots.lib.mjs and are unit-tested there.
import { expectedRailTip, railAlignProblems, railCountProblems, expandedCountProblems, tipProblems, tipContrastProblems, tipShiftProblems, tipTimingProblems } from './ui-shots.lib.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Installed once per page: small readers of the rail, so the Node side stays short.
export const PROBE = `(() => {
  const vis = (e) => { const r = e.getBoundingClientRect(); const cs = getComputedStyle(e); return r.width > 0 && r.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden'; };
  const box = (r) => ({ left: r.left, top: r.top, right: r.right, bottom: r.bottom });
  const TILE = { Cores: 'Cores & BIOS', Controls: 'Controls', Macros: 'Macros', Settings: 'Settings, data and backup' };
  const items = () => [...document.querySelectorAll('aside .brand, aside .fold, aside nav button:not(.label), aside .tiles .tile, aside .addbtn')].filter(vis);
  const describe = (i) => {
    const el = items()[i];
    if (el.matches('.brand')) return { name: 'Vuretro: back to the library' };
    if (el.matches('.fold')) return { name: 'Open the sidebar · Ctrl/⌘ B' };
    if (el.matches('.tile')) return { name: TILE[el.querySelector('span').textContent.trim()] };
    if (el.matches('.addbtn')) return { name: 'Add games' };
    if (el.matches('.homerow')) return { name: el.dataset.tip }; // the Home row has no count: its tooltip names the shortcut
    return { name: el.querySelector('.nm').textContent.trim(), count: Number(el.querySelector('small').textContent), off: el.classList.contains('off') };
  };
  const tip = () => document.querySelector('.railtip');
  const shown = () => { const t = tip(); if (!t) return false; const cs = getComputedStyle(t); return cs.visibility !== 'hidden' && Number(cs.opacity) >= 0.95; };
  const gone = () => { const t = tip(); if (!t) return true; const cs = getComputedStyle(t); return cs.visibility === 'hidden' || Number(cs.opacity) === 0 || cs.display === 'none'; };
  const visibleCount = () => [...document.querySelectorAll('.railtip, [role=tooltip]')].filter((t) => { const cs = getComputedStyle(t); return cs.visibility !== 'hidden' && Number(cs.opacity) > 0 && cs.display !== 'none'; }).length;
  // where to put the pointer: the middle of the part of the item that its own list shows
  const point = (i) => {
    const el = items()[i]; let b = box(el.getBoundingClientRect()); const nav = el.closest('nav');
    if (nav) { const n = nav.getBoundingClientRect(); b = { left: Math.max(b.left, n.left), right: Math.min(b.right, n.right), top: Math.max(b.top, n.top), bottom: Math.min(b.bottom, n.bottom) }; }
    return { x: (b.left + b.right) / 2, y: (b.top + b.bottom) / 2, ok: b.bottom > b.top + 2 && b.right > b.left };
  };
  const reveal = (i) => { items()[i].scrollIntoView({ block: 'nearest' }); return true; };
  // T3: the part of the item its own list shows (the whole box for items outside the list)
  const visible = (el) => { const b = box(el.getBoundingClientRect()); const nav = el.closest('nav'); if (!nav) return b; const n = nav.getBoundingClientRect(); return { left: Math.max(b.left, n.left), right: Math.min(b.right, n.right), top: Math.max(b.top, n.top), bottom: Math.min(b.bottom, n.bottom) }; };
  const setScroll = (v) => { document.querySelector('aside nav').scrollTop = v; return document.querySelector('aside nav').scrollTop; };
  // rows the list cuts: seen for at least 6 px, but not whole
  const partial = () => items().map((el, i) => ({ el, i })).filter(({ el }) => { if (!el.closest('nav')) return false; const b = el.getBoundingClientRect(); const v = visible(el); return v.bottom - v.top >= 6 && v.bottom - v.top < b.height - 1; }).map(({ i }) => i);
  const measure = (i) => {
    const el = items()[i]; const t = tip(); if (!t) return null; const r = t.getBoundingClientRect(); const cs = getComputedStyle(t);
    const pe = cs.pointerEvents; t.style.pointerEvents = 'auto';
    const at = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2); const hit = !!at && (at === t || t.contains(at));
    t.style.pointerEvents = '';
    const clippers = [];
    // body's overflow goes to the viewport when html's is visible, and clips nothing that is position: fixed
    const htmlVisible = getComputedStyle(document.documentElement).overflow === 'visible';
    for (let p = t.parentElement; p && p !== document.documentElement; p = p.parentElement) {
      if (p === document.body && htmlVisible) continue;
      const c = getComputedStyle(p);
      if (c.overflowX !== 'visible' || c.overflowY !== 'visible') clippers.push(p.tagName.toLowerCase() + (typeof p.className === 'string' && p.className ? '.' + p.className.split(' ')[0] : '') + ' (overflow ' + c.overflowX + '/' + c.overflowY + ')');
    }
    const tn = t.querySelector('.tn'); const tc = t.querySelector('.tc');
    return { text: t.textContent.replace(/\\s+/g, ' ').trim(), label: el.getAttribute('aria-label'), hasTitle: el.hasAttribute('title'), box: box(r), item: visible(el),
      railRight: document.querySelector('aside').getBoundingClientRect().right, vw: document.documentElement.clientWidth, vh: document.documentElement.clientHeight,
      pointerEvents: pe, hit, clippers, fontSize: parseFloat(cs.fontSize), ariaHidden: t.getAttribute('aria-hidden'),
      colours: { name: { fg: tn ? getComputedStyle(tn).color : '', bg: cs.backgroundColor }, count: tc ? { fg: getComputedStyle(tc).color, bg: cs.backgroundColor } : null },
      transform: cs.transform, transitionDuration: cs.transitionDuration };
  };
  const snap = () => ({ boxes: [...document.querySelectorAll('aside, aside nav, aside .dock, aside button, main')].map((e) => box(e.getBoundingClientRect())), scroll: { w: document.documentElement.scrollWidth, h: document.documentElement.scrollHeight } });
  const iconX = (i) => { const el = items()[i]; return [...document.querySelectorAll('aside nav button:not(.label) svg, aside .tiles .tile svg')].filter((s) => !el.contains(s)).map((s) => { const r = s.getBoundingClientRect(); return (r.left + r.right) / 2; }); };
  const hoveredIconX = (i) => { const s = items()[i].querySelector('svg'); if (!s) return null; const r = s.getBoundingClientRect(); return (r.left + r.right) / 2; };
  const systemIndex = (off) => items().findIndex((e) => e.matches('nav button[style*="--c"]') && e.classList.contains('off') === off);
  const overflows = () => { const n = document.querySelector('aside nav'); return n.scrollHeight > n.clientHeight + 1; };
  const scrollList = () => { const n = document.querySelector('aside nav'); n.scrollTop = n.scrollTop > 5 ? 0 : 12; return true; };
  const active = () => items().indexOf(document.activeElement);
  const isActiveRow = (i) => items()[i].classList.contains('active');
  const railOn = () => document.querySelector('aside').classList.contains('rail');
  window.__probe = { setScroll, partial, items: () => items().length, describe, shown, gone, visibleCount, point, reveal, measure, snap, iconX, hoveredIconX, systemIndex, overflows, scrollList, active, isActiveRow, railOn };
  return true;
})()`;

export function makeDriver(page, size) {
  const P = (call) => page.evaluate(`window.__probe.${call}`);
  const mouse = (type, x, y, extra = {}) => page.send('Input.dispatchMouseEvent', { type, x, y, button: 'none', ...extra });
  const park = () => mouse('mouseMoved', size.w - 40, size.h - 40);
  const click = async (x, y) => {
    await mouse('mouseMoved', x, y);
    await mouse('mousePressed', x, y, { button: 'left', clickCount: 1 });
    await mouse('mouseReleased', x, y, { button: 'left', clickCount: 1 });
  };
  const key = async (name, modifiers = 0) => {
    const code = { Tab: 9, Escape: 27 }[name];
    for (const type of ['rawKeyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type, key: name, code: name, windowsVirtualKeyCode: code, nativeVirtualKeyCode: code, modifiers });
  };
  return { P, mouse, park, click, key };
}

/** C1-C3 (and the system icon of C2) on the rail at rest. Returns problems. */
export async function railRestProblems(page) {
  const m = await page.evaluate(`(() => {
    const rail = document.querySelector('aside.rail');
    const vis = (e) => { const r = e.getBoundingClientRect(); const cs = getComputedStyle(e); return r.width > 0 && r.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden'; };
    const numbers = [...rail.querySelectorAll('*')].filter((e) => vis(e) && [...e.childNodes].some((n) => n.nodeType === 3 && /^\\d+$/.test(n.textContent.trim()))).map((e) => ({ text: e.textContent.trim() }));
    const disp = (e) => getComputedStyle(e).display;
    const hidden = { cnt: [...rail.querySelectorAll('.cnt')].map(disp).find((d) => d !== 'none') ?? 'none', small: [...rail.querySelectorAll('small')].map(disp), nm: [...rail.querySelectorAll('.nm')].map(disp) };
    let rightmostText = 0; const w = document.createTreeWalker(rail, NodeFilter.SHOW_TEXT);
    for (let n = w.nextNode(); n; n = w.nextNode()) {
      if (!n.textContent.trim() || !n.parentElement || !vis(n.parentElement)) continue;
      const rg = document.createRange(); rg.selectNodeContents(n); const r = rg.getBoundingClientRect(); if (r.width > 0) rightmostText = Math.max(rightmostText, r.right);
    }
    const hr = rail.querySelector('.headrow'); const hb = hr.getBoundingClientRect(); const sp = hr.querySelector('.sepline'); const sb = sp && vis(sp) ? sp.getBoundingClientRect() : null;
    const headrow = { height: hb.height, rowCy: (hb.top + hb.bottom) / 2, sep: sb ? { height: sb.height, cy: (sb.top + sb.bottom) / 2, width: sb.width } : null };
    const bs = [...rail.querySelectorAll('nav button:not(.label)')].filter(vis).map((b) => b.getBoundingClientRect()).sort((a, b) => a.top - b.top);
    let maxGap = 0;
    for (let i = 1; i < bs.length; i++) {
      const a = bs[i - 1]; const b = bs[i];
      if (hb.top >= a.bottom - 0.5 && hb.bottom <= b.top + 0.5) maxGap = Math.max(maxGap, hb.top - a.bottom, b.top - hb.bottom); else maxGap = Math.max(maxGap, b.top - a.bottom);
    }
    const bx = (s) => { const r = rail.querySelector(s).getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom }; };
    return { count: { numbers, hidden, rightmostText, headrow, maxGap }, sys: bx('nav .sysico svg') };
  })()`);
  return [...railCountProblems(m.count)];
}

/** C4: the expanded sidebar still shows the Systems heading count. */
export async function expandedCountCheck(page) {
  const m = await page.evaluate(`(() => { const c = document.querySelector('aside .headrow .cnt'); if (!c) return { display: 'none', text: '', expected: 0, width: 0 };
    return { display: getComputedStyle(c).display, text: c.textContent.trim(), expected: document.querySelectorAll('aside nav button[style*="--c"]').length, width: c.getBoundingClientRect().width }; })()`);
  return expandedCountProblems(m);
}

/** C2 for the system icon, next to the existing icons (called with the page's measured list). */
export const railAlign = railAlignProblems;

/** The tooltip scenarios. Returns { problems, notes }. */
export async function runTipChecks(page, sc, size) {
  const bad = [];
  const notes = [];
  const d = makeDriver(page, size);
  const { P } = d;
  await page.evaluate(PROBE);
  if (process.env.TIP_DEBUG) await page.evaluate(`(() => { window.__log = []; const t0 = performance.now(); for (const ty of ['scroll', 'pointerover', 'pointerout', 'pointerdown', 'pointerleave']) document.addEventListener(ty, (e) => window.__log.push(Math.round(performance.now() - t0) + ' ' + ty + ' ' + (e.target.className?.baseVal ?? e.target.className ?? e.target.nodeName)), true); return true; })()`);
  await page.evaluate(`(() => { document.querySelector('aside nav').scrollTop = 0; return true; })()`);
  await d.park();
  await sleep(450);
  const n = await P('items()');
  if (n < 10) bad.push(`only ${n} rail items were found (expected the logo, the fold button, the rows, the tiles and Add games)`);
  const fail = (what, list) => list.forEach((p) => bad.push(`${what}: ${p}`));
  let contrastDone = false;
  const judge = async (i, expected, at) => {
    const m = await P(`measure(${i})`);
    if (!m) { bad.push(`${expected}: there is no tooltip element`); return { colours: {} }; }
    fail(expected, tipProblems({ ...m, expected }));
    if (m.ariaHidden !== 'true') bad.push(`${expected}: the tooltip is not aria-hidden`);
    if (!contrastDone && m.colours.count) { fail('contrast', tipContrastProblems(m.colours)); contrastDone = true; }
    return m;
  };
  const short = !!sc.height;

  if (sc.tip === 'hover') {
    let scrollChecked = false;
    for (let i = 0; i < n; i++) {
      const expected = expectedRailTip(await P(`describe(${i})`));
      if (process.env.TIP_DEBUG) console.error(`  tip ${i}/${n} ${expected}`);
      const fresh = i % 4 === 0 || i === n - 1;
      const t = {};
      let before = null;
      if (fresh) {
        await d.park();
        await sleep(450);
        await P(`reveal(${i})`);
        await d.mouse('mouseMoved', size.w - 41, size.h - 41); // flushes the list's scroll event (see below)
        await sleep(100);
      } else {
        // a scroll event of the list (it hides a pointer tooltip) is only sent with the next frame, which headless Chrome makes when
        // input arrives: a pointer move in the empty page flushes it, then the pointer goes to the item within the 300 ms grace
        await P(`reveal(${i})`);
        await d.park();
        await sleep(60);
      }
      const pt = await P(`point(${i})`);
      if (!pt.ok) { bad.push(`${expected}: no part of the item can be reached by the pointer`); continue; }
      await d.mouse('mouseMoved', pt.x, pt.y);
      if (fresh) {
        await sleep(250);
        t.hidden250 = await P('gone()');
        before = await P('snap()');
        await sleep(350);
        t.shown600 = await P('shown()');
      } else {
        await sleep(100);
        t.neighbour100 = await P('shown()');
        if (process.env.TIP_DEBUG && !t.neighbour100) {
          const st = () => page.evaluate(`(() => { const t = document.querySelector('.railtip'); const c = getComputedStyle(t); return c.opacity + ' ' + c.visibility + ' ' + t.className + ' "' + t.textContent + '" nav.scrollTop=' + document.querySelector('aside nav').scrollTop; })()`);
          console.error(`   at100: ${await st()} pt=${JSON.stringify(pt)}`);
          console.error('   log: ' + JSON.stringify(await page.evaluate('window.__log.splice(0).slice(-12)')));
          await sleep(150);
          console.error(`   at250: ${await st()}`);
          await sleep(400);
          console.error(`   at650: ${await st()}`);
        }
        await sleep(60);
        t.shown600 = null;
      }
      t.maxVisible = await P('visibleCount()');
      if (t.neighbour100 === false || t.shown600 === false) { fail(expected, tipTimingProblems({ ...t, hidden250: t.hidden250 ?? null })); continue; }
      await judge(i, expected);
      if (before) fail(expected, tipShiftProblems(before, await P('snap()')));
      if (short) {
        const xs = await P(`iconX(${i})`);
        xs.filter((x) => Math.abs(x - 32) > 1).forEach((x) => bad.push(`${expected}: another rail icon is at x ${Math.round(x)}, not 32, while the tooltip shows`));
        const hx = await P(`hoveredIconX(${i})`);
        if (hx !== null && Math.abs(hx - 32) > 1) notes.push(`the hovered icon sits at x ${Math.round(hx)} (the existing 2 px hover nudge)`);
        if (!scrollChecked && (await P('overflows()'))) {
          scrollChecked = true;
          await P('scrollList()');
          await sleep(100);
          fail(expected, tipTimingProblems({ goneAfterScroll: await P('gone()') }));
        }
      }
      if ((i + 1) % 4 === 0 || i === n - 1) {
        await d.park();
        await sleep(100);
        fail(expected, tipTimingProblems({ goneAfterLeave: await P('gone()') }));
      }
      if (!short && i === 0) notes.push('list scroll hides the tooltip: checked only in the short window (the list does not scroll at this height)');
    }
    if (short) {
      // DEF-002: rows left half hidden by the 31 px list, hovered as they are (no scrollIntoView), judged against the visible part
      const seenPartial = [];
      for (const st of [10, 20, 40, 70, 100]) {
        await P(`setScroll(${st})`);
        await d.park();
        await sleep(450);
        for (const i of await P('partial()')) {
          const expected = expectedRailTip(await P(`describe(${i})`));
          const pt = await P(`point(${i})`);
          await d.mouse('mouseMoved', pt.x, pt.y);
          await sleep(650);
          if (!(await P('shown()'))) { bad.push(`${expected} (list at ${st}): no tooltip on a half-hidden row`); continue; }
          fail(`${expected} (list at ${st}, half hidden)`, tipProblems({ ...(await P(`measure(${i})`)), expected }));
          seenPartial.push(i);
          await d.park();
          await sleep(450);
        }
      }
      if (!seenPartial.length) bad.push('no half-hidden row was found to hover (the list did not cut any row)');
      notes.push(`${seenPartial.length} half-hidden rows hovered where they were`);
    }
    if (!short) {
      // T6: a click on the item under a shown tooltip works, and hides it
      const k = await P('systemIndex(false)');
      await d.park();
      await sleep(450);
      const pt = await P(`point(${k})`);
      await d.mouse('mouseMoved', pt.x, pt.y);
      await sleep(600);
      const shownBefore = await P('shown()');
      await d.click(pt.x, pt.y);
      await sleep(100);
      if (!shownBefore) bad.push('click test: the tooltip was not shown before the click');
      if (!(await P(`isActiveRow(${k})`))) bad.push('click test: a click on the item under the tooltip did not reach it (the system did not open)');
      fail('click', tipTimingProblems({ goneAfterClick: await P('gone()') }));
      // T10: reduced motion
      await page.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
      await d.park();
      await sleep(450);
      const j = await P('systemIndex(true)');
      const pj = await P(`point(${j})`);
      await d.mouse('mouseMoved', pj.x, pj.y);
      await sleep(650);
      const rm = (await P(`measure(${j})`)) ?? { transitionDuration: 'no tooltip element', transform: 'none' };
      if (!/^0s(, 0s)*$/.test(rm.transitionDuration)) bad.push(`reduced motion: the tooltip's transition-duration is ${rm.transitionDuration}, wanted 0s`);
      if (rm.transform !== 'none') bad.push(`reduced motion: the tooltip has a transform (${rm.transform})`);
      await page.send('Emulation.setEmulatedMedia', { features: [] });
      // T11 (expanded): unfold, rest the pointer on a row for 800 ms, no custom tooltip; fold again
      const fold = await P('point(1)');
      await d.park();
      await d.click(fold.x, fold.y);
      await sleep(700);
      if (await P('railOn()')) bad.push('click test: the fold button did not open the sidebar');
      const row = await page.evaluate(`(() => { const r = document.querySelector('aside nav .grp button').getBoundingClientRect(); return { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }; })()`);
      await d.mouse('mouseMoved', row.x, row.y);
      await sleep(800);
      fail('expanded', tipTimingProblems({ expandedVisible: await P('visibleCount()') }));
      const fold2 = await page.evaluate(`(() => { const r = document.querySelector('aside .fold').getBoundingClientRect(); return { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }; })()`);
      await d.click(fold2.x, fold2.y);
      await sleep(700);
      await d.park();
      if (!(await P('railOn()'))) bad.push('the fold button did not fold the sidebar again');
    }
    // the picture: the pointer rests on a system row
    await d.park();
    await sleep(450);
    const k2 = await P('systemIndex(false)');
    await P(`reveal(${k2})`);
    await sleep(60);
    const p2 = await P(`point(${k2})`);
    await d.mouse('mouseMoved', p2.x, p2.y);
    await sleep(700);
    notes.push(`tooltip rests on "${(await P(`describe(${k2})`)).name}"`);
  } else {
    // keyboard: Tab through the whole rail
    await page.evaluate(`(() => { document.activeElement && document.activeElement.blur(); document.body.focus(); return true; })()`);
    const seen = new Set();
    let last = -1;
    for (let step = 0; step < n + 3; step++) {
      await d.key('Tab');
      await sleep(150);
      const i = await P('active()');
      if (i < 0) {
        if (seen.size) fail('focus leaving', tipTimingProblems({ goneAfterBlur: await P('gone()') }));
        break;
      }
      seen.add(i);
      last = i;
      const expected = expectedRailTip(await P(`describe(${i})`));
      const t = { focus150: await P('shown()'), maxVisible: await P('visibleCount()') };
      fail(expected, tipTimingProblems(t));
      if (!t.focus150) continue;
      await judge(i, expected);
      const during = await P('snap()');
      if (short) {
        const xs = await P(`iconX(${i})`);
        xs.filter((x) => Math.abs(x - 32) > 1).forEach((x) => bad.push(`${expected}: another rail icon is at x ${Math.round(x)}, not 32, while the tooltip shows`));
      }
      if (i !== n - 1) {
        await d.key('Escape');
        await sleep(100);
        fail(expected, tipTimingProblems({ goneAfterEscape: await P('gone()'), focusKept: (await P('active()')) === i }));
        fail(expected, tipShiftProblems(await P('snap()'), during));
      }
    }
    if (seen.size < n) bad.push(`Tab reached ${seen.size} of ${n} rail items`);
    // the picture: the ring and the tooltip together on a system row
    await page.evaluate(`document.querySelectorAll('aside nav button[style*="--c"]')[0].focus()`);
    await sleep(300);
    if (!(await page.evaluate(`document.activeElement.matches(':focus-visible')`))) bad.push('the focused row does not match :focus-visible');
    notes.push(`last item focused by Tab: ${last}`);
  }
  return { problems: bad, notes };
}
