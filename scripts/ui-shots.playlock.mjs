// PLAY-LOCK-01 on the real page (screen spec docs/03-design/PLAY-LOCK-01/screen-spec.md 11): the page boots as a reload while a
// game is open or starting (`#playing=`, ui/src/lib/mock.js), is used like a person would, and is measured. The picture is
// what is left on the screen. `mockLock.calls` holds what was asked of the backend.
import { key, NOW } from './ui-shots.home.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const SHOOTER = '/roms/neogeo/shooter.zip';
const REALMS = '/roms/snes/realms.sfc'; // a long title
const RACER = '/roms/psx/racer.chd'; // never played, not a favourite
const ROUTES = {
  'library:play-lock:grid': `library,playing=${SHOOTER}`,
  'library:play-lock:list': `library,playing=${SHOOTER}`,
  'library:play-lock:list-end': `library,playing=${SHOOTER}`,
  'library:play-lock:menu': `library,playing=${SHOOTER}`,
  'library:play-lock:starting': `library,playing=starting-${SHOOTER}`,
  'library:play-lock:native': 'native,playing=demo',
  'library:play-lock:welcome': 'library,empty,playing=demo',
  'library:play-lock:wizard': `library,archive=small,playing=${SHOOTER}`,
  'library:play-lock:wizard-end': `library,archive=small,playing=${SHOOTER}`,
  'home:play-lock:welcome': 'home,empty,playing=demo',
  'home:play-lock:open': `home,playing=${SHOOTER}`,
  'home:play-lock:confirm': `home,playing=${SHOOTER}`,
  'home:play-lock:other': `home,playing=${REALMS}`,
  'home:play-lock:jump': `home,playing=${RACER}`,
  'home:play-lock:menu': `home,playing=${REALMS}`,
  'home:play-lock:demo': 'home,playing=demo',
  'home:play-lock:demo-message': 'home,playing=demo',
  'home:play-lock:starting': `home,playing=starting-${SHOOTER}`,
  'home:play-lock:steam-wait': 'home,steamgames,playing=starting-steam:620',
};
export const PLAY_LOCK_SCENARIOS = Object.keys(ROUTES);
/** The address a scenario of this module boots with, or null. */
export const playLockHash = (sc) => (sc?.tab === 'play-lock' ? ROUTES[`${sc.kind}:play-lock:${sc.variant}`] : null);

const near = (a, b, tol = 1) => Math.abs(a - b) <= tol;
const TOASTS = `[...document.querySelectorAll('.toast')].map((t) => t.textContent.replace('✕', '').trim())`;
const card = (title) => `[...document.querySelectorAll('.card')].find((c) => c.textContent.includes(${JSON.stringify(title)}))`;
const DETAILS = `[...document.querySelectorAll('aside.detail .btn.wide')].find((b) => b.classList.contains('held') || b.classList.contains('primary'))`;
/** Whether the banner's Stop is drawn and a click in its middle reaches it. */
const STOP_CLEAR = `(() => { const s = document.querySelector('.banner .stop'); if (!s) return null; const b = s.getBoundingClientRect(); return getComputedStyle(s.closest('.banner')).opacity === '1' && s.contains(document.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2)); })()`;
const look = (el) => `(() => { const e = ${el}; if (!e) return null; const s = getComputedStyle(e), b = e.getBoundingClientRect(); return { text: e.textContent.trim(), aria: e.getAttribute('aria-disabled'), disabled: e.disabled, title: e.title, icon: e.querySelector('svg')?.getBoundingClientRect().width ?? null, dot: e.querySelector('.dot')?.getBoundingClientRect().width ?? null, w: b.width, h: b.height, x: b.x + b.width / 2, y: b.y + b.height / 2, bg: s.backgroundColor, color: s.color, border: s.borderTopColor, cursor: s.cursor, transform: s.transform, filter: s.filter, over: e.scrollWidth - e.clientWidth }; })()`;

