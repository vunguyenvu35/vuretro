// The measured part of the Home scenarios of scripts/ui-shots.mjs (UI-09 W3 steps 4 and 5):
//   home:shell        the sidebar's Home row opens Home; Home has no sidebar; Esc / B go back to the Library;
//   home:shell:rail   the same from the folded rail (icon only, tooltip names the shortcut);
//   home:open         the first state of the real Home against the spec's numbers (V1-V17, V30, V33, V34, V31, V40);
//   home:keys         the keyboard paths: the zones, the tabs, the jumps, the "..." menu, the search, Escape layer by layer, Play;
//   home:settings     Home > Settings (the real icon) > Esc or B > Home, the same game still focused (R5, R78);
//   home:states       the empty library, an empty tab, every system off, a blocked game, a Windows game, the banner and toast slot (R35, R11, R24, D17, D19, V104-V106);
//   home:many         150 games: the shelf keeps at most 60 tiles in the page (R14);
//   home:drag         dragging the shelf with real mouse events over 1000 games (UI-32): follow, snap, ends, Esc, every way to lose a drag, click and cursor;
//   home:contrast     the scrims (V43, V43b) and the text over a very bright picture at the four windows (V45b).
// Real key events and clicks over the DevTools protocol; the pure judgement is in ui-shots.lib.mjs.
import { homeShellProblems, homeOpenProblems, homeNavProblems, escapeLadder, homeBarProblems, homeSlotProblems, contrastBoxProblems, contrastRatio, parseRgb, homeDragProblems, layoutsSettled, moveLayouts } from './ui-shots.lib.mjs';
import { press } from './ui-shots.menu.mjs';
import { PITCH } from '../ui/src/lib/homeLayout.js';

const contrastRatioOf = (x) => contrastRatio(parseRgb(x.color), x.bg);

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const STATE = `(() => { const r = (e) => { if (!e) return null; const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; };
  const side = document.querySelector('aside');
  return { home: !!document.querySelector('section.home'), asides: document.querySelectorAll('aside').length, tips: document.querySelectorAll('.railtip').length,
    main: r(document.querySelector('main')), rail: !!side?.classList.contains('rail'), folded: localStorage.getItem('vuretro.sidebarFolded'),
    cards: document.querySelectorAll('.card').length, focus: document.activeElement?.textContent.trim() ?? null,
    back: document.querySelector('section.home .back')?.textContent.trim() ?? null, backName: document.querySelector('section.home .back')?.getAttribute('aria-label') ?? null,
    focusTile: !!document.activeElement?.closest?.('[data-zone="shelf"]') }; })()`;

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
  if (s.back !== 'Library' || s.backName !== 'Back to the Library') bad.push(`the way out reads "${s.back}" (name "${s.backName}"), wanted "Library" named "Back to the Library"`);
  if (!s.focusTile) bad.push(`focus is on "${s.focus}", wanted the first tile (R16)`);

  // 3. Escape with the "..." menu open closes only the menu (R4); the menu is opened from the real button with Enter
  await page.evaluate(`document.querySelector('section.home [data-more]').focus()`);
  await press(page, 'Enter');
  await waitFor(page, `!!document.querySelector('.menu')`, 'the "..." menu on Home');
  await press(page, 'Escape');
  s = await page.evaluate(STATE);
  if (!s.home) bad.push('the first Escape left Home although a menu was open');
  if (await page.evaluate(`!!document.querySelector('.menu')`)) bad.push('Escape did not close the menu on Home');

  // 4. Escape with nothing open goes to the Library; the sidebar is back as it was
  await press(page, 'Escape');
  await waitFor(page, `!document.querySelector('section.home') && !!document.querySelector('aside')`, 'Escape to leave Home').catch(() => bad.push('Escape did not leave Home'));
  // DEF-W3B-01: when Home is still open nothing below can work; say the real cause instead of a failure further on
  if (await page.evaluate(`!!document.querySelector('section.home')`)) throw new Error([...bad, 'Escape with nothing open did not leave Home, so the remaining steps were not run'].join('; '));
  s = await page.evaluate(STATE);
  if (s.rail !== before.rail || s.folded !== before.folded) bad.push(`the sidebar came back ${s.rail ? 'folded' : 'open'}, it was ${before.rail ? 'folded' : 'open'}`);
  if (s.cards !== before.cards) bad.push(`the Library shows ${s.cards} cards, it showed ${before.cards}`);

  // 5. the gamepad's B is sent as Escape on the document (gamepadNav.js): it leaves Home too
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home to open again');
  await page.evaluate(`(() => { document.activeElement?.blur?.(); document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true; })()`);
  await waitFor(page, `!document.querySelector('section.home')`, 'B to leave Home').catch(() => bad.push('B (Escape on the document) did not leave Home'));
  if (await page.evaluate(`!!document.querySelector('section.home')`)) throw new Error([...bad, 'B did not leave Home, so the remaining steps were not run'].join('; '));

  // 6. the "‹ Library" button leaves with Enter and with a click
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `!!document.querySelector('section.home .back')`, 'the back button');
  await page.evaluate(`document.querySelector('section.home .back').focus()`);
  await press(page, 'Enter');
  await waitFor(page, `!document.querySelector('section.home')`, 'Enter on ‹ Library').catch(() => bad.push('Enter on ‹ Library did not leave Home'));
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home to open for the click');
  await page.evaluate(`document.querySelector('section.home .back').click()`);
  await waitFor(page, `!document.querySelector('section.home')`, 'a click on ‹ Library').catch(() => bad.push('a click on ‹ Library did not leave Home'));

  // 7. a fresh start with no hash is Home: no sidebar and no Library card in the page, ever before Home (R7, UI-31); the development hash
  //    #library opens the Library, #home still opens Home. The page keeps no view between runs (R8: the keys it stores are not views).
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  const seen = await page.send('Page.addScriptToEvaluateOnNewDocument', {
    source: `window.__sawLibrary = false; window.__homeSeen = false; const hit = (n, s) => n.nodeType === 1 && (n.matches(s) || !!n.querySelector(s));
      new MutationObserver((ms) => { for (const m of ms) for (const n of m.addedNodes) { if (hit(n, 'section.home')) window.__homeSeen = true; if (hit(n, 'aside, .card') && !window.__homeSeen) window.__sawLibrary = true; } }).observe(document, { childList: true, subtree: true });`,
  });
  await page.send('Page.navigate', { url: `${base}/` });
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home at start').catch(() => bad.push('the app did not start on Home'));
  await sleep(400);
  if (await page.evaluate(`window.__sawLibrary`)) bad.push('a sidebar or a Library card was added to the page before Home at start (R7)');
  s = await page.evaluate(STATE);
  if (s.asides || s.cards) bad.push(`at start: ${s.asides} sidebar(s) and ${s.cards} card(s) on screen, wanted none`);
  bad.push(...homeShellProblems({ win, main: s.main, asides: s.asides, tips: s.tips }).map((p) => `at start: ${p}`));
  if (!s.focusTile) bad.push(`at start the focus is on "${s.focus}", wanted the first tile (R16)`);
  // R81 from a cold start: Escape goes to the Library with its sidebar
  await press(page, 'Escape');
  await waitFor(page, `!document.querySelector('section.home') && !!document.querySelector('aside')`, 'Escape to leave Home at start').catch(() => bad.push('Escape at a cold start did not reach the Library (R81)'));
  // R8: the keys the app stores (none of them a view) after visiting the Library, Settings and Home
  await page.evaluate(`document.querySelector('.tile[title^="Settings"]')?.click()`);
  await sleep(300);
  await page.evaluate(`document.querySelector('aside .homerow')?.click()`);
  await sleep(300);
  const keys = await page.evaluate(`Object.entries(localStorage).map(([k, v]) => [k, String(v)])`);
  const ALLOWED = ['vuretro.layout', 'vuretro.sidebar', 'vuretro.sidebarFolded', 'vuretro.sections', 'vuretro.settingsTab', 'vuretro.checkUpdates', 'vuretro.macro-names', 'vuretro.homeBlur'];
  for (const [k, v] of keys) {
    if (!ALLOWED.some((a) => k === a || k.startsWith(a))) bad.push(`an unexpected stored key "${k}" (R8)`);
    if (['home', 'library', 'cores', 'controls', 'macros', 'native'].includes(v.trim().toLowerCase()) && k !== 'vuretro.settingsTab') bad.push(`the stored value of "${k}" looks like a view: "${v}" (R8)`);
  }
  await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: seen.identifier });
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  await page.send('Page.navigate', { url: `${base}/#library` });
  await waitFor(page, `!!document.querySelector('.card') && !!document.querySelector('aside')`, '#library to open the Library').catch(() => bad.push('#library did not open the Library'));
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

// ---- the real Home (step 5) -----------------------------------------------------------------------------------------

/** What is focused and which tile is current. `zone` is where the focus is: topbar, shelf, actions or welcome. */
export const NOW = `(() => { const a = document.activeElement; const cur = document.querySelector('[data-zone="shelf"][data-current]'); const z = a?.closest?.('[data-zone]');
  return { zone: z?.dataset.zone ?? null, tile: cur ? +cur.dataset.tile : null, name: a?.getAttribute?.('aria-label') ?? a?.textContent?.trim() ?? null,
    tab: a?.dataset?.tab ?? null, selected: document.querySelector('[role=tab][aria-selected=true]')?.dataset.tab ?? null,
    title: document.querySelector('[data-caption] h2')?.textContent ?? null, view: document.querySelector('section.home') ? 'home' : document.querySelector('.card') ? 'library' : 'other',
    play: document.querySelector('[data-play]')?.textContent.trim() ?? null, tiles: document.querySelectorAll('[data-zone="shelf"]').length,
    menu: !!document.querySelector('.menu'), searchOpen: !!document.querySelector('section.home .field'), query: document.querySelector('section.home .field input')?.value ?? null }; })()`;

/** A fresh page on the development hash of Home; `extra` adds mock switches (empty, nofavs, slow). */
export async function openHome(page, base, waitFor, extra = '') {
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  await page.send('Page.navigate', { url: `${base}/#home${extra}` });
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home to open');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 });
  await sleep(500);
  // the pointer is only parked out of the way: these pages are opened as if by the keyboard (ring shown), so V52's "mouse" mode is not left on by the parking move
  await page.evaluate(`delete document.documentElement.dataset.input`);
}

const box = (sel) => `(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; })()`;
export const key = async (page, k) => { await press(page, k); await sleep(60); };
export const WINDOWS = [{ w: 1920, h: 1080 }, { w: 1280, h: 800 }, { w: 1000, h: 640 }, { w: 640, h: 400 }];
/** Resize the emulated window (the page follows with its own resize handler). */
export const setWindow = async (page, w, h) => {
  await page.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
  await sleep(450);
};

/** The top bar's boxes, in the shape homeBarProblems wants (V9-V12, V99, V100). */
const BAR = `(() => { const r = (e) => { const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; };
  const text = (e) => { const g = document.createRange(); g.selectNodeContents(e); const b = g.getBoundingClientRect(); return { w: b.width, h: b.height }; };
  const bar = document.querySelector('[data-bar]'); const strip = document.querySelector('.tabs'); const sep = getComputedStyle(document.querySelector('[data-bar] .sep'));
  const clock = document.querySelector('[data-bar] .clock');
  return { u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')), bar: { ...r(bar), scrollWidth: bar.scrollWidth, clientWidth: bar.clientWidth },
    back: { box: r(document.querySelector('[data-bar] .back')) }, sep: { width: parseFloat(sep.width), height: parseFloat(sep.height), marginLeft: parseFloat(sep.marginLeft), marginRight: parseFloat(sep.marginRight) },
    tabs: [...document.querySelectorAll('[role=tab]')].map((t) => ({ box: r(t), textWidth: text(t).w, textHeight: text(t).h })), strip: { scrollWidth: strip.scrollWidth, clientWidth: strip.clientWidth },
    search: { box: r(document.querySelector('[data-search]')) }, settings: { box: r(document.querySelector('[data-settings]')) }, clock: { box: r(clock), textHeight: text(clock).h, text: clock.textContent },
    underline: (() => { const tabs = [...document.querySelectorAll('[role=tab]')]; const at = tabs.findIndex((t) => t.getAttribute('aria-selected') === 'true'); return { tab: at, width: parseFloat(getComputedStyle(tabs[at], '::after').width) }; })() }; })()`;

