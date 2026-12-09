// The cold-start scenarios of scripts/ui-shots.mjs (UI-31, Home is the screen the app opens on):
//   home:cold          the first second of the app: Home from the first frame, never a Library frame, no false Welcome while the
//                      library list is on its way (the mock delays it 1500 ms), no layout jump when it arrives, the first focus
//                      on the first tile or the first Welcome button, and a focus the user already moved is left alone (V107, V115-V125);
//   home:update-toast  the one text-only update toast on every screen: when it comes, where, that it is quiet, and that it comes once (V127-V138).
// Real page, mock backend, headless Chrome. A recorder is installed at document start (before the app's script), so nothing before
// the first paint is missed. The pure judgement of the numbers is small enough to live here.
import { homeScale } from '../ui/src/lib/homeLayout.js';
import { press } from './ui-shots.menu.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const near = (a, b, tol) => Math.abs(a - b) <= tol;

/**
 * Installed at document start. Records: every frame (state of Home, Welcome text, sidebar and card counts, where the focus is, key boxes),
 * every toast node (when it came and went, its box, the focus at that moment), and whether a sidebar or a card was ever added before Home.
 */
const RECORDER = `(() => {
  const R = (window.__rec = { frames: [], toasts: [], sawLibrary: false, homeSeen: false, firstTileAt: 0, firstWelcomeAt: 0 });
  const rect = (s) => { const e = document.querySelector(s); if (!e) return null; const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; };
  const hit = (n, sel) => n.nodeType === 1 && (n.matches(sel) || !!n.querySelector(sel));
  new MutationObserver((ms) => {
    for (const m of ms) {
      for (const n of m.addedNodes) {
        if (hit(n, 'section.home')) R.homeSeen = true;
        if (hit(n, 'aside, .card') && !R.homeSeen) R.sawLibrary = true;
        if (hit(n, '.toast')) {
          const el = n.matches('.toast') ? n : n.querySelector('.toast');
          R.toasts.push({ el, at: performance.now(), gone: 0, text: el.querySelector('.body')?.textContent ?? '', role: el.getAttribute('role'), title: el.getAttribute('title'),
            kids: [...el.children].map((c) => c.tagName.toLowerCase() + (c.className && typeof c.className === 'string' ? '.' + c.className.split(' ')[0] : '')),
            buttons: el.querySelectorAll('button, a, [role=button], [tabindex]').length, links: el.querySelectorAll('a').length,
            active: document.activeElement, activeSame: true, inToast: false });
        }
      }
      for (const n of m.removedNodes) {
        const t = R.toasts.find((x) => x.el === n);
        if (t && !t.gone) { t.gone = performance.now(); t.activeSame = document.activeElement === t.active; }
      }
    }
  }).observe(document, { childList: true, subtree: true });
  document.addEventListener('focusin', (e) => {
    const t = e.target;
    if (!R.firstTileAt && t.closest?.('[data-zone="shelf"]')) R.firstTileAt = performance.now();
    if (!R.firstWelcomeAt && t.closest?.('[data-zone="welcome"]')) R.firstWelcomeAt = performance.now();
    if (t.closest?.('.toast')) for (const x of R.toasts) x.inToast = true;
  }, true);
  const frame = () => {
    const home = document.querySelector('section.home');
    const a = document.activeElement;
    const z = a?.closest?.('[data-zone]');
    R.frames.push({ t: performance.now(), state: home?.dataset.state ?? null, welcome: document.body.textContent.includes('Welcome to vuretro'),
      asides: document.querySelectorAll('aside').length, cards: document.querySelectorAll('.card').length, toasts: document.querySelectorAll('.toast').length,
      zone: a === document.body || !a ? 'body' : z ? z.dataset.zone : 'other', tile: z?.dataset.zone === 'shelf' ? Number(z.dataset.tile) : null,
      title: home?.querySelector('[data-caption] h2')?.textContent ?? null, play: home?.querySelector('[data-play]') ? { disabled: home.querySelector('[data-play]').disabled } : null,
      tabs: home?.querySelectorAll('[role=tab]').length ?? 0, search: !!home?.querySelector('[data-search]'), h2: !!home?.querySelector('h2'),
      input: document.documentElement.dataset.input ?? null, text: home ? home.innerText.replace(/\\d{1,2}:\\d{2}/g, '').trim() : '',
      back: rect('.back'), settings: rect('[data-settings]'), bar: rect('[data-bar]'), root: rect('section.home') });
    if (R.frames.length < 4000) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
})()`;

