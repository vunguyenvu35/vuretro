// STEAM-STARTING-1: the card "Opening Steam…", the notice without the fix and the failure card on the real page (screen spec
// docs/03-design/STEAM-STARTING-1/screen-spec.md 9). The page boots with `#steamopen=<case>` (ui/src/lib/mock.js) and a clock
// that can be moved on, so a wait of five minutes takes a moment: `__skip(ms)` runs every timer in its order. The picture
// scenarios measure and are photographed; `:checks` and `:order` walk through the rows that need no picture.

import { FAKE_PAD, hold } from './ui-shots.home.mjs';
import { parseRgb, contrastRatio } from './ui-shots.lib.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** variant -> the page's hash. */
const LIBRARY = {
  '': 'steamopen=cold',
  rail: 'steamopen=cold',
  menu: 'steamopen=cold',
  longer: 'steamopen=nowindow',
  uninstall: 'steamgames,steamopen=cold',
  notice: 'steamopen=cold,leftover',
  'notice-other': 'steamopen=cold,other',
  'notice-game': 'steamopen=cold,leftover',
  failed: 'steamopen=closedlog',
  checks: 'steamopen=cold',
  order: 'steamopen=cold',
  focus: 'steamopen=cold',
  access: 'steamopen=cold',
};
// on Home the Steam game of `steamplay=` is the one in front, so its "…" menu has the Open Steam row
const HOME = { '': 'steamplay=w1,steamopen=cold', notice: 'steamplay=w1,steamopen=cold,leftover', failed: 'steamplay=w1,steamopen=closedlog' };
const name = (kind) => (v) => `${kind}:steam-opening${v ? `:${v}` : ''}`;
export const STEAM_OPENING_SCENARIOS = [...Object.keys(LIBRARY).map(name('library')), ...Object.keys(HOME).map(name('home'))];

/** The hash a scenario boots with, or null for any other scenario. */
export function steamOpeningHash(sc) {
  if (sc?.tab !== 'steam-opening') return null;
  return `${sc.kind},${(sc.kind === 'home' ? HOME : LIBRARY)[sc.variant ?? '']}`;
}