const OPEN_MEASURE = `(() => { const r = (e) => { const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; };
    const tiles = [...document.querySelectorAll('[data-zone="shelf"]')];
    const scale = (e) => { const t = getComputedStyle(e).transform; return t === 'none' ? 1 : +t.slice(7).split(',')[0]; };
    const cur = tiles.findIndex((t) => t.hasAttribute('data-current'));
    const lefts = tiles.map((t) => t.offsetLeft);
    const at = document.elementFromPoint(2, innerHeight / 2);
    return { u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')), hero: r(document.querySelector('.hero')), bar: r(document.querySelector('[data-bar]')),
      tiles: tiles.map((t) => ({ w: t.offsetWidth, h: t.offsetHeight, scale: scale(t) })), pitches: tiles.slice(cur + 1, cur + 4).map((t, i, a) => i ? t.offsetLeft - a[i - 1].offsetLeft : null).filter((x) => x !== null),
      current: r(tiles[cur]), caption: r(document.querySelector('[data-caption] h2')), play: r(document.querySelector('[data-play]')), more: r(document.querySelector('[data-more]')),
      atEdge: at?.closest('aside') ? 'aside' : at?.closest('.hero') || at?.classList.contains('hero') ? 'hero' : (at?.className || at?.tagName),
      overflow: document.documentElement.scrollWidth > innerWidth || document.documentElement.scrollHeight > innerHeight, tileCount: tiles.length,
      info: document.querySelector('[data-caption] p')?.textContent, text: document.body.innerText, panelText: document.querySelector('.panel')?.innerText.replace(/\\s+/g, ' ').trim(), panel: (() => { const p = document.querySelector('.panel'); if (!p) return null; const b = p.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height, thumb: !!p.querySelector('.thumb') }; })(),
      focusTile: document.activeElement?.hasAttribute('data-current'), inert: document.querySelector('section.home').inert, label: document.querySelector('[data-more]').getAttribute('aria-label'),
      hintsVisible: getComputedStyle(document.querySelector('.hints')).visibility, tabs: [...document.querySelectorAll('[role=tab]')].map((t) => t.textContent.trim() + (t.getAttribute('aria-selected') === 'true' ? '*' : '')),
      barItems: [...document.querySelectorAll('[data-bar] > button, [data-bar] .right > *')].map((e) => e.getAttribute('aria-label') ?? e.tagName) }; })()`;

/** home:open: the first state of the real Home against the spec's numbers and strings. */
export async function runHomeOpen(page, size, waitFor, base) {
  const bad = [];
  const win = { width: size.w, height: size.h };
  await openHome(page, base, waitFor);
  await waitFor(page, `!!document.querySelector('[data-play]') && document.querySelector('[data-play]').textContent.trim() === 'Resume'`, 'the Resume button (the slots loaded)').catch(() => bad.push('the button never read "Resume" for a game with save states'));
  await waitFor(page, `document.querySelector('.hero')?.dataset.kind === 'picture'`, 'the hero picture', 4000).catch(() => bad.push('the hero is not a picture for a game with a cover'));
  await sleep(400);

  const m = await page.evaluate(OPEN_MEASURE);
  bad.push(...homeOpenProblems({ win, ...m }));
  if (m.overflow) bad.push('Home scrolls (a scrollbar would show)');
  if (m.tileCount > 60) bad.push(`${m.tileCount} tiles in the DOM, wanted at most 60 (R14)`);
  if (!m.focusTile) bad.push('the first tile does not have the focus (R16)');
  if (!/^Neo Geo · Last played (just now|\d+ min ago|\d+ h ago|\d+ d ago)$/.test(m.info ?? '')) bad.push(`info line "${m.info}" does not match the pattern of V31`);
  if ((m.text.match(/Last played/g) ?? []).length !== 1) bad.push(`"Last played" appears ${(m.text.match(/Last played/g) ?? []).length} times, wanted once (R40)`);
  if (m.panelText !== 'Play time 3h 12m Save states 3') bad.push(`the panel reads "${m.panelText}", wanted "Play time 3h 12m Save states 3"`);
  if (m.label !== 'More actions for Sample Shooter') bad.push(`the "..." is named "${m.label}"`);
  if (m.tabs.join() !== 'Games*,Recent,Favorites,Recently added') bad.push(`tabs ${m.tabs.join()}, wanted Games*,Recent,Favorites,Recently added (the mock has dates added)`);
  if (m.hintsVisible !== 'hidden') bad.push('the pad hints show although no pad was used (R52)');
  // UI-40 amended R41: the mock library has several systems, so the System button is the first item of the right group
  if (m.barItems.join() !== 'Back to the Library,System: All,Search,Settings,TIME') bad.push(`the bar holds ${m.barItems.join()}, wanted Back to the Library,System: All,Search,Settings,TIME (R41 as amended by UI-40)`);

  // a pad press shows the hints, a mouse move hides them (V42)
  await page.evaluate(`document.documentElement.dataset.input = 'pad'`);
  const hints = await page.evaluate(`document.querySelector('.hints').innerText.replace(/\\s+/g, ' ').trim()`);
  if (hints !== 'A Resume B Back') bad.push(`pad hints read "${hints}", wanted "A Resume B Back"`);
  await page.evaluate(`delete document.documentElement.dataset.input`);

  // idle: no animation, no running timer but the clock's (V56)
  const idle = await page.evaluate(`document.getAnimations().length`);
  if (idle) bad.push(`${idle} animations are running on an idle Home (R56)`);

  // V101: the same four-tab data at the four windows of the spec: every box of the table (V69) and the top bar (V9-V12, V99, V100)
  const bars = [];
  for (const win of WINDOWS) {
    await setWindow(page, win.w, win.h);
    const at = `${win.w}x${win.h}`;
    const w = { width: win.w, height: win.h };
    const pass = await page.evaluate(OPEN_MEASURE);
    if (win.w !== size.w || win.h !== size.h) bad.push(...homeOpenProblems({ win: w, ...pass }).map((p) => `${at}: ${p}`));
    if (pass.overflow) bad.push(`${at}: Home scrolls (a scrollbar would show)`);
    if (pass.tabs.length !== 4) bad.push(`${at}: ${pass.tabs.length} tabs, wanted 4 (Recently added present)`);
    const bar = await page.evaluate(BAR);
    bad.push(...homeBarProblems({ win: w, ...bar }).map((p) => `${at}: ${p}`));
    bars.push(`${at} u ${bar.u}: tabs ${bar.tabs.map((t) => t.box.width.toFixed(1)).join('/')}, clock ${bar.clock.box.width.toFixed(1)}x${bar.clock.box.height.toFixed(1)}, icons ${bar.search.box.width.toFixed(1)}x${bar.search.box.height.toFixed(1)}, underline ${bar.underline.width.toFixed(1)} under a ${bar.tabs[bar.underline.tab].textWidth.toFixed(1)} label`);
  }
  await setWindow(page, size.w, size.h);

  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}, --u ${m.u}: bar, shelf, caption, Play and "..." at the spec's positions; Resume, info line, panel (${m.panel.height.toFixed(1)} high) and hero picture; ${m.tileCount} tiles in the DOM; four tabs at four windows: ${bars.join('; ')})`;
}

