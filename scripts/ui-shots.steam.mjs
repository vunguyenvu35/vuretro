// The measured part of the STEAM-1 slice-1 scenarios of scripts/ui-shots.mjs (screen spec docs/03-design/STEAM-1/screen-spec.md 9.1):
//   library:menu:steam-setup / steam-open  the Add games "…" menu with the Steam row (hovered), its place and anatomy;
//   steam:<state>                           the Steam dialog in each state, reached like a person (menu row, buttons);
//   settings:data:steam(-confirm)           the Steam group of Disk space, and the Remove Steam confirmation.
// The page runs on the mock (`#steam=`, ui/src/lib/mock.js); the pure judgement is in ui-shots.lib.mjs.
import { steamMenuProblems, steamDialogProblems, steamGroupProblems } from './ui-shots.lib.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const STEPS = ['Preparing a Windows for Steam', 'Downloading Steam from Valve', 'Installing Steam', 'Starting Steam for the first time', 'Sign in in Steam’s window'];
const ROW = ['Set up Steam…', 'Setting up Steam…', 'Open Steam'];

/** What each dialog scenario wants: the title, the focused button, the menu row that opens it, the button pressed in it. */
const DIALOG = {
  intro: { title: 'Set up Steam', focus: 'Set up Steam', row: 'Set up Steam…' },
  working: { title: 'Setting up Steam', focus: 'Close', row: 'Setting up Steam…', steps: true },
  engine: { title: 'Setting up Steam', focus: 'Close', row: 'Setting up Steam…', steps: true },
  signin: { title: 'Sign in to Steam', focus: 'Close', row: 'Set up Steam…', press: 'Set up Steam', steps: true },
  ready: { title: 'Steam is ready', focus: 'Close', row: 'Set up Steam…', press: 'Set up Steam', steps: true },
  failed: { title: 'Setting up Steam', focus: 'Try again', row: 'Set up Steam…', press: 'Set up Steam', steps: true, notice: true },
};

const MENU = `document.querySelector('aside .menu[aria-label="Add games"]')`;