const overlap = (a, b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;

/** Problems of the card from its measurements (VSS-3 to 6); [] when it is fine. `height`: wanted, off Home, when it is known. */
export function openingProblems(m) {
  const c = m.card;
  if (!c) return ['the card is not drawn'];
  const bad = [];
  const want = (what, got, wanted, tol = 1) => Math.abs(got - wanted) > tol && bad.push(`${what} is ${got.toFixed(1)} (wanted ${wanted.toFixed(1)})`);
  if (!m.home) {
    want('left', c.left, m.side + 20);
    want('the gap to the bottom', m.win.height - c.bottom, 20);
    want('width', c.width, Math.min(350, m.win.width - m.side - 40));
    if (m.height) want('height', c.height, m.height, 2);
    if (c.left < m.side || m.add.some((b) => b && overlap(c, b))) bad.push('the card covers the sidebar');
  } else {
    want('left', c.left, 0.05 * m.win.width);
    want('bottom', c.bottom, m.play.top - 24 * m.u);
    want('width', c.width, m.slot);
    for (const [what, b] of [['Play', m.play], ['the "…" button', m.more], ['the panel', m.panel], ['the shelf frame', m.frame]]) if (b && overlap(c, b)) bad.push(`the card covers ${what}`);
  }
  if (m.x) {
    const size = m.home ? 40 * m.u : 24;
    want('the X width', m.x.width, size);
    want('the X height', m.x.height, size);
    want('the X to the right edge', c.right - m.x.right, m.home ? 16 * m.u : 15);
    if (m.title) want('the X centre', (m.x.top + m.x.bottom) / 2, (m.title.top + m.title.bottom) / 2);
  }
  return bad;
}

const CLOCK = `(() => {
  const real = performance.now.bind(performance), later = window.setTimeout.bind(window);
  const queue = new Map(); let off = 0, id = 1e6;
  performance.now = () => real() + off;
  const first = () => [...queue].sort((a, b) => a[1].at - b[1].at)[0];
  const run = () => { for (let n = first(); n && n[1].at <= performance.now(); n = first()) { queue.delete(n[0]); n[1].f(...n[1].a); } };
  window.setTimeout = (f, ms = 0, ...a) => { queue.set(++id, { f, a, at: performance.now() + (Number(ms) || 0) }); later(run, ms); return id; };
  window.clearTimeout = (k) => queue.delete(k);
  setInterval(run, 5);
  window.__skip = async (ms) => {
    const end = off + ms;
    while (off < end) { const n = first(); off = Math.min(end, off + Math.max(1, n ? n[1].at - performance.now() : ms)); run(); for (let i = 0; i < 6; i++) await null; }
    await new Promise((r) => later(r, 30));
  };
  window.__openCalls = 0;
})()`;

const STATE = `(() => { const q = (s) => document.querySelector(s); const t = (e) => e ? e.innerText.replace(/\\s+/g, ' ').replace(' ✕', '').trim() : null;
  const vis = (e) => e && getComputedStyle(e).visibility !== 'hidden' ? e : null;
  return { a: t(q('.so:not(.note)')), b: t(q('.so.note')), play: t(q('.sw')), qx: t(vis(q('.qx'))), setup: t(q('.banner.prep')), playing: document.querySelectorAll('.banner .stop').length,
    toasts: [...document.querySelectorAll('.toast .body')].map(t), calls: window.__openCalls, signs: window.__steamSigns ?? [], count: document.querySelectorAll('.so').length }; })()`;

const MEASURE = `(() => { const b = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }; };
  const q = (s) => document.querySelector(s); const root = getComputedStyle(document.documentElement);
  return { win: { width: innerWidth, height: innerHeight }, side: b(q('aside'))?.width ?? 0, card: b(q('.so')), x: b(q('.so .x')), title: b(q('.so .title')),
    add: [...document.querySelectorAll('aside button')].map(b), u: parseFloat(root.getPropertyValue('--home-u')) || 1, slot: parseFloat(root.getPropertyValue('--home-slot')) || 0,
    play: b(q('[data-play]')), more: b(q('[data-more]')), panel: b(q('.panel')), frame: b(q('[data-frame]')) }; })()`;

const S1 = 'Opening Steam… ';
const S2 = `${S1}This can take a minute or more. Steam’s window opens by itself.`;
const S3 = `${S1}This can take a minute or more. Then confirm the uninstall in Steam’s window.`;
const S4 = `${S1}This is taking longer than usual. Steam may be updating itself. You can keep using Vuretro.`;
const B0 = 'Steam is running without Vuretro’s fix for the Dock and menu bar.';
const B1 = `${B0} To bring the fix back, quit and reopen Vuretro, then open Steam.`;
const B2 = `${B0} To bring the fix back, finish your game, then quit and reopen Vuretro.`;
const F1 = 'Steam did not open Steam closed before its window appeared. Open Steam to try again.';
const F2 = 'Steam did not open Steam is running, but its window has not appeared. Open Steam to try again. If that does not help, quit and reopen Vuretro.';
const T2 = 'Confirm the uninstall in Steam’s window.';

const ROW = `[...document.querySelectorAll('aside .menu [role=menuitem]')].find((b) => /Steam/.test(b.textContent))`;

/** One page of a scenario, with everything a person does to it. */
function driver(page, waitFor, base, bad) {
  const d = {
    async load(hash, { rail = false, script = '' } = {}) {
      const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: `${script}; ${CLOCK}; try { localStorage.clear(); ${rail ? "localStorage.setItem('vuretro.sidebarFolded', '1');" : ''} } catch (e) {}` });
      await page.send('Page.navigate', { url: 'about:blank' });
      await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
      await page.send('Page.navigate', { url: `${base}/#${hash}` });
      await waitFor(page, hash.startsWith('home') ? `!!document.querySelector('section.home [data-play]')` : `!!document.querySelector('.card')`, 'the page');
      await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: boot.identifier });
      await sleep(150);
    },
    skip: (ms) => page.evaluate(`__skip(${ms}).then(() => true)`),
    async menu() {
      await page.evaluate(`document.querySelector('aside .more').click()`);
      await waitFor(page, `!!(${ROW})`, 'the Steam row');
    },
    async row() {
      await d.menu();
      const r = await page.evaluate(`(() => { const b = ${ROW}; return { text: b.textContent.trim(), disabled: b.disabled }; })()`);
      await page.evaluate(`document.querySelector('aside .more').click()`);
      return r;
    },
    /** Press the row; gives how long the card took to be there, in ms (null: not within 90 ms). */
    async open() {
      await d.menu();
      return page.evaluate(`(async () => { const t = performance.now(); (${ROW}).click(); while (performance.now() - t < 90) { if (document.querySelector('.so')) return performance.now() - t; await new Promise((r) => requestAnimationFrame(r)); } return null; })()`);
    },
    async gameMenu(title) {
      if (title) await page.evaluate(`(() => { const c = [...document.querySelectorAll('.card')].find((c) => c.textContent.includes(${JSON.stringify(title)})); c.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 500, clientY: 200 })); })()`);
      else await page.evaluate(`document.querySelector('section.home [data-more]').click()`);
      await waitFor(page, `[...document.querySelectorAll('.menu button')].length > 3`, 'the menu of the game');
    },
    async choose(label) {
      const ok = await page.evaluate(`(() => { const b = [...document.querySelectorAll('.menu button')].find((b) => b.textContent.trim().startsWith(${JSON.stringify(label)})); b?.click(); return !!b; })()`);
      if (!ok) throw new Error(`no "${label}" in the menu`);
      await sleep(60);
    },
    async uninstall() {
      await d.gameMenu('Sample Puzzle Lab');
      await d.choose('Uninstall in Steam…');
    },
    async openOnHome() {
      await waitFor(page, `document.querySelector('section.home')?.innerText.includes('Sample Steam Game')`, 'the Steam game in front on Home');
      await d.gameMenu(null);
      await d.choose('Open Steam');
    },
    async play(title) {
      await page.evaluate(`[...document.querySelectorAll('.card')].find((c) => c.textContent.includes(${JSON.stringify(title)})).click()`);
      await waitFor(page, `[...document.querySelectorAll('button.btn.primary')].some((b) => /Play/.test(b.textContent))`, 'the Play button');
      await page.evaluate(`[...document.querySelectorAll('button.btn.primary')].find((b) => /Play/.test(b.textContent)).click()`);
      await sleep(80);
    },
    /** One of the mock's other cards (`mockCards`). */
    async other(call) {
      await page.evaluate(`(mockCards.${call}, true)`);
      await sleep(60);
    },
    async x(sel = '.so .x') {
      await page.evaluate(`document.querySelector('${sel}').click()`);
      await sleep(60);
    },
    async key(k, code) {
      await page.send('Input.dispatchKeyEvent', { type: k === 'Enter' ? 'keyDown' : 'rawKeyDown', key: k, code: k, windowsVirtualKeyCode: code, ...(k === 'Enter' ? { text: '\r' } : {}) });
      await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code: k, windowsVirtualKeyCode: code });
      await sleep(60);
    },
    /** The wanted keys of the state; everything else is not looked at. */
    async expect(what, wanted) {
      const s = await page.evaluate(STATE);
      for (const [k, v] of Object.entries(wanted)) {
        const ok = v instanceof RegExp ? v.test(s[k] ?? '') : JSON.stringify(s[k]) === JSON.stringify(v);
        if (!ok) bad.push(`${what}: ${k} is ${JSON.stringify(s[k])} (wanted ${v instanceof RegExp ? v : JSON.stringify(v)})`);
      }
      if (s.count > 1) bad.push(`${what}: ${s.count} cards in one place`);
      return s;
    },
    async place(what, home, height) {
      const m = await page.evaluate(MEASURE);
      bad.push(...openingProblems({ ...m, home, height }).map((p) => `${what}: ${p}`));
      return m.card;
    },
    async same(what, a, b) {
      if (!a || !b || ['left', 'bottom', 'width'].some((k) => Math.abs(a[k] - b[k]) > 1)) bad.push(`${what}: not in the same place`);
    },
  };
  return d;
}

