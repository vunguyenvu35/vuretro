// The measured part of the menu scenarios of scripts/ui-shots.mjs (UI-09 W3 steps 1 and 2):
//   library:menu:*   the Library's right-click menu of a normal, a blocked and a Windows game, and the Wine tools flyout,
//                    plus the Library keyboard path (arrows in the menu, Enter, Escape, Delete, Enter on a selected game);
//   home:menu-bottom a menu opened from a button near the bottom of a short window: above it, never over it, focus back;
//                    and the cap of the menu between the bar and Play at the four windows of the spec (V102, V103).
// It drives the page with real key events over the DevTools protocol; the pure judgement is in ui-shots.lib.mjs.
import { menuPlacementProblems, homeMenuProblems, homeTileMenuProblems } from './ui-shots.lib.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const KEYS = { ArrowDown: 40, ArrowUp: 38, ArrowLeft: 37, ArrowRight: 39, Enter: 13, Escape: 27, Delete: 46, PageUp: 33, PageDown: 34, End: 35, Home: 36, '/': 191, ' ': 32 };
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
  blocked: { title: 'Sample Fighter', first: 'Play (unavailable)', rows: ['Play (unavailable)', 'Add to favorites', 'Rename…', 'Show in folder', 'Apply patch…', 'Select…', 'Remove from library…'] },
  windows: { title: 'Sample Runner', first: 'Play', rows: ['Play', 'Add to favorites', 'Rename…', 'Show in folder', 'Apply patch…', 'Select…', 'Program and Windows settings…', 'Wine tools', 'Open folder', 'Remove from library…'] },
};
EXPECT.wine = EXPECT.windows;
// STEAM-1 slice 2 (screen spec 2.6, VST-58, VST-62b): a Steam game's menu, playable and while Steam updates it
EXPECT['steam-game'] = { title: 'Sample Puzzle Lab', first: 'Play', rows: ['Play', 'Add to favorites', 'Rename…', 'Show in folder', 'Open Steam', 'Uninstall in Steam…'] };
EXPECT['steam-updating'] = { title: 'Sample Outpost', first: 'Play (unavailable)', rows: ['Play (unavailable)', 'Add to favorites', 'Rename…', 'Show in folder', 'Open Steam', 'Uninstall in Steam…'] };
const LOCKED = ['blocked', 'steam-updating'];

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
  if (m.focus !== (LOCKED.includes(state) ? 'Add to favorites' : want.first)) bad.push(`first focus is "${m.focus}"`);
  if (LOCKED.includes(state) && !m.rows[0].disabled) bad.push('Play (unavailable) is not disabled');
  if (state.startsWith('steam-')) {
    // VST-55, VST-56, VST-58, VST-62b: the sub-line words, no badge but star and lock, the hints, Open Steam enabled
    const tile = await page.evaluate(`(() => { const c = [...document.querySelectorAll('.card')].find((c) => c.querySelector('.title')?.textContent === ${JSON.stringify(want.title)});
      return { sub: c.querySelector('.sub').textContent, badges: [...c.querySelectorAll('.cover > b, .cover > i:not(.pw), .cover > span.tick')].map((b) => ['star', 'lock'].find((k) => b.classList.contains(k)) ?? b.className), lock: c.querySelector('.cover .lock')?.title ?? null }; })()`);
    if (tile.sub !== 'PC (Windows) · Steam') bad.push(`the tile sub-line is "${tile.sub}" (wanted "PC (Windows) · Steam", VST-55)`);
    if (tile.badges.some((c) => c !== 'lock' && c !== 'star')) bad.push(`a badge other than star and lock: ${JSON.stringify(tile.badges)} (VST-56)`);
    if (state === 'steam-updating' && tile.lock !== 'Updating in Steam') bad.push(`the lock says "${tile.lock}" (wanted "Updating in Steam", VST-62b)`);
    const hints = Object.fromEntries(m.rows.map((r) => [r.label, r.hint]));
    if (hints['Uninstall in Steam…'] !== '⌫') bad.push(`Uninstall in Steam… hint "${hints['Uninstall in Steam…']}"`);
    if (m.rows.find((r) => r.label === 'Open Steam')?.disabled) bad.push('Open Steam is disabled');
    if (m.seps !== 2) bad.push(`${m.seps} separators (wanted 2, VST-58)`);
  }
  if (state === 'normal') {
    const hints = Object.fromEntries(m.rows.map((r) => [r.label, r.hint]));
    if (hints.Play !== '⏎' || hints['Add to favorites'] !== 'F' || hints['Remove from library…'] !== '⌫') bad.push(`hints ${JSON.stringify(hints)}`);
  }
  let note = ` (${want.rows.length} entries${LOCKED.includes(state) ? ', Play disabled' : ''})`;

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

/**
 * home:menu-bottom: the real "..." of Home near the bottom of a short window (480 px): the menu goes above it, never over it,
 * Escape closes it and the focus returns to the button; in a 400 px window the menu is capped, scrolls and still clears the button.
 */
