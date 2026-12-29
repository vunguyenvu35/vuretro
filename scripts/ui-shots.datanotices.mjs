// SEC-AUDIT-1.3: the data notices on the real page (screen spec docs/03-design/SEC-AUDIT-1.3/screen-spec.md 9). The page boots with
// `#data=<case>` (ui/src/lib/dataNotices.fixtures.js); `dataMock` then plays the backend. `library:data:<case>` and `home:data:<case>`
// check the place and take the picture; `home:data-empty:<case>` is Home without games; `library:data-course` and
// `home:data-course` go through the courses that have times, keys and other cards in them (VDN-8 to VDN-18, VDN-20).
import { quickExitProblems, boxesOverlap } from './ui-shots.lib.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
/** The numbers of the mockup, in its order; `relink` presses Link a folder in the sidebar and lets that save fail. */
const LIBRARY = ['full', 'cannotwrite', 'whole', 'settings', 'both', 'unreadable', 'unreadablesettings', 'unreadableboth', 'nocopy', 'awaysettings', 'notmarked', 'appearedsettings', 'refused', 'relink'];
const HOME = ['part', 'unreadablesettings', 'awaysettings', 'relink'];
const EMPTY = ['settings', 'whole', 'both', 'unreadablesettings', 'unreadableboth', 'awaysettings', 'awayboth', 'notmarked', 'refused'];

export const DATA_SCENARIOS = [
  ...LIBRARY.map((c) => `library:data:${c}`), ...HOME.map((c) => `home:data:${c}`), ...EMPTY.map((c) => `home:data-empty:${c}`),
  'library:data-playing', 'home:data-playing', 'library:data-course', 'home:data-course',
];

export const isDataScenario = (sc) => ['data', 'data-empty', 'data-playing', 'data-course'].includes(sc?.tab) && ['library', 'home'].includes(sc.kind);

export function dataHash(sc) {
  if (!isDataScenario(sc)) return null;
  if (sc.tab === 'data-course') return `${sc.kind},data=part`;
  if (sc.tab === 'data-playing') return `${sc.kind},data=part,playing=demo`;
  const page = sc.tab === 'data-empty' ? 'home,empty' : sc.kind;
  return `${page},data=${sc.variant === 'relink' ? 'hold' : sc.variant}`;
}

const MEASURE = `(() => {
  const b = (el) => { if (!el) return null; const r = el.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }; };
  const q = (s) => document.querySelector(s);
  const card = q('.qx');
  const root = getComputedStyle(document.documentElement);
  return {
    win: { width: innerWidth, height: innerHeight }, card: b(card), chip: b(q('.qx .chip')), x: b(q('.qx .x')),
    role: card.getAttribute('role'), ariaLive: card.getAttribute('aria-live'), dismiss: q('.qx .x').getAttribute('aria-label'),
    focusKept: !card.contains(document.activeElement), scrolls: card.scrollHeight - card.clientHeight,
    overflowX: ['.title', '.body', '.loglabel'].map((s) => { const e = q('.qx ' + s); return e ? e.scrollWidth - e.clientWidth : 0; }),
    u: parseFloat(root.getPropertyValue('--home-u')) || 1, slot: parseFloat(root.getPropertyValue('--home-slot')) || 0,
    play: b(q('[data-play]')), more: b(q('[data-more]')), panel: b(q('.panel')), frame: b(q('[data-frame]')), bar: b(q('[data-bar]')),
    welcome: [...document.querySelectorAll('.empty button')].map((e) => ({ what: e.textContent.trim(), ...b(e) })),
    buttons: [...card.querySelectorAll('button, a')].map((e) => e.getAttribute('aria-label') ?? e.textContent.trim()),
    title: q('.qx .title').textContent, body: q('.qx .body').textContent, label: q('.qx .loglabel')?.textContent ?? '',
    labelLines: (() => { const e = q('.qx .loglabel'); return e ? Math.round(e.getBoundingClientRect().height / parseFloat(getComputedStyle(e).lineHeight)) : 0; })(),
    labelMuted: (() => { const e = q('.qx .loglabel'); if (!e) return true; const p = document.createElement('i'); p.style.color = 'var(--muted)'; e.append(p); const same = getComputedStyle(p).color === getComputedStyle(e).color; p.remove(); return same; })(),
  };
})()`;