/** A fresh document with the recorder (and `extra` page script) in place before the app starts. Returns what is needed to take it out again. */
async function fresh(page, base, hash, waitFor, extra = '') {
  await page.send('Page.navigate', { url: 'about:blank' });
  await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
  const rec = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: RECORDER });
  const ex = extra ? await page.send('Page.addScriptToEvaluateOnNewDocument', { source: extra }) : null;
  await page.send('Page.navigate', { url: `${base}/${hash}` });
  return async () => {
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: rec.identifier });
    if (ex) await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: ex.identifier });
  };
}

const REC = `(() => { const R = window.__rec; return { frames: R.frames, sawLibrary: R.sawLibrary, firstTileAt: R.firstTileAt, firstWelcomeAt: R.firstWelcomeAt }; })()`;
const rectsAlike = (a, b, tol = 1) => !!a && !!b && ['left', 'top', 'right', 'bottom'].every((k) => near(a[k], b[k], tol));

/** Frames of one cold start -> problems. `empty`: the profile has no games. `delay`: ms the list was held back. */
function judgeCold({ frames, sawLibrary, firstTileAt, firstWelcomeAt }, { empty, delay }) {
  const bad = [];
  const home = frames.filter((f) => f.state);
  if (!home.length) return ['Home was never on screen'];
  // V107: no Library frame at all; the first frame with Home in it is Home (the observer saw no sidebar or card before it)
  if (sawLibrary) bad.push('a sidebar or a Library card was added to the page before Home (V107)');
  const lib = frames.find((f) => f.asides || f.cards);
  if (lib) bad.push(`a frame at ${Math.round(lib.t)} ms has ${lib.asides} sidebar(s) and ${lib.cards} card(s) (V107, V108)`);
  const loading = frames.filter((f) => f.state === 'loading');
  const loaded = frames.find((f) => f.state && f.state !== 'loading');
  if (!loading.length) bad.push('Home never showed its loading state (a delayed list must show it)');
  if (!loaded) return [...bad, 'Home never left its loading state'];
  const first = frames.findIndex((f) => f.state);
  if (frames[first].state !== 'loading') bad.push(`the first frame of Home is "${frames[first].state}", wanted "loading" (V115, V125)`);
  if (loading.length && loading[loading.length - 1].t - loading[0].t < delay * 0.6) bad.push('the loading state did not last as long as the delay: Home left it before the data arrived');
  // V115: never a Welcome before the data is there; V125: no text, no spinner while it waits
  const welcomeEarly = loading.find((f) => f.welcome);
  if (welcomeEarly) bad.push('the Welcome title was on screen while loading (V115)');
  if (loading.some((f) => f.state !== 'loading' && f.state !== null)) bad.push('inconsistent states');
  const states = [...new Set(home.map((f) => f.state))];
  const wrongState = empty ? states.filter((s) => !['loading', 'empty'].includes(s)) : states.filter((s) => !['loading', 'shelf'].includes(s));
  if (wrongState.length) bad.push(`Home passed through "${wrongState.join(', ')}" on the way (wanted loading then ${empty ? 'empty' : 'shelf'})`);
  const texty = loading.find((f) => f.text.replace(/\s+/g, '') !== 'LibraryBackSettings' && f.text.replace(/\s+/g, '') !== '‹LibrarySettings' && /\w{4,}/.test(f.text.replace(/Library|Settings|Back/g, '')));
  if (texty) bad.push(`text on screen while loading: "${texty.text.slice(0, 40)}" (V125)`);
  if (loading.some((f) => f.play || f.tabs || f.search)) bad.push('Play, tabs or search were shown while loading (V66, V122)');
  // V124 and the defect: while loading nothing is focused by Home (the tab strip must not take it)
  const stolen = loading.find((f) => f.zone !== 'body');
  if (stolen) bad.push(`the focus was on "${stolen.zone}" while loading, wanted the body (nothing yet)`);
  // V122: the bar does not move between the last loading frame and the first loaded one
  const lastLoading = loading[loading.length - 1];
  for (const k of ['root', 'back', 'settings', 'bar']) if (!rectsAlike(lastLoading[k], loaded[k])) bad.push(`the ${k} box moved when the data arrived (V122)`);
  // V109 / V117 / V124: the first focus
  const at = empty ? firstWelcomeAt : firstTileAt;
  const t0 = loaded.t;
  const focused = frames.find((f) => f.t >= t0 && (empty ? f.zone === 'welcome' : f.zone === 'shelf' && f.tile === 0));
  if (!focused) bad.push(`the focus never reached ${empty ? 'the first Welcome button' : 'tile 0'} (R${empty ? 80 : 16}, V${empty ? 117 : 109})`);
  else if (focused.t - t0 > 50) bad.push(`the focus took ${Math.round(focused.t - t0)} ms after the data to reach ${empty ? 'the Welcome button' : 'tile 0'}, wanted one frame (V124)`);
  if (!at) bad.push('no focusin on the first control was recorded');
  if (focused && focused.input === 'mouse') bad.push('the input mode is "mouse" at cold start (V109)');
  if (!empty && loaded && focused && !focused.title) bad.push('the hero/title of the first game is not shown (V110)');
  if (!empty && focused && !(focused.play && !focused.play.disabled)) bad.push('the Play button is not enabled once the data is there (V111)');
  if (empty && focused && (focused.tabs || focused.search || focused.play)) bad.push('the Welcome shows tabs, search or Play (V116)');
  return bad;
}