/** home:keys: every key path of the zones, the tabs, the search, Escape layer by layer and Play. */
export async function runHomeKeys(page, size, waitFor, base) {
  const bad = [];
  const check = async (step, want) => {
    const before = last;
    last = await page.evaluate(NOW);
    bad.push(...homeNavProblems({ step, before, after: last, want }));
  };
  let last = null;
  await openHome(page, base, waitFor);
  last = await page.evaluate(NOW);
  if (last.zone !== 'shelf' || last.tile !== 0) bad.push(`Home opened with the focus in the ${last.zone} on tile ${last.tile}, wanted the first tile`);

  // the shelf: Right and Left one tile, no wrap, the title follows at once (R13, R17)
  await key(page, 'ArrowLeft');
  await check('Left at the first tile', { zone: 'shelf', tile: 0 });
  await key(page, 'ArrowRight'); await key(page, 'ArrowRight');
  await check('Right twice', { zone: 'shelf', tile: 2 });
  const title2 = last.title;
  // UI-39 VF1, VF2 (this replaces V52: the ring is the one fixed frame, shown with the keyboard, the mouse and the pad alike; no tile has a ring of its own).
  // data-input still follows the last input ("mouse" after a real mouse move, gone after the next key): the hints and the Play ring use it.
  const ringNow = `(() => { const t = document.activeElement; return { frame: document.querySelectorAll('[data-frame]').length === 1 && getComputedStyle(document.querySelector('[data-frame]')).boxShadow !== 'none', tileRing: getComputedStyle(t).boxShadow !== 'none', input: document.documentElement.dataset.input ?? null, tile: t.dataset.tile ?? null }; })()`;
  let rg = await page.evaluate(ringNow);
  if (!rg.frame) bad.push('after a key there is no selection frame (VF1)');
  if (rg.tileRing) bad.push('after a key the focused tile has a ring of its own, wanted only the frame (VF2)');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 500, y: Math.round(size.h * 0.7) });
  await sleep(60);
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 530, y: Math.round(size.h * 0.7) + 12 });
  await sleep(80);
  rg = await page.evaluate(ringNow);
  if (!rg.frame || rg.tileRing || rg.input !== 'mouse') bad.push(`after a mouse move the frame is ${rg.frame ? 'there' : 'gone'}, the tile ring ${rg.tileRing ? 'is there' : 'is gone'} and data-input is ${JSON.stringify(rg.input)}, wanted the frame, no tile ring and "mouse" (VF1, VF2)`);
  await key(page, 'ArrowLeft');
  rg = await page.evaluate(ringNow);
  if (!rg.frame || rg.tileRing || rg.input === 'mouse' || rg.tile !== '1') bad.push(`the key after a mouse move left frame ${rg.frame}, tile ring ${rg.tileRing}, data-input ${JSON.stringify(rg.input)}, tile ${rg.tile}; wanted the frame, no tile ring and focus on tile 1`);
  await key(page, 'ArrowRight');
  last = await page.evaluate(NOW);
  // down to Play, right to "...", up goes back to the tile last focused (R18)
  await key(page, 'ArrowDown');
  await check('Down', { zone: 'actions' });
  await key(page, 'ArrowRight');
  await check('Right on Play', { zone: 'actions' });
  if (last.name !== `More actions for ${title2}`) bad.push(`Right on Play reached "${last.name}", wanted the "..." of ${title2}`);
  await key(page, 'ArrowUp');
  await check('Up from "..."', { zone: 'shelf', tile: 2 });
  // jumps of ten and the ends (R78)
  await key(page, 'End');
  await check('End', { zone: 'shelf', tile: 11 });
  await key(page, 'ArrowRight');
  await check('Right at the last tile', { zone: 'shelf', tile: 11 });
  await key(page, 'Home');
  await check('Home', { zone: 'shelf', tile: 0 });
  await key(page, 'PageDown');
  await check('PageDown', { zone: 'shelf', tile: 10 });
  await key(page, 'PageDown');
  await check('PageDown at the end', { zone: 'shelf', tile: 11 });
  await key(page, 'PageUp');
  await check('PageUp', { zone: 'shelf', tile: 1 });
  await key(page, 'Home');

  // up to the selected tab, sideways without choosing, Enter chooses and lands on the first tile (R18, R42)
  await key(page, 'ArrowUp');
  await check('Up from the shelf', { zone: 'topbar' });
  if (last.tab !== 'games') bad.push(`Up from the shelf reached "${last.name}", wanted the selected tab`);
  await key(page, 'ArrowRight');
  await check('Right in the bar', { zone: 'topbar' });
  if (last.tab !== 'recent' || last.selected !== 'games') bad.push(`Right in the bar: on "${last.name}", selected tab "${last.selected}", wanted focus on Recent and Games still selected`);
  await key(page, 'Enter');
  await waitFor(page, `document.querySelector('[role=tab][aria-selected=true]')?.dataset.tab === 'recent'`, 'the Recent tab');
  await sleep(120);
  await check('Enter on Recent', { zone: 'shelf', tile: 0 });
  if (last.tiles > 8) bad.push(`the Recent tab shows ${last.tiles} tiles, wanted only the games that were played`);
  await key(page, 'ArrowDown'); await key(page, 'ArrowUp'); // down to Play and back
  await key(page, 'ArrowUp'); await key(page, 'ArrowLeft'); await key(page, 'Enter');
  await waitFor(page, `document.querySelector('[role=tab][aria-selected=true]')?.dataset.tab === 'games'`, 'the Games tab again');
  await sleep(120);

  // the "..." menu: Enter opens it with the first row focused, the shelf does not move while it is open, Escape closes it and the focus returns (R19, R51)
  await key(page, 'ArrowDown'); await key(page, 'ArrowRight');
  await key(page, 'Enter');
  await waitFor(page, `!!document.querySelector('.menu')`, 'the "..." menu');
  await sleep(250);
  const menu = await page.evaluate(`(() => { const m = document.querySelector('.menu'); return { title: m.querySelector('.mtitle')?.textContent, rows: [...m.querySelectorAll('button')].map((b) => b.querySelector('.l').textContent.trim()), focus: document.activeElement?.querySelector?.('.l')?.textContent.trim() }; })()`);
  const want = ['Play from the start', 'Continue from slot 1', 'Continue from slot 2', 'Continue from slot 3', 'Set a cover…', 'Add to favorites', 'Rename…', 'Show in folder', 'Apply patch…', 'Remove from library…'];
  const wantRows = menu.rows.includes('Remove from favorites') ? want.map((r) => (r === 'Add to favorites' ? 'Remove from favorites' : r)) : want;
  if (menu.title !== 'Sample Shooter') bad.push(`menu header "${menu.title}"`);
  if (JSON.stringify(menu.rows) !== JSON.stringify(wantRows)) bad.push(`menu rows ${JSON.stringify(menu.rows)}, wanted ${JSON.stringify(wantRows)} (V60)`);
  if (menu.focus !== 'Play from the start') bad.push(`the menu opened with focus on "${menu.focus}", wanted the first row`);
  const tileBefore = (await page.evaluate(NOW)).tile;
  await key(page, 'ArrowRight');
  if ((await page.evaluate(NOW)).tile !== tileBefore) bad.push('Right with the menu open moved the shelf behind it (R51)');
  await key(page, 'Escape');
  last = await page.evaluate(NOW);
  if (last.menu) bad.push('Escape did not close the menu');
  if (last.view !== 'home') bad.push('the Escape that closed the menu also left Home');
  if (last.name !== 'More actions for Sample Shooter') bad.push(`after the menu closed the focus is on "${last.name}", wanted the "..." (R19)`);
  await key(page, 'ArrowUp');

  // a right-click on a tile makes it current and opens its menu (R34)
  await page.evaluate(`(() => { const t = document.querySelector('[data-zone="shelf"][data-tile="1"]'); const r = t.getBoundingClientRect(); t.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: r.left + 20, clientY: r.top + 20 })); return true; })()`);
  await waitFor(page, `!!document.querySelector('.menu')`, 'the right-click menu');
  last = await page.evaluate(NOW);
  if (last.tile !== 1) bad.push(`a right-click on tile 1 left tile ${last.tile} current`);
  await key(page, 'Escape');
  await sleep(100);

  // the search: "/" opens the field in place of the tabs; Escape clears, then closes, then leaves Home (V65)
  await page.evaluate(`document.activeElement?.blur?.()`);
  await key(page, '/');
  await waitFor(page, `!!document.querySelector('section.home .field input') && document.activeElement?.tagName === 'INPUT'`, 'the search field with the focus');
  const ladder = escapeLadder({ menu: false, query: 'qx', search: true });
  await key(page, 'q'); await key(page, 'x');
  last = await page.evaluate(NOW);
  if (last.query !== 'qx') bad.push(`typed "qx", the field holds "${last.query}"`);
  const none = await page.evaluate(`document.querySelector('section.home .msg h2')?.textContent`);
  if (none !== 'No games match') bad.push(`a search with no result says "${none}", wanted "No games match"`);
  const step = async (what) => {
    await key(page, 'Escape');
    const n = await page.evaluate(NOW);
    if (what === 'clear' && !(n.view === 'home' && n.searchOpen && n.query === '')) bad.push(`the first Escape did not just clear the text (${JSON.stringify({ view: n.view, open: n.searchOpen, query: n.query })})`);
    if (what === 'close' && !(n.view === 'home' && !n.searchOpen)) bad.push(`the second Escape did not close the field (${JSON.stringify({ view: n.view, open: n.searchOpen })})`);
    if (what === 'leave' && n.view !== 'library') bad.push(`the third Escape did not leave Home (${n.view})`);
  };
  for (const what of ladder) await step(what);

  // the same ladder when the focus is on a tile, not in the field: Down from the field goes to the shelf, the first Escape still clears the text (V65)
  await openHome(page, base, waitFor);
  await key(page, '/');
  await waitFor(page, `document.activeElement?.tagName === 'INPUT'`, 'the search field with the focus');
  await key(page, 's'); await key(page, 'a');
  await key(page, 'ArrowDown');
  last = await page.evaluate(NOW);
  if (last.zone !== 'shelf' || last.query !== 'sa' || !last.searchOpen) bad.push(`Down from the search field: zone ${last.zone}, query "${last.query}", search open ${last.searchOpen}; wanted a tile focused with "sa" still in the field`);
  for (const what of escapeLadder({ menu: false, query: 'sa', search: true })) await step(what);
  if (bad.length) throw new Error(bad.join('; '));

  // Play: Enter on the first tile starts the game, a second press does not start another (R33, R75)
  await openHome(page, base, waitFor);
  await key(page, 'Enter');
  await waitFor(page, `[...document.querySelectorAll('.toast')].some((t) => t.textContent.includes('Started Sample Shooter'))`, 'Enter on the first tile to start the game').catch(() => bad.push('Enter on the first tile did not start the game'));
  await key(page, 'Enter');
  await sleep(300);
  const started = await page.evaluate(`[...document.querySelectorAll('.toast')].filter((t) => t.textContent.includes('Started')).length`);
  if (started !== 1) bad.push(`${started} "Started" notices after two presses of Enter, wanted 1 (R75)`);
  const banner = await page.evaluate(`document.querySelector('.banner')?.textContent.includes('Sample Shooter')`);
  if (!banner) bad.push('no "Playing Sample Shooter" banner after Play (R6)');
  if (bad.length) throw new Error(bad.join('; '));
  return ' (keys: Left/Right, Down/Up between zones, End/Home/PageUp/PageDown, the bar, Enter on a tab, the "..." menu with Escape and the focus back, a right-click menu, search with "/" and the three Escapes, Enter plays once)';
}

/** home:settings: Home > the Settings icon > Esc (or B) > Home with the same game focused (R5, R78). */
export async function runHomeSettings(page, size, waitFor, base) {
  const bad = [];
  await openHome(page, base, waitFor);
  await key(page, 'ArrowRight'); await key(page, 'ArrowRight');
  const before = await page.evaluate(NOW);
  for (const via of ['Escape key', 'B (Escape on the document)']) {
    await page.evaluate(`document.querySelector('section.home [data-settings]').click()`);
    await waitFor(page, `!document.querySelector('section.home') && !!document.querySelector('aside') && !!document.querySelector('.scroller, #spanel-display, [role=tabpanel]')`, 'Settings to open from Home');
    if (via === 'Escape key') await key(page, 'Escape');
    else await page.evaluate(`(() => { document.activeElement?.blur?.(); document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true; })()`);
    await waitFor(page, `!!document.querySelector('section.home')`, `Home to come back with ${via}`).catch(() => bad.push(`${via} did not return to Home from Settings`));
    if (bad.length) throw new Error(bad.join('; '));
    await sleep(250);
    const after = await page.evaluate(NOW);
    if (after.title !== before.title || after.tile !== before.tile) bad.push(`after ${via} Home shows "${after.title}" (tile ${after.tile}), it showed "${before.title}" (tile ${before.tile})`);
    if (after.zone !== 'shelf') bad.push(`after ${via} the focus is in the ${after.zone}, wanted the shelf (R78)`);
  }
  // Settings opened from the Library keeps Escape to itself: it does not jump to Home (R5)
  await key(page, 'Escape');
  await waitFor(page, `!document.querySelector('section.home') && !!document.querySelector('.card')`, 'the Library');
  await page.evaluate(`document.querySelector('.tile[title^="Settings"]').click()`);
  await waitFor(page, `!!document.querySelector('#spanel-display, [role=tabpanel]')`, 'Settings from the Library');
  await key(page, 'Escape');
  await sleep(200);
  if (await page.evaluate(`!!document.querySelector('section.home')`)) bad.push('Escape on Settings opened from the Library went to Home');
  // leave the picture on Home
  await openHome(page, base, waitFor);
  if (bad.length) throw new Error(bad.join('; '));
  return ' (Settings icon, Esc and B both return to the same tile of Home; Settings from the Library does not go to Home)';
}

/** Start the first game at one window and measure the banner and the toast for homeSlotProblems; the toast is waited out to see the banner come back (V106). */
async function slotAt(page, win, waitFor, base, longTitle = null) {
  await setWindow(page, win.w, win.h);
  await openHome(page, base, waitFor, ',slow');
  await waitFor(page, `document.querySelector('[data-play]')?.textContent.trim() === 'Resume'`, 'the Resume button');
  if (longTitle) {
    // DEF-W3C-11: a title that does not fit the slot (40 characters): the banner must still be two lines, inside the slot
    for (let i = 0; i < 14 && (await page.evaluate(`document.querySelector('[data-caption] h2')?.textContent`)) !== longTitle; i++) await key(page, 'ArrowRight');
    await sleep(300);
  }
  await key(page, 'Enter');
  await waitFor(page, `!!document.querySelector('.banner') && [...document.querySelectorAll('.toast')].some((t) => t.textContent.includes('Started'))`, 'the banner and the toast', 6000);
  await sleep(450);
  const r = `(sel) => { const e = document.querySelector(sel); if (!e) return null; const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; }`;
  const m = await page.evaluate(`(() => { const r = ${r}; return { u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')), banner: r('.banner'), toast: r('.toast'),
    others: { shelf: r('[data-shelf]'), caption: r('[data-caption]'), play: r('[data-play]'), more: r('[data-more]'), panel: r('.panel') }, infoBottom: r('[data-caption] p').bottom,
    banners: document.querySelector('.banner .t').textContent,
    // 15.3: what is at the centre of Stop while the toast is up, the toast's and banner's own look, and the two banner lines' heights
    stopHit: (() => { const b = document.querySelector('.banner .stop').getBoundingClientRect(); const e = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2); return e?.closest('.stop') ? 'stop' : e?.closest('.toast') ? 'toast' : (e?.className || e?.tagName); })(),
    toastPointerEvents: getComputedStyle(document.querySelector('.toast')).pointerEvents, toastTitle: document.querySelector('.toast').getAttribute('title') ?? '',
    bannerTitle: document.querySelector('.banner').getAttribute('title') ?? '', bannerOpacityUnderToast: +getComputedStyle(document.querySelector('.banner')).opacity,
    bannerLines: { title: document.querySelector('.banner .t').getBoundingClientRect().height, small: document.querySelector('.banner small').getBoundingClientRect().height } }; })()`);
  await waitFor(page, `document.querySelectorAll('.toast').length === 0`, 'the toast to leave', 9000);
  await sleep(150);
  m.bannerAfterToast = await page.evaluate(`(() => { const r = ${r}; return r('.banner'); })()`);
  return m;
}