/** Problems of the card on Home without games (VDN-7). */
export function emptyProblems(m) {
  const bad = [];
  const near = (a, b) => Math.abs(a - b) <= 1;
  const c = m.card;
  if (!near(c.left, 0.05 * m.win.width)) bad.push(`the card's left is ${c.left.toFixed(1)} (wanted 5 % of the width)`);
  if (!near(m.win.height - c.bottom, 0.05 * m.win.height)) bad.push(`the card's bottom is ${(m.win.height - c.bottom).toFixed(1)} px from the window (wanted 5 % of the height)`);
  const width = Math.min(1280 * m.u, 0.9 * m.win.width);
  if (!near(c.width, width)) bad.push(`the card is ${c.width.toFixed(1)} px wide (wanted ${width.toFixed(1)})`);
  if (!m.welcome.some((b) => b.what === 'Try the demo')) bad.push('"Try the demo" is not on the page');
  for (const b of m.welcome) {
    if (boxesOverlap(c, b)) bad.push(`the card covers "${b.what}"`);
    else if (c.top - b.bottom < 7.5) bad.push(`the card is ${(c.top - b.bottom).toFixed(1)} px under "${b.what}" (wanted 8)`);
  }
  return bad;
}

export async function runDataNotice(page, sc, size, waitFor) {
  const home = sc.kind === 'home';
  const ready = sc.tab === 'data-empty' ? `!!document.querySelector('.empty button')` : home ? `!!document.querySelector('section.home [data-play]')` : `document.querySelectorAll('.card').length > 3`;
  await waitFor(page, ready, 'the page to load');
  if (sc.tab === 'data-course') return home ? homeCourse(page, waitFor) : libraryCourse(page, waitFor);
  if (sc.tab === 'data-playing') return besideBanner(page, home, waitFor);
  if (sc.variant === 'relink') {
    // linkFolder of the page: the stand-in refuses the save of the link
    await page.evaluate(`(() => { dataMock.refuseLink('notMarked'); return true; })()`);
    await linkAFolder(page, waitFor, home);
  }
  if (sc.variant === 'refused') {
    await waitFor(page, `document.querySelector('.qx .title')?.textContent.includes('cannot open')`, 'the notice of the start');
    await sleep(800);
    await page.evaluate(`(() => { document.querySelector('.qx .x').click(); return true; })()`);
    await sleep(50);
    await page.evaluate(`(() => { dataMock.fail('settings', 'unreadable'); return true; })()`);
  }
  await waitFor(page, `!!document.querySelector('.qx')`, 'the card');
  await waitFor(page, `!document.querySelector('.toast')`, 'the toasts to go', 9000);
  await page.evaluate(`document.fonts.ready.then(() => true)`);
  await sleep(400);
  const m = await page.evaluate(MEASURE);
  const bad = sc.tab === 'data-empty' ? emptyProblems(m) : quickExitProblems({ ...m, home });
  if (sc.tab === 'data-empty') bad.push(...quickExitProblems({ ...m, home: false }).filter((p) => !/^the card('s| width)/.test(p) || /aria|role/.test(p)));
  if (m.scrolls > 1) bad.push(`the text is ${m.scrolls} px higher than the card`);
  const u = home ? m.u : 1;
  const want = home ? [36 * u, 40 * u] : [30, 24];
  if (Math.abs(m.chip.width - want[0]) > 1 || Math.abs(m.x.width - want[1]) > 1) bad.push(`chip ${m.chip.width}, X ${m.x.width} (wanted ${want})`);
  if (m.labelLines > 1 || !m.labelMuted) bad.push(`the label "${m.label}" has ${m.labelLines} lines, muted: ${m.labelMuted} (mockup 9 to 11: one muted line)`);
  const names = m.label ? 'Show in folder,Dismiss' : 'Dismiss';
  if (m.buttons.join() !== names) bad.push(`the buttons are ${m.buttons} (wanted ${names}, VDN-19)`);
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}: "${m.title}", card ${m.card.width.toFixed(1)} x ${m.card.height.toFixed(1)} at ${m.card.left.toFixed(1)}, ${m.card.top.toFixed(1)})`;
}

/** VDN-8: with a game open the card stands on the Playing banner, and its Stop takes the click. */
async function besideBanner(page, home, waitFor) {
  await waitFor(page, `!!document.querySelector('.qx') && !!document.querySelector('.banner .stop')`, 'the card and the Playing banner');
  await sleep(400);
  const m = await page.evaluate(`(() => {
    const stop = document.querySelector('.banner .stop'), s = stop.getBoundingClientRect();
    return { gap: stop.closest('.banner').getBoundingClientRect().top - document.querySelector('.qx').getBoundingClientRect().bottom,
      hit: stop.contains(document.elementFromPoint(s.x + s.width / 2, s.y + s.height / 2)), u: parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--home-u')) || 1 };
  })()`);
  const want = home ? 12 * m.u : 10;
  if (Math.abs(m.gap - want) > 1) throw new Error(`the card is ${m.gap.toFixed(1)} px above the banner (wanted ${want.toFixed(1)}, VDN-8)`);
  if (!m.hit) throw new Error('the middle of Stop does not take a click (VDN-8)');
  return ` (${m.gap.toFixed(1)} px above the Playing banner, Stop is free)`;
}

async function linkAFolder(page, waitFor, home) {
  const button = `[...document.querySelectorAll('button')].find((b) => ['Change', 'Link a folder…'].includes(b.textContent.trim()))`;
  if (home) {
    // Home has no such button: link in the Library, then come back
    await page.evaluate(`(() => { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true; })()`);
    await waitFor(page, `!document.querySelector('section.home')`, 'the Library');
  }
  if (!(await page.evaluate(`!!${button}`))) {
    await page.evaluate(`(() => { document.querySelector('aside .more')?.click(); return true; })()`);
    await sleep(300);
  }
  await waitFor(page, `!!${button}`, 'a button that links a folder');
  await page.evaluate(`(() => { ${button}.click(); return true; })()`);
  await waitFor(page, `!!document.querySelector('.qx')`, 'the card after the link');
  if (home) {
    await page.evaluate(`(() => { [...document.querySelectorAll('aside button')].find((b) => /home/i.test((b.getAttribute('aria-label') ?? '') + b.textContent)).click(); return true; })()`);
    await waitFor(page, `!!document.querySelector('section.home [data-play]')`, 'Home');
  }
}

const drive = (page, waitFor) => ({
  run: (code) => page.evaluate(`(() => { ${code}; return true; })()`),
  see: (js) => page.evaluate(js),
  title: () => page.evaluate(`document.querySelector('.qx')?.querySelector('.title').textContent ?? null`),
  until: (js, what, ms = 1000) => waitFor(page, js, what, ms),
  key: (key) => page.evaluate(`(() => { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: '${key}', bubbles: true })); return true; })()`),
});
const must = (ok, what) => {
  if (!ok) throw new Error(what);
};
const F = 'Your last changes are not saved yet';
const L1 = 'Some library information was damaged';
const has = (title) => `document.querySelector('.qx .title')?.textContent === ${JSON.stringify(title)}`;
const X = `document.querySelector('.qx .x').click()`;

async function libraryCourse(page, waitFor) {
  const p = drive(page, waitFor);
  await p.until(has(L1), 'L1');
  // VDN-10: another page keeps it
  await p.run(`[...document.querySelectorAll('button.tile')].find((b) => b.textContent.trim() === 'Cores').click()`);
  await sleep(300);
  must((await p.title()) === L1, 'the card went with the change of page (VDN-10)');
  // VDN-16
  await p.run(`document.querySelector('.qx .reveal').click()`);
  await sleep(100);
  const shown = await p.see('dataMock.revealed');
  must(shown.length === 1 && /damaged\/library-\d+\.json$/.test(shown[0]), `Show in folder asked for ${shown} (VDN-16)`);
  must((await p.title()) === L1, 'the card went after Show in folder (VDN-16)');
  // VDN-11, VDN-14: F takes the place, five more failures change nothing, X brings L1 back
  await p.run(`window.__cards = 0; window.__reads = 0; window.__obs = new MutationObserver((all) => { __cards = Math.max(__cards, document.querySelectorAll('.qx').length); for (const m of all) if ([...m.addedNodes].some((n) => n.classList?.contains('qx'))) __reads += 1; }); __obs.observe(document.body, { childList: true, subtree: true }); dataMock.fail('library', 'diskFull')`);
  await p.until(has(F), 'F after the failed save (VDN-11)');
  await p.run(`for (let i = 0; i < 5; i++) dataMock.fail('library', 'diskFull')`);
  await sleep(200);
  must((await p.see('window.__reads')) === 1, 'more than one new card for the same cause (VDN-11)');
  must((await p.see('window.__cards')) === 1, 'two cards at a time (VDN-14)');
  await p.run(X);
  await p.until(has(L1), 'L1 after F', 300);
  // VDN-12: saved after X: the toast, 10 px above the card (VDN-8)
  await p.run(`dataMock.save('library')`);
  await p.until(`document.querySelector('.toast')?.textContent.includes('Your changes are saved now.')`, 'the toast', 300);
  await sleep(400);
  const gap = await p.see(`document.querySelector('.qx').getBoundingClientRect().top - document.querySelector('.toast').getBoundingClientRect().bottom`);
  must(Math.abs(gap - 10) <= 1, `the toast is ${gap} px above the card (VDN-8)`);
  // VDN-17: Escape closes the card and nothing else
  await p.key('Escape');
  await sleep(100);
  must((await p.title()) === null, 'Escape did not close the card (VDN-17)');
  // VDN-18: contrast
  await p.run(`dataMock.fail('library', 'cannotWrite')`);
  await p.until(has(F), 'F again');
  await sleep(300);
  const c = await p.see(`(() => {
    const px = (v) => { const k = document.createElement('canvas').getContext('2d', { willReadFrequently: true }); k.fillStyle = v; k.fillRect(0, 0, 1, 1); return [...k.getImageData(0, 0, 1, 1).data].slice(0, 3); };
    const lum = (v) => px(v).map((x) => x / 255).map((x) => (x <= .03928 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4)).reduce((a, x, i) => a + x * [.2126, .7152, .0722][i], 0);
    const ratio = (a, b) => { const [h, l] = [lum(a), lum(b)].sort((x, y) => y - x); return (h + .05) / (l + .05); };
    const bg = getComputedStyle(document.querySelector('.qx')).backgroundColor;
    return Object.fromEntries(['.title', '.body', '.loglabel', '.x', '.chip'].map((s) => [s, ratio(getComputedStyle(document.querySelector('.qx ' + s)).color, bg)]));
  })()`);
  for (const [what, least] of [['.title', 4.5], ['.body', 4.5], ['.loglabel', 4.5], ['.x', 3], ['.chip', 3]]) must(c[what] >= least, `contrast of ${what} is ${c[what].toFixed(2)} (VDN-18)`);
  // VDN-20
  await page.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  must((await p.see(`getComputedStyle(document.querySelector('.qx')).animationName`)) === 'none', 'it fades with reduced motion (VDN-20)');
  await page.send('Emulation.setEmulatedMedia', { features: [] });
  return ` (page change, Show in folder, F over L1, five failures, X, toast, Escape, contrast ${Object.values(c).map((v) => v.toFixed(1)).join('/')}, reduced motion)`;
}

async function homeCourse(page, waitFor) {
  const p = drive(page, waitFor);
  await p.until(has(L1), 'L1');
  // VDN-17: the focus stays; the first Escape closes the card, the second leaves Home
  must(await p.see(`!document.querySelector('.qx').contains(document.activeElement)`), 'the card took the focus (VDN-17)');
  // the focus was in the card when it went: to Play, not to nothing (section 7)
  await p.run(`document.querySelector('.qx .x').focus(); ${X}`);
  await sleep(100);
  must((await p.title()) === null, 'X did not close the card');
  must(await p.see(`document.activeElement?.hasAttribute('data-play')`), 'the focus went to nothing with the card (section 7)');
  await p.run(`dataMock.fail('settings', 'notMarked')`);
  await p.until(has(F), 'F on Home');
  // VDN-14: a quick exit meanwhile waits behind F
  await p.run(`dataMock.quickExit()`);
  await sleep(200);
  must((await p.title()) === F, 'the quick exit came before F (VDN-14)');
  await p.key('Escape');
  await p.until(`/closed right after/.test(document.querySelector('.qx .title')?.textContent)`, 'the quick exit after F', 300);
  await p.key('Escape');
  await sleep(100);
  must((await p.title()) === null && (await p.see(`!!document.querySelector('section.home')`)), 'Escape did more than close the card (VDN-17)');
  await p.run(`dataMock.fail('library', 'diskFull')`);
  await p.until(has(F), 'F for the library');
  return ' (focus, X, F before a quick exit, Escape twice)';
}