export async function runHomeCold(page, size, waitFor, base) {
  const bad = [];
  const win = { width: size.w, height: size.h };
  const wait = async (what, expr, ms = 10000) => waitFor(page, expr, what, ms);

  // 1. a profile with games, list held back 1500 ms
  let undo = await fresh(page, base, '#lateload', waitFor);
  await wait('Home to leave its loading state', `window.__rec.frames.some((f) => f.state === 'shelf')`);
  await sleep(500);
  bad.push(...judgeCold(await page.evaluate(REC), { empty: false, delay: 1500 }).map((p) => `with games: ${p}`));
  await undo();

  // 2. the same on a profile with no games: the Welcome only after the data, its first button focused, no Library frame
  undo = await fresh(page, base, '#empty,lateload', waitFor);
  await wait('the Welcome state', `window.__rec.frames.some((f) => f.state === 'empty')`);
  await sleep(500);
  bad.push(...judgeCold(await page.evaluate(REC), { empty: true, delay: 1500 }).map((p) => `empty profile: ${p}`));
  const e = await page.evaluate(`(() => ({ asides: document.querySelectorAll('aside').length, first: document.activeElement?.closest?.('[data-zone="welcome"]') === document.querySelector('[data-zone="welcome"]') }))()`);
  if (e.asides) bad.push('the sidebar is on screen with the Welcome');
  if (!e.first) bad.push('the focus is not on the first Welcome button');
  await undo();

  // 3. V124: a key pressed while loading moves the focus into the bar; the data arriving must not take it back
  undo = await fresh(page, base, '#lateload', waitFor);
  await wait('the loading state', `!!document.querySelector('section.home[data-state="loading"]')`);
  await press(page, 'Tab');
  const mine = await page.evaluate(`(() => { const a = document.activeElement; window.__mine = a; return a && a !== document.body ? (a.getAttribute('aria-label') || a.tagName) : null; })()`);
  if (!mine) bad.push('Tab during loading focused nothing (cannot test that the data arriving leaves the focus alone)');
  await wait('the shelf', `!!document.querySelector('section.home[data-state="shelf"]')`);
  await sleep(300);
  if (mine && !(await page.evaluate(`document.activeElement === window.__mine`))) bad.push(`the focus the user moved to "${mine}" was taken away when the data arrived (V124)`);
  await undo();

  // 4. with games and no delay: the way the app really starts. Home first, Esc to the Library (R81), and the picture left for the Tester
  undo = await fresh(page, base, '', waitFor);
  await wait('Home on the first tile', `!!document.querySelector('section.home[data-state="shelf"]') && !!document.activeElement?.closest?.('[data-zone="shelf"]')`);
  await sleep(400);
  const r = await page.evaluate(REC);
  if (r.sawLibrary) bad.push('a Library frame was added before Home on a fast start (V107)');
  const f = r.frames.filter((x) => x.state);
  const sidebarFrames = r.frames.filter((x) => x.asides).length;
  if (sidebarFrames) bad.push(`${sidebarFrames} frame(s) with a sidebar on a fast start`);
  const m = await page.evaluate(`(() => { const b = document.querySelector('section.home').getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; })()`);
  if (!(m.left === 0 && m.top === 0 && m.right >= win.width && m.bottom >= win.height)) bad.push(`Home does not fill the window: ${JSON.stringify(m)} (V108)`);
  if (!f.length) bad.push('no frame of Home recorded');
  await undo();

  if (bad.length) throw new Error(bad.join('; '));
  return ' (Home from the first frame, never a Library frame or sidebar; no Welcome while the list was held back 1500 ms; the bar did not move when the data arrived; focus on tile 0 / the first Welcome button within one frame; a key the user pressed while loading kept its focus; this picture is the fast start, focus on the first tile)';
}

