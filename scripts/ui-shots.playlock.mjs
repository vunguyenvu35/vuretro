// PLAY-LOCK-01 on the real page (screen spec docs/03-design/PLAY-LOCK-01/screen-spec.md 11): the page boots as a reload while a
// game is open or starting (`#playing=`, ui/src/lib/mock.js), is used like a person would, and is measured. The picture is
// what is left on the screen. `mockLock.calls` holds what was asked of the backend.
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const SHOOTER = '/roms/neogeo/shooter.zip';
const enc = encodeURIComponent;
const ROUTES = {
  'library:play-lock:grid': `library,playing=${SHOOTER}`,
  'library:play-lock:list': `library,playing=${SHOOTER}`,
  'library:play-lock:menu': `library,playing=${SHOOTER}`,
  'library:play-lock:starting': `library,playing=starting-${SHOOTER}`,
  'library:play-lock:native': 'native,playing=demo',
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
  await (sc.kind === 'home' ? runHome(tools, sc) : runLibrary(tools, sc));
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}: looks, reasons, presses and calls checked)`;
}

async function runLibrary({ page, bad, want, mouse, waitFor }, { variant }) {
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
  if (variant === 'list') {
    // it ends by itself: everything is free at once
    await page.evaluate(`mockLock.end()`);
    await sleep(250);
    want('after the end', await page.evaluate(`[document.querySelectorAll('.held, .playing, .banner').length, ${DETAILS}.textContent.trim(), document.querySelector('.hero .btn').textContent.trim()]`), [0, '▶ Play', '▶ Resume']);
    await page.evaluate(`document.querySelector('[aria-label="Grid view"]')?.focus()`);
  }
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

async function runHome() {
  throw new Error('run 4');
}
void enc;