/** home:states: the empty library, an empty tab (D19), a blocked game, Windows games with and without time (D17). The picture is the blocked game. */
export async function runHomeStates(page, size, waitFor, base) {
  const bad = [];
  // 0. a running game: the banner and the toast share one slot that touches nothing, at the four windows (V67, V104-V106)
  const slots = [];
  for (const win of WINDOWS) {
    const w = { width: win.w, height: win.h };
    const r = await slotAt(page, win, waitFor, base);
    bad.push(...homeSlotProblems({ win: w, ...r }).map((p) => `${win.w}x${win.h}: ${p}`));
    slots.push(`${win.w}x${win.h}: banner ${r.banner.width.toFixed(0)}x${r.banner.height.toFixed(1)}, toast ${r.toast.height.toFixed(1)} high`);
  }
  // DEF-W3C-11: a 40-character title at the two windows with the narrowest slot
  const LONG = 'The Legend of the Seven Sample Realms II';
  for (const win of [{ w: 1000, h: 640 }, { w: 640, h: 400 }]) {
    const r = await slotAt(page, win, waitFor, base, LONG);
    if (!r.banners.includes(LONG)) bad.push(`${win.w}x${win.h}: the banner reads "${r.banners}", wanted it to name "${LONG}"`);
    bad.push(...homeSlotProblems({ win: { width: win.w, height: win.h }, ...r }).map((p) => `${win.w}x${win.h}, 40-character title: ${p}`));
    slots.push(`${win.w}x${win.h} long title: banner ${r.banner.width.toFixed(0)}x${r.banner.height.toFixed(1)}`);
  }
  await setWindow(page, size.w, size.h);
  // 1. no games at all: the first-run words, the first button focused, only Back, Settings and the clock in the bar (R35, V63)
  await openHome(page, base, waitFor, ',empty');
  const e = await page.evaluate(`(() => ({ focus: document.activeElement?.textContent.trim(), title: document.querySelector('section.home h1')?.textContent, tabs: document.querySelectorAll('[role=tab]').length, shelf: document.querySelectorAll('[data-zone="shelf"]').length,
    play: !!document.querySelector('[data-play]'), search: !!document.querySelector('[data-search]'), panel: !!document.querySelector('.panel'), scene: document.querySelector('.hero')?.dataset.kind, variant: document.querySelector('.hero [data-variant]')?.dataset.variant,
    buttons: [...document.querySelectorAll('[data-zone="welcome"]')].map((b) => b.textContent.trim()), bar: [...document.querySelectorAll('[data-bar] button')].map((b) => b.getAttribute('aria-label')) }))()`);
  if (e.focus !== 'Import ROMs…') bad.push(`an empty library focuses "${e.focus}", wanted "Import ROMs…"`);
  if (e.title !== 'Welcome to vuretro') bad.push(`empty library title "${e.title}"`);
  if (e.tabs || e.shelf || e.play || e.search || e.panel) bad.push(`an empty library shows tabs ${e.tabs}, tiles ${e.shelf}, Play ${e.play}, search ${e.search}, panel ${e.panel}`);
  if (e.scene !== 'logo' || e.variant !== 'A') bad.push(`the empty library hero is "${e.scene}" variant "${e.variant}", wanted the logo scene A`);
  if (e.bar.join() !== 'Back to the Library,Settings') bad.push(`the bar of an empty library holds ${e.bar.join()}, wanted Back to the Library,Settings`);
  await key(page, 'ArrowDown');
  if (!(await page.evaluate(NOW)).zone) bad.push('a key press on the empty library lost the focus (R21)');

  // 2. an empty tab: the strip stays, the message takes the shelf's place, any key lands on the selected tab (V64, V98, D19)
  await openHome(page, base, waitFor, ',nofavs');
  await page.evaluate(`document.querySelector('[data-tab="favorites"]').click()`);
  await waitFor(page, `document.querySelector('section.home .msg h2')?.textContent === 'No favorites yet'`, 'the empty Favorites message');
  await sleep(150);
  const t = await page.evaluate(`(() => ({ tabs: document.querySelectorAll('[role=tab]').length, shelf: document.querySelectorAll('[data-zone="shelf"]').length, play: !!document.querySelector('[data-play]'), caption: !!document.querySelector('[data-caption]'), panel: !!document.querySelector('.panel'), line: document.querySelector('section.home .msg p')?.textContent }))()`);
  if (t.tabs !== 4 || t.shelf || t.play || t.caption || t.panel) bad.push(`an empty tab shows tabs ${t.tabs}, tiles ${t.shelf}, Play ${t.play}, caption ${t.caption}, panel ${t.panel}`);
  if (t.line !== 'Open the “…” menu on a game and choose Add to favorites.') bad.push(`empty Favorites says "${t.line}"`);
  for (const k of ['ArrowDown', 'ArrowLeft', 'ArrowRight', 'ArrowUp']) {
    await page.evaluate(`document.activeElement?.blur?.()`);
    await key(page, k);
    const n = await page.evaluate(NOW);
    if (n.tab !== 'favorites' || n.selected !== 'favorites') bad.push(`${k} on an empty tab landed on "${n.name}" (tab ${n.tab}), wanted the selected tab, never Back (V98)`);
  }

  // 2b. every system switched off: the library has games and none is visible: the Games tab says why (copy table, V98)
  await openHome(page, base, waitFor, ',nosys');
  await waitFor(page, `!!document.querySelector('section.home .msg h2')`, 'the empty Games tab message');
  const g = await page.evaluate(`(() => ({ title: document.querySelector('section.home .msg h2')?.textContent, line: document.querySelector('section.home .msg p')?.textContent, tabs: [...document.querySelectorAll('[role=tab]')].map((t) => t.textContent.trim()), shelf: document.querySelectorAll('[data-zone="shelf"]').length, state: document.querySelector('section.home').dataset.state }))()`);
  if (g.title !== 'No games to show' || g.line !== 'Check which systems are switched on in Settings.') bad.push(`the empty Games tab says "${g.title}" / "${g.line}", wanted "No games to show" / "Check which systems are switched on in Settings."`);
  if (g.shelf || g.state !== 'empty-tab' || g.tabs[0] !== 'Games') bad.push(`the empty Games tab shows ${g.shelf} tiles in state "${g.state}" with tabs ${g.tabs.join()}`);
  await page.evaluate(`document.activeElement?.blur?.()`);
  await key(page, 'ArrowDown');
  const gn = await page.evaluate(NOW);
  if (gn.tab !== 'games' || gn.selected !== 'games') bad.push(`a key on the empty Games tab landed on "${gn.name}", wanted the selected tab (V98)`);

  // 3. Windows games: no save states of ours, the generated tinted scene, an approximate time (R24, D17, V96, V68)
  await openHome(page, base, waitFor);
  const goTo = async (title) => {
    for (let i = 0; i < 14; i++) {
      if ((await page.evaluate(NOW)).title === title) return true;
      await key(page, 'ArrowRight');
    }
    return false;
  };
  await page.evaluate(`document.querySelector('[data-zone="shelf"][data-current]').focus()`);
  if (!(await goTo('Sample Tycoon'))) bad.push('the Windows game with play time is not on the shelf');
  await sleep(500);
  const w = await page.evaluate(`(() => ({ play: document.querySelector('[data-play]').textContent.trim(), panel: document.querySelector('.panel').innerText.replace(/\\s+/g, ' ').trim(), wide: document.querySelector('.panel').classList.contains('wide'),
    info: document.querySelector('[data-caption] p').textContent, hero: document.querySelector('.hero').dataset.kind, t1: getComputedStyle(document.querySelector('.hero [data-variant]') ?? document.body).getPropertyValue('--t1').trim(), img: !!document.querySelector('.hero img') }))()`);
  if (w.play !== 'Play Game') bad.push(`a Windows game reads "${w.play}", wanted "Play Game"`);
  if (w.panel !== 'Play time about 2h No save states (the game saves by itself)') bad.push(`Windows panel "${w.panel}"`);
  if (w.wide) bad.push('a Windows game has a panel with a thumbnail');
  if (!w.info.startsWith('PC (Windows) · Last played ')) bad.push(`Windows info line "${w.info}"`);
  if (w.hero !== 'logo' || w.t1 !== '#6ea8fe' || w.img) bad.push(`Windows hero is "${w.hero}" tinted "${w.t1}" with an image ${w.img}, wanted the logo scene in #6ea8fe`);
  await page.evaluate(`document.querySelector('[data-zone="shelf"][data-current]').focus()`);
  await key(page, 'Home');
  if (!(await goTo('Sample Runner'))) bad.push('Sample Runner is not on the shelf');
  await sleep(300);
  const n2 = await page.evaluate(`document.querySelector('.panel').innerText.replace(/\\s+/g, ' ').trim()`);
  if (n2 !== 'No save states (the game saves by itself)') bad.push(`a Windows game never played shows "${n2}"`);

  // 4. a blocked game: Play disabled with the lock, the reason in the panel (R11, V36)
  await openHome(page, base, waitFor, ',nobios');
  await page.evaluate(`document.querySelector('[data-zone="shelf"][data-current]').focus()`);
  if (!(await goTo('Sample Fighter'))) bad.push('the blocked game is not on the shelf');
  await sleep(500);
  const b = await page.evaluate(`(() => { const p = document.querySelector('[data-play]'); return { title: document.querySelector('[data-caption] h2').textContent, disabled: p.disabled, lock: !!p.querySelector('svg'), panel: document.querySelector('.panel').innerText.replace(/\\s+/g, ' ').trim(), chip: document.querySelector('[data-zone="shelf"][data-current] .chip')?.textContent.trim(), name: document.querySelector('[data-zone="shelf"][data-current]').getAttribute('aria-label') }; })()`);
  if (b.title !== 'Sample Fighter' || !b.disabled || !b.lock) bad.push(`the blocked game "${b.title}": Play disabled ${b.disabled}, lock ${b.lock}`);
  if (!b.panel.startsWith('Unavailable BIOS missing')) bad.push(`the blocked panel reads "${b.panel}"`);
  if (b.chip !== 'Unavailable' || !b.name.includes('BIOS missing')) bad.push(`the blocked tile chip "${b.chip}", name "${b.name}"`);
  await key(page, 'ArrowDown');
  if ((await page.evaluate(NOW)).name !== 'More actions for Sample Fighter') bad.push('Down from a blocked game did not go to "..." (Play is disabled)');
  await key(page, 'ArrowUp');
  if (bad.length) throw new Error(bad.join('; '));
  return ` (empty library: first button focused, bar of three; empty Favorites: any key lands on the tab; every system off: "No games to show"; Windows games: Play Game, "about 2h", blue scene; blocked game: Play disabled with its reason; banner and toast in one slot: ${slots.join('; ')})`;
}

/** A pad that the page cannot tell from a real one: `window.__pad.b[i]` are the standard-mapping buttons, `ax` the stick. */
export const FAKE_PAD = `window.__pad = { b: Array(17).fill(false), ax: [0, 0] };
navigator.getGamepads = () => [{ id: 'fake pad', index: 0, connected: true, mapping: 'standard', axes: window.__pad.ax, buttons: window.__pad.b.map((p) => ({ pressed: p, touched: p, value: p ? 1 : 0 })) }, null, null, null];`;
export const BTN = { a: 0, b: 1, lb: 4, rb: 5, up: 12, down: 13, left: 14, right: 15 };
export const hold = async (page, name, ms) => {
  await page.evaluate(`window.__pad.b[${BTN[name]}] = true`);
  await sleep(ms);
  await page.evaluate(`window.__pad.b[${BTN[name]}] = false`);
  await sleep(90);
};

