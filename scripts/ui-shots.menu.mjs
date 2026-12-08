// The measured part of the menu scenarios of scripts/ui-shots.mjs (UI-09 W3 steps 1 and 2):
//   library:menu:*   the Library's right-click menu of a normal, a blocked and a Windows game, and the Wine tools flyout,
//                    plus the Library keyboard path (arrows in the menu, Enter, Escape, Delete, Enter on a selected game);
//   home:menu-bottom a menu opened from a button near the bottom of a short window: above it, never over it, focus back.
// It drives the page with real key events over the DevTools protocol; the pure judgement is in ui-shots.lib.mjs.
import { menuPlacementProblems } from './ui-shots.lib.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const KEYS = { ArrowDown: 40, ArrowUp: 38, ArrowLeft: 37, ArrowRight: 39, Enter: 13, Escape: 27, Delete: 46 };
export async function press(page, key) {
  const text = key.length === 1 ? key : key === 'Enter' ? '\r' : undefined;
  const base = { key, code: key.length === 1 ? `Key${key.toUpperCase()}` : key, windowsVirtualKeyCode: KEYS[key] ?? key.toUpperCase().charCodeAt(0) };
  await page.send('Input.dispatchKeyEvent', { type: text ? 'keyDown' : 'rawKeyDown', ...base, ...(text ? { text } : {}) });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
  await sleep(120);
}

/** The labels of the open menu (and its hints), the focused entry, the flyout's labels. */
const READ = `(() => {
  const m = document.querySelector('.menu:not(.flyout)');
  if (!m) return null;
  const rows = (root) => [...root.querySelectorAll('button')].map((b) => ({ label: b.querySelector('.l').textContent.trim(), hint: b.querySelector('kbd')?.textContent ?? '', disabled: b.disabled }));
  const fly = document.querySelector('.menu.flyout');
  return { title: m.querySelector('.mtitle')?.textContent ?? '', rows: rows(m), seps: m.querySelectorAll('.sep').length, focus: document.activeElement?.querySelector?.('.l')?.textContent.trim() ?? null, fly: fly ? rows(fly) : null };
})()`;

const EXPECT = {
  normal: { title: 'Sample Adventure', first: 'Play', rows: ['Play', 'Add to favorites', 'Rename…', 'Show in folder', 'Apply patch…', 'Select…', 'Remove from library…'] },
  blocked: { title: 'Sample Racer', first: 'Play (unavailable)', rows: ['Play (unavailable)', 'Add to favorites', 'Rename…', 'Show in folder', 'Apply patch…', 'Select…', 'Remove from library…'] },
  windows: { title: 'Mega Man X8', first: 'Play', rows: ['Play', 'Add to favorites', 'Rename…', 'Show in folder', 'Apply patch…', 'Select…', 'Program and Windows settings…', 'Wine tools', 'Open folder', 'Remove from library…'] },
};
EXPECT.wine = EXPECT.windows;

async function openGameMenu(page, title, waitFor) {
  await waitFor(page, `[...document.querySelectorAll('.card')].some((c) => c.textContent.includes(${JSON.stringify(title)}))`, `the card of ${title}`);
  await page.evaluate(`(() => { const c = [...document.querySelectorAll('.card')].find((c) => c.textContent.includes(${JSON.stringify(title)})); const r = c.getBoundingClientRect();
    c.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 })); return true; })()`);
  await waitFor(page, `!!document.querySelector('.menu')`, 'the menu');
  await sleep(350); // the pop animation and the late drive entries
}