/** VSS-1, 2, 7 to 13, 15, 17, 19, 20, and the page's side of 26, 28 and 29: the course of an opening. */
async function checks(d, page, bad) {
  const L = 'library,steamopen=';
  // VSS-2
  for (const c of ['warm500', 'warm2900']) {
    await d.load(L + c);
    await d.open();
    let seen = 0;
    for (let t = 0; t < 3300; t += 100) {
      await d.skip(100);
      seen += (await d.expect(c, {})).count;
    }
    if (seen) bad.push(`VSS-2 ${c}: the card was drawn`);
  }
  await d.load(L + 'warm');
  await d.open();
  await d.skip(2600);
  await d.expect('VSS-2, before 3 s', { a: null });
  await d.skip(400);
  await d.expect('VSS-2, at 3 s', { a: S2 });
  // VSS-1, 11, 9, 12, 13, 7, 10 (F2)
  await d.load(L + 'nowindow');
  const row = async (what, text) => {
    const r = await d.row();
    if (r.text !== text || r.disabled) bad.push(`${what}: the row reads "${r.text}", disabled ${r.disabled}`);
  };
  await row('VSS-11 before', 'Open Steam');
  if ((await d.open()) === null) bad.push('VSS-1: no card within 90 ms');
  await d.expect('VSS-1', { a: S2, toasts: [] });
  await row('VSS-11', 'Opening Steam…');
  await d.skip(5000);
  await d.expect('VSS-9', { a: S2 });
  await d.open();
  await d.menu();
  await page.evaluate(`(${ROW}).focus()`);
  await d.key('Enter', 13);
  await d.expect('VSS-12', { a: S2, calls: 1 });
  await d.x();
  await d.expect('VSS-13', { a: null, calls: 1, signs: [] });
  await row('VSS-11, hidden', 'Opening Steam…');
  await d.open();
  await d.expect('VSS-12, after X', { a: S2, calls: 1 });
  const before = await d.place('VSS-7', false, 110);
  await d.skip(112_000);
  await d.expect('VSS-7, before 120 s', { a: S2 });
  await d.skip(5000);
  await d.expect('VSS-7, after 120 s', { a: S4 });
  await d.same('VSS-7', before, await d.place('VSS-7', false));
  await d.x();
  await d.skip(180_000);
  await d.expect('VSS-10, F2 (VSS-13: after X)', { a: null, qx: new RegExp(`^${F2.replace(/[.]/g, '\\.')} The log below may say more\\. Open Steam Log`), toasts: [] });
  await row('VSS-11 after', 'Open Steam');
  await d.skip(60_000);
  await d.expect('VSS-10, F2 stays', { qx: /^Steam did not open/ });
  await d.x('.qx .x');
  await d.expect('VSS-29, closed', { qx: null, signs: ['failure'] });
  // VSS-10 (F1, no log), and the retry from the card
  await d.load(L + 'closed');
  await d.open();
  await d.skip(2100);
  await d.expect('VSS-10, F1', { a: null, qx: `${F1} Open Steam`, toasts: [] });
  await d.skip(60_000);
  await d.expect('VSS-10, F1 stays', { qx: `${F1} Open Steam` });
  await page.evaluate(`document.querySelector('.qx .opensteam').click()`);
  await sleep(80);
  await d.expect('Open Steam of the failure card', { a: S2, qx: null, calls: 2 });
  await d.load(L + 'closedfast');
  await d.open();
  await d.skip(220);
  await d.expect('VSS-10, failed in the first second', { a: null, qx: `${F1} Open Steam`, toasts: [] });
  // VSS-8
  await d.load(L + 'cold');
  await d.open();
  await d.skip(9000);
  await d.expect('VSS-8, before 10 s', { a: S2 });
  await d.skip(1300);
  await d.expect('VSS-8, the window came', { a: null, qx: null, toasts: [] });
  await d.load(L + 'coldfast');
  await d.open();
  await d.skip(500);
  await d.expect('VSS-8, the first second', { a: S2 });
  await d.skip(600);
  await d.expect('VSS-8, after it', { a: null });
  // a late window, and a window that cannot be told
  await d.load(L + 'latewindow');
  await d.open();
  await d.skip(301_000);
  await d.expect('late window, F2', { qx: `${F2} Open Steam` });
  await d.skip(30_000);
  await d.expect('late window, gone', { qx: null, signs: [] });
  await d.load(L + 'untold');
  await d.open();
  await d.skip(51_000);
  await d.expect('VSS-26', { a: null, qx: null, toasts: [] });
  for (const [c, toast] of [['notsetup', 'Steam is not set up any more. Set it up from the Add games menu.'], ['isbusy', 'Steam is already being set up.']]) {
    await d.load(L + c);
    await d.open();
    await d.skip(250);
    await d.expect(`VSS-28 ${c}`, { a: null, qx: null, toasts: [toast] });
  }
  // VSS-15
  await d.load('library,steamgames,steamopen=cold');
  await d.uninstall();
  await d.skip(200);
  await d.expect('VSS-15, Steam stopped', { a: S3, toasts: [] });
  await d.gameMenu('Sample Puzzle Lab');
  if (!(await page.evaluate(`[...document.querySelectorAll('.menu button')].some((b) => b.textContent.trim() === 'Opening Steam…' && !b.disabled)`))) bad.push('VSS-11: the menu of the Steam game does not say Opening Steam…');
  await d.load('library,steamgames,steamopen=warm500');
  await d.uninstall();
  await d.skip(600);
  await d.expect('VSS-15, Steam running', { a: null, toasts: [T2] });
  // VSS-17, 19, 20
  await d.load(L + 'stops,leftover');
  await d.open();
  await d.skip(8000);
  await d.expect('VSS-17, while A shows', { b: null, signs: [] });
  const a = await d.place('A', false);
  await d.skip(2300);
  await d.expect('VSS-17, after A', { a: null, b: B1, signs: ['notice'] });
  await d.same('VSS-17', a, await d.place('B', false));
  await d.play('Sample Runner');
  await d.expect('VSS-19, a game open', { b: B2, playing: 1 });
  await d.other('exited()');
  await d.expect('VSS-19, the game ended', { b: B1 });
  await d.skip(12_100);
  await d.expect('VSS-20, gone after its time', { b: null });
  await d.load(L + 'stops,leftover');
  await d.open();
  await d.skip(10_200);
  await page.evaluate(`window.dispatchEvent(new Event('blur'))`);
  await sleep(60);
  await d.skip(65_000);
  await d.expect('VSS-20, in the background', { b: B1 });
  await d.skip(6200);
  await d.expect('VSS-20, Steam stopped', { b: null });
  await page.evaluate(`window.dispatchEvent(new Event('focus'))`);
  await d.open();
  await d.skip(10_300);
  await d.expect('VSS-20, the next run', { b: B1, signs: ['notice', 'notice'] });
  for (const [c, want] of [['cold,other', B0], ['cold', null], ['closed,leftover', null], ['warm500', null]]) {
    await d.load(L + c);
    await d.open();
    await d.skip(10_300);
    await d.expect(`VSS-19 ${c}`, { b: want });
  }
  // a page loaded in each stage (VSS-20, VSS-29)
  for (const [c, want] of [['at-opening', { a: S2 }], ['at-longer', { a: S4 }], ['at-quiet', { a: null }], ['at-nowindow', { qx: /^Steam did not open Steam is running/ }], ['at-closed', { qx: /^Steam did not open Steam closed/ }], ['at-notice', { b: B1 }], ['at-shown', { b: null }]]) {
    await d.load(L + c);
    await d.expect(`loaded ${c}`, want);
  }
}