/** home:pad: a fake pad drives the real gamepad loop: the D-pad in the zones, hold and repeat, LB/RB, A, B and the hints (R17, R18, R48, R51, R52, R78). */
export async function runHomePad(page, size, waitFor, base) {
  const bad = [];
  const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: FAKE_PAD });
  try {
    await openHome(page, base, waitFor);
    const hints = async () => page.evaluate(`getComputedStyle(document.querySelector('.hints')).visibility`);
    if ((await hints()) !== 'hidden') bad.push('the pad hints show before any pad press (R52)');
    await hold(page, 'right', 60);
    let n = await page.evaluate(NOW);
    if (n.tile !== 1) bad.push(`one short D-pad Right press moved to tile ${n.tile}, wanted 1`);
    if ((await hints()) !== 'visible') bad.push('the pad hints did not show after a pad press (R52)');
    await hold(page, 'left', 60);
    // tile 0 (Sample Shooter) has saved slots, so its Play reads Resume
    await waitFor(page, `document.querySelector('.hints').innerText.replace(/\\s+/g, ' ').trim() === 'A Resume B Back'`, 'the pad hints for a game with a save').catch(async () => {
      const label = await page.evaluate(`document.querySelector('.hints').innerText.replace(/\\s+/g, ' ').trim()`);
      bad.push(`pad hints read "${label}", wanted "A Resume B Back"`);
    });
    // down to Play, right to "...", up back to the tile last focused (R18)
    await hold(page, 'down', 60);
    n = await page.evaluate(NOW);
    if (n.zone !== 'actions') bad.push(`D-pad Down reached the ${n.zone}, wanted the actions`);
    await hold(page, 'right', 60);
    if ((await page.evaluate(NOW)).name !== 'More actions for Sample Shooter') bad.push('D-pad Right on Play did not reach "..."');
    await hold(page, 'up', 60);
    n = await page.evaluate(NOW);
    if (n.zone !== 'shelf' || n.tile !== 0) bad.push(`D-pad Up from "..." reached the ${n.zone} on tile ${n.tile}, wanted the shelf, tile 0`);
    // RB jumps ten, LB goes back ten; once per press, no repeat (R78)
    await hold(page, 'rb', 700);
    n = await page.evaluate(NOW);
    if (n.tile !== 10) bad.push(`RB held 700 ms moved to tile ${n.tile}, wanted 10 (once per press, no repeat)`);
    await hold(page, 'lb', 60);
    if ((await page.evaluate(NOW)).tile !== 0) bad.push('LB did not go back ten tiles');
    // hold Right for 1.5 s: first repeat after 380 ms, then every 110 ms, no skipped tile; released it stops (R48)
    const seen = [];
    await page.evaluate(`window.__pad.b[${BTN.right}] = true`);
    for (let i = 0; i < 15; i++) { await sleep(100); seen.push((await page.evaluate(NOW)).tile); }
    await page.evaluate(`window.__pad.b[${BTN.right}] = false`);
    await sleep(60);
    const at = (await page.evaluate(NOW)).tile;
    await sleep(350);
    const later = (await page.evaluate(NOW)).tile;
    if (later !== at) bad.push(`the focus kept moving after release: ${at} then ${later} (R48)`);
    if (at < 6 || at > 11) bad.push(`Right held 1.5 s ended on tile ${at}, wanted 6 to 11 (380 ms, then every 110 ms)`);
    const jumps = seen.map((t, i) => t - (i ? seen[i - 1] : 0)).filter((d) => d > 1);
    if (jumps.length) bad.push(`a held Right skipped tiles: ${seen.join(',')} (R48)`);
    // a menu: the D-pad moves inside it, the shelf behind does not move, B closes only the menu (R51)
    await hold(page, 'down', 60);
    await hold(page, 'right', 60);
    await hold(page, 'a', 60);
    await waitFor(page, `!!document.querySelector('.menu')`, 'A on "..." to open the menu');
    await sleep(250);
    const tile = (await page.evaluate(NOW)).tile;
    const rowAt = `(() => { const m = document.querySelector('.menu'); const bs = [...m.querySelectorAll('button:not(:disabled)')]; return bs.indexOf(document.activeElement); })()`;
    const f0 = await page.evaluate(rowAt);
    if (f0 !== 0) bad.push(`the menu opened with the pad on row ${f0}, wanted the first row`);
    await hold(page, 'down', 60);
    const f = await page.evaluate(rowAt);
    if (f !== 1) bad.push(`D-pad Down in the menu reached row ${f}, wanted the second row`);
    await hold(page, 'right', 60);
    if ((await page.evaluate(NOW)).tile !== tile) bad.push('the D-pad moved the shelf behind an open menu (R51)');
    await hold(page, 'b', 60);
    n = await page.evaluate(NOW);
    if (n.menu || n.view !== 'home') bad.push(`B with the menu open: menu ${n.menu}, view ${n.view}; wanted the menu closed and Home still open`);
    if (n.name !== `More actions for ${n.title}`) bad.push(`after B the focus is on "${n.name}", wanted the "..."`);
    // A on the first tile of a fresh page starts the game, and on the search icon opens the Library's search (R33, R43)
    await hold(page, 'up', 60);
    await hold(page, 'up', 60);
    n = await page.evaluate(NOW);
    if (n.zone !== 'topbar') bad.push('D-pad Up twice did not reach the top bar');
    await page.evaluate(`document.querySelector('[data-search]').focus()`);
    await hold(page, 'a', 60);
    await waitFor(page, `!document.querySelector('section.home') && document.activeElement?.getAttribute('aria-label') === 'Search games'`, "A on the search icon to open the Library's search").catch(() => bad.push("A on the search icon did not open the Library's search field (R43)"));
    await openHome(page, base, waitFor);
    await hold(page, 'a', 60);
    await waitFor(page, `[...document.querySelectorAll('.toast')].some((t) => t.textContent.includes('Started Sample Shooter'))`, 'A on the first tile to start the game').catch(() => bad.push('A on the first tile did not start the game (R33)'));
    await hold(page, 'a', 60);
    await sleep(300);
    const started = await page.evaluate(`[...document.querySelectorAll('.toast')].filter((t) => t.textContent.includes('Started')).length`);
    if (started !== 1) bad.push(`${started} games started by two presses of A, wanted 1 (R75)`);
    if (bad.length) throw new Error(bad.join('; '));
    return ` (fake pad: D-pad in the zones, Right held ends on tile ${at} and stops on release, RB/LB jump 10 once, menu with A and B, A on the search icon and on a tile, hints "A Resume B Back")`;
  } finally {
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: boot.identifier });
  }
}

/** home:reduced: with the OS "reduce motion" on, nothing animates, nothing blurs, the picture is contained and dimmed (R28, R53, R73, V47, V55). */
export async function runHomeReduced(page, size, waitFor, base) {
  const bad = [];
  await page.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  try {
    await openHome(page, base, waitFor);
    await waitFor(page, `document.querySelector('.hero')?.dataset.kind === 'picture'`, 'the hero picture', 4000).catch(() => bad.push('no hero picture'));
    await sleep(500);
    const m = await page.evaluate(`(() => { const all = [...document.querySelector('section.home').querySelectorAll('*')];
      const dur = (e) => { const c = getComputedStyle(e); return Math.max(...c.transitionDuration.split(',').map((x) => parseFloat(x) * (x.includes('ms') ? 1 : 1000)), 0); };
      const stage = document.querySelector('.hero .stage'); const cur = document.querySelector('[data-zone="shelf"][data-current]');
      return { longest: Math.max(...all.map(dur)), anims: document.getAnimations().length, blurs: all.filter((e) => /blur/.test(getComputedStyle(e).filter)).length, blur: document.querySelector('.hero').dataset.blur,
        canvases: document.querySelectorAll('.hero canvas').length, stage: stage ? { opacity: +getComputedStyle(stage).opacity, w: stage.getBoundingClientRect().width, nat: stage.naturalWidth, win: innerWidth, pix: getComputedStyle(stage).imageRendering } : null,
        scale: getComputedStyle(cur).transform, info: document.querySelector('[data-caption] p')?.textContent, play: document.querySelector('[data-play]')?.textContent.trim(),
        ring: document.querySelector('[data-frame]') ? getComputedStyle(document.querySelector('[data-frame]')).boxShadow !== 'none' : false }; })()`);
    if (m.longest > 0) bad.push(`a transition of ${m.longest} ms is left on Home (V55)`);
    if (m.anims) bad.push(`${m.anims} animations are running (V55)`);
    if (m.blurs) bad.push(`${m.blurs} elements still have a blur filter (V47)`);
    if (m.blur !== 'off' || m.canvases) bad.push(`the hero is "${m.blur}" with ${m.canvases} blurred canvases, wanted the stage picture with the blur off`);
    if (!m.stage) bad.push('no contained stage picture');
    else {
      if (Math.abs(m.stage.opacity - 0.45) > 0.03) bad.push(`the stage picture has opacity ${m.stage.opacity}, wanted 0.45 +/- 0.03 (V47, 15.8)`);
      if (m.stage.w > 4 * m.stage.nat + 1 || m.stage.w > m.stage.win) bad.push(`the stage picture is ${m.stage.w} wide for a ${m.stage.nat} px picture (wanted at most 4x and the window)`);
    }
    if (!m.scale.startsWith('matrix(1.12')) bad.push(`the current tile has transform ${m.scale}, wanted scale 1.12 even without motion`);
    if (!m.info || !m.play) bad.push('the info line or Play is missing without motion');
    if (bad.length) throw new Error(bad.join('; '));
    return ` (reduced motion: no transition, no animation, no blur filter, the picture is contained at opacity ${m.stage.opacity}; the enlarged tile and the text stay)`;
  } finally {
    await page.send('Emulation.setEmulatedMedia', { features: [] });
  }
}


/** home:many: 150 games. The shelf keeps at most 60 tiles in the page wherever the focus is (R14), and the ends are reachable. */
export async function runHomeMany(page, size, waitFor, base) {
  const bad = [];
  await openHome(page, base, waitFor, ',many');
  const count = () => page.evaluate(`document.querySelectorAll('[data-zone="shelf"]').length`);
  const seen = [];
  const sample = async (what) => {
    const n = await count();
    const at = await page.evaluate(NOW);
    seen.push(n);
    if (n > 60) bad.push(`${what}: ${n} tiles in the page, wanted at most 60 (R14)`);
    if (n < 1) bad.push(`${what}: no tile in the page`);
    return at;
  };
  await sample('open');
  await key(page, 'End');
  await sleep(150);
  const end = await sample('End');
  if (end.tile < 140) bad.push(`End reached tile ${end.tile}, wanted the last of 150 or more games`);
  for (let i = 0; i < 3; i++) await key(page, 'PageUp');
  await sample('PageUp x3 from the end');
  await key(page, 'Home');
  await sleep(150);
  for (let i = 0; i < 6; i++) await key(page, 'PageDown');
  const mid = await sample('PageDown x6 from the start');
  if (mid.tile !== 60) bad.push(`PageDown x6 reached tile ${mid.tile}, wanted 60`);
  // the held Right key of the pad is covered by home:pad; here only the wheel
  await page.evaluate(`document.querySelector('[data-shelf]').dispatchEvent(new WheelEvent('wheel', { deltaY: 3000, bubbles: true, cancelable: true }))`);
  await sleep(200);
  await sample('a big wheel turn');
  await page.evaluate(`document.querySelector('[data-zone="shelf"][data-current]')?.focus()`);
  await key(page, 'Home');
  await sleep(200);
  const total = await page.evaluate(`document.querySelector('section.home').dataset.state`);
  if (total !== 'shelf') bad.push(`Home is in state "${total}"`);
  if (bad.length) throw new Error(bad.join('; '));
  return ` (150 games: ${Math.max(...seen)} tiles at most in the page over ${seen.length} samples (open, End, PageUp, PageDown, wheel); End reached tile ${end.tile})`;
}

// ---- home:drag (UI-32) ----------------------------------------------------------------------------------------------

