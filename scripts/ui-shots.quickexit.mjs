// PC-QUICKEXIT-1: the quick-exit card on the real page (screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md 8).
// The page boots with `#quickexit=<kind>`; the mock then sends one `game-exited` with a quick exit (ui/src/lib/mock.js).
// The card is measured and judged (quickExitProblems); the variants esc, x and play press a key or a button like a person
// and check that the card goes (VQ-36, VQ-38), so their picture shows the page after it. The variant toast opens Cores & BIOS
// (the card stays: it is not Home), raises the mock's "All cores are up to date" toast and measures it over the card (VQ-13, VQ-14).
import { quickExitProblems, quickExitToastProblems } from './ui-shots.lib.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const MEASURE = `(() => {
  const b = (el) => { if (!el) return null; const r = el.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }; };
  const q = (s) => document.querySelector(s);
  const card = q('.qx');
  const root = getComputedStyle(document.documentElement);
  return {
    win: { width: innerWidth, height: innerHeight },
    card: b(card), x: b(q('.qx .x')),
    role: card.getAttribute('role'), ariaLive: card.getAttribute('aria-live'), dismiss: q('.qx .x')?.getAttribute('aria-label'),
    focusKept: !card.contains(document.activeElement),
    overflowX: ['.title', '.body', '.loglabel', '.path'].map((s) => { const e = q('.qx ' + s); return e ? e.scrollWidth - e.clientWidth : 0; }),
    u: parseFloat(root.getPropertyValue('--home-u')) || 1, slot: parseFloat(root.getPropertyValue('--home-slot')) || 0,
    play: b(q('[data-play]')), more: b(q('[data-more]')), panel: b(q('.panel')), frame: b(q('[data-frame]')), bar: b(q('[data-bar]')),
    playEnabled: !!q('[data-play]') && !q('[data-play]').disabled,
    text: card.innerText.replace(/\\s+/g, ' ').trim(),
    view: q('section.home') ? 'home' : 'library',
  };
})()`;

export async function runQuickExit(page, sc, size, waitFor) {
  const home = sc.kind === 'home';
  await waitFor(page, home ? `!!document.querySelector('section.home [data-play]')` : `[...document.querySelectorAll('.card')].some((c) => c.textContent.includes('Sample Runner'))`, 'the page to load');
  await waitFor(page, `!!document.querySelector('.qx')`, 'the quick-exit card');
  await page.evaluate(`document.fonts.ready.then(() => true)`);
  await sleep(300); // the 200 ms fade
  const m = await page.evaluate(MEASURE);
  const bad = quickExitProblems({ ...m, home });
  if (home && !m.playEnabled) bad.push('Play is not enabled while the card is shown (VQ-46)');
  if (/\[mvk-info\]|warn:seh|err:seh|c0000409|\[S_API FAIL\]|SteamAPI_Init|:\/\//.test(m.text)) bad.push('the card shows raw tool output (VQ-43)');
  // DEF-QEXIT-02: the X is last in the DOM but drawn in row 1, column 3 (screen spec 3.1 / 3.2): its box against the card's
  // top-right corner, +/- 0.5 px. Off Home: border 1 + padding 12 (+ margin 3 on top), 24 x 24; Home: padding 16u, margin -2u, 40u.
  const u = home ? m.u : 1;
  const want = home ? { right: 16 * u, top: 14 * u, size: 40 * u } : { right: 13, top: 16, size: 24 };
  const xr = m.x ? { right: m.card.right - m.x.right, top: m.x.top - m.card.top, w: m.x.width, h: m.x.height } : null;
  if (!xr) bad.push('the X is not drawn');
  else {
    const off = (a, b) => Math.abs(a - b) > 0.5;
    if (off(xr.right, want.right) || off(xr.top, want.top) || off(xr.w, want.size) || off(xr.h, want.size))
      bad.push(`the X is ${xr.w.toFixed(1)} x ${xr.h.toFixed(1)}, ${xr.right.toFixed(1)} px from the card's right and ${xr.top.toFixed(1)} px below its top (wanted ${want.size.toFixed(1)} x ${want.size.toFixed(1)}, ${want.right.toFixed(1)}, ${want.top.toFixed(1)}; row 1, column 3)`);
  }
  if (bad.length) throw new Error(bad.join('; '));
  let note = ` (${size.w}x${size.h}${home ? `, --u ${m.u}` : ''}: card ${m.card.width.toFixed(1)} x ${m.card.height.toFixed(1)} at ${m.card.left.toFixed(1)}, ${m.card.top.toFixed(1)}; X ${m.x.width.toFixed(1)} x ${m.x.height.toFixed(1)} at ${m.x.left.toFixed(1)}, ${m.x.top.toFixed(1)}; place, width, role, focus, wrapping and the X's cell checked)`;

  const gone = () => waitFor(page, `!document.querySelector('.qx')`, 'the card to go', 3000);
  if (sc.variant === 'esc') {
    // VQ-38: the first Escape closes the card and nothing else; on Home the next one goes to the Library (D-5 = A)
    const esc = () => page.evaluate(`(() => { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true; })()`);
    await esc();
    await gone();
    const view = await page.evaluate(`document.querySelector('section.home') ? 'home' : 'library'`);
    if (view !== m.view) throw new Error(`Escape closed the card and also left ${m.view} for ${view}`);
    if (home) {
      await esc();
      await waitFor(page, `!document.querySelector('section.home')`, 'the second Escape to go to the Library');
    }
    note += home ? ' (Escape: the card went, still Home; Escape again: the Library)' : ' (Escape: the card went, still the Library)';
  } else if (sc.variant === 'x') {
    await page.evaluate(`(() => { document.querySelector('.qx .x').click(); return true; })()`);
    await gone();
    note += ' (X pressed: the card went)';
  } else if (sc.variant === 'play') {
    // VQ-36: the card goes when a launch is asked for, before the Playing banner is drawn
    await page.evaluate(`(() => { window.__qxOrder = []; new MutationObserver(() => { const c = !!document.querySelector('.qx'), b = !!document.querySelector('.banner'); window.__qxOrder.push(c + ':' + b); }).observe(document.body, { childList: true, subtree: true }); return true; })()`);
    await page.evaluate(`[...document.querySelectorAll('.card')].find((c) => c.textContent.includes('Sample Runner')).click()`);
    await waitFor(page, `[...document.querySelectorAll('button.btn.primary')].some((b) => /Play/.test(b.textContent))`, 'the Play button of the details');
    await page.evaluate(`[...document.querySelectorAll('button.btn.primary')].find((b) => /Play/.test(b.textContent)).click()`);
    await gone();
    await waitFor(page, `!!document.querySelector('.banner')`, 'the Playing banner');
    const order = await page.evaluate('window.__qxOrder');
    if (order.includes('true:true')) throw new Error('the card and the Playing banner were on the page together');
    note += ' (Play pressed: the card went before the Playing banner came)';
  } else if (sc.variant === 'toast') {
    // VQ-13, VQ-14 (DEF-QEXIT-01): off Home a toast stacks 10 px above the card, in the same 380 px column
    await page.evaluate(`[...document.querySelectorAll('button.tile')].find((b) => b.textContent.trim() === 'Cores').click()`);
    await waitFor(page, `[...document.querySelectorAll('button.btn')].some((b) => b.textContent.trim() === 'Check for updates')`, 'Cores & BIOS');
    await page.evaluate(`[...document.querySelectorAll('button.btn')].find((b) => b.textContent.trim() === 'Check for updates').click()`);
    await waitFor(page, `!!document.querySelector('.toast')`, 'the toast');
    await sleep(400); // the 240 ms slide-in of the toast
    const t = await page.evaluate(`(() => { const b = (el) => { if (!el) return null; const r = el.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }; };
      const all = [...document.querySelectorAll('.toast')].map(b); const low = all.sort((x, y) => y.bottom - x.bottom)[0] ?? null;
      return { card: b(document.querySelector('.qx')), toast: low, view: document.querySelector('section.home') ? 'home' : 'other' }; })()`);
    if (!t.card) throw new Error('the card went when Cores & BIOS opened');
    if (t.view === 'home') throw new Error('the page is Home, wanted Cores & BIOS');
    const tb = quickExitToastProblems(t);
    if (tb.length) throw new Error(tb.join('; '));
    note += ` (toast ${t.toast.left.toFixed(1)}..${t.toast.right.toFixed(1)}, bottom ${t.toast.bottom.toFixed(1)}; card top ${t.card.top.toFixed(1)}: gap ${(t.card.top - t.toast.bottom).toFixed(1)} px, same edges)`;
  }
  return note;
}
