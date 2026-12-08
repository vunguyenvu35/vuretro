// The measured part of the Home shell scenarios of scripts/ui-shots.mjs (UI-09 W3 step 4):
//   home:shell        the sidebar's Home row opens Home; Home has no sidebar; Esc / B go back to the Library;
//   home:shell:rail   the same from the folded rail (icon only, tooltip names the shortcut).
// Real key events and clicks over the DevTools protocol; the pure judgement is in ui-shots.lib.mjs.
import { homeShellProblems } from './ui-shots.lib.mjs';
import { press } from './ui-shots.menu.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const STATE = `(() => { const r = (e) => { if (!e) return null; const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; };
  const side = document.querySelector('aside');
  return { home: !!document.querySelector('section.home'), asides: document.querySelectorAll('aside').length, tips: document.querySelectorAll('.railtip').length,
    main: r(document.querySelector('main')), rail: !!side?.classList.contains('rail'), folded: localStorage.getItem('vuretro.sidebarFolded'),
    cards: document.querySelectorAll('.card').length, focus: document.activeElement?.textContent.trim() ?? null,
    back: document.querySelector('section.home .back')?.textContent.trim() ?? null }; })()`;

/** The picture is Home, open; every problem found on the way is thrown at the end. */
export async function runHomeShell(page, sc, size, waitFor, base) {
  const rail = sc.variant === 'rail';
  const win = { width: size.w, height: size.h };
  const bad = [];
  await waitFor(page, `!!document.querySelector('aside .homerow') && document.querySelectorAll('.card').length > 0`, 'the sidebar and the library');
  await sleep(300);

  // 1. the row: first in the list, named, 36 px high, a hairline under it; the rail shows the icon on the centre line
  const row = await page.evaluate(`(() => { const nav = document.querySelector('aside nav'); const b = document.querySelector('aside .homerow'); const r = b.getBoundingClientRect(); const ic = b.querySelector('svg').getBoundingClientRect();
    return { first: nav.firstElementChild === b, label: b.getAttribute('aria-label'), tip: b.dataset.tip, height: r.height, iconX: ic.left + ic.width / 2, sep: b.nextElementSibling?.classList.contains('homesep') ?? false, text: b.textContent.trim() }; })()`);
  if (!row.first) bad.push('the Home row is not the first row of the sidebar');
  // UI-05: a rail item's aria-label is its tooltip text (V71 words the label as just "Home screen": spec gap in the handoff)
  if (row.label !== row.tip || !row.label.startsWith('Home screen')) bad.push(`aria-label "${row.label}" must equal the tooltip "${row.tip}" and start with "Home screen"`);
  if (!/^Home screen · (⌘⇧H|Ctrl\+Shift\+H)$/.test(row.tip ?? '')) bad.push(`tooltip text "${row.tip}"`);
  if (Math.abs(row.height - 36) > 1) bad.push(`row height ${row.height}, wanted 36`);
  if (!row.sep) bad.push('no hairline under the Home row');
  if (rail && Math.abs(row.iconX - 32) > 1) bad.push(`rail icon centre at x ${row.iconX}, wanted 32`);
  if (!rail && row.text !== 'Home screen') bad.push(`row text "${row.text}"`);
  if (rail) {
    const at = await page.evaluate(`(() => { const r = document.querySelector('aside .homerow').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
    await waitFor(page, `document.querySelector('.railtip.on')?.textContent.startsWith('Home screen')`, 'the rail tooltip of the Home row', 3000).catch(() => bad.push('the rail tooltip of the Home row did not show'));
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: size.w - 40, y: size.h - 40 });
  }

  // 2. a click opens Home: no sidebar, no tooltip element, the window is one column; the way out is focused
  const before = await page.evaluate(STATE);
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home to open');
  await sleep(200);
  let s = await page.evaluate(STATE);
  bad.push(...homeShellProblems({ win, main: s.main, asides: s.asides, tips: s.tips }));
  if (s.back !== '‹ Library') bad.push(`the way out reads "${s.back}", wanted "‹ Library"`);
  if (s.focus !== '‹ Library') bad.push(`focus is on "${s.focus}", wanted the ‹ Library button`);

  // 3. Escape with a menu open closes only the menu (R4)
  await page.evaluate(`(() => { const b = document.querySelector('section.home .back'); window.__vuretroUi.openMenuAt(b.getBoundingClientRect(), [{ label: 'One' }, { label: 'Two' }], 'Test'); return true; })()`);
  await waitFor(page, `!!document.querySelector('.menu')`, 'a menu on Home');
  await press(page, 'Escape');
  s = await page.evaluate(STATE);
  if (!s.home) bad.push('the first Escape left Home although a menu was open');
  if (await page.evaluate(`!!document.querySelector('.menu')`)) bad.push('Escape did not close the menu on Home');

  // 4. Escape with nothing open goes to the Library; the sidebar is back as it was
  await press(page, 'Escape');
  await waitFor(page, `!document.querySelector('section.home') && !!document.querySelector('aside')`, 'Escape to leave Home').catch(() => bad.push('Escape did not leave Home'));
  s = await page.evaluate(STATE);
  if (s.rail !== before.rail || s.folded !== before.folded) bad.push(`the sidebar came back ${s.rail ? 'folded' : 'open'}, it was ${before.rail ? 'folded' : 'open'}`);
  if (s.cards !== before.cards) bad.push(`the Library shows ${s.cards} cards, it showed ${before.cards}`);

  // 5. the gamepad's B is sent as Escape on the document (gamepadNav.js): it leaves Home too
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home to open again');
  await page.evaluate(`(() => { document.activeElement?.blur?.(); document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true; })()`);
  await waitFor(page, `!document.querySelector('section.home')`, 'B to leave Home').catch(() => bad.push('B (Escape on the document) did not leave Home'));

  // 6. the "‹ Library" button leaves with Enter and with a click
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `document.activeElement?.classList.contains('back')`, 'the back button to have the focus');
  await press(page, 'Enter');
  await waitFor(page, `!document.querySelector('section.home')`, 'Enter on ‹ Library').catch(() => bad.push('Enter on ‹ Library did not leave Home'));
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home to open for the click');
  await page.evaluate(`document.querySelector('section.home .back').click()`);
  await waitFor(page, `!document.querySelector('section.home')`, 'a click on ‹ Library').catch(() => bad.push('a click on ‹ Library did not leave Home'));

  // 7. the development hash opens Home from a fresh page (the packaged app has no hash), and the app still starts on the Library without it
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  await page.send('Page.navigate', { url: `${base}/` });
  await waitFor(page, `!!document.querySelector('.card')`, 'the Library at start').catch(() => bad.push('the app did not start on the Library'));
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  await page.send('Page.navigate', { url: `${base}/#home` });
  await waitFor(page, `!!document.querySelector('section.home')`, '#home to open Home').catch(() => bad.push('#home did not open Home'));
  await sleep(300);
  s = await page.evaluate(STATE);
  bad.push(...homeShellProblems({ win, main: s.main, asides: s.asides, tips: s.tips }).map((p) => `from #home: ${p}`));

  if (bad.length) throw new Error(bad.join('; '));
  return ` (${rail ? 'rail: icon on x 32 with its tooltip; ' : ''}Home row first and 36 px; Home has no sidebar and fills ${size.w}x${size.h}; Esc closes a menu first, then leaves; B and Enter and a click leave; #home opens Home)`;
}