export async function runHomeMenuBottom(page, size, waitFor, base) {
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  await page.send('Page.navigate', { url: `${base}/#home` });
  await waitFor(page, `!!document.querySelector('section.home [data-more]')`, 'the "..." button of Home');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 });
  await waitFor(page, `document.querySelector('[data-play]')?.textContent.trim() === 'Resume'`, 'the slots of the first game (the menu then lists them)');
  const read = (sel) => `(() => { const e = document.querySelector(${JSON.stringify(sel)}); const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; })()`;
  const open = async () => {
    await page.evaluate(`document.querySelector('[data-more]').focus()`);
    await press(page, 'Enter');
    await waitFor(page, `!!document.querySelector('.menu')`, 'the menu');
    await sleep(350);
  };
  const bad = [];
  await open();
  const m = { menu: await page.evaluate(read('.menu')), button: await page.evaluate(read('[data-more]')), above: await page.evaluate(`document.querySelector('.menu').classList.contains('above')`) };
  bad.push(...menuPlacementProblems({ menu: m.menu, button: m.button, win: { width: size.w, height: size.h } }));
  if (!m.above) bad.push('the menu did not open above the button');
  await press(page, 'Escape');
  if (await page.evaluate(`!!document.querySelector('.menu')`)) bad.push('Escape did not close the menu');
  if (!(await page.evaluate(`document.activeElement === document.querySelector('[data-more]')`))) bad.push('focus did not return to the "..." button that opened the menu');
  if (!(await page.evaluate(`!!document.querySelector('section.home')`))) bad.push('the Escape that closed the menu also left Home');
  // a window too short for the menu on either side: it takes the side with more room, is capped, scrolls, and still clears the button
  const short = { w: size.w, h: 400 };
  await page.send('Emulation.setDeviceMetricsOverride', { width: short.w, height: short.h, deviceScaleFactor: 1, mobile: false });
  await sleep(400);
  await open();
  const c = await page.evaluate(`(() => { const r = (e) => { const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; }; const m = document.querySelector('.menu');
    return { menu: r(m), button: r(document.querySelector('[data-more]')), scrolls: m.scrollHeight > m.clientHeight + 1, capped: !!m.style.maxHeight }; })()`);
  bad.push(...menuPlacementProblems({ menu: c.menu, button: c.button, win: { width: short.w, height: short.h } }).map((p) => `${short.h} px window: ${p}`));
  if (!c.capped || !c.scrolls) bad.push(`${short.h} px window: the menu is not capped and scrollable (capped ${c.capped}, scrolls ${c.scrolls})`);
  await press(page, 'Escape');
  await page.send('Emulation.setDeviceMetricsOverride', { width: size.w, height: size.h, deviceScaleFactor: 1, mobile: false });
  await sleep(400);
  // V102, V103: at the four windows of the spec the menu of a game with 3 save states stays between the bar + 24u and Play - 16u
  const seen = [];
  const tiles = [];
  for (const win of [{ w: 1920, h: 1080 }, { w: 1280, h: 800 }, { w: 1000, h: 640 }, { w: 640, h: 400 }]) {
    await page.send('Emulation.setDeviceMetricsOverride', { width: win.w, height: win.h, deviceScaleFactor: 1, mobile: false });
    await page.send('Page.navigate', { url: 'about:blank' });
    await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
    await page.send('Page.navigate', { url: `${base}/#home` });
    await waitFor(page, `document.querySelector('[data-play]')?.textContent.trim() === 'Resume'`, `the slots of the first game at ${win.w}x${win.h}`);
    await sleep(300);
    const r = await menuAt(page, win, press, sleep, waitFor);
    bad.push(...homeMenuProblems(r.m).map((p) => `${win.w}x${win.h}, 3 save states: ${p}`));
    // V102b: the right-click menu on the current tile obeys the same room (inside the safe area, below the bar + 24u, scrolls when taller)
    await sleep(200);
    const rc = await menuAt(page, win, press, sleep, waitFor, 'tile');
    bad.push(...homeTileMenuProblems(rc.m).map((p) => `${win.w}x${win.h}, right-click on a tile: ${p}`));
    await page.evaluate(`document.querySelector('[data-more]').focus()`); // the menu gave the focus back to the tile; the steps below start from the "..." as before
    tiles.push(`${win.w}x${win.h}: top ${rc.m.menu.top.toFixed(1)} (>= ${(rc.m.bar.bottom + 24 * rc.m.u).toFixed(1)}), ${rc.m.menu.height.toFixed(1)} high${rc.m.scrolls ? ' scrolls' : ''}`);
    seen.push(`${win.w}x${win.h}: ${r.m.menu.height.toFixed(1)} of cap ${(r.m.play.top - 16 * r.m.u - r.m.bar.bottom - 24 * r.m.u).toFixed(1)}${r.m.scrolls ? ' scrolls' : ''}`);
    // a game without save states: its menu is shorter and, where it fits, has its natural height and no scrollbar
    if (win.w === 1280) {
      await press(page, 'ArrowUp');
      for (let i = 0; i < 12 && (await page.evaluate(`document.querySelector('[data-caption] h2')?.textContent`)) !== 'Sample Fighter'; i++) { await press(page, 'ArrowRight'); }
      await sleep(400);
      const f = await menuAt(page, win, press, sleep, waitFor);
      if (f.title !== 'Sample Fighter') bad.push(`${win.w}x${win.h}: could not reach the game without save states (on "${f.title}")`);
      bad.push(...homeMenuProblems(f.m).map((p) => `${win.w}x${win.h}, no save states: ${p}`));
      if (f.m.scrolls) bad.push(`${win.w}x${win.h}: the menu of a game without save states scrolls (${f.m.natural.toFixed(1)} px content)`);
    }
  }
  await page.send('Emulation.setDeviceMetricsOverride', { width: size.w, height: size.h, deviceScaleFactor: 1, mobile: false });
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  await page.send('Page.navigate', { url: `${base}/#home` });
  await waitFor(page, `document.querySelector('[data-play]')?.textContent.trim() === 'Resume'`, 'the first game again');
  await sleep(300);
  // the picture shows the menu open: open it again and leave it
  await open();
  if (bad.length) throw new Error(bad.join('; '));
  return ` (window ${size.w}x${size.h}: the real "..." at the bottom, menu above it and clear of it, Escape returns the focus to the button; at 400 px high the menu is capped, scrolls and still clears the button; menu height at the four windows: ${seen.join('; ')}; right-click on a tile: ${tiles.join('; ')})`;
}