export async function runPlayLock(page, sc, size, waitFor) {
  const bad = [];
  const want = (what, got, expected) => JSON.stringify(got) === JSON.stringify(expected) || bad.push(`${what}: ${JSON.stringify(got)} (wanted ${JSON.stringify(expected)})`);
  const mouse = (type, x, y, extra = {}) => page.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1, ...extra });
  const tools = { page, bad, want, mouse, waitFor, size };
  await waitFor(page, `!!globalThis.mockLock`, 'the mock');
  if (sc.variant === 'welcome') await runWelcome(tools);
  else await (sc.kind === 'home' ? runHome(tools, sc) : runLibrary(tools, sc));
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}: looks, reasons, presses and calls checked)`;
}

async function runLibrary({ page, bad, want, mouse, waitFor }, { variant: name }) {
  const variant = name === 'list-end' ? 'list' : name;
  if (variant.startsWith('wizard')) return runWizard({ page, want, waitFor }, variant === 'wizard-end');
  if (variant === 'native') return runNative({ page, want, waitFor });
  await waitFor(page, `!!${card('Sample Racer')}`, 'the library');
  const starting = variant === 'starting';
  const reason = starting ? 'Starting Sample Shooter…' : 'Sample Shooter is open';
  const line = starting ? 'Sample Shooter is still starting. Only one game can be open.' : 'Sample Shooter is open. Close it to play another game.';
  if (variant === 'list') await page.evaluate(`document.querySelector('[aria-label="List view"]').click()`);
  await page.evaluate(`${card('Sample Racer')}.click()`);
  await waitFor(page, `!!${DETAILS}`, 'the details');
  await sleep(600);

  const b = await page.evaluate(look(DETAILS));
  want('details button', [b.text, b.aria, b.disabled, b.title], [reason, 'true', false, reason]);
  if (!near(b.icon, 14)) bad.push(`lock icon ${b.icon} px (VW-PL-8)`);
  const full = await page.evaluate(`document.querySelector('aside.detail .btn.wide:not(.held)').getBoundingClientRect().toJSON()`);
  if (!near(b.w, full.width) || !near(b.h, full.height)) bad.push(`details button ${b.w} x ${b.h} px (the free buttons: ${full.width} x ${full.height}, VW-PL-10)`);

  const own = await page.evaluate(look(`document.querySelector('.hero .btn')`));
  want('Continue card button', [own.text, own.aria, own.disabled], [starting ? 'Starting…' : 'Playing', 'true', false]);
  if (!starting) want('its dot', own.dot, 8);

  const covers = await page.evaluate(`[...document.querySelectorAll('.card')].map((c) => [c.querySelector('.title, .rname b').textContent, +getComputedStyle(c.querySelector('.cover')).opacity])`);
  for (const [t, o] of covers) if (o !== (['Sample Racer', 'Sample Shooter'].includes(t) ? 1 : 0.6)) bad.push(`cover of ${t} at ${o} (VW-PL-1, 2)`);
  want('badges', await page.evaluate(`[...document.querySelectorAll('.card .playing')].map((p) => [p.textContent, p.closest('.card').textContent.includes('Sample Shooter')])`), starting ? [] : [['Playing', true]]);
  if (variant === 'grid') {
    const at = await page.evaluate(`(() => { const p = document.querySelector('.cover .playing').getBoundingClientRect(), c = document.querySelector('.cover .playing').closest('.cover').getBoundingClientRect(); return [p.left - c.left, c.bottom - p.bottom]; })()`);
    if (!near(at[0], 6, 1.1) || !near(at[1], 6, 1.1)) bad.push(`badge at ${at} (VW-PL-5)`);
  }
  if (variant === 'list') want('the open row', await page.evaluate(`(() => { const rows = [...document.querySelectorAll('.card')], h = rows.map((r) => r.offsetHeight), open = rows.find((r) => r.querySelector('.playing')); const b = open.querySelector('.rname b'); return [b.scrollWidth - b.clientWidth, Math.max(...h) - Math.min(...h) <= 1]; })()`), [0, true]); // VW-PL-7b
  if (variant === 'list') want('row Play buttons', await page.evaluate(`[...document.querySelectorAll('.rplay')].filter((r) => getComputedStyle(r).visibility !== 'hidden').length`), 0);

  // hover, press, keyboard: the reason, and never a call
  await page.evaluate(`${DETAILS}.scrollIntoView({ block: 'center' })`);
  const p = await page.evaluate(look(DETAILS));
  await mouse('mouseMoved', p.x, p.y, { button: 'none' });
  await sleep(250);
  const h = await page.evaluate(look(DETAILS));
  want('hover', [h.cursor, h.border, h.bg], ['not-allowed', 'rgb(115, 123, 148)', b.bg]);
  await mouse('mousePressed', p.x, p.y);
  const d = await page.evaluate(look(DETAILS));
  want('pressed', [d.transform, d.filter], ['none', 'none']);
  await mouse('mouseReleased', p.x, p.y);
  await sleep(100);
  want('toast', await page.evaluate(TOASTS), [line]);
  await page.evaluate(`${DETAILS}.focus()`);
  want('focus', await page.evaluate(`document.activeElement === ${DETAILS}`), true);
  for (const type of ['rawKeyDown', 'char', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: type === 'char' ? '\r' : undefined });
  await page.evaluate(`${card('Sample Racer')}.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`);
  await page.evaluate(`${card('Sample Shooter')}.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`);
  await page.evaluate(`document.querySelector('.hero .btn').click()`);
  await sleep(100);
  want('toasts after four more presses', await page.evaluate(TOASTS), [line]);
  want('calls', await page.evaluate(`mockLock.calls`), []);
  if (!starting) want('Stop is clear of the toast', await page.evaluate(STOP_CLEAR), true);
  want('Stop buttons', await page.evaluate(`[...document.querySelectorAll('button')].filter((x) => /^Stop( game)?$/.test(x.textContent.trim())).length`), starting ? 0 : 1);
  if (!starting) {
    const s = await page.evaluate(`(() => { const e = document.querySelector('.banner small'); return [e.textContent, e.scrollWidth - e.clientWidth, /dock|wine/i.test(e.closest('.banner').outerHTML)]; })()`);
    want('banner', [/^(⌘⌥Q|Ctrl\+Alt\+Q) stops it from anywhere$/.test(s[0]), s[1], s[2]], [true, 0, false]);
  }
  want('sideways scroll', await page.evaluate(`document.documentElement.scrollWidth - innerWidth`), 0);

  if (variant === 'menu') {
    await page.evaluate(`${card('Sample Racer')}.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: 420, clientY: 330 }))`);
    await waitFor(page, `!!document.querySelector('.menu')`, 'the menu');
    want('note', await page.evaluate(`(() => { const n = document.querySelector('.menu .mtitle').nextElementSibling; return [n.className.split(' ')[0], n.textContent, getComputedStyle(n).fontSize]; })()`), ['mnote', reason, '12px']);
    want('rows off', await page.evaluate(`[...document.querySelectorAll('.menu button:disabled .l')].map((l) => l.textContent)`), ['Play', 'Select…', 'Remove from library…']); // the last two as always: it is in a linked folder
  }
  if (name === 'list-end') {
    // it ends by itself: everything is free at once
    await page.evaluate(`mockLock.end()`);
    await sleep(250);
    want('after the end', await page.evaluate(`[document.querySelectorAll('.held, .playing, .banner').length, ${DETAILS}.textContent.trim(), document.querySelector('.hero .btn').textContent.trim()]`), [0, '▶ Play', '▶ Resume']);
    await page.evaluate(`document.querySelector('[aria-label="Grid view"]')?.focus()`);
  }
}

/** The wizard's last page: a game just installed cannot be played while another is open (VW-PL-29), and is free after it. */
async function runWizard({ page, want, waitFor }, ends) {
  await waitFor(page, `[...document.querySelectorAll('button')].some((b) => /Windows game/.test(b.textContent))`, 'the library');
  await page.evaluate(`[...document.querySelectorAll('button')].find((b) => b.textContent.trim() === '+ Windows game').click()`);
  // walk to the end: choose the archive, agree, and press what goes on
  for (let i = 0; i < 80 && !(await page.evaluate(`!!document.querySelector('.playnow')`)); i++) {
    await page.evaluate(`(() => {
      const box = [...document.querySelectorAll('input[type=checkbox]:not(:checked)')].find((b) => /I understand the risk/.test(b.closest('label')?.textContent ?? ''));
      const all = [...document.querySelectorAll('footer button, [role=dialog] button')].filter((b) => !b.disabled);
      const by = (re) => all.find((b) => re.test(b.textContent.trim()));
      if (box) return box.click();
      (by(/^(Next|Unpack|Unpack and continue|Install|Summary|I agree)/) ?? by(/^(Choose|Browse)/))?.click();
    })()`);
    await sleep(200);
  }
  await waitFor(page, `!!document.querySelector('.playnow')`, `the last page of the wizard; it stands at: ${await page.evaluate(`document.querySelector('footer')?.parentElement.innerText.slice(0, 600)`)}`);
  const foot = `(() => { const b = document.querySelector('.playnow'); return [b.disabled, +getComputedStyle(b).opacity, document.querySelector('footer .why')?.textContent ?? null, [...document.querySelectorAll('footer button')].find((x) => x.textContent === 'Done').disabled]; })()`;
  want('the footer', await page.evaluate(foot), [true, 0.45, 'Sample Shooter is open', false]);
  await page.evaluate(`document.querySelector('.playnow').click()`);
  want('calls', await page.evaluate(`mockLock.calls`), []);
  if (!ends) return;
  await page.evaluate(`mockLock.end()`);
  await sleep(300);
  want('after the end', await page.evaluate(foot), [false, 1, null, false]);
}

async function runNative({ page, want, waitFor }) {
  await waitFor(page, `!!document.querySelector('section ul li .btn.held')`, 'the native games');
  want('banner', await page.evaluate(`document.querySelector('.banner .t').textContent`), 'Playing Demo');
  const b = await page.evaluate(look(`document.querySelector('section ul li .btn')`));
  want('native Play', [b.text, b.aria, b.disabled], ['Demo is open', 'true', false]);
  await page.evaluate(`document.querySelector('section ul li .btn').click()`);
  await sleep(100);
  want('toast', await page.evaluate(TOASTS), ['Demo is open. Close it to play another game.']);
  want('calls', await page.evaluate(`mockLock.calls`), []);
}

/** An empty library while the demo is open: "Play demo" is its own control, off, and one Stop is there. */
async function runWelcome({ page, want, waitFor }) {
  await waitFor(page, `!!document.querySelector('.held')`, 'the first-run page');
  const b = await page.evaluate(look(`document.querySelector('.held')`));
  want('the demo button', [b.text, b.aria, b.disabled], ['Playing', 'true', false]);
  await page.evaluate(`document.querySelector('.held').click()`);
  await sleep(150);
  want('a press', [await page.evaluate(`mockLock.calls`), await page.evaluate(TOASTS)], [[], []]);
  want('Stop buttons', await page.evaluate(`[...document.querySelectorAll('button')].filter((x) => /^Stop( game)?$/.test(x.textContent.trim())).length`), 1);
}

const PILL = `document.querySelector('[data-play]')`;
const HOME = `(() => { const now = ${NOW}; const p = ${PILL}, s = getComputedStyle(p), b = p.getBoundingClientRect(), w = p.querySelector('.words'), sq = p.querySelector('.square'), ic = p.querySelector('svg');
  const t = p.querySelector('.title'), bn = document.querySelector('.banner.onhome'), bb = bn?.getBoundingClientRect(), panel = document.querySelector('[data-panel], .panel')?.getBoundingClientRect();
  const sqs = sq && getComputedStyle(sq);
  return { ...now, text: p.textContent.trim(), label: p.getAttribute('aria-label'), disabled: p.hasAttribute('disabled'), aria: p.getAttribute('aria-disabled'), h: p.offsetHeight, w: p.offsetWidth, left: b.left, gap: innerHeight - b.bottom,
    bg: s.backgroundColor, color: s.color, outline: s.outlineWidth + ' ' + s.outlineColor, animation: s.animationName, moreOver: panel ? document.querySelector('[data-more]').getBoundingClientRect().right > panel.left : false, over: w ? w.scrollWidth - w.clientWidth : 0, pillOver: p.scrollWidth - p.clientWidth, cut: t ? t.scrollWidth > t.clientWidth : false,
    square: sq && [sq.offsetWidth, sq.offsetHeight, sqs.borderTopLeftRadius, sqs.backgroundColor], icon: ic?.getBoundingClientRect().width ?? null, u: parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--home-u')),
    focus: document.activeElement === p ? 'pill' : document.activeElement?.closest('[data-zone="shelf"]') ? 'tile' : document.activeElement?.tagName,
    bannerButtons: bn ? [...bn.querySelectorAll('button')].map((x) => x.textContent) : null, bannerGap: bb ? b.top - bb.bottom : null, bannerRight: bb ? innerWidth - bb.right : null, overPanel: bb && panel ? bb.right > panel.left && bb.bottom > panel.top : false,
    bannerPad: bn ? [getComputedStyle(bn).paddingLeft, getComputedStyle(bn).paddingRight].map(parseFloat) : null, bannerCut: bn ? bn.querySelector('small').scrollWidth - bn.querySelector('small').clientWidth : 0, system: document.querySelector('[data-system]')?.textContent.trim() ?? null, toasts: ${TOASTS}, calls: mockLock.calls, dialog: !!document.querySelector('[role=alertdialog]') }; })()`;

async function runHome(t, { variant }) {
  const { page, bad, want, waitFor, size, mouse } = t;
  await waitFor(page, `!!document.querySelector('section.home [data-play]') && ${PILL}.getClientRects().length > 0`, 'Home');
  await mouse('mouseMoved', 1, 1, { button: 'none' });
  await sleep(500);
  await page.evaluate(`delete document.documentElement.dataset.input`);
  const at = () => page.evaluate(HOME);
  const go = async (k) => { await key(page, k); await sleep(120); return at(); };
  const place = (m, what) => { // WP-5, WP-6, VW-PL-18, WP-3, WP-N2, VW-PL-24: the same in every case
    if (!near(m.left, size.w * 0.05) || !near(m.gap, size.h * 0.05 + 56 * m.u)) bad.push(`${what}: the pill is at ${m.left}, ${m.gap} from the bottom (WP-5)`);
    if (!near(m.h, 72 * m.u) || m.w > 600 * m.u + 1 || m.w < 280 * m.u - 1) bad.push(`${what}: the pill is ${m.w} x ${m.h}, u ${m.u}`);
    want(`${what}: disabled, animation, overflow, "..." over the panel`, [m.disabled, m.animation, m.over, m.pillOver, m.moreOver], [false, 'none', 0, 0, false]);
    if (m.bannerButtons?.length === 0 && !m.bannerPad.every((p) => near(p, 24 * m.u))) bad.push(`${what}: banner padding ${m.bannerPad} (WP-B4b)`);
    if (m.bannerButtons && (m.bannerGap < 8 * Math.min(1, m.u) || m.bannerRight < size.w * 0.05 - 1 || m.overPanel || m.bannerCut > 1)) bad.push(`${what}: banner gap ${m.bannerGap}, right ${m.bannerRight}, over the panel ${m.overPanel}, cut ${m.bannerCut}`);
  };
  const isStop = (m, title, what) => {
    want(what, [m.text, m.label, m.aria, m.bg, m.outline, m.bannerButtons], ['Stop game', `Stop ${title}`, null, 'rgb(19, 23, 36)', '2px rgb(255, 122, 122)', []]);
    if (!m.square || !near(m.square[0], 20 * m.u) || !near(m.square[1], 20 * m.u) || m.square[3] !== 'rgb(255, 122, 122)') bad.push(`${what}: square ${m.square} (WP-B1)`);
    place(m, what);
  };

  let m = await at();
  if (variant === 'open' || variant === 'confirm') {
    isStop(m, 'Sample Shooter', 'the open game');
    want('focus at open', m.focus, 'tile');
    m = await go('Enter');
    want('Enter on its tile', [m.focus, m.dialog, m.toasts, m.calls], ['pill', false, [], []]);
    await key(page, 'ArrowUp');
    m = await go('ArrowDown');
    want('Down from the shelf', m.focus, 'pill');
    await go('Enter');
    want('the question', await page.evaluate(`(() => { const d = document.querySelector('[role=alertdialog]'); return [d.querySelector('h2').textContent, d.querySelector('.msg').textContent, [...d.querySelectorAll('.note, .warn')].length, [...d.querySelectorAll('.buttons button')].map((b) => b.textContent), document.activeElement.textContent, !!d.querySelector('.icon circle'), d.classList.contains('danger')]; })()`),
      ['Stop Sample Shooter?', 'The game closes at once. Anything it has not saved is lost.', 0, ['Keep playing', 'Stop game'], 'Keep playing', true, true]);
    if (variant === 'confirm') return;
    m = await go('Escape');
    want('Escape', [m.dialog, m.focus, m.calls, m.text], [false, 'pill', [], 'Stop game']);
    await go('Enter');
    for (const type of ['mousePressed', 'mouseReleased']) await mouse(type, 30, size.h / 2);
    await sleep(150);
    m = await at();
    want('a click beside it', [m.dialog, m.focus, m.calls], [false, 'pill', []]);
    await go('Enter');
    if (!(await at()).dialog) throw new Error(`${bad.join('; ')}; no question after Enter: ${JSON.stringify(await at())}`);
    await page.evaluate(`[...document.querySelectorAll('[role=alertdialog] button')].find((b) => b.textContent === 'Stop game').click()`);
    await waitFor(page, `!document.querySelector('.banner.onhome')`, 'the game to end');
    await sleep(250);
    m = await at();
    want('after Stop', [m.calls, m.focus, m.aria, m.disabled, /^(Play Game|Resume)$/.test(m.text), m.bg], [['stop_game'], 'pill', null, false, true, 'rgb(255, 179, 71)']);
    await page.evaluate(`mockLock.calls.length = 0`);
    return;
  }
  if (variant === 'other' || variant === 'menu') {
    const title = 'The Legend of the Seven Sample Realms II';
    want('first tile', m.title === title, false);
    want('another game', [m.text, m.aria, m.bg, m.bannerButtons], [`${title} is open`, 'true', 'rgb(19, 23, 36)', []]);
    if (!near(m.icon, 28 * m.u)) bad.push(`lock ${m.icon} px`);
    place(m, 'another game');
    if (variant === 'menu') {
      await page.evaluate(`document.querySelector('[data-more]').click()`);
      await waitFor(page, `!!document.querySelector('.menu')`, 'the menu');
      want('note', await page.evaluate(`document.querySelector('.menu .mnote').textContent`), `${title} is open`);
      const offRows = await page.evaluate(`[...document.querySelectorAll('.menu button:disabled .l')].map((l) => l.textContent)`);
      if (!offRows.includes('Play from the start') || !offRows.some((l) => /^Continue from slot/.test(l))) bad.push(`rows off: ${offRows}`);
      return;
    }
    for (const from of ['tile', 'pill']) {
      await go('Home');
      if (from === 'pill') await go('ArrowDown');
      m = await go('Enter');
      await sleep(300);
      m = await at();
      want(`Enter on another game's ${from}`, [m.focus, m.title, m.calls, m.toasts, m.dialog], ['tile', title, [], [], false]);
      isStop(m, title, 'then');
    }
    await go('Home');
    return;
  }
  if (variant === 'jump') {
    const racer = (x, what, rest) => { want(what, [x.focus, x.title, x.selected, x.query, x.calls, x.toasts], ['tile', 'Sample Racer', 'games', rest, [], []]); isStop(x, 'Sample Racer', what); };
    const tab = async (id) => { await page.evaluate(`document.querySelector('[data-tab="${id}"]').click()`); await sleep(300); };
    await tab('favorites');
    await go('ArrowRight');
    const was = (await at()).title;
    // WP-R6: no list is drawn but the first and the last
    await page.evaluate(`(() => { globalThis.seenTabs = []; const look = () => { seenTabs.push(document.querySelector('[role=tab][aria-selected=true]').dataset.tab + document.querySelectorAll('[data-zone=shelf]').length); if (seenTabs.length < 25) requestAnimationFrame(look); }; look(); })()`);
    await go('Enter');
    await sleep(400);
    racer(await at(), 'WP-R1', null);
    const seen = await page.evaluate(`[...new Set(seenTabs)]`);
    if (seen.length > 2) bad.push(`lists drawn on the way: ${seen} (WP-R6)`);
    await tab('favorites');
    want('WP-R7', (await at()).title, was);
    // WP-R2: a search that does not match
    await tab('games');
    await key(page, '/');
    for (const c of 'shoo') await key(page, c);
    await go('ArrowDown');
    await go('Enter');
    await sleep(300);
    racer(await at(), 'WP-R2', null);
    // WP-R4: another system
    await page.evaluate(`document.querySelector('[data-system]').click()`);
    await sleep(150);
    await page.evaluate(`[...document.querySelectorAll('[role=menu] button, [role=menuitemradio], [role=option]')].find((b) => /Super Nintendo/.test(b.textContent)).click()`);
    await sleep(400);
    m = await at();
    if (!/Super Nintendo/.test(m.system)) bad.push(`the system was not chosen: ${m.system}`);
    await go('ArrowDown');
    await key(page, 'Enter');
    await key(page, 'ArrowDown'); // a pad Down right after the press reaches the pill (WP-R10)
    await sleep(300);
    m = await at();
    want('WP-R4, WP-R10', [m.focus, m.title, m.selected, /All/.test(m.system), m.calls], ['pill', 'Sample Racer', 'games', true, []]);
    return;
  }
  if (variant.startsWith('demo')) {
    want('the demo', [m.text, m.aria, m.bannerButtons], ['Demo is open', 'true', ['Stop']]);
    place(m, 'the demo');
    await go('Enter');
    m = await go('Enter');
    want('WP-R8', [m.focus, m.title, m.toasts, m.calls], ['tile', 'Sample Shooter', ['Demo is open. Close it to play another game.'], []]);
    want('its Stop takes a click', await page.evaluate(STOP_CLEAR), true);
    const gap = await page.evaluate(`(() => { const r = (q) => document.querySelector(q)?.getBoundingClientRect(), t = r('.toast'), b = r('.banner'), c = r('[data-caption]'), p = r('.panel'); return { gap: b.top - t.bottom, caption: c ? t.top < c.bottom : false, panel: p ? t.right > p.left && t.bottom > p.top : false }; })()`);
    if (!near(gap.gap, 12 * m.u) || gap.caption || gap.panel) bad.push(`the message over the banner: ${JSON.stringify(gap)}, u ${m.u} (WP-D7)`);
    if (variant === 'demo-message') return;
    await page.evaluate(`document.querySelector('.toast .x').click()`);
    await sleep(150);
    for (const k of ['ArrowDown', 'ArrowRight', 'ArrowUp', 'ArrowUp']) if ((await go(k)).name === 'Stop') bad.push('the pad reaches the banner (WP-D5)');
    await page.evaluate(`document.querySelector('.banner .stop').click()`);
    await waitFor(page, `!document.querySelector('.banner.onhome')`, 'the demo to end');
    want('Stop', (await at()).calls, ['stop_game']);
    await page.send('Page.reload');
    await waitFor(page, `document.querySelector('.banner .stop')`, 'the demo after a reload');
    await sleep(500);
    return;
  }
  // starting, steam-wait
  const title = variant === 'starting' ? 'Sample Shooter' : 'Sample Puzzle Lab';
  const order = await page.evaluate(`document.querySelector('[data-caption] h2').textContent`);
  if (order !== title) for (let i = 0; i < 20 && (await at()).title !== title; i++) await go('ArrowRight');
  m = await at();
  want('its own pill', [m.title, m.text, m.aria, m.bannerButtons], [title, 'Starting…', 'true', null]);
  place(m, 'starting');
  await go('Enter');
  m = await go('ArrowRight');
  want('another pill', [m.text, m.aria], [`Starting ${title}…`, 'true']);
  place(m, 'another while starting');
  await go('Enter');
  await sleep(200);
  m = await at();
  want('Enter there', [m.title, m.focus, m.calls, m.toasts], [title, 'tile', [], []]);
  if (variant === 'steam-wait') {
    const card = await page.evaluate(`(() => { const c = document.querySelector('.sw'); return c && [c.querySelector('.title').textContent, c.querySelector('.body')?.textContent, [...c.querySelectorAll('button')].map((b) => b.textContent)]; })()`);
    want('WP-W2', card, ['Waiting for Steam…', `If Steam’s window asks you to sign in, sign in there with your account name and password, or scan the QR code with the Steam mobile app. ${title} starts when Steam is ready.`, ['Open Steam', 'Stop waiting']]);
  } else await go('ArrowRight');
}
