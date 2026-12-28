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
  dialog: 'steam=signedOut,steamopen=cold',
  lift: 'steamopen=closedlog',
  retry: 'steamopen=closed',
  everywhere: 'steamopen=cold',
  above: 'steamopen=cold',
  setup: 'steamopen=cold',
  'dialog-signin': 'steam=signedOut,steamopen=cold',
  'dialog-opening': 'steam=signedOut,steamopen=nowindow',
  'dialog-failed': 'steam=signedOut,steamopen=closedlog',
  'failed-game': 'steamopen=closedlog',
  wide: 'steamopen=cold',
};
// on Home the Steam game of `steamplay=` is the one in front, so its "…" menu has the Open Steam row
const HOME = { '': 'steamplay=w1,steamopen=cold', notice: 'steamplay=w1,steamopen=cold,leftover', failed: 'steamplay=w1,steamopen=closedlog', setup: 'steamplay=w1,steamopen=cold', game: 'steamplay=fast,steamopen=cold', 'failed-game': 'steamplay=fast,steamopen=closedlog' };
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
    async load(hash, { rail = false, script = '', side = 0 } = {}) {
      const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: `${script}; ${CLOCK}; try { localStorage.clear(); ${rail ? "localStorage.setItem('vuretro.sidebarFolded', '1');" : ''} ${side ? `localStorage.setItem('vuretro.sidebar', '${side}');` : ''} } catch (e) {}` });
      await page.send('Page.navigate', { url: 'about:blank' });
      await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
      await page.send('Page.navigate', { url: `${base}/#${hash}` });
      await waitFor(page, hash.includes(',empty') ? `!!document.querySelector('.so')` : hash.startsWith('home') ? `!!document.querySelector('section.home [data-play]')` : `!!document.querySelector('.card')`, 'the page');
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
    /** Through the setup to the dialog's sign-in step. */
    async signIn() {
      await d.menu();
      await page.evaluate(`(${ROW}).click()`);
      await waitFor(page, `!!document.querySelector('.sd .primary')`, 'the Steam dialog');
      await page.evaluate(`document.querySelector('.sd .primary').click()`);
      await waitFor(page, `document.querySelector('.sd h2')?.textContent === 'Sign in to Steam'`, 'the sign-in step');
      await sleep(80);
    },
    /** `click` (a JS expression) and then every frame for 90 ms: how many ms until `there` holds (null: never), and how many frames had neither `there` nor `before`. */
    timed: (click, there, before = 'true') => page.evaluate(`(async () => { const t = performance.now(); let took = null, none = 0; ${click}; await null; while (performance.now() - t < 90) { await new Promise((r) => requestAnimationFrame(r)); const is = !!(${there}); if (is && took === null) took = performance.now() - t; if (!is && !(${before})) none++; } return { took, none }; })()`),
    /** From the next click on, on the page's own clock: when `sel` goes. Read it with `life()`. */
    watch: (sel) => page.evaluate(`(() => { const l = (window.__life = { from: null, gone: null }); let was = false; window.addEventListener('click', () => (l.from = performance.now()), { capture: true, once: true });
      new MutationObserver((_, o) => { const is = !!document.querySelector('${sel}'); if (was && !is) (l.gone = performance.now()), o.disconnect(); was = is; }).observe(document.body, { childList: true, subtree: true }); return true; })()`),
    async life(what) {
      const { from, gone } = await page.evaluate('window.__life');
      const ms = from === null || gone === null ? null : gone - from;
      if (ms === null || ms < 995 || ms > 1200) bad.push(`${what}: the sign was there for ${ms} ms (wanted 1000 to 1200)`);
    },
    async noToast() {
      for (let i = 0; i < 100 && (await page.evaluate(`!!document.querySelector('.toast')`)); i++) await sleep(80);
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
  await d.skip(81_000);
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
  await d.expect('the setup card', { a: S2, setup: /^Setting the game up/ });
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
  // Home: the opening fails with a log while Play waits: Play's card alone, then the failure (page test r2, R1)
  await d.load('home,steamplay=w1,steamopen=closedlog');
  await d.openOnHome();
  await page.evaluate(`document.querySelector('section.home [data-play]').click()`);
  await d.skip(3000);
  await d.expect('R1, a failure behind Play’s card', { a: null, qx: null, play: /^Starting Steam/ });
  await page.evaluate(`[...document.querySelectorAll('.sw button')].find((b) => b.textContent.trim() === 'Stop waiting').click()`);
  await sleep(100);
  await d.expect('R1, the failure after Play’s card', { play: null, qx: /^Steam did not open/ });
  // Home: the Playing banner keeps the place; a toast lies over it, and B's time stands still under it
  await d.load('home,steamplay=fast,steamopen=cold,leftover');
  await page.evaluate(`document.querySelector('section.home [data-play]').click()`);
  await d.skip(900);
  await d.openOnHome();
  await d.expect('the Playing banner, on Home', { a: S2, playing: 1, calls: 1 });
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

const FOCUS = `(() => { const e = document.activeElement; return !e || e === document.body ? 'body' : e.matches('aside .more') ? 'more' : e.matches('aside .addbtn') ? 'add' : e.matches('[data-play]') ? 'play' : e.matches('.so .x') ? 'x' : e === [...document.querySelectorAll('aside button, section.home [data-zone=topbar]')].find((b) => !b.disabled && b.getClientRects().length) ? 'first' : e.tagName + '.' + e.className; })()`;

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

  // P5: neither button can be pressed (an import runs), and Home without games
  for (const rail of [false, true]) {
    for (const [c, how] of [['cold', 'itself'], ['at-opening', 'X on A'], ['at-notice', 'X on B']]) {
      await d.load(L + c, { rail });
      if (how === 'itself') await d.open();
      await page.evaluate(`document.querySelectorAll('aside .more, aside .addbtn').forEach((b) => (b.disabled = true))`);
      await x();
      if (how === 'itself') await d.skip(10_300);
      else await d.key('Enter', 13);
      await d.expect(`VSS-14, no Add games, ${how}`, { count: 0 });
      await at(`VSS-14, no Add games, ${how}${rail ? ', rail' : ''}`, 'first');
    }
  }
  for (const c of ['at-opening', 'at-notice']) {
    await d.load(`home,empty,steamopen=${c}`);
    await x();
    await d.key('Enter', 13);
    await at(`VSS-14, Home without games, ${c}`, 'first');
  }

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

const DLG = `(() => { const s = document.querySelector('.sd'); if (!s) return null; const c = s.querySelector('.callout'); const b = [...s.querySelectorAll('.btns button')]; const r = b.map((e) => e.getBoundingClientRect());
  return { title: s.querySelector('h2').textContent, text: s.innerText.replace(/\\s+/g, ' '), callout: c ? c.innerText.replace(/\\s+/g, ' ').trim() : null, alert: s.querySelector('[role=alert]')?.innerText.replace(/\\s+/g, ' ').replace('⚠ ', '').trim() ?? null,
    log: !!s.querySelector('.logrow'), bar: !!s.querySelector('.callout [role=progressbar]'), live: !!s.querySelector('.callout [role=status][aria-live=polite]'), left: b[0].textContent.trim(), enabled: !b[0].disabled, tops: r.map((e) => e.top),
    focus: document.activeElement === window.__left, scrolls: s.scrollHeight > s.clientHeight + 1, seen: r[0].top >= s.getBoundingClientRect().top && r[0].bottom <= s.getBoundingClientRect().bottom && r[0].bottom <= innerHeight }; })()`;
const SMALL = ' Vuretro never sees your password. If Steam asks for a code, it is in your email or in the Steam mobile app.';
const DT0 = `Sign in in Steam’s window with your Steam account name and password, or scan the QR code with the Steam mobile app. The window can take a minute to appear. If you do not see it, press Open Steam.${SMALL}`;
const DT1 = `${S1}This can take a minute or more. Then sign in in Steam’s window.${SMALL}`;
const DT2 = `${S1}This is taking longer than usual. Steam may be updating itself. You can close this and keep using Vuretro.${SMALL}`;
const DT3 = 'Steam did not open Steam closed before its window appeared.';
const DT4 = 'Steam did not open Steam is running, but its window has not appeared. If trying again does not help, quit and reopen Vuretro.';
const LEFT = `document.querySelector('.sd .btns button')`;

/** VSS-30, 31, 31b: the sign-in dialog says itself that Steam is opening. */
async function dialog(d, page, bad) {
  let tops = null;
  const see = async (what, wanted) => {
    const s = await page.evaluate(DLG);
    if (!s) return bad.push(`${what}: no dialog`);
    for (const [k, v] of Object.entries(wanted)) if (s[k] !== v) bad.push(`${what}: ${k} is ${JSON.stringify(s[k])} (wanted ${JSON.stringify(v)})`);
    if (/window is open/i.test(s.text)) bad.push(`${what}: it says that a window is open`);
    if (!s.enabled || !s.seen) bad.push(`${what}: the left button is disabled or not in view`);
    if (s.callout) {
      if (s.scrolls) bad.push(`${what}: the dialog scrolls`);
      tops ??= s.tops;
      if (s.tops.some((t, i) => Math.abs(t - tops[i]) > 1)) bad.push(`${what}: the buttons moved from ${tops} to ${s.tops}`);
    }
    await d.expect(what, { a: null, b: null, qx: null });
  };
  const D1 = { callout: DT1, bar: true, live: true, left: 'Opening Steam…' };
  const press = async (what) => {
    const { took } = await d.timed(`window.__left = ${LEFT}; __left.click()`, `document.querySelector('.callout [role=progressbar]')`);
    if (took === null) bad.push(`${what}: no sign within 90 ms`);
  };
  const boot = async (c, o) => (await d.load(`library,steam=signedOut,steamopen=${c}`, o), await d.signIn());
  for (const c of ['nowindow', 'warm']) {
    await boot(c);
    await see(`VSS-31 ${c}, D0`, { callout: DT0, left: 'Open Steam', bar: false });
    await press(`VSS-30 ${c}`);
    await see(`VSS-30 ${c}, D1`, { ...D1, focus: true });
    await d.key('Enter', 13);
    await d.expect(`VSS-30 ${c}, a second press`, { calls: 1, toasts: [] });
    await d.skip(121_000);
    await see(`VSS-31 ${c}, D2`, { callout: DT2, left: 'Opening Steam…', focus: true });
    await d.skip(180_000);
    const log = c === 'nowindow';
    await see(`VSS-31 ${c}, D3`, { callout: null, alert: DT4 + (log ? ' The log below may say more.' : ''), log, left: 'Try again', focus: true });
    await press(`VSS-31 ${c}, Try again`);
    await see(`VSS-31 ${c}, D1 again`, { ...D1, focus: true });
  }
  for (const [c, log] of [['closed', false], ['closedlog', true]]) {
    await boot(c);
    await press(c);
    await d.skip(2100);
    await see(`VSS-31 ${c}`, { alert: DT3 + (log ? ' The log below may say more.' : ''), log, left: 'Try again', focus: true });
  }
  // the keyboard, and the pad
  await boot('warmfast', { script: FAKE_PAD });
  for (const [how, act] of [['Enter', () => d.key('Enter', 13)], ['pad A', () => hold(page, 'a', 80)]]) {
    await page.evaluate(`(window.__left = ${LEFT}).focus()`);
    await page.evaluate(`window.__openCalls = 0`);
    await d.watch('.callout [role=progressbar]');
    await act();
    // the window came after 0.2 s; the sign stays its first second
    await d.skip(1300);
    await d.life(`VSS-30, ${how}`);
    await see(`VSS-30, ${how}, after it`, { callout: DT0, left: 'Open Steam', focus: true });
    await d.expect(`VSS-30, ${how}`, { calls: 1, toasts: [] });
  }
  // VSS-31b
  for (const how of ['Close', 'Escape']) {
    await boot('closed');
    await press(how);
    const { took } = await d.timed(how === 'Close' ? `document.querySelectorAll('.sd .btns button')[1].click()` : `window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))`, `document.querySelector('.so') && !document.querySelector('.sd')`);
    if (took === null) bad.push(`VSS-31b, ${how}: no card within 90 ms`);
    await d.expect(`VSS-31b, ${how}`, { a: S2, calls: 1 });
    await d.skip(2100);
    await d.expect(`VSS-31b, ${how}, then a failure`, { a: null, qx: `${F1} Open Steam` });
  }
  await boot('closed');
  await press('D3');
  await d.skip(2100);
  await page.evaluate(`document.querySelectorAll('.sd .btns button')[1].click()`);
  await sleep(150);
  await d.expect('VSS-31b, closed on a failure', { a: null, qx: null, signs: ['failure'] });
}

/** VSS-32, 33, 36: a game is open, or the sidebar is wide. */
async function lift(d, page, bad) {
  const BOXES = `(() => { const b = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }; }; const q = (s) => b(document.querySelector(s));
    const stop = document.querySelector('.banner .stop'); const s = b(stop); const os = q('.qx .opensteam'); const qx = q('.qx');
    return { game: b(stop?.closest('.banner')), stop: stop ? document.elementFromPoint(s.left + s.width / 2, s.top + s.height / 2) === stop : null, so: q('.so'), qx, open: !os || (os.top >= qx.top && os.bottom <= qx.bottom),
      u: parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--home-u')) || 1, rest: ['[data-play]', '[data-more]', '.panel', '[data-frame]'].map((s) => [s, q(s)]), win: { w: innerWidth, h: innerHeight } }; })()`;
  const near = (what, got, want) => Math.abs(got - want) > 1 && bad.push(`${what} is ${got.toFixed(1)} (wanted ${want.toFixed(1)})`);
  const over = async (what, card, home) => {
    const m = await page.evaluate(BOXES);
    const c = m[card];
    if (!c || !m.game) return bad.push(`${what}: ${c ? 'no Playing banner' : 'the card is not drawn'}`);
    if (!m.stop) bad.push(`${what}: Stop cannot be clicked`);
    if (!m.open) bad.push(`${what}: its Open Steam is not in view`);
    near(`${what}: the gap to the banner`, m.game.top - c.bottom, home ? 12 * m.u : 10);
    if (home) {
      near(`${what}: left`, c.left, 0.05 * m.win.w);
      for (const [s, b] of m.rest) if (b && overlap(c, b)) bad.push(`${what}: it covers ${s}`);
    } else near(`${what}: the gap to the right`, m.win.w - c.right, 20);
  };
  // VSS-32
  for (const rail of [false, true]) {
    for (const [c, ms] of [['closedlog', 2100], ['nowindow', 301_000]]) {
      await d.load(`library,steamopen=${c}`, { rail });
      await d.play('Sample Runner');
      await d.open();
      await d.skip(ms);
      await d.expect('VSS-32', { qx: /^Steam did not open/, playing: 1 });
      await over(`VSS-32 ${c}${rail ? ', rail' : ''}`, 'qx', false);
    }
  }
  await d.other('exited()');
  const m = await page.evaluate(BOXES);
  near('VSS-32, the game ended: the bottom', m.win.h - m.qx.bottom, 20);
  // VSS-33
  const play = async (c) => {
    await d.load(`home,steamplay=fast,steamopen=${c}`);
    await waitFor(page, `document.querySelector('section.home')?.innerText.includes('Sample Steam Game')`, 'the Steam game in front on Home');
    await page.evaluate(`document.querySelector('section.home [data-play]').click()`);
    await d.skip(900);
  };
  for (const [c, ms] of [['closedlog', 2100], ['nowindow', 301_000]]) {
    await play(c);
    await d.gameMenu(null);
    const { took } = await d.timed(`[...document.querySelectorAll('.menu button')].find((b) => b.textContent.trim() === 'Open Steam').click()`, `document.querySelector('.so')`);
    if (took === null) bad.push('VSS-33: no card within 90 ms');
    await d.expect('VSS-33, under a toast', { a: S2, playing: 1, toasts: ['Started Sample Steam Game'] });
    await over('VSS-33 A', 'so', true);
    await d.skip(ms);
    await d.expect('VSS-33, the failure', { qx: /^Steam did not open/, playing: 1 });
    await over(`VSS-33 ${c}`, 'qx', true);
  }
  await play('cold,leftover');
  await d.openOnHome();
  await d.skip(10_300);
  await d.expect('VSS-33 B', { b: B2, playing: 1 });
  await over('VSS-33 B', 'so', true);
  // VSS-36, for a window of 1000 px; in a wider one nothing meets
  const narrow = (await page.evaluate('innerWidth')) === 1000;
  for (const side of [224, 300, 440]) {
    for (const other of ['message', 'banner', 'B']) {
      await d.load(`library,steamopen=cold${other === 'B' ? ',leftover' : ''}`, { side });
      if (other === 'message') await d.other(`quickExit('unknown')`);
      else {
        await d.play('Sample Runner');
        await page.evaluate(`document.querySelector('.banner .stop').closest('.banner').style.width = '360px'`);
        await page.evaluate(`document.querySelector('.banner .stop').closest('.banner').style.boxSizing = 'border-box'`);
        await d.noToast();
      }
      await d.open();
      if (other === 'B') await d.skip(10_300);
      await sleep(60);
      const b = await page.evaluate(BOXES);
      const c = other === 'message' ? b.qx : b.game;
      const what = `VSS-36, sidebar ${side}, ${other}`;
      if (!b.so || !c) bad.push(`${what}: a card is not drawn`);
      else {
        if (overlap(b.so, c)) bad.push(`${what}: they overlap`);
        near(`${what}: the bottom`, b.so.bottom, narrow && side > 224 ? c.top - 10 : b.win.h - 20);
      }
    }
  }
  async function waitFor(p, expr, what) {
    for (let i = 0; i < 100; i++, await sleep(50)) if (await p.evaluate(expr)) return;
    throw new Error(`waited for ${what}`);
  }
}

/** VSS-34, 35: the retry from the failure card, and Steam that stops under it. */
async function retry(d, page, bad) {
  for (const c of ['closed', 'warm']) {
    for (const how of ['button', 'menu']) {
      await d.load(`library,steamopen=${c}`);
      await d.open();
      await d.skip(c === 'closed' ? 2100 : 301_000);
      await d.expect(`VSS-34 ${c}`, { a: null, qx: /^Steam did not open/ });
      if (how === 'menu') await d.menu();
      const { took, none } = await d.timed(how === 'button' ? `document.querySelector('.qx .opensteam').click()` : `(${ROW}).click()`, `document.querySelector('.so') && !document.querySelector('.qx')`, `document.querySelector('.qx')`);
      if (took === null || none) bad.push(`VSS-34 ${c}, ${how}: the card after ${took} ms, ${none} frames with neither`);
      await d.expect(`VSS-34 ${c}, ${how}`, { a: S2, qx: null, toasts: [] });
      const r = await d.row();
      if (r.text !== 'Opening Steam…') bad.push(`VSS-34 ${c}: the row reads "${r.text}"`);
    }
  }
  // the window after 0.2 s
  await d.load('library,steamopen=at-nowindow-warmfast');
  await d.expect('VSS-34, fast', { qx: /^Steam did not open/ });
  await d.watch('.so');
  await page.evaluate(`document.querySelector('.qx .opensteam').click()`);
  await d.skip(1300);
  await d.life('VSS-34, fast');
  await d.expect('VSS-34, fast, after it', { a: null, qx: null });
  // VSS-35
  await d.load('library,steamopen=quits');
  await d.open();
  await d.skip(301_000);
  await d.expect('VSS-35', { qx: /^Steam did not open Steam is running/ });
  await d.skip(20_000);
  await d.expect('VSS-35, Steam closed', { qx: /^Steam did not open Steam’s window did not appear, and Steam is closed now\. Open Steam to try again\. The log below may say more\. Open Steam Log/ });
  await d.skip(20_000);
  await d.expect('VSS-35, Steam runs again', { qx: /^Steam did not open Steam is running/ });
}

/** AC-ST-14: every place with Open Steam, with and without a game open, Steam stopped and running without a window: a sign within 3 s. (The dialog: `dialog`.) */
async function everywhere(d, page, bad) {
  const button = (sel) => async () => {
    const ok = await page.evaluate(`(() => { const b = [...document.querySelectorAll('${sel} button')].find((b) => b.textContent.trim() === 'Open Steam'); b?.click(); return !!b; })()`);
    if (!ok) throw new Error(`no Open Steam in ${sel}`);
  };
  const places = {
    'the Add games menu': [d.open],
    'the Add games menu, on Settings': [async () => (await page.evaluate(`document.querySelector('.tile[title^="Settings"]').click()`), await sleep(120), d.open())],
    'the menu of a game': [async () => (await d.gameMenu('Sample Puzzle Lab'), d.choose('Open Steam'))],
    'the menu of a game, on Home': [d.openOnHome, true],
    'a message card': [async () => (await d.other(`quickExit('steamgame')`), button('.qx')()), false, true],
    'a message card, on Home': [async () => (await d.other(`quickExit('steamgame')`), button('.qx')()), true, true],
  };
  for (const c of ['nowindow', 'warm']) {
    for (const game of [false, true]) {
      for (const [what, [press, home, alone]] of Object.entries(places)) {
        if (game && alone) continue; // that card comes when a game has ended
        await d.load(home ? `home,steamplay=fast,steamopen=${c}` : `library,steamgames,steamopen=${c}`);
        if (game && home) await page.evaluate(`document.querySelector('section.home [data-play]').click()`);
        else if (game) await d.play('Sample Runner');
        if (game) await d.skip(900);
        await press();
        await d.skip(3050);
        await d.expect(`AC-ST-14, ${what}, ${c}`, { a: S2, playing: game ? 1 : 0, calls: 1 });
      }
    }
  }
  // Play's own card is the sign for its Open Steam button
  await d.load('home,steamplay=w2,steamopen=warm');
  await page.evaluate(`document.querySelector('section.home [data-play]').click()`);
  await d.skip(1500);
  await button('.sw')();
  await d.skip(3050);
  await d.expect('AC-ST-14, Play’s card', { play: /^Waiting for Steam sign-in/, calls: 1 });
}

/** VSS-37: the setup card or the core download card is there; the opening card stands above it. */
async function above(d, page, bad) {
  const BOX = `(() => { const b = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom }; };
    return { so: b(document.querySelector('.so')), other: b([...document.querySelectorAll('.banner')].find((e) => !e.querySelector('.stop'))), h: innerHeight, w: innerWidth, frame: b(document.querySelector('[data-frame]')), same: document.querySelector('.so') === window.__card }; })()`;
  const near = (what, got, want) => Math.abs(got - want) > 1 && bad.push(`${what} is ${got.toFixed(1)} (wanted ${want.toFixed(1)})`);
  const others = { 'the setup card': [() => d.other(`preparing('Installing corefonts (winetricks)')`), 'prepared()'], 'the download card': [() => d.other(`downloading('snes9x_libretro')`), 'downloaded()'] };
  const pages = [['library', 224, {}], ['library', 64, { rail: true }], ['library', 440, { side: 440 }], ['home', 0, {}]];
  for (const [name, [show, end]] of Object.entries(others)) {
    for (const [view, side, o] of pages) {
      const home = view === 'home';
      const what = `VSS-37, ${name}, ${home ? 'Home' : `sidebar ${side}`}`;
      // Play a game first when its core is fetched; then, for Home, go there: the Steam game is in front
      const boot = async () => {
        const core = name === 'the download card';
        await d.load(home ? `${core ? 'library' : 'home'},steamplay=w1,steamopen=cold,leftover` : 'library,steamopen=cold,leftover', o);
        if (core) await d.other('holdLaunch()'), await d.play('Sample Adventure');
        if (core && home) await page.evaluate(`document.querySelector('.homerow').click()`), await sleep(400);
        await show();
      };
      await boot();
      const before = (await page.evaluate(BOX)).other;
      if (!before) { bad.push(`${what}: it is not drawn`); continue; }
      await (home ? d.gameMenu(null) : d.menu());
      const { took } = await d.timed(home ? `[...document.querySelectorAll('.menu button')].find((b) => b.textContent.trim() === 'Open Steam').click()` : `(${ROW}).click()`, `document.querySelector('.so')`);
      if (took === null) bad.push(`${what}: no card within 90 ms`);
      await d.expect(what, { a: S2, b: null });
      const m = await page.evaluate(`(window.__card = document.querySelector('.so'), ${BOX})`);
      if (!m.so) continue;
      const meets = m.so.left < before.right;
      if (overlap(m.so, m.other)) bad.push(`${what}: they overlap`);
      near(`${what}: its top`, m.other.top, before.top);
      if (home) {
        if (m.other.top - m.so.bottom < 9.5) bad.push(`${what}: the gap is ${(m.other.top - m.so.bottom).toFixed(1)}`);
        if (m.frame && overlap(m.so, m.frame)) bad.push(`${what}: it covers the shelf frame`);
      } else near(`${what}: the bottom`, m.so.bottom, meets ? m.other.top - 10 : m.h - 20);
      if (side === 440 && m.w === 1000 && meets) bad.push(`${what}: they meet`);
      // it goes: A is at its usual place, and is still the same element (nothing is read again)
      await d.other(end);
      const after = await page.evaluate(BOX);
      if (!after.so || !after.same) bad.push(`${what}: the card was drawn anew`);
      await d.place(`${what}, after it`, home);
      // B waits for the other card
      await boot();
      await (home ? d.openOnHome() : d.open());
      await d.skip(10_300);
      await d.expect(`${what}, B is due`, { a: null, b: null, signs: [] });
      await d.other(end);
      await d.expect(`${what}, B after it`, { b: B1, signs: ['notice'] });
    }
  }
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
    dialog: [dialog, 'VSS-30, 31, 31b'],
    lift: [lift, 'VSS-32, 33, 36'],
    retry: [retry, 'VSS-34, 35'],
    everywhere: [everywhere, 'AC-ST-14'],
    above: [above, 'VSS-37'],
  };
  if (walks[v]) {
    const more = await walks[v][0](d, page, bad);
    note = `${walks[v][1]}${more ? `; ${more}` : ''}`;
  } else {
    await d.load(steamOpeningHash(sc), { rail: v === 'rail', side: v === 'wide' ? 440 : 0 });
    const game = v.endsWith('game') && v !== 'notice-game';
    if (game && home) {
      await waitFor(page, `document.querySelector('section.home')?.innerText.includes('Sample Steam Game')`, 'the Steam game in front on Home');
      await page.evaluate(`document.querySelector('section.home [data-play]').click()`);
      await d.skip(900);
    } else if (game) await d.play('Sample Runner');
    if (v === 'setup') await d.other(`preparing('Installing corefonts (winetricks)')`);
    if (v === 'wide') await d.other(`quickExit('unknown')`);
    if (v.startsWith('dialog')) {
      await d.signIn();
      if (v !== 'dialog-signin') await page.evaluate(`${LEFT}.click()`);
    } else if (v === 'uninstall') await d.uninstall();
    else if (home) await d.openOnHome();
    else await d.open();
    if (v === 'longer') await d.skip(121_000);
    if (v.startsWith('notice')) await d.skip(10_300);
    if (v === 'notice-game') await d.play('Sample Runner');
    if (v.includes('failed')) await d.skip(2100);
    if (game) await d.noToast();
    if (v === 'menu') await d.menu();
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: size.w - 30, y: 300 });
    await page.evaluate(`document.fonts.ready.then(() => true)`);
    await sleep(300);
    const want = { longer: { a: S4 }, uninstall: { a: S3 }, notice: { b: B1 }, 'notice-other': { b: B0 }, 'notice-game': { b: B2 }, failed: { a: null, qx: /^Steam did not open/ }, 'failed-game': { qx: /^Steam did not open/, playing: 1 }, game: { a: S2, playing: 1 } }[v] ?? (v.startsWith('dialog') ? { a: null, qx: null } : null) ?? { a: S2 };
    await d.expect(v || 'the card', want);
    note = v.startsWith('dialog') ? 'measured by :dialog' : v === 'setup' ? 'measured by :above' : game || v === 'wide' ? 'measured by :lift' : 'the message card reads F0 and F1';
    if (v !== 'failed' && !game && v !== 'wide' && v !== 'setup' && !v.startsWith('dialog')) {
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