/** library:menu:<state>: the picture is the open menu; the keyboard path is checked first on a second menu. */
export async function runLibraryMenu(page, sc, waitFor) {
  const state = sc.variant;
  const want = EXPECT[state];
  const bad = [];
  await openGameMenu(page, want.title, waitFor);
  const m = await page.evaluate(READ);
  if (m.title !== want.title) bad.push(`menu title "${m.title}", wanted "${want.title}"`);
  const got = m.rows.map((r) => r.label);
  if (JSON.stringify(got) !== JSON.stringify(want.rows)) bad.push(`entries ${JSON.stringify(got)}, wanted ${JSON.stringify(want.rows)}`);
  if (m.focus !== (state === 'blocked' ? 'Add to favorites' : want.first)) bad.push(`first focus is "${m.focus}"`);
  if (state === 'blocked' && !m.rows[0].disabled) bad.push('Play (unavailable) is not disabled');
  if (state === 'normal') {
    const hints = Object.fromEntries(m.rows.map((r) => [r.label, r.hint]));
    if (hints.Play !== '⏎' || hints['Add to favorites'] !== 'F' || hints['Remove from library…'] !== '⌫') bad.push(`hints ${JSON.stringify(hints)}`);
  }
  let note = ` (${want.rows.length} entries${state === 'blocked' ? ', Play disabled' : ''})`;

  if (state === 'normal') {
    // The Library keyboard path, on a real key press each. The Library has no context-menu key (no Shift+F10 handler):
    // the menu opens by right-click only, so that is what is driven; the keys below are the ones it does have.
    await press(page, 'ArrowDown');
    if ((await page.evaluate(READ)).focus !== 'Add to favorites') bad.push('ArrowDown in the menu did not move to Add to favorites');
    await press(page, 'ArrowDown');
    await press(page, 'Enter'); // Rename… : the detail panel opens its name box
    await waitFor(page, `!document.querySelector('.menu') && !!document.querySelector('input[aria-label="Name in the library"]')`, 'Enter on Rename… to close the menu and open the name box').catch(() => bad.push('Enter on Rename… did not close the menu and start renaming'));
    await page.evaluate(`(() => { document.activeElement?.blur?.(); return true; })()`);
    await press(page, 'Escape'); // leaves the rename box / details
    await press(page, 'Escape');
    await openGameMenu(page, want.title, waitFor);
    await press(page, 'Escape');
    if (await page.evaluate(`!!document.querySelector('.menu')`)) bad.push('Escape did not close the menu');
    await page.evaluate(`[...document.querySelectorAll('.card')].find((c) => c.textContent.includes('Sample Adventure')).click()`);
    await sleep(150);
    await page.evaluate(`(() => { document.activeElement?.blur?.(); return true; })()`);
    await press(page, 'Enter'); // plays the selected game: a toast says so
    await waitFor(page, `[...document.querySelectorAll('.toast')].some((t) => t.textContent.includes('Started Sample Adventure'))`, 'Enter to play the selected game').catch(() => bad.push('Enter on the selected game did not play it'));
    await press(page, 'Delete'); // asks before removing
    await waitFor(page, `!!document.querySelector('[role=alertdialog]')`, 'Delete to ask before removing').catch(() => bad.push('Delete on the selected game did not ask to remove it'));
    await press(page, 'Escape');
    note += ' (keyboard: ArrowDown moves, Enter on Rename starts renaming, Escape closes, Enter plays, Delete asks; F not observable in the mock)';
    // a fresh page for the picture: no toast, no "playing" banner, so the picture is the same every run
    await page.send('Page.reload');
    await sleep(300);
    await openGameMenu(page, want.title, waitFor);
  }
  if (state === 'wine') {
    await page.evaluate(`document.querySelector('.menu button[data-sub]').scrollIntoView?.(); true`);
    const at = await page.evaluate(`(() => { const b = [...document.querySelectorAll('.menu:not(.flyout) button')].find((b) => b.textContent.includes('Wine tools')); const r = b.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
    await waitFor(page, `!!document.querySelector('.menu.flyout')`, 'the Wine tools flyout');
    await sleep(250);
    const f = (await page.evaluate(READ)).fly.map((r) => r.label);
    const wantFly = ['Registry editor', 'Configuration', 'Command prompt', 'Task manager'];
    if (JSON.stringify(f) !== JSON.stringify(wantFly)) bad.push(`flyout ${JSON.stringify(f)}, wanted ${JSON.stringify(wantFly)}`);
    note += ' (Wine tools flyout open)';
  }
  if (state === 'windows') {
    // the late drive entry: Open folder gets "R: drive" a moment after the menu opened
    const at = await page.evaluate(`(() => { const b = [...document.querySelectorAll('.menu:not(.flyout) button')].find((b) => b.textContent.includes('Open folder')); const r = b.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
    await waitFor(page, `!!document.querySelector('.menu.flyout')`, 'the Open folder flyout');
    const f = (await page.evaluate(READ)).fly.map((r) => r.label);
    const wantFly = ['Game files', 'Game data', 'C: drive', 'R: drive'];
    if (JSON.stringify(f) !== JSON.stringify(wantFly)) bad.push(`Open folder flyout ${JSON.stringify(f)}, wanted ${JSON.stringify(wantFly)}`);
    note += ' (Open folder flyout lists the late R: drive)';
    // the picture of this state is the menu itself: the pointer goes back to its first entry, which closes the flyout
    const first = await page.evaluate(`(() => { const r = document.querySelector('.menu:not(.flyout) button').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: first.x, y: first.y });
    await waitFor(page, `!document.querySelector('.menu.flyout')`, 'the flyout to close');
  }
  if (bad.length) throw new Error(bad.join('; '));
  return note;
}

/** home:menu-bottom: a menu opened from a button at the bottom of a short window (480 px) goes above it; in a 400 px window it is capped. */
export async function runHomeMenuBottom(page, size, waitFor) {
  await waitFor(page, `!!window.__vuretroUi && !!document.querySelector('aside .fold')`, 'the app and the menu door');
  await page.evaluate(`(() => {
    const b = document.createElement('button');
    b.id = 'shots-opener'; b.textContent = '...'; b.setAttribute('aria-label', 'More about this game');
    b.style.cssText = 'position:fixed; left:420px; bottom:24px; width:44px; height:44px; z-index:5; border-radius:22px; border:1px solid #888; background:#222; color:#fff; font-size:20px';
    document.body.append(b); b.focus(); return true; })()`);
  const items = `[{ label: 'Play from the start' }, { label: 'Continue from slot 1', hint: '2 h ago' }, { label: 'Continue from slot 2', hint: '3 d ago' }, { separator: true }, { label: 'Set a cover…' }, { label: 'Add to favorites' }, { label: 'Rename…' }, { separator: true }, { label: 'Show in folder' }, { label: 'Apply patch…' }, { separator: true }, { label: 'Remove from library…', danger: true }]`;
  await page.evaluate(`(() => { const b = document.getElementById('shots-opener'); window.__vuretroUi.openMenuAt(b.getBoundingClientRect(), ${items}, 'Sample Adventure'); return true; })()`);
  await waitFor(page, `!!document.querySelector('.menu')`, 'the menu');
  await sleep(350);
  const m = await page.evaluate(`(() => { const r = (e) => { const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; };
    return { menu: r(document.querySelector('.menu')), button: r(document.getElementById('shots-opener')), above: document.querySelector('.menu').classList.contains('above') }; })()`);
  const bad = menuPlacementProblems({ menu: m.menu, button: m.button, win: { width: size.w, height: size.h } });
  if (!m.above) bad.push('the menu did not open above the button');
  await press(page, 'Escape');
  if (await page.evaluate(`!!document.querySelector('.menu')`)) bad.push('Escape did not close the menu');
  if (!(await page.evaluate(`document.activeElement === document.getElementById('shots-opener')`))) bad.push('focus did not return to the button that opened the menu');
  // a window too short for the menu on either side: it takes the side with more room, is capped, scrolls, and still clears the button
  const short = { w: size.w, h: 400 };
  await page.send('Emulation.setDeviceMetricsOverride', { width: short.w, height: short.h, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  await page.evaluate(`(() => { const b = document.getElementById('shots-opener'); b.focus(); window.__vuretroUi.openMenuAt(b.getBoundingClientRect(), ${items}, 'Sample Adventure'); return true; })()`);
  await waitFor(page, `!!document.querySelector('.menu')`, 'the menu in the 400 px window');
  await sleep(350);
  const c = await page.evaluate(`(() => { const r = (e) => { const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; }; const m = document.querySelector('.menu');
    return { menu: r(m), button: r(document.getElementById('shots-opener')), scrolls: m.scrollHeight > m.clientHeight + 1, capped: !!m.style.maxHeight }; })()`);
  bad.push(...menuPlacementProblems({ menu: c.menu, button: c.button, win: { width: short.w, height: short.h } }).map((p) => `${short.h} px window: ${p}`));
  if (!c.capped || !c.scrolls) bad.push(`${short.h} px window: the menu is not capped and scrollable (capped ${c.capped}, scrolls ${c.scrolls})`);
  await press(page, 'Escape');
  await page.send('Emulation.setDeviceMetricsOverride', { width: size.w, height: size.h, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  // the picture shows the menu open: open it again and leave it
  await page.evaluate(`(() => { const b = document.getElementById('shots-opener'); b.focus(); window.__vuretroUi.openMenuAt(b.getBoundingClientRect(), ${items}, 'Sample Adventure'); return true; })()`);
  await waitFor(page, `!!document.querySelector('.menu')`, 'the menu again');
  await sleep(350);
  if (bad.length) throw new Error(bad.join('; '));
  return ` (window ${size.w}x${size.h}: button at the bottom, menu above it and clear of it, Escape returns the focus to the button; at 400 px high the menu is capped, scrolls and still clears the button)`;
}