/** VSS-16 and VSS-21: one card at a time. */
async function order(d, page, bad) {
  await d.load('library,steamplay=w1,steamopen=nowindow,leftover');
  await d.open();
  await d.skip(3000);
  await d.expect('A before Play', { a: S2, play: null });
  // counted at every frame from the press on, for 2 s
  await page.evaluate(`(() => { window.__samples = []; const t = performance.now(); const f = () => { window.__samples.push(document.querySelectorAll('.so, .sw').length); if (performance.now() - t < 2000) requestAnimationFrame(f); else window.__sampled = true; }; f(); })()`);
  await d.play('Sample Steam Game');
  for (let i = 0; i < 60 && !(await page.evaluate(`!!window.__sampled`)); i++) await sleep(60);
  const samples = await page.evaluate(`window.__samples`);
  const wrong = samples.filter((n) => n !== 1).length;
  if (samples.length < 40 || wrong) bad.push(`VSS-16: ${wrong} of ${samples.length} samples without exactly one card`);
  await d.expect('VSS-16, Play’s card', { a: null, b: null, play: /^Starting Steam/ });
  await page.evaluate(`[...document.querySelectorAll('.sw button')].find((b) => b.textContent.trim() === 'Stop waiting').click()`);
  await sleep(100);
  await d.expect('A after Play’s card', { a: S2, play: null });
  await d.other(`preparing('Installing corefonts (winetricks)')`);
  await d.expect('the setup card', { a: null, setup: /^Setting the game up/ });
  await d.other('prepared()');
  await d.expect('after the setup card', { a: S2, setup: null });
  // a message card, off Home
  await d.load('library,steamopen=cold,other');
  await d.open();
  await d.other(`quickExit('unknown')`);
  await d.expect('a message, off Home', { a: S2, qx: /closed right after it started/ });
  await d.skip(10_500);
  await d.expect('B waits for the message', { a: null, b: null, qx: /closed right after/ });
  await d.x('.qx .x');
  await d.expect('B after the message', { b: B0, signs: ['notice'] });
  await d.load('library,steamopen=at-closed');
  await d.play('Sample Runner');
  await d.expect('VSS-29, a game starts', { qx: null, signs: ['failure'] });
  // Home: a message waits behind A, and Escape does not close it unseen
  await d.load('home,steamplay=w1,steamopen=cold,leftover');
  await d.openOnHome();
  await d.other(`quickExit('unknown')`);
  await d.expect('a message, on Home', { a: S2, qx: null });
  await d.skip(10_500);
  await d.expect('the message is back after A', { a: null, b: null, qx: /closed right after/ });
  await d.x('.qx .x');
  await d.expect('B on Home', { b: B1 });
  // Home: the Playing banner keeps the place; a toast lies over it, and B's time stands still under it
  await d.load('home,steamplay=fast,steamopen=cold,leftover');
  await page.evaluate(`document.querySelector('section.home [data-play]').click()`);
  await d.skip(900);
  await d.openOnHome();
  await d.expect('the Playing banner, on Home', { a: null, playing: 1, calls: 1 });
  await d.other('exited()');
  await d.expect('the game ended, on Home', { a: S2, playing: 0 });
  await d.skip(10_300);
  await d.skip(30_000);
  await d.expect('B under a toast, on Home', { b: B1, toasts: ['Started Sample Steam Game'] });
  for (let i = 0; i < 100 && (await page.evaluate(`!!document.querySelector('.toast')`)); i++) await sleep(80);
  await d.skip(11_000);
  await d.expect('B after the toast', { b: B1, toasts: [] });
  await d.skip(1200);
  await d.expect('B after its time', { b: null });
}