/**
 * Open the "..." menu of the game that has the focus and measure it for homeMenuProblems: boxes, whether it scrolls, the pinned
 * header after scrolling to the end, and whether every row, reached with Down (wrapping to the first), is fully in view below the header.
 */
async function menuAt(page, win, press, sleep, waitFor, via = 'more') {
  if (via === 'tile') {
    // V102b: a real right-click on the current tile (no anchor: the menu is placed at the pointer)
    const t = await page.evaluate(`(() => { const r = document.querySelector('[data-zone="shelf"][data-current]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: t.x, y: t.y });
    await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: t.x, y: t.y, button: 'right', buttons: 2, clickCount: 1 });
    await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: t.x, y: t.y, button: 'right', buttons: 0, clickCount: 1 });
  } else {
    await page.evaluate(`document.querySelector('[data-more]').focus()`);
    await press(page, 'Enter');
  }
  await waitFor(page, `!!document.querySelector('.menu')`, 'the menu');
  await sleep(350);
  const base = await page.evaluate(`(() => { const r = (e) => { const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; };
    const m = document.querySelector('.menu'); return { u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')), bar: r(document.querySelector('[data-bar]')), play: r(document.querySelector('[data-play]')), menu: r(m),
      natural: m.scrollHeight + (m.offsetHeight - m.clientHeight), scrolls: m.scrollHeight > m.clientHeight + 1, overflowY: getComputedStyle(m).overflowY, title: m.querySelector('.mtitle')?.textContent, rows: m.querySelectorAll('button').length }; })()`);
  // every row, in turn, fully inside the menu and not under the pinned header
  let inside = true;
  const where = `(() => { const m = document.querySelector('.menu'); const a = document.activeElement; const mb = m.getBoundingClientRect(); const rb = a.getBoundingClientRect(); const h = m.querySelector('.mtitle').getBoundingClientRect();
    return { top: rb.top, bottom: rb.bottom, menuTop: mb.top, menuBottom: mb.bottom, headerBottom: h.bottom }; })()`;
  for (let i = 0; i < base.rows; i++) {
    await press(page, 'ArrowDown');
    await sleep(40);
    const w = await page.evaluate(where);
    if (w.bottom > w.menuBottom + 1 || w.top < w.headerBottom - 1) inside = false;
  }
  // the last row: Up from the first wraps to it; the list is scrolled to its end and the header must still be where it was
  await press(page, 'ArrowUp');
  await sleep(120);
  await page.evaluate(`(() => { const m = document.querySelector('.menu'); m.scrollTop = m.scrollHeight; })()`);
  await sleep(80);
  const end = await page.evaluate(`(() => { const m = document.querySelector('.menu'); const b = m.getBoundingClientRect(); return { headerTop: m.querySelector('.mtitle').getBoundingClientRect().top, menu: { top: b.top, bottom: b.bottom, height: b.height } }; })()`);
  await press(page, 'Escape');
  await sleep(150);
  return { title: base.title, m: { win: { width: win.w, height: win.h }, u: base.u, bar: base.bar, play: base.play, menu: { ...base.menu, top: end.menu.top, bottom: end.menu.bottom, height: end.menu.height }, natural: base.natural, scrolls: base.scrolls, overflowY: base.overflowY, headerTop: end.headerTop, lastRowInside: inside } };
}