// ---- the update toast ------------------------------------------------------------------------------------------------

const TOAST = `(() => { const R = window.__rec; return R.toasts.map((t) => ({ at: t.at, gone: t.gone, text: t.text, role: t.role, title: t.title, kids: t.kids, buttons: t.buttons, links: t.links, activeSame: t.activeSame, inToast: t.inToast })); })()`;
const BOX = `(() => { const t = document.querySelector('.toast'); if (!t) return null; const r = (e) => { if (!e) return null; const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; };
  const b = r(t); const c = document.elementFromPoint((b.left + b.right) / 2, (b.top + b.bottom) / 2);
  return { box: b, pe: getComputedStyle(t).pointerEvents, underCentre: !c || !t.contains(c), play: r(document.querySelector('[data-play]')), panel: r(document.querySelector('[data-panel]')), u: parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--home-u')) || 1,
    aside: r(document.querySelector('aside')), win: { w: innerWidth, h: innerHeight } }; })()`;
const nodes = (page) => page.evaluate(TOAST);

export async function runHomeUpdateToast(page, size, waitFor, base) {
  const bad = [];
  const u = homeScale(size.w, size.h);
  const wait = (what, expr, ms) => waitFor(page, expr, what, ms);
  const text = 'Update 9.9.9 available';

  // 1. Home, fast overview: when, what, where, quiet, how long
  let undo = await fresh(page, base, '#update', waitFor);
  await wait('the update toast on Home', `window.__rec.toasts.length > 0`, 9000);
  await sleep(380); // the 240 ms entrance has ended
  let t = (await nodes(page))[0];
  let b = await page.evaluate(BOX);
  const info = await page.evaluate(`(() => ({ first: window.__rec.firstTileAt, active: document.activeElement?.closest?.('[data-zone]')?.dataset.zone ?? null, state: document.querySelector('section.home')?.dataset.state, hash: location.hash }))()`);
  if (t.text !== text) bad.push(`text "${t.text}", wanted "${text}" (V127)`);
  if (t.title !== text) bad.push(`title "${t.title}" differs from the text (V127)`);
  if (t.role !== 'status') bad.push(`role "${t.role}", wanted status (V127)`);
  if (t.buttons !== 1 || t.links) bad.push(`the toast has ${t.buttons} focusable control(s) and ${t.links} link(s), wanted only the dismiss button (R85, V127)`);
  if (t.kids.join() !== 'span.ico,div.body,button.x,span.bar') bad.push(`parts of the toast: ${t.kids.join()} (R85, V127)`);
  if (t.at < 4000) bad.push(`it came at ${Math.round(t.at)} ms, the check only starts at 4000 ms (R86)`);
  if (t.at < info.first + 1400) bad.push(`it came ${Math.round(t.at - info.first)} ms after the first tile was focused, wanted at least 1500 (+/- 100) (R89)`);
  if (t.at > 4800) bad.push(`it came at ${Math.round(t.at)} ms; with a fast list it is due at the check's answer, about 4000 to 4500 ms (V129)`);
  if (info.active !== 'shelf') bad.push(`the focus is in "${info.active}" with the toast shown, wanted the shelf (V130)`);
  if (b.pe !== 'none') bad.push(`pointer-events "${b.pe}" on Home, wanted none (V128)`);
  if (!b.underCentre) bad.push('the toast takes the pointer on Home (V132)');
  if (!near(b.box.left, size.w * 0.05, 1.5)) bad.push(`left ${b.box.left}, wanted the safe x ${size.w * 0.05} (V128)`);
  if (!near(b.box.bottom, b.play.top - 24 * b.u, 1.5)) bad.push(`bottom ${b.box.bottom}, wanted 24u above Play (${b.play.top - 24 * b.u}) (V128)`);
  if (b.box.height > 56 * b.u + 1.5) bad.push(`height ${b.box.height} > 56u (${56 * b.u}) (V128)`);
  if (b.panel && b.box.right > b.panel.left - 24 * b.u + 1.5) bad.push('the toast reaches into the progress panel (V128)');
  if (b.box.bottom > b.play.top) bad.push('the toast covers Play (V128)');
  await wait('the toast to leave', `window.__rec.toasts[0].gone > 0`, 8000);
  t = (await nodes(page))[0];
  if (!near(t.gone - t.at, 4440, 300)) bad.push(`the toast lived ${Math.round(t.gone - t.at)} ms, wanted 4440 +/- 300 (V133, R84 c)`);
  if (!t.activeSame) bad.push('the focused element changed while the toast showed (V130, V131)');
  if (t.inToast) bad.push('the focus entered the toast (V131)');

  // 2. V136: Home, Library, Settings, Home for 10 s after it left: no second toast
  await press(page, 'Escape');
  await wait('the Library', `!!document.querySelector('aside')`, 3000);
  await sleep(2500);
  await page.evaluate(`document.querySelector('.tile[title^="Settings"]').click()`);
  await wait('Settings', `!!document.querySelector('#spanel-display, #stab-display')`, 4000);
  await sleep(2500);
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await wait('Home again', `!!document.querySelector('section.home')`, 3000);
  await sleep(2500);
  const total = (await nodes(page)).length;
  if (total !== 1) bad.push(`${total} toast nodes in the session, wanted exactly 1 (R87, V136)`);
  await undo();

  // 3. V129: the list arrives at 6000 ms, after the check's answer: no toast while loading, 1500 ms after the first tile once it is there
  undo = await fresh(page, base, '#lateload6000,update', waitFor);
  await wait('the update toast after a late list', `window.__rec.toasts.length > 0`, 12000);
  const late = await page.evaluate(`(() => { const R = window.__rec; return { first: R.firstTileAt, at: R.toasts[0].at, early: R.frames.filter((f) => f.state === 'loading' && f.toasts > 0).length, loadingFrames: R.frames.filter((f) => f.state === 'loading').length }; })()`);
  if (!late.loadingFrames) bad.push('a late list: Home never showed its loading state');
  if (late.early) bad.push(`${late.early} frame(s) with a toast while Home was loading (V129)`);
  const lag = late.at - late.first;
  if (lag < 1400 || lag > 1900) bad.push(`with a late list the toast came ${Math.round(lag)} ms after the first tile, wanted 1400 to 1900 (V129)`);
  await undo();

  // 4. V138: the Welcome is not covered
  undo = await fresh(page, base, '#update,empty', waitFor);
  await wait('the Welcome', `!!document.querySelector('section.home[data-state="empty"]')`, 6000);
  await sleep(7000 - 0);
  if ((await nodes(page)).length) bad.push('a toast was shown over the Welcome state (R89, V138)');
  if (!(await page.evaluate(`!!document.querySelector('section.home[data-state="empty"]')`))) bad.push('Home left the Welcome state by itself');
  await undo();

  // 5. V134: the Library and Settings: the normal stack, bottom right, focus unchanged
  for (const view of ['library', 'settings']) {
    undo = await fresh(page, base, `#${view},update`, waitFor);
    await wait(`the toast on ${view}`, `window.__rec.toasts.length > 0`, 9000);
    await sleep(380);
    const before = await page.evaluate(`(() => { const a = document.activeElement; window.__a = a; return a === document.body; })()`);
    const v = await page.evaluate(BOX);
    const n = await nodes(page);
    if (n.length !== 1 || n[0].text !== text) bad.push(`${view}: ${n.length} toast(s), text "${n[0]?.text}"`);
    if (!near(v.box.right, v.win.w - 20, 1.5) || !near(v.box.bottom, v.win.h - 20, 1.5)) bad.push(`${view}: toast right/bottom ${Math.round(v.box.right)}/${Math.round(v.box.bottom)}, wanted ${v.win.w - 20}/${v.win.h - 20} (V134)`);
    if (v.box.width > 381 || v.box.width > v.win.w - 39) bad.push(`${view}: toast width ${v.box.width} (V134)`);
    if (v.aside && v.box.left < v.aside.right) bad.push(`${view}: the toast reaches the sidebar (V134)`);
    if (!(await page.evaluate(`document.activeElement === window.__a`)) || !before && false) bad.push(`${view}: the focus changed`);
    await undo();
  }

  // 6. R86: automatic check off: nothing, on the Library and then on Home
  undo = await fresh(page, base, '#library,update', waitFor, `try { localStorage.setItem('vuretro.checkUpdates', 'off'); } catch (e) {}`);
  await wait('the Library', `!!document.querySelector('aside')`, 6000);
  await sleep(6500);
  await page.evaluate(`document.querySelector('aside .homerow').click()`);
  await wait('Home', `!!document.querySelector('section.home')`, 3000);
  await sleep(2200);
  if ((await nodes(page)).length) bad.push('a toast was shown with automatic update checks off (R86, V136)');
  await undo();

  // 7. V131: Esc on Home with the toast shown goes to the Library
  undo = await fresh(page, base, '#update', waitFor);
  await wait('the toast', `window.__rec.toasts.length > 0`, 9000);
  await sleep(300);
  await press(page, 'Escape');
  await wait('the Library after Esc', `!!document.querySelector('aside') && !document.querySelector('section.home')`, 800).catch(() => bad.push('Esc on Home with the toast shown did not reach the Library within 250 ms + margin (V131)'));
  await undo();

  // the picture: Home with the toast on screen
  undo = await fresh(page, base, '#update', waitFor);
  await wait('the toast for the picture', `window.__rec.toasts.length > 0`, 9000);
  await sleep(450);
  await undo();

  if (bad.length) throw new Error(bad.join('; '));
  return ` (Home: "${text}" at the check's answer, after the first tile + 1500 ms, quiet, ${u.toFixed(2)}u slot, gone after 4440 ms; late list, Welcome, Library, Settings, off and Esc checked; picture: the toast on Home)`;
}
