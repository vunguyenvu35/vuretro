// STEAM-1 slice 3: Play through Steam on the real page (screen spec docs/03-design/STEAM-1/screen-spec.md 2.7, 2.8, 9).
// The page boots with `#steamplay=<case>` (ui/src/lib/mock.js): Play is pressed on the mock Steam game like a person (the
// Library details' Play, or Home's Play with the Steam game in front), then the wait card (W1, W2, W3) or the message card
// (PF1) is measured and judged; the picture is taken after. The Steam quick exit is a quick-exit scenario
// (library:quick-exit:steam-game, ui-shots.quickexit.mjs).

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** The scenarios of this module (the Steam quick exit is listed with the quick-exit ones). */
export const STEAM_PLAY_SCENARIOS = ['library:steam-wait:w1', 'library:steam-wait:w2', 'library:steam-wait:w3', 'home:steam-wait', 'library:steam-failed'];

/** The mock's `#steamplay=` value a scenario boots with, or null for any other scenario. */
export function steamPlayHash(sc) {
  if (sc?.tab === 'steam-wait') return `steamplay=${sc.variant ?? 'w2'}`;
  if (sc?.tab === 'steam-failed') return 'steamplay=issue-notSignedIn';
  return null;
}

const boxesOverlap = (a, b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;

/**
 * Problems of the shown wait card from page measurements; [] when it is fine. Boxes are {left, top, right, bottom, width,
 * height}. Off Home: { home: false, win, card } (VST-34, VST-35). On Home also { u, slot, play, more, panel, frame, bar }
 * (VST-42, VST-43). Both: { focusKept } (VST-46).
 */
export function steamWaitProblems(m) {
  const bad = [];
  const near = (a, b, tol = 1) => Math.abs(a - b) <= tol;
  const c = m.card;
  if (!c) return ['the wait card is not drawn'];
  if (!m.home) {
    if (!near(c.left, 20)) bad.push(`the card's left is ${c.left.toFixed(1)} px (wanted 20)`);
    if (!near(m.win.height - c.bottom, 20)) bad.push(`the card's bottom is ${(m.win.height - c.bottom).toFixed(1)} px from the window (wanted 20)`);
    const w = Math.min(350, m.win.width - 40);
    if (!near(c.width, w)) bad.push(`the card width is ${c.width.toFixed(1)} px (wanted ${w})`);
  } else {
    const u = m.u;
    if (!near(c.left, 0.05 * m.win.width)) bad.push(`the card's left is ${c.left.toFixed(1)} (wanted 5 % of the width, ${(0.05 * m.win.width).toFixed(1)})`);
    if (!near(c.bottom, m.play.top - 24 * u)) bad.push(`the card's bottom is ${c.bottom.toFixed(1)} (wanted Play top - 24u = ${(m.play.top - 24 * u).toFixed(1)})`);
    if (!near(c.width, m.slot)) bad.push(`the card width is ${c.width.toFixed(1)} px (wanted --home-slot ${m.slot})`);
    for (const [what, b] of [['Play', m.play], ['the "…" button', m.more], ['the panel', m.panel], ['the selection frame', m.frame], ['the top bar', m.bar]]) {
      if (b && boxesOverlap(c, b)) bad.push(`the card covers ${what}`);
    }
    if (m.frame && c.top < m.frame.bottom + 16 * u - 1) bad.push(`the card's top ${c.top.toFixed(1)} is above the selection frame's bottom + 16u (${(m.frame.bottom + 16 * u).toFixed(1)})`);
  }
  if (!m.focusKept) bad.push('the card took the focus when it appeared');
  return bad;
}

const MEASURE = (sel) => `(() => {
  const b = (el) => { if (!el) return null; const r = el.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }; };
  const q = (s) => document.querySelector(s);
  const card = q('${sel}');
  const root = getComputedStyle(document.documentElement);
  return {
    win: { width: innerWidth, height: innerHeight }, card: b(card),
    focusKept: !!card && !card.contains(document.activeElement),
    u: parseFloat(root.getPropertyValue('--home-u')) || 1, slot: parseFloat(root.getPropertyValue('--home-slot')) || 0,
    play: b(q('[data-play]')), more: b(q('[data-more]')), panel: b(q('.panel')), frame: b(q('[data-frame]')), bar: b(q('[data-bar]')),
    playText: q('[data-play]')?.textContent.trim() ?? null, playDisabled: !!q('[data-play]')?.disabled,
    text: card ? card.innerText.replace(/\\s+/g, ' ').trim() : '',
  };
})()`;

async function pressPlay(page, home, waitFor) {
  if (home) {
    await waitFor(page, `!!document.querySelector('section.home [data-play]')`, 'Home');
    await waitFor(page, `document.querySelector('section.home')?.innerText.includes('Sample Steam Game')`, 'the Steam game in front on Home');
    await page.evaluate(`(() => { document.querySelector('section.home [data-play]').click(); return true; })()`);
    return;
  }
  await waitFor(page, `[...document.querySelectorAll('.card')].some((c) => c.textContent.includes('Sample Steam Game'))`, 'the Steam game in the library');
  await page.evaluate(`[...document.querySelectorAll('.card')].find((c) => c.textContent.includes('Sample Steam Game')).click()`);
  await waitFor(page, `[...document.querySelectorAll('button.btn.primary')].some((b) => /Play/.test(b.textContent))`, 'the Play button of the details');
  await page.evaluate(`[...document.querySelectorAll('button.btn.primary')].find((b) => /Play/.test(b.textContent)).click()`);
}

export async function runSteamPlay(page, sc, size, waitFor) {
  const home = sc.kind === 'home';
  await pressPlay(page, home, waitFor);
  const pressed = Date.now();
  if (sc.tab === 'steam-failed') {
    await waitFor(page, `!!document.querySelector('.qx')`, 'the message card', 5000);
    await page.evaluate(`document.fonts.ready.then(() => true)`);
    await sleep(300);
    const m = await page.evaluate(MEASURE('.qx'));
    const bad = [];
    if (!m.text.startsWith('Steam was not signed in')) bad.push(`the card reads "${m.text}" (wanted PF1)`);
    const row = await page.evaluate(`(() => { const o = document.querySelector('.qx .opensteam'), b = document.querySelector('.qx .body'); if (!o || !b) return null; const r = o.getBoundingClientRect(), t = b.getBoundingClientRect(); return { gap: r.top - t.bottom, left: r.left - t.left, h: r.height, log: !!document.querySelector('.qx .logrow') }; })()`);
    if (!row) bad.push('no Open Steam row');
    else {
      if (Math.abs(row.gap - 10) > 1) bad.push(`Open Steam is ${row.gap.toFixed(1)} px under the body (wanted 10, VST-50)`);
      if (Math.abs(row.left) > 1) bad.push(`Open Steam's left is ${row.left.toFixed(1)} px off the body's (VST-50)`);
      if (Math.abs(row.h - 28) > 1) bad.push(`Open Steam is ${row.h.toFixed(1)} px high (wanted 28)`);
      if (row.log) bad.push('PF1 has a log row (VST-52)');
    }
    if (!m.focusKept) bad.push('the card took the focus');
    if (bad.length) throw new Error(bad.join('; '));
    return ` (${size.w}x${size.h}: PF1 card ${m.card.width.toFixed(1)} x ${m.card.height.toFixed(1)}; Open Steam 10 px under the body, 28 high, no log row)`;
  }
  // VST-41: the card comes 1 s after Play, not before
  await sleep(600);
  const early = await page.evaluate(`!!document.querySelector('.sw')`);
  await waitFor(page, `!!document.querySelector('.sw')`, 'the wait card', 3000);
  const after = Date.now() - pressed;
  await page.evaluate(`document.fonts.ready.then(() => true)`);
  await sleep(400); // W1 -> W2 in the w2 case
  const m = await page.evaluate(MEASURE('.sw'));
  const bad = steamWaitProblems({ ...m, home });
  if (early) bad.push('the wait card was there 600 ms after Play (VST-41: from 1000 ms)');
  const want = { w1: 'Starting Steam…', w2: 'Waiting for Steam sign-in…', w3: 'Starting Sample Steam Game…' }[sc.variant ?? 'w2'];
  if (!m.text.startsWith(want)) bad.push(`the card reads "${m.text}" (wanted ${want})`);
  if (home && (m.playText !== 'Starting…' || !m.playDisabled)) bad.push(`Play reads "${m.playText}", disabled ${m.playDisabled} (VST-45: Starting…, disabled)`);
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}${home ? `, --u ${m.u}` : ''}: card ${m.card.width.toFixed(1)} x ${m.card.height.toFixed(1)} at ${m.card.left.toFixed(1)}, ${m.card.top.toFixed(1)}; came ${after} ms after Play; place, width, state and focus checked)`;
}