const FOCUS = `(() => { const e = document.activeElement; return !e || e === document.body ? 'body' : e.matches('aside .more') ? 'more' : e.matches('aside .addbtn') ? 'add' : e.matches('[data-play]') ? 'play' : e.matches('.so .x') ? 'x' : e.tagName + '.' + e.className; })()`;

/** VSS-14 (the focus), VSS-18 (B's time) and VSS-12 with a pad. */
async function focus(d, page, bad) {
  const L = 'library,steamopen=';
  const at = async (what, wanted) => {
    const f = await page.evaluate(FOCUS);
    if (f !== wanted) bad.push(`${what}: the focus is on ${f} (wanted ${wanted})`);
  };
  // the focus stays through A1, A2, a failure, and B
  await d.load(L + 'nowindow');
  await d.open();
  await at('VSS-14, after the press', 'more');
  await d.skip(121_000);
  await at('VSS-14, A2', 'more');
  await d.skip(180_000);
  await d.expect('VSS-14', { qx: /^Steam did not open/ });
  await at('VSS-14, the failure', 'more');
  const x = () => page.evaluate(`document.querySelector('.so .x').focus()`);
  await d.load(L + 'cold,leftover');
  await d.open();
  await d.skip(5000);
  await x();
  await at('VSS-14, Tab to the X', 'x');
  await d.skip(5300);
  await d.expect('VSS-14', { b: B1 });
  await at('VSS-14, A went with the focus on its X', 'more');
  await x();
  await d.key('Escape', 27);
  await d.expect('VSS-14, Esc in B', { b: null });
  await at('VSS-14, Esc in B', 'more');
  await d.load(L + 'cold', { rail: true });
  await d.open(); // the rail hides the "…" button: its menu is opened by script
  await x();
  await d.key('Enter', 13);
  await d.expect('VSS-14, the rail', { a: null });
  await at('VSS-14, the rail', 'add');
  await d.load('home,steamplay=w1,steamopen=cold');
  await d.openOnHome();
  await x();
  await d.skip(10_300);
  await d.expect('VSS-14, Home', { a: null });
  await at('VSS-14, Home', 'play');

  // VSS-18
  const still = {
    'the window in the background': [() => page.evaluate(`window.dispatchEvent(new Event('blur'))`), () => page.evaluate(`window.dispatchEvent(new Event('focus'))`)],
    'the pointer in it': [async () => page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...(await page.evaluate(`(() => { const r = document.querySelector('.so').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`)) }), () => page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 900, y: 200 })],
    'the focus in it': [x, () => page.evaluate(`document.querySelector('aside .more').focus()`)],
  };
  await d.load(L + 'at-notice');
  await d.skip(11_300);
  await d.expect('VSS-18, before 12 s', { b: B1 });
  await d.skip(900);
  await d.expect('VSS-18, after 12 s', { b: null });
  for (const [what, [stop, go]] of Object.entries(still)) {
    await d.load(L + 'at-notice');
    await d.skip(5000);
    await stop();
    await sleep(80);
    await d.skip(30_000);
    await d.expect(`VSS-18, ${what}`, { b: B1 });
    await go();
    await sleep(80);
    await d.skip(6000);
    await d.expect(`VSS-18, ${what}, its remaining time`, { b: B1 });
    await d.skip(1200);
    await d.expect(`VSS-18, ${what}, then gone`, { b: null });
  }

  // VSS-12, pad A on the row; and the card is no pad stop
  await d.load(L + 'nowindow', { script: FAKE_PAD });
  await d.open();
  await d.menu();
  await page.evaluate(`(${ROW}).focus()`);
  await hold(page, 'a', 80);
  await d.expect('VSS-12, pad A', { a: S2, calls: 1 });
  await at('VSS-12, pad A', 'more');
  // a stand-in button at the height of the X, just right of the card: the nearest thing to its left would be the X
  await page.evaluate(`(() => { const x = document.querySelector('.so .x').getBoundingClientRect(); const b = document.createElement('button'); b.textContent = '.'; b.style.cssText = 'position:fixed;z-index:99;width:24px;height:24px;top:' + x.top + 'px;left:' + (x.right + 40) + 'px'; document.body.append(b); b.focus(); })()`);
  await hold(page, 'left', 60);
  if ((await page.evaluate(FOCUS)) === 'x') bad.push('the pad moved to the X; the card is no pad stop');
  // the label of a menu that is open when the opening ends
  await d.load('library,steamgames,steamopen=cold');
  await d.open();
  await d.gameMenu('Sample Puzzle Lab');
  await d.skip(10_300);
  const label = await page.evaluate(`[...document.querySelectorAll('.menu button')].map((b) => b.textContent.trim()).find((t) => /Steam…?$/.test(t) && t.startsWith('Open'))`);
  if (label !== 'Open Steam') bad.push(`VSS-11: the open menu still reads "${label}"`);
}