async function hover(page, expr) {
  const at = await page.evaluate(`(() => { const e = ${expr}; if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  if (at) await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
}

async function openAddMenu(page, waitFor) {
  await waitFor(page, `!!document.querySelector('aside .more')`, 'the "…" button of Add games');
  // the row needs the Steam status, which the page reads at start
  await sleep(300);
  await page.evaluate(`document.querySelector('aside .more').click()`);
  await waitFor(page, `!!${MENU}`, 'the Add games menu');
  await waitFor(page, `[...${MENU}.querySelectorAll(':scope > button')].some((b) => ${JSON.stringify(ROW)}.includes(b.textContent.trim()))`, 'the Steam row of the menu');
}

const rowOf = (text) => `[...${MENU}.querySelectorAll(':scope > button')].find((b) => b.textContent.trim() === ${JSON.stringify(text)})`;

/** library:menu:steam-*: the 4th row, after the Windows row, with its anatomy; hovered for the picture. */
async function runMenu(page, sc, waitFor) {
  const wanted = sc.variant === 'steam-open' ? 'Open Steam' : 'Set up Steam…';
  await openAddMenu(page, waitFor);
  const m = await page.evaluate(`(() => {
    const rows = [...${MENU}.querySelectorAll(':scope > button')];
    const texts = rows.map((b) => b.textContent.trim());
    const index = texts.findIndex((t) => ${JSON.stringify(ROW)}.includes(t));
    const look = (b) => { const cs = getComputedStyle(b); const i = b.querySelector('svg').getBoundingClientRect();
      return { height: b.getBoundingClientRect().height, paddingTop: parseFloat(cs.paddingTop), paddingLeft: parseFloat(cs.paddingLeft), fontSize: parseFloat(cs.fontSize), gap: parseFloat(cs.columnGap || cs.gap), icon: i.width }; };
    const win = rows.find((b) => b.textContent.trim() === 'Install a Windows game…');
    // the Windows row's label wraps to two lines in the 199 px menu (as before this item): the height of a one-line row
    // ("Import ROM files…", the menu's --menu-row) is the one to match (screen spec 4.1)
    const one = look(rows[0]);
    return { index, prev: index > 0 ? texts[index - 1] : null, text: index >= 0 ? texts[index] : null, steam: index >= 0 ? look(rows[index]) : null, windows: { ...look(win), height: one.height }, winHeight: look(win).height, title: index >= 0 ? rows[index].title : null };
  })()`);
  const bad = steamMenuProblems({ ...m, wanted });
  const tip = sc.variant === 'steam-open'
    ? 'Install, update and uninstall games in Steam’s window. Installed games appear in your library by themselves.'
    : 'Play your Windows Steam games here. You sign in and install them in Steam’s own window.';
  if (m.title !== tip) bad.push(`the row's tooltip is "${m.title}"`);
  if (bad.length) throw new Error(bad.join('; '));
  await hover(page, rowOf(wanted));
  await sleep(250);
  return ` (row 4 "${wanted}", after "Install a Windows game…", same anatomy as it, ${Math.round(m.steam.height)} px high like a one-line row; the Windows row is ${Math.round(m.winHeight)} px, hovered)`;
}

const MEASURE_DIALOG = `(() => {
  const sd = document.querySelector('.sd[role=dialog]');
  const scrim = sd.parentElement;
  const box = (e) => { const r = e.getBoundingClientRect(); return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height }; };
  const cs = getComputedStyle(sd);
  const title = sd.querySelector('h2');
  const tcs = getComputedStyle(title);
  const blocks = [...sd.querySelectorAll(':scope > .lead, :scope > .facts, :scope > .steps, :scope > .callout, :scope > .notice, :scope > .foot, :scope > .logrow, :scope > .path')];
  const buttons = [...sd.querySelectorAll('.btns button')].map((b) => { const r = b.getBoundingClientRect(); return { height: r.height, radius: parseFloat(getComputedStyle(b).borderTopLeftRadius), right: r.right, left: r.left, font: getComputedStyle(b).fontWeight + ' ' + getComputedStyle(b).fontSize }; }).sort((a, b) => b.right - a.right);
  return {
    win: { width: innerWidth, height: innerHeight }, box: box(sd), padding: cs.paddingTop, radius: cs.borderTopLeftRadius,
    blur: getComputedStyle(scrim).backdropFilter || 'none', scrollX: sd.scrollWidth - sd.clientWidth,
    chip: box(sd.querySelector('.chip')), title: { left: title.getBoundingClientRect().left, font: tcs.fontWeight + ' ' + tcs.fontSize },
    lefts: blocks.map((b) => b.getBoundingClientRect().left), rights: blocks.map((b) => b.getBoundingClientRect().right), buttons,
    focus: document.activeElement?.textContent.trim() ?? null, titleText: title.textContent.trim(),
    steps: sd.querySelector('.steps') ? [...sd.querySelectorAll('.steps > li')].map((li) => li.firstElementChild.nextElementSibling.firstChild.textContent.trim()) : null,
    current: sd.querySelectorAll('[aria-current=step]').length,
    textColor: (() => { const p = document.createElement('span'); p.style.color = 'var(--text)'; sd.append(p); const c = getComputedStyle(p).color; p.remove(); return c; })(),
    stepColors: [...sd.querySelectorAll('.steps > li.now, .steps > li.fail')].map((li) => getComputedStyle(li.children[1]).color),
    inputs: sd.querySelectorAll('input, textarea, [contenteditable]').length,
  };
})()`;

/** steam:<state>: the dialog reached from the menu row (and its button), measured, the focus where the spec wants it. */
async function runDialog(page, sc, waitFor) {
  const want = DIALOG[sc.tab];
  await openAddMenu(page, waitFor);
  await page.evaluate(`${rowOf(want.row)}.click()`);
  await waitFor(page, `!!document.querySelector('.sd[role=dialog]')`, 'the Steam dialog');
  if (want.press) {
    await page.evaluate(`[...document.querySelectorAll('.sd .btns button')].find((b) => b.textContent.trim() === ${JSON.stringify(want.press)}).click()`);
  }
  await waitFor(page, `document.querySelector('.sd h2')?.textContent.trim() === ${JSON.stringify(want.title)} && (${!!want.notice} ? !!document.querySelector('.sd .notice') : true)`, `the dialog state "${want.title}"`, 10000);
  if (sc.tab === 'engine') await waitFor(page, `!!document.querySelector('.sd .bar span[style*="40%"]')`, 'the engine download at 40 %');
  if (sc.tab === 'working') await waitFor(page, `(document.querySelector('.sd [aria-current=step]')?.textContent ?? '').includes('Starting Steam for the first time')`, 'step 4 current');
  await sleep(300);
  const m = await page.evaluate(MEASURE_DIALOG);
  const bad = steamDialogProblems({ ...m, wantedFocus: want.focus, wantedSteps: want.steps ? STEPS : null });
  if (m.inputs) bad.push('the dialog has a text field');
  if (want.steps && sc.tab !== 'ready' && sc.tab !== 'failed' && m.current !== 1) bad.push(`${m.current} steps are current, wanted 1`);
  if (bad.length) throw new Error(bad.join('; '));
  // the pointer away, so no hover is in the picture
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 4, y: 4 });
  return ` ("${m.titleText}", ${Math.round(m.box.width)}x${Math.round(m.box.height)}, focus on "${m.focus}")`;
}