const D_GEO = `(() => { const s = document.querySelector('[data-shelf]').getBoundingClientRect(); return { left: s.left, top: s.top, right: s.right, bottom: s.bottom, u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')) }; })()`;
const D_TX = `new DOMMatrix(getComputedStyle(document.querySelector('[data-shelf] .track')).transform).m41`;
const D_TITLE = `document.querySelector('[data-caption] h2')?.textContent ?? null`;
const FRAME_BOX = `(() => { const r = document.querySelector('[data-frame]').getBoundingClientRect(); return { left: Math.round(r.left * 10) / 10, top: Math.round(r.top * 10) / 10, width: Math.round(r.width * 10) / 10, height: Math.round(r.height * 10) / 10 }; })()`;
const D_STARTED = `[...document.querySelectorAll('.toast')].filter((t) => t.textContent.includes('Started')).length`;
const D_ATTR = `document.documentElement.hasAttribute('data-dragging')`;
const mouse = (page, type, x, y, extra = {}) => page.send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' && !extra.buttons ? 'none' : 'left', buttons: 0, clickCount: type === 'mouseMoved' ? 0 : 1, ...extra });
const mDown = (page, x, y) => mouse(page, 'mousePressed', x, y, { buttons: 1 });
const mMove = (page, x, y) => mouse(page, 'mouseMoved', x, y, { buttons: 1 });
const mUp = (page, x, y) => mouse(page, 'mouseReleased', x, y, { buttons: 0 });
const tileCenter = (page, i) => page.evaluate(`(() => { const r = document.querySelector('[data-tile="${i}"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
const curTile = async (page) => (await page.evaluate(NOW)).tile;
/** Move the pointer from x0 to x1 in steps of `step` px, 16 ms apart; `at` is called with (x, k) after each. */
async function slide(page, x0, y, x1, step, at) {
  const n = Math.max(1, Math.round(Math.abs(x1 - x0) / step));
  for (let k = 1; k <= n; k++) {
    const x = x0 + ((x1 - x0) * k) / n;
    await mMove(page, x, y);
    await sleep(16);
    if (at) await at(x, k);
  }
}
const tileScale = (page, i) => page.evaluate(`new DOMMatrix(getComputedStyle(document.querySelector('[data-tile="${i}"]')).transform).a`);
const cursorAt = (page, x, y) => page.evaluate(`getComputedStyle(document.elementFromPoint(${x}, ${y})).cursor`);
const wheel = (page, n) => page.evaluate(`document.querySelector('[data-shelf]').dispatchEvent(new WheelEvent('wheel', { deltaY: ${n}, bubbles: true, cancelable: true }))`);
const chipOffset = (page) => page.evaluate(`(() => { const c = document.querySelector('[data-tile] .chip'); if (!c) return null; const t = c.closest('[data-tile]'); const a = c.getBoundingClientRect(); const b = t.getBoundingClientRect();
  return { tile: t.dataset.tile, dx: Math.round((a.left - b.left) * 10) / 10, dy: Math.round((a.top - b.top) * 10) / 10 }; })()`);
const clickOn = (page, i, detail) => page.evaluate(`document.querySelector('[data-tile="${i}"]').dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail: ${detail} }))`);

/**
 * home:drag: the shelf pulled with real mouse events (Input.dispatchMouseEvent) over 1000 games (#home,many1000), at the window the run
 * was started with. Measures; the judging is homeDragProblems. UI_SHOTS_DRAG_SHOT=<file.png> also writes a picture taken in the middle of a drag.
 */
export async function runHomeDrag(page, size, waitFor, base) {
  // a real controller on this machine (B is Escape for Home) would leave Home in the middle of a run: the pages see no pad unless a step fakes one
  const noPad = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: 'navigator.getGamepads = () => [null, null, null, null];' });
  try {
    return await dragRun(page, size, waitFor, base);
  } catch (e) {
    const where = await page.evaluate(`({ href: location.href, view: document.querySelector('section.home') ? 'home' : document.querySelector('.card') ? 'library' : 'other', shelf: !!document.querySelector('[data-shelf]'), state: document.querySelector('section.home')?.dataset.state ?? null, tiles: document.querySelectorAll('[data-zone="shelf"]').length })`).catch(() => null);
    throw new Error(`${e.message} (at: ${dragAt.step}; page: ${JSON.stringify(where)})`);
  } finally {
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: noPad.identifier });
  }
}
const dragAt = { step: 'start' };
async function dragRun(page, size, waitFor, base) {
  const m = { cancels: [], band: [], follow: [] };
  const bad = [];
  await page.send('Performance.enable');
  const layouts = async () => (await page.send('Performance.getMetrics')).metrics.find((x) => x.name === 'LayoutCount').value;
  const watch = (what) => page.evaluate(`(() => { window.__changes = 0; window.__obs?.disconnect(); window.__obs = new MutationObserver((ms) => { for (const r of ms) if (r.target.hasAttribute('data-current')) window.__changes++; });
    window.__obs.observe(document.querySelector('[data-shelf]'), { attributes: true, subtree: true, attributeFilter: ['data-current'] }); return '${what}'; })()`);
  const changes = () => page.evaluate('window.__changes');
  const toTile = async (n) => { // from the first tile, PageDown is 10 tiles
    await key(page, 'Home');
    for (let i = 0; i < n / 10; i++) await key(page, 'PageDown');
    await sleep(450);
    return curTile(page);
  };
  const fresh = async () => {
    await openHome(page, base, waitFor, ',many1000');
    await waitFor(page, `document.querySelectorAll('[data-zone="shelf"]').length > 10`, '1000 games on the shelf');
    return page.evaluate(D_GEO);
  };

  // ---- page 1: the follow, the release, the click, the ends, a long drag ----
  let g = await fresh();
  const { u } = g;
  m.u = u;
  const pitch = PITCH * u;
  const y = g.top + 128 * u;
  if ((await toTile(100)) !== 100) bad.push('PageDown x10 did not reach tile 100');
  const restTiles = await page.evaluate(`document.querySelectorAll('[data-zone="shelf"]').length`); // mid-list: 20 on each side
  await watch('page 1');
  dragAt.step = '1. a press on a tile';
  // 1. a press on a tile and 3 px: nothing moves, the hand is open, and the release is a click (the tile becomes current)
  let rest = await page.evaluate(D_TX);
  const t101 = await tileCenter(page, 101);
  await mDown(page, t101.x, t101.y);
  await mMove(page, t101.x + 3, t101.y);
  await sleep(80);
  m.click = { rest, after3: await page.evaluate(D_TX), cursor: await page.evaluate(`getComputedStyle(document.querySelector('[data-shelf]')).cursor`), tileCursor: await page.evaluate(`getComputedStyle(document.querySelector('[data-tile="101"]')).cursor`), expect: 101 };
  await mUp(page, t101.x + 3, t101.y);
  await sleep(450);
  m.click.current = await curTile(page);

  await page.evaluate(`window.__ghost = false; window.addEventListener('dragstart', (e) => { if (!e.defaultPrevented) window.__ghost = true; });`);
  // 1b. where a press starts a drag (VD1-VD3): inside the band 40 px left moves the strip 40 px; outside it moves nothing
  dragAt.step = 'drag area';
  m.area = [];
  const P = await page.evaluate(`(() => { const r = (s) => { const b = document.querySelector(s).getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; };
    return { caption: r('[data-caption] h2'), play: r('[data-play]'), tab: r('[role=tab][aria-selected=true]'), t101: r('[data-tile="101"]') }; })()`);
  const area = async (what, x, yy, inside, dir = -1) => {
    const r0 = await page.evaluate(D_TX);
    await mDown(page, x, yy);
    await slide(page, x, yy, x + dir * 40, 10);
    await sleep(80);
    const off = Math.round(((await page.evaluate(D_TX)) - r0) * 10) / 10;
    await mUp(page, x + dir * 40, yy);
    await sleep(inside ? 450 : 200);
    m.area.push({ what, inside, off });
  };
  await area('above the shelf', g.left + 500, g.top - 4 * u, false);
  await area('below the shelf', g.left + 500, g.bottom + 4 * u, false);
  await area('in the left safe margin', g.left - 4 * u, y, false);
  await area('in the right safe margin', g.right + 4 * u, y, false);
  await area('on the caption', P.caption.left + 30, (P.caption.top + P.caption.bottom) / 2, false);
  await area('on a tab', (P.tab.left + P.tab.right) / 2, (P.tab.top + P.tab.bottom) / 2, false, 1);
  await area('on Play', P.play.right - 4, (P.play.top + P.play.bottom) / 2, false, 1);
  await area('in the open band', g.left + 600, (P.caption.bottom + P.play.top) / 2, false);
  await area('at the top left corner of the shelf', g.left + 4 * u, g.top + 4 * u, true);
  await area('at the top right corner of the shelf', g.right - 4 * u, g.top + 4 * u, true);
  await area('at the bottom left corner of the shelf', g.left + 4 * u, g.bottom - 4 * u, true);
  await area('at the bottom right corner of the shelf', g.right - 4 * u, g.bottom - 4 * u, true);
  await area('in a gap between tiles', P.t101.right + 14 * u, y, true);
  await area('on the faded end', g.right - 24 * u, y, true);
  const afterArea = await page.evaluate(NOW);
  if (afterArea.tile !== 101 || (await page.evaluate(D_STARTED)) > 0) bad.push(`presses around the shelf changed the current tile to ${afterArea.tile} or started a game`);
  // 1c. the pressed look before the threshold (0.97) and not after it (VD13); the drag ends on the start tile, so the focus goes back to the current tile (onrefocus)
  dragAt.step = 'pressed look';
  const t102 = await tileCenter(page, 102);
  await mouse(page, 'mouseMoved', t102.x, t102.y);
  await sleep(300);
  const hoverScale = await tileScale(page, 102);
  await mDown(page, t102.x, t102.y);
  await sleep(300);
  const pressedScale = await tileScale(page, 102);
  await slide(page, t102.x, t102.y, t102.x - 30, 10);
  await sleep(300);
  const releasedScale = await tileScale(page, 102);
  await mUp(page, t102.x - 30, t102.y);
  await sleep(450);
  m.refocus = { onCurrent: await page.evaluate(`document.activeElement?.hasAttribute('data-current') === true`) };
  dragAt.step = '2. a drag from tile 101';
  // 2. a drag from tile 101: the strip follows 1:1, nothing that is current changes, the closed hand is everywhere
  rest = await page.evaluate(D_TX);
  const start = await curTile(page);
  const frameRest = await page.evaluate(FRAME_BOX);
  await watch('drag');
  const x0 = g.right - 100;
  await mDown(page, x0, y);
  const total = -3.2 * pitch;
  let sampled = 0;
  const wantSamples = [-10, -100, -400].map((v) => v * u / 0.7); // the old numbers were for u 0.85: scaled to the desktop floor 0.70 they still stay inside the 3.2 pitches of the drag
  await slide(page, x0, y, x0 + total, 10, async (x) => {
    const dx = x - x0;
    if (sampled < wantSamples.length && dx <= wantSamples[sampled]) {
      await sleep(70);
      m.follow.push({ dx: Math.round(dx * 10) / 10, shown: Math.round(((await page.evaluate(D_TX)) - rest) * 10) / 10 });
      sampled++;
      if (sampled === wantSamples.length) {
        await sleep(260); // the 200 ms dimming and scale changes of the tile that just reached the frame are over
        // UI-39 VF13, VF14, VD12: no enlarged tile (the start tile shrank back), no hover or pressed scale and no outline on any tile, and exactly one lit tile
        // (the dimming overlay of a tile is transparent), the one whose centre is nearest the centre of the frame
        m.look = await page.evaluate(`(() => { const ts = [...document.querySelectorAll('[data-zone="shelf"]')]; const sc = (e) => new DOMMatrix(getComputedStyle(e).transform).a;
          const big = ts.filter((t) => Math.abs(sc(t) - 1.12) < 0.005); const other = ts.filter((t) => !big.includes(t) && (Math.abs(sc(t) - 1) > 0.005 || getComputedStyle(t).outlineStyle !== 'none'));
          const f = document.querySelector('[data-frame]').getBoundingClientRect(); const fc = (f.left + f.right) / 2;
          const lit = ts.filter((t) => parseFloat(getComputedStyle(t, '::after').opacity) < 0.05).map((t) => +t.dataset.tile);
          const dist = (t) => { const r = t.getBoundingClientRect(); return Math.abs((r.left + r.right) / 2 - fc); };
          const nearest = ts.reduce((a, t) => (dist(t) < dist(a) ? t : a)); 
          return { enlarged: big.length, others: other.length, lit, nearest: +nearest.dataset.tile }; })()`);
        m.frameDuring = await page.evaluate(FRAME_BOX);
      }
    }
  });
  if (process.env.UI_SHOTS_DRAG_SHOT) {
    const { writeFileSync } = await import('node:fs');
    writeFileSync(process.env.UI_SHOTS_DRAG_SHOT, Buffer.from((await page.send('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
  }
  m.frame = { rest: frameRest, during: m.frameDuring };
  m.select = await page.evaluate(`({ selection: getSelection().toString(), ghost: !!window.__ghost, scroll: Math.abs(document.scrollingElement.scrollTop) + Math.abs(document.scrollingElement.scrollLeft) + document.querySelector('[data-shelf]').scrollLeft + document.querySelector('[data-shelf]').scrollTop })`);
  const tabC = { x: (P.tab.left + P.tab.right) / 2, y: (P.tab.top + P.tab.bottom) / 2 };
  await mMove(page, tabC.x, tabC.y);
  await sleep(60);
  m.look.tabCursor = await cursorAt(page, tabC.x, tabC.y);
  m.look.hover = hoverScale;
  m.look.pressed = pressedScale;
  m.look.released = releasedScale;
  await mMove(page, x0 + total, g.bottom + 200);
  await sleep(80);
  m.during = {
    current: await curTile(page), start, title: await page.evaluate(D_TITLE), viewTitle: await page.evaluate(`document.querySelector('[data-tile="${start + 3}"]')?.getAttribute('aria-label') ?? null`), changes: await changes(), attr: await page.evaluate(D_ATTR),
    rootCursor: await page.evaluate(`getComputedStyle(document.documentElement).cursor`),
    belowCursor: await page.evaluate(`getComputedStyle(document.elementFromPoint(${x0 + total}, ${g.bottom + 200})).cursor`),
    played: (await page.evaluate(D_STARTED)) > 0,
  };
  dragAt.step = '3. the release, below';
  // 3. the release, below the shelf: one pick, the target at the anchor, the click after it swallowed, the keys go on from the target
  await mUp(page, x0 + total, g.bottom + 200);
  await clickOn(page, start + 5, 1); // what a webview that sends the click to a tile would do right after the release
  await sleep(60);
  const immediate = await curTile(page);
  await sleep(500);
  const target = start + 3;
  m.release = {
    current: await curTile(page), expect: target, title: await page.evaluate(D_TITLE), tileTitle: await page.evaluate(`document.querySelector('[data-tile="${target}"]')?.getAttribute('aria-label') ?? null`),
    changes: await changes(), attr: await page.evaluate(D_ATTR), cursor: await page.evaluate(`getComputedStyle(document.querySelector('[data-shelf]')).cursor`),
    relLeft: await page.evaluate(`${D_TX} + document.querySelector('[data-tile="${target}"]').offsetLeft`), played: (await page.evaluate(D_STARTED)) > 0,
  };
  m.after = { belowCursor: await cursorAt(page, x0 + total, g.bottom + 200), tabCursor: await cursorAt(page, tabC.x, tabC.y) };
  await key(page, 'ArrowRight');
  await sleep(300);
  const keyed = await curTile(page);
  await clickOn(page, target + 2, 1); // 250 ms are over: a real click selects again
  await sleep(300);
  m.swallow = { immediate, late: await curTile(page), key: keyed };

  dragAt.step = '4. past the first tile';
  // 3c. a right button pressed and released during a drag does not end it or change the target
  dragAt.step = 'right button';
  const rb0 = await curTile(page);
  await mDown(page, x0, y);
  await slide(page, x0, y, x0 - 1.2 * pitch, 20);
  await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: x0 - 1.2 * pitch, y, button: 'right', buttons: 3, clickCount: 1 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: x0 - 1.2 * pitch, y, button: 'right', buttons: 1, clickCount: 1 });
  await sleep(100);
  const rbAttr = await page.evaluate(D_ATTR);
  await mUp(page, x0 - 1.2 * pitch, y);
  await sleep(500);
  m.rightButton = { attr: rbAttr, current: rb0, final: await curTile(page) };
  // 4. past the first tile: the rubber band, then back
  await key(page, 'Home');
  await sleep(450);
  rest = await page.evaluate(D_TX);
  const xb = g.left + 10;
  await mDown(page, xb, y);
  await mMove(page, xb + 8, y);
  const o1 = pitch, o2 = 3 * pitch;
  for (const o of [o1, o2]) {
    await slide(page, xb + 8, y, xb + o, 20);
    await mMove(page, xb + o, y);
    await sleep(80);
    m.band.push({ o: Math.round(o * 10) / 10, shown: Math.round(((await page.evaluate(D_TX)) - rest) * 10) / 10 });
  }
  await mUp(page, xb + o2, y);
  await sleep(500);
  m.end = { current: await curTile(page), off: Math.abs((await page.evaluate(D_TX)) - rest) };

  dragAt.step = '5. layouts over';
  // 5. layouts over a short drag (inside one tile), then 40 tiles in one gesture with the tile count and the anchor sampled
  const xs = g.right - 60;
  // count only what the drag causes: wait until the counter is quiet (a late cover or the end of a slide is not the drag)
  const readings = [await layouts()];
  for (let i = 0; i < 16 && !layoutsSettled(readings); i++) {
    await sleep(250);
    readings.push(await layouts());
  }
  const chipRest = await chipOffset(page);
  // the strip moves by transform only, so a move where no content arrived must add no layout. Content that arrives during the drag is not the strip
  // moving: a tile mounted when the half pitch is crossed, and covers that load late (the cover of the last pinned tile lands about 1.4 s after
  // the page opens, inside this window; DEF-UI32-01 traced it with a MutationObserver). A move with such an arrival, and the next one, are left out.
  await page.evaluate(`(() => { window.__dirty = false; window.__mo?.disconnect(); window.__mo = new MutationObserver((ms) => { for (const r of ms) if (r.type === 'childList' || r.target.tagName === 'IMG' || r.target.tagName === 'CANVAS') window.__dirty = true; });
    window.__mo.observe(document.querySelector('[data-shelf]'), { attributes: true, childList: true, subtree: true }); return true; })()`);
  await mDown(page, xs, y);
  const moves = [];
  for (let k = 1; k <= 60; k++) {
    await page.evaluate(`window.__dirty = false`);
    const a = await layouts();
    await mMove(page, xs - (180 * k) / 60, y);
    await sleep(16);
    const dirty = await page.evaluate(`window.__dirty`);
    moves.push({ delta: (await layouts()) - a, dirty });
  }
  await page.evaluate(`window.__mo.disconnect()`);
  const l0 = 0;
  const l1 = moveLayouts(moves);
  const chipDuring = await chipOffset(page);
  m.look.chip = { found: !!chipRest && !!chipDuring, tile: chipDuring?.tile, rest: chipRest, during: chipDuring };
  await mUp(page, xs - 180, y);
  await sleep(500);
  await key(page, 'Home');
  await sleep(450);
  await page.evaluate(`(() => { window.__frames = []; window.__rec = true; let last = 0; const t = (now) => { if (last) window.__frames.push(now - last); last = now; if (window.__rec) requestAnimationFrame(t); }; requestAnimationFrame(t); return true; })()`);
  const samples = [];
  let covered = false;
  const far = -40.1 * pitch;
  await mDown(page, xs, y);
  await slide(page, xs, y, xs + far, pitch / 3, async (x, k) => {
    if (k === 60) {
      await sleep(300);
      const k1 = Math.max(0, Math.floor(-(x - xs) / pitch));
      covered = await page.evaluate(`[0, 1, 2, 3].every((i) => !!document.querySelector('[data-tile="' + (${k1} + i) + '"] img.art'))`);
    }
    if (k % 10) return;
    await sleep(25);
    const dx = x - xs;
    const k0 = Math.max(0, Math.floor(-dx / pitch));
    samples.push(await page.evaluate(`(() => ({ tiles: document.querySelectorAll('[data-zone="shelf"]').length, anchor: [0, 1, 2, 3, 4].every((i) => !!document.querySelector('[data-tile="' + (${k0} + i) + '"]')) }))()`));
  });
  await mUp(page, xs + far, y);
  await page.evaluate(`window.__rec = false`);
  await sleep(500);
  const endTile = await curTile(page);
  if (endTile !== 40) bad.push(`a drag of 40.1 pitches from tile 0 ended on tile ${endTile}, wanted 40`);
  m.window = { samples, frames: await page.evaluate(`window.__frames`), layouts: l1 - l0, restTiles, covered };

  dragAt.step = '6. Esc: back';
  // 6. Esc: back to the start tile, Home stays, the release does nothing, the second Esc leaves as before
  await toTile(50);
  rest = await page.evaluate(D_TX);
  await mDown(page, x0, y);
  await slide(page, x0, y, x0 - 300, 20);
  await key(page, 'Escape');
  await sleep(450);
  m.esc = { current: await curTile(page), start: 50, view: (await page.evaluate(NOW)).view, attr: await page.evaluate(D_ATTR), off: Math.abs((await page.evaluate(D_TX)) - rest) };
  await mUp(page, x0 - 300, y);
  await sleep(300);
  m.esc.afterRelease = await curTile(page);
  await key(page, 'Escape');
  await sleep(300);
  m.esc.second = (await page.evaluate(NOW)).view;

  dragAt.step = '---- page 2';
  // ---- page 2: every other way to lose a drag ----
  g = await fresh();
  await toTile(50);
  const lose = async (what, fn) => {
    const from = await curTile(page);
    rest = await page.evaluate(D_TX);
    await mDown(page, x0, y);
    await slide(page, x0, y, x0 - 100, 20);
    await fn(from);
    await sleep(450);
    const k = { what, attr: await page.evaluate(D_ATTR), current: await curTile(page), start: from, off: Math.abs((await page.evaluate(D_TX)) - rest) };
    await mUp(page, x0 - 100, y);
    return k;
  };
  const next = async (k) => { // the next drag must be a normal one: 1.2 pitches left is one tile on
    const from = await curTile(page);
    await mDown(page, x0, y);
    await slide(page, x0, y, x0 - 1.2 * pitch, 20);
    await mUp(page, x0 - 1.2 * pitch, y);
    await sleep(500);
    k.next = await curTile(page);
    k.expectNext = from + 1;
    return k;
  };
  m.cancels.push(await next(await lose('blur', () => page.evaluate(`window.dispatchEvent(new Event('blur'))`))));
  m.cancels.push(await next(await lose('hidden', () => page.evaluate(`(() => { Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true }); document.dispatchEvent(new Event('visibilitychange')); delete document.visibilityState; return true; })()`))));
  const menu = await lose('menu', () => page.evaluate(`document.querySelector('section.home [data-more]').click()`));
  if (!(await page.evaluate(`!!document.querySelector('.menu')`))) bad.push('the "..." menu did not open during the drag');
  await key(page, 'Escape');
  await sleep(300);
  m.cancels.push(await next(menu));
  // a ctrl+click (a right click on macOS) and a context menu while dragging open the tile menu: the drag is cancelled, no pick
  const ctxAt = (i) => page.evaluate(`(() => { const t = document.querySelector('[data-tile="${i}"]'); const r = t.getBoundingClientRect(); return t.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: r.left + 10, clientY: r.top + 10 })); })()`);
  const ctx = await lose('context menu', (from) => ctxAt(from));
  if (!(await page.evaluate(`!!document.querySelector('.menu')`))) bad.push('the tile menu did not open during the drag');
  await key(page, 'Escape');
  await sleep(300);
  m.cancels.push(await next(ctx));
  {
    const from = await curTile(page);
    rest = await page.evaluate(D_TX);
    const c = await tileCenter(page, from);
    await mouse(page, 'mousePressed', c.x, c.y, { buttons: 1, modifiers: 2 }); // ctrl held, before any move: still only a press
    await ctxAt(from);
    await sleep(450);
    const k = { what: 'ctrl+press', attr: await page.evaluate(D_ATTR), current: await curTile(page), start: from, off: Math.abs((await page.evaluate(D_TX)) - rest) };
    if (!(await page.evaluate(`!!document.querySelector('.menu')`))) bad.push('the tile menu did not open on a ctrl+press');
    await mUp(page, c.x, c.y);
    await key(page, 'Escape');
    await sleep(300);
    m.cancels.push(await next(k));
  }
  // the window is resized during a drag: the pitch in the state is stale, so it is cancelled
  const rz = await lose('resize', () => setWindow(page, 1920, 1080));
  await setWindow(page, size.w, size.h);
  rz.off = null;
  m.cancels.push(await next(rz));
  const tabFrom = await curTile(page);
  const tab = await lose('tab', async () => {
    await page.evaluate(`[...document.querySelectorAll('[role=tab]')].find((t) => t.getAttribute('aria-selected') !== 'true').click()`);
    await sleep(200);
    await page.evaluate(`[...document.querySelectorAll('[role=tab]')].find((t) => t.dataset.tab === 'games').click()`);
    await sleep(300);
  });
  tab.start = tabFrom; // Games remembers its game (R78)
  const beforeKey = await curTile(page);
  await key(page, 'ArrowRight'); // Home is not left blocked by a stale "dragging"
  await sleep(250);
  tab.keyMoved = (await curTile(page)) === beforeKey + 1;
  m.cancels.push(await next(tab));
  // the list empties under the drag (a search with no match): the shelf is removed with the drag in it
  {
    const from = await curTile(page);
    await mDown(page, x0, y);
    await slide(page, x0, y, x0 - 100, 20);
    await page.evaluate(`document.querySelector('section.home [data-search]').click()`);
    await sleep(250);
    const typeQuery = (q) => page.evaluate(`(() => { const i = document.querySelector('section.home .field input'); i.value = ${JSON.stringify(q)}; i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()`);
    await typeQuery('zzzzqq');
    await sleep(450);
    const k = { what: 'empty list', attr: await page.evaluate(D_ATTR) };
    if (await page.evaluate(`!!document.querySelector('[data-shelf]')`)) bad.push('the shelf is still there with a search that matches nothing');
    await mUp(page, x0 - 100, y);
    await typeQuery('');
    await sleep(450);
    await key(page, 'ArrowDown'); // from the search field to the first tile
    await sleep(200);
    const at = await curTile(page);
    await key(page, 'ArrowRight');
    await sleep(250);
    k.keyMoved = (await curTile(page)) === at + 1;
    void from;
    m.cancels.push(await next(k));
  }
  await mDown(page, x0, y);
  await slide(page, x0, y, x0 - 100, 20);
  await page.evaluate(`document.querySelector('section.home .back').click()`);
  await sleep(450);
  m.cancels.push({ what: 'leave', attr: await page.evaluate(D_ATTR), view: (await page.evaluate(NOW)).view });
  await mUp(page, x0 - 100, y);

  dragAt.step = '---- page 3';
  // ---- page 3: a drag never plays; reduced motion snaps at once; a click still plays ----
  g = await fresh();
  await toTile(50);
  const c50 = await tileCenter(page, 50);
  await mDown(page, c50.x, c50.y);
  await slide(page, c50.x, c50.y, c50.x + 30, 10);
  await mUp(page, c50.x + 30, c50.y);
  await sleep(450);
  const stayed = await curTile(page);
  if (stayed !== 50) bad.push(`a drag of 30 px (below half a pitch) ended on tile ${stayed}, wanted 50`);
  await page.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  await sleep(200);
  await mDown(page, x0, y);
  await slide(page, x0, y, x0 - 1.2 * pitch, 30);
  await mUp(page, x0 - 1.2 * pitch, y);
  await sleep(50);
  const rt = await curTile(page);
  m.reduced = { relLeft: await page.evaluate(`${D_TX} + document.querySelector('[data-tile="${rt}"]').offsetLeft`) };
  await page.send('Emulation.setEmulatedMedia', { features: [] });
  await sleep(250); // the click below comes about 300 ms after the release
  const afterDrag = (await page.evaluate(D_STARTED)) > 0;
  const cc = await tileCenter(page, rt);
  await mDown(page, cc.x, cc.y);
  await mUp(page, cc.x, cc.y);
  const played = await waitFor(page, `${D_STARTED} > 0`, 'a click on the current tile to start the game', 3000).then(() => true, () => false);
  m.play = { afterDrag, afterClick: played };

  // ---- page 4: wheel, keys and the pad during a drag; Enter right after a drag (a keyboard click is not swallowed) ----
  dragAt.step = '---- page 4';
  const padBoot = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: FAKE_PAD });
  try {
    g = await fresh();
    await toTile(50);
    await wheel(page, 30); // half a step waits in the accumulator
    rest = await page.evaluate(D_TX);
    const dx4 = Math.round(-1.2 * pitch);
    await mDown(page, x0, y);
    await slide(page, x0, y, x0 + dx4, 20);
    await wheel(page, 300);
    await key(page, 'ArrowRight');
    await hold(page, 'right', 250);
    await sleep(100);
    m.inputs = { start: 50, during: await curTile(page), shown: Math.round(((await page.evaluate(D_TX)) - rest) * 10) / 10, dx: Math.round((x0 + dx4 - x0) * 10) / 10, target: 51 };
    await mUp(page, x0 + dx4, y);
    await sleep(500);
    await wheel(page, 59);
    await sleep(200);
    m.inputs.after59 = await curTile(page);
    await wheel(page, 1);
    await sleep(300);
    m.inputs.after60 = await curTile(page);
    await mDown(page, x0, y);
    await slide(page, x0, y, x0 - 1.2 * pitch, 20);
    await mUp(page, x0 - 1.2 * pitch, y);
    await press(page, 'Enter'); // at once: the click of a key has detail 0 and is not swallowed
    m.enter = { played: await waitFor(page, `${D_STARTED} > 0`, 'Enter right after a drag to start the game', 3000).then(() => true, () => false) };
  } finally {
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: padBoot.identifier });
  }
  await mMove(page, 1, 1).catch(() => {});
  bad.push(...homeDragProblems(m));
  if (bad.length) throw new Error(bad.join('; '));
  const worst = Math.max(...m.window.frames).toFixed(0);
  return ` (1000 games at u ${u}: follows within 1 px, release on tile ${m.release.expect}, rubber band ${m.band.map((b) => b.shown).join('/')} px, ${Math.max(...m.window.samples.map((s) => s.tiles))} tiles at most over ${m.window.samples.length} samples, slowest frame ${worst} ms, ${m.window.layouts} layouts in a short drag; Esc, blur, hidden, menu, tab change, leaving Home all cancel; reduced motion snaps at once; a click after a drag plays)`;
}

/** The two bottom/top scrims of the hero as the stops the page really has (computed gradient, "to top" for the bottom one). */
const SCRIMS = `(() => [...document.querySelectorAll('.hero .scrim')].map((e) => getComputedStyle(e).backgroundImage))()`;
const stops = (css) => ({ alpha: +(/rgba\(\s*9,\s*11,\s*16,\s*([\d.]+)\)/.exec(css)?.[1] ?? NaN), at: [...css.matchAll(/(\d+(?:\.\d+)?)%/g)].map((m) => +m[1]), up: /to top|0deg/.test(css) });

/**
 * home:contrast: the scrims (V43, V43b) and the text over a very bright but plausible picture (V45b). The fixture is `#home,bright`: every
 * cover is 8 x 8 px blocks of a random colour with each channel between 170 and 255. Text is hidden, the page is photographed, and for
 * every text the brightest pixel in each 40 x 20 px box along it is taken as its background (a stricter reading than a mean).
 */
export async function runHomeContrast(page, size, waitFor, base) {
  const bad = [];
  const notes = [];
  // fixture 'bright': plausible very bright covers (hero kind picture); 'noise': static the app rejects, so every hero is the system's scene (kind logo).
  // `all`: step through every game of the shelf and keep the lowest ratio of each text (the games differ in picture or in system tint)
  const run = async (win, reduced, fixture = 'bright', all = false) => {
    await page.send('Emulation.setEmulatedMedia', { features: reduced ? [{ name: 'prefers-reduced-motion', value: 'reduce' }] : [] });
    await setWindow(page, win.w, win.h);
    const scene = fixture === 'noise';
    await openHome(page, base, waitFor, `,${fixture}`);
    await waitFor(page, `document.querySelector('.hero')?.dataset.kind === '${scene ? 'logo' : 'picture'}'`, `the ${scene ? 'generated scene' : 'bright hero picture'}`, 5000);
    await sleep(600);
    // the scrims as drawn: V43 above 700 px high, V43b at 700 or less
    const sc = (await page.evaluate(SCRIMS)).map(stops);
    const [top, bottom] = [sc.find((x) => !x.up), sc.find((x) => x.up)];
    const want = win.h <= 700 ? 66 : 52;
    const at = `${win.w}x${win.h}${reduced ? ' blur off' : ''}${scene ? ' scene' : ''}`;
    if (!top || !bottom) bad.push(`${at}: the hero has ${sc.length} scrims, wanted a top and a bottom one`);
    else {
      const [ta, ba] = scene ? [0.28, 0.5] : [0.64, 0.9];
      if (Math.abs(top.alpha - ta) > 0.03 || top.at.join() !== '46,62') bad.push(`${at}: top scrim ${top.alpha} solid to ${top.at[0]} % zero at ${top.at[1]} %, wanted ${ta}, 46, 62 (${scene ? 'V81' : 'V43'})`);
      if (Math.abs(bottom.alpha - ba) > 0.03 || bottom.at.length < 2 || Math.abs(bottom.at[0] - 26) > 1 || Math.abs(bottom.at[1] - want) > 1) bad.push(`${at}: bottom scrim ${bottom.alpha} solid to ${bottom.at[0]} % and zero at ${bottom.at[1]} % (from the bottom), wanted ${ba}, 26 and ${want} (${scene ? 'V81, 15.8' : `V43${win.h <= 700 ? 'b' : ''}`})`);
    }
    const measure = async () => {
    // the text boxes and colours, then hide everything but the hero and photograph it
    await page.evaluate(`document.documentElement.dataset.input = 'pad'`);
    await sleep(100);
    const texts = await page.evaluate(`(() => { const out = []; const add = (name, e) => { if (!e) return; const rg = document.createRange(); rg.selectNodeContents(e); const b = e.namespaceURI === 'http://www.w3.org/2000/svg' || !e.textContent.trim() ? e.getBoundingClientRect() : rg.getBoundingClientRect(); /* boxes along the text itself, not the whole element (section 7) */ if (b.width < 2 || b.height < 2) return; out.push({ name, color: getComputedStyle(e).color, left: b.left, top: b.top, right: b.right, bottom: b.bottom }); };
      add('Back', document.querySelector('[data-bar] .back span')); document.querySelectorAll('[role=tab]').forEach((t) => add('tab ' + t.textContent.trim(), t)); add('clock', document.querySelector('[data-bar] .clock'));
      add('back arrow', document.querySelector('[data-bar] .back svg')); add('Search icon', document.querySelector('[data-search] svg')); add('Settings icon', document.querySelector('[data-settings] svg'));
      add('title', document.querySelector('[data-caption] h2')); add('info line', document.querySelector('[data-caption] p')); document.querySelectorAll('.hints span').forEach((e, i) => add('hint ' + i, e));
      return out; })()`);
    await page.evaluate(`(() => { const st = document.createElement('style'); st.id = 'hide-all'; st.textContent = 'section.home > :not(.hero) { visibility: hidden !important; }'; document.head.append(st); })()`);
    await sleep(150);
    const shot = await page.send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false });
    await page.evaluate(`document.getElementById('hide-all')?.remove(); delete document.documentElement.dataset.input`);
    return await page.evaluate(`(async () => { const img = new Image(); img.src = 'data:image/png;base64,${shot.data}'; await img.decode();
      const c = document.createElement('canvas'); c.width = img.width; c.height = img.height; const g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(img, 0, 0);
      const lum = (r, gg, b) => { const f = (v) => ((v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4); return 0.2126 * f(r) + 0.7152 * f(gg) + 0.0722 * f(b); };
      const texts = ${JSON.stringify(texts)}; const scale = img.width / innerWidth;
      return texts.map((t) => { let best = null;
        for (let y = t.top; y < t.bottom - 0.5; y += 20) for (let x = t.left; x < t.right - 0.5; x += 40) {
          const w = Math.max(1, Math.min(40, Math.ceil(t.right - x))), h = Math.max(1, Math.min(20, Math.ceil(t.bottom - y)));
          const d = g.getImageData(Math.max(0, Math.floor(x * scale)), Math.max(0, Math.floor(y * scale)), Math.max(1, Math.round(w * scale)), Math.max(1, Math.round(h * scale))).data;
          for (let i = 0; i < d.length; i += 4) { const l = lum(d[i], d[i + 1], d[i + 2]); if (!best || l > best.l) best = { l, bg: [d[i], d[i + 1], d[i + 2]] }; } }
        return { name: t.name, color: t.color, bg: best?.bg ?? [0, 0, 0], title: document.querySelector('[data-caption] h2')?.textContent, kind: document.querySelector('.hero')?.dataset.kind }; }); })()`);
    };
    let worst = await measure();
    if (all) {
      // the shelf has one tile per game: step with the keyboard and keep the lowest ratio of each text
      const n = await page.evaluate(`document.querySelectorAll('[data-zone="shelf"]').length`);
      await page.evaluate(`document.querySelector('[data-zone="shelf"][data-current]').focus()`);
      for (let i = 1; i < n; i++) {
        await key(page, 'ArrowRight');
        await sleep(650);
        const next = await measure();
        worst = worst.map((w) => { const o = next.find((x) => x.name === w.name); return o && contrastRatioOf(o) < contrastRatioOf(w) ? { ...o, game: i } : w; });
      }
    }
    const probs = contrastBoxProblems(worst, 4.5);
    return { at, probs, worst };
  };
  try {
    for (const win of WINDOWS) {
      for (const reduced of win.h <= 700 ? [false, true] : [false]) {
        const r = await run(win, reduced);
        // V45b is the rule at 1000x640 and 640x400; with blur on the two larger windows are measured and reported (their numbers are V43/V45 as before)
        const low = Math.min(...r.worst.map((x) => contrastRatioOf(x)));
        notes.push(`${r.at}: lowest ${low.toFixed(2)}:1${r.probs.length && win.h > 700 ? ' (below 4.5, V43 unchanged)' : ''}`);
        if (win.h <= 700) bad.push(...r.probs.map((p) => `${r.at}: ${p}`));
      }
    }
    // 15.8 (DEF-W3C-10): V45b also holds at 1280x800 and 1920x1080 with the blur off (every game of the shelf) ...
    for (const win of [{ w: 1280, h: 800 }, { w: 1920, h: 1080 }]) {
      const r = await run(win, true, 'bright', true);
      const low = Math.min(...r.worst.map((x) => contrastRatioOf(x)));
      notes.push(`${r.at} (all games): lowest ${low.toFixed(2)}:1`);
      bad.push(...r.probs.map((p) => `${r.at}: ${p}`));
    }
    // ... and over the generated scene of every system (Neo Geo, PlayStation, Super Nintendo, Game Boy Advance, PC (Windows), PC Engine) at the two compact windows
    for (const win of [{ w: 1000, h: 640 }, { w: 640, h: 400 }]) {
      const r = await run(win, false, 'noise', true);
      const low = r.worst.reduce((a, x) => (contrastRatioOf(x) < contrastRatioOf(a) ? x : a));
      notes.push(`${r.at} (all games): lowest ${contrastRatioOf(low).toFixed(2)}:1 (${low.name}, game ${low.game ?? 0})`);
      bad.push(...r.probs.map((p) => `${r.at}: ${p}`));
    }
  } finally {
    await page.send('Emulation.setEmulatedMedia', { features: [] });
    await setWindow(page, size.w, size.h);
  }
  if (bad.length) throw new Error(bad.join('; '));
  return ` (fixtures #home,bright and #home,noise: text over the brightest pixel of each 40x20 box; ${notes.join('; ')})`;
}