/** VSS-22 (contrast), 23 (screen reader), 24 (reduced motion). */
async function access(d, page, bad) {
  const notes = [];
  const look = async (what) => {
    const m = await page.evaluate(`(() => { const c = document.querySelector('.so'); const fg = (s) => { const e = c.querySelector(s); return e ? getComputedStyle(e).color : null; };
      return { bg: getComputedStyle(c).backgroundColor, opacity: getComputedStyle(c).opacity, text: [fg('.title'), fg('.text'), fg('.text strong')], icon: [fg('.x'), fg('.ico')] }; })()`);
    if (m.opacity !== '1') bad.push(`VSS-22, ${what}: the card is not opaque`);
    for (const [kind, min] of [['text', 4.5], ['icon', 3]]) {
      for (const c of m[kind].filter(Boolean)) {
        const r = contrastRatio(parseRgb(c), parseRgb(m.bg));
        notes.push(r);
        if (r < min) bad.push(`VSS-22, ${what}: a ${kind} has ${r.toFixed(2)}:1 (wanted ${min}:1)`);
      }
    }
  };
  // every text that is put into the live region, in its order
  const LISTEN = `addEventListener('DOMContentLoaded', () => { window.__read = []; let last = null;
    new MutationObserver(() => { const e = document.querySelector('.so[role=status][aria-live=polite]'); const t = e ? e.querySelector('.text').textContent : null; if (t !== last || (e && e !== window.__card)) { if (t) window.__read.push(t); last = t; window.__card = e; } }).observe(document.body, { childList: true, subtree: true, characterData: true }); })`;
  await d.load('library,steamopen=stops,leftover', { script: LISTEN });
  await d.open();
  await sleep(300);
  await look('A');
  const bar = await page.evaluate(`(() => { const b = document.querySelector('.so [role=progressbar]'); return { name: b.getAttribute('aria-label'), value: b.hasAttribute('aria-valuenow') }; })()`);
  if (bar.name !== 'Opening Steam' || bar.value) bad.push(`VSS-23: the bar is named "${bar.name}", with a value: ${bar.value}`);
  for (const tile of ['Settings', 'Cores']) {
    await page.evaluate(`document.querySelector('.tile[title^="${tile}"]').click()`);
    await sleep(80);
  }
  await page.evaluate(`document.querySelector('.homerow').click()`);
  await sleep(400);
  await d.expect('VSS-23, on Home', { a: S2 });
  await look('A on Home');
  await d.skip(10_300);
  await sleep(300);
  await look('B on Home');
  const read = async (what, wanted) => {
    const got = await page.evaluate(`window.__read`);
    if (JSON.stringify(got) !== JSON.stringify(wanted.map((t) => t.replace(S1, '')))) bad.push(`VSS-23, ${what}: put into the live region: ${JSON.stringify(got)}`);
  };
  await read('A, three pages, B', [S2, B1]);
  await d.load('library,steamopen=nowindow', { script: LISTEN });
  await d.open();
  await d.skip(125_000);
  await d.skip(100_000);
  await read('A1, A2', [S2, S4]);
  // VSS-24
  const moving = `(() => { const c = document.querySelector('.so'); return { running: c.getAnimations({ subtree: true }).length, fade: getComputedStyle(c).animationDuration }; })()`;
  await d.load('library,steamopen=cold');
  await d.open();
  const m = await page.evaluate(moving);
  if (m.fade !== '0.2s' || m.running < 1) bad.push(`the card fades in ${m.fade}, ${m.running} animations (wanted 0.2s, the bar moving)`);
  await page.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  try {
    for (const c of ['at-opening', 'at-notice']) {
      await d.load(`library,steamopen=${c}`);
      const r = await page.evaluate(moving);
      if (r.running) bad.push(`VSS-24, ${c}: ${r.running} animations with reduced motion`);
    }
  } finally {
    await page.send('Emulation.setEmulatedMedia', { features: [] });
  }
  return `lowest contrast ${Math.min(...notes).toFixed(2)}:1`;
}