const GROUP = `(() => {
  const gh = [...document.querySelectorAll('#spanel-data .gh')].find((g) => g.firstElementChild.textContent.trim().toLowerCase() === 'steam');
  if (!gh) return { header: null };
  const hint = gh.nextElementSibling?.classList.contains('gd') ? gh.nextElementSibling.textContent.trim() : null;
  let row = gh.nextElementSibling; while (row && !row.classList.contains('item')) row = row.nextElementSibling;
  const b = row?.querySelector('button');
  const look = (e) => { if (!e) return null; const cs = getComputedStyle(e); return { height: e.getBoundingClientRect().height, padding: cs.padding, radius: cs.borderTopLeftRadius, font: cs.fontWeight + ' ' + cs.fontSize }; };
  const clean = [...document.querySelectorAll('#spanel-data .row.item button')].find((x) => x.textContent.trim() === 'Clean');
  return { header: gh.firstElementChild.textContent.trim(), hint, label: row?.querySelector('.t')?.textContent.trim() ?? null, button: b?.textContent.trim() ?? null, remove: look(b), clean: look(clean) };
})()`;

/** settings:data:steam(-confirm): the Steam group (Remove Steam… hovered), or the confirmation after the press. */
async function runGroup(page, sc, waitFor, openSettings) {
  await waitFor(page, `!!document.querySelector('aside .more')`, 'the sidebar');
  await openSettings(page, 'data');
  await waitFor(page, `[...document.querySelectorAll('#spanel-data .gh')].some((g) => g.textContent.toLowerCase().includes('steam'))`, 'the Steam group of Disk space');
  await page.evaluate(`[...document.querySelectorAll('#spanel-data h2.group')].find((h) => h.textContent.trim() === 'Disk space').scrollIntoView({ block: 'start' })`);
  await sleep(200);
  const m = await page.evaluate(GROUP);
  const bad = steamGroupProblems({ ...m, wantedLabel: 'Steam' });
  if (bad.length) throw new Error(bad.join('; '));
  const btn = `[...document.querySelectorAll('#spanel-data .row.item button')].find((x) => x.textContent.trim() === 'Remove Steam…')`;
  if (sc.variant === 'steam-confirm') {
    await page.evaluate(`${btn}.click()`);
    await waitFor(page, `!!document.querySelector('[role=alertdialog]')`, 'the confirmation box');
    const c = await page.evaluate(`(() => { const d = document.querySelector('[role=alertdialog]'); return { title: d.querySelector('h2').textContent.trim(), danger: d.classList.contains('danger'), warn: !!d.querySelector('.warn'), buttons: [...d.querySelectorAll('button')].map((b) => b.textContent.trim()), focus: document.activeElement?.textContent.trim() }; })()`);
    const cb = [];
    if (c.title !== 'Remove Steam?') cb.push(`the confirmation title is "${c.title}"`);
    if (!c.danger) cb.push('the confirmation is not in the danger tone');
    if (c.warn) cb.push('a warn block shows with no Steam games');
    if (JSON.stringify(c.buttons) !== JSON.stringify(['Cancel', 'Remove Steam'])) cb.push(`the buttons are ${JSON.stringify(c.buttons)}`);
    if (c.focus !== 'Cancel') cb.push(`the focus is on "${c.focus}", wanted Cancel`);
    if (cb.length) throw new Error(cb.join('; '));
    return ' (Remove Steam… pressed: the danger confirmation, Cancel focused, no warn block with no Steam games)';
  }
  await hover(page, btn);
  await sleep(200);
  return ' (Data scrolled to Disk space, the Steam group, Remove Steam… hovered)';
}

/** One STEAM-1 scenario; the page was navigated to its boot URL. */
export async function runSteam(page, sc, waitFor, openSettings) {
  if (sc.kind === 'library') return runMenu(page, sc, waitFor);
  if (sc.kind === 'settings') return runGroup(page, sc, waitFor, openSettings);
  return runDialog(page, sc, waitFor);
}