export async function runSteamOpening(page, sc, size, waitFor, base) {
  const bad = [];
  const v = sc.variant ?? '';
  const home = sc.kind === 'home';
  const d = driver(page, waitFor, base, bad);
  let note = '';
  const walks = {
    checks: [checks, 'VSS-1, 2, 7 to 13, 15, 17, 19, 20, 26, 28 and a page loaded in each stage'],
    order: [order, 'VSS-16, and VSS-21 with Play, setup, message, Playing banner and toast'],
    focus: [focus, 'VSS-14, 18, and 12 with a pad'],
    access: [access, 'VSS-22, 23, 24'],
  };
  if (walks[v]) {
    const more = await walks[v][0](d, page, bad);
    note = `${walks[v][1]}${more ? `; ${more}` : ''}`;
  } else {
    await d.load(steamOpeningHash(sc), { rail: v === 'rail' });
    if (v === 'uninstall') await d.uninstall();
    else if (home) await d.openOnHome();
    else await d.open();
    if (v === 'longer') await d.skip(121_000);
    if (v.startsWith('notice')) await d.skip(10_300);
    if (v === 'notice-game') await d.play('Sample Runner');
    if (v === 'failed') await d.skip(2100);
    if (v === 'menu') await d.menu();
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: size.w - 30, y: 300 });
    await page.evaluate(`document.fonts.ready.then(() => true)`);
    await sleep(300);
    const want = { longer: { a: S4 }, uninstall: { a: S3 }, notice: { b: B1 }, 'notice-other': { b: B0 }, 'notice-game': { b: B2 }, failed: { a: null, qx: /^Steam did not open/ } }[v] ?? { a: S2 };
    await d.expect(v || 'the card', want);
    note = 'the message card reads F0 and F1';
    if (v !== 'failed') {
      if (v === '' && !home) {
        // VSS-3: the same place on the other pages
        for (const tile of ['Settings', 'Controls', 'Cores']) {
          await page.evaluate(`document.querySelector('.tile[title^="${tile}"]').click()`);
          await sleep(120);
          await d.place(`on ${tile}`, false, 110);
        }
        await page.evaluate(`[...document.querySelectorAll('aside nav button')].find((b) => /^\\s*All/.test(b.textContent)).click()`);
        await waitFor(page, `!!document.querySelector('.card')`, 'the Library again');
        await sleep(400);
      }
      const c = await d.place(v || 'the card', home, v.startsWith('notice') ? null : 110);
      if (c) note = `card ${c.width.toFixed(1)} x ${c.height.toFixed(1)} at ${c.left.toFixed(1)}, ${c.top.toFixed(1)}; place, size, X and text checked`;
    }
  }
  if (bad.length) {
    if (!process.env.UI_SHOTS_KEEP_FAILED) throw new Error(bad.join('; '));
    console.log(`      problems of ${sc.name}:\n        ${bad.join('\n        ')}`);
    note = `${bad.length} PROBLEMS, picture kept: UI_SHOTS_KEEP_FAILED`;
  }
  return ` (${size.w}x${size.h}: ${note})`;
}
