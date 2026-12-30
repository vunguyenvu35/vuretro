// WIZ-ARCHIVE-CRASH: an install that did not finish (docs/03-design/WIZ-ARCHIVE-CRASH/screen-spec.md, VWC-1 to VWC-6), fed by the
// mock's "#unfinished" (ui/src/lib/mock.js). Run with --size 1000x640. A problem throws.
//   settings:data:unfinished            the group in Disk space (VWC-1); the picture shows its row
//   settings:data:unfinished-question   every way to say no, a refusal and a yes, with mouse, keys and pad (VWC-2 to VWC-5); the picture is the question
//   library:name-taken                  the two new messages of the wizard (VWC-6)
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export const UNFINISHED_SCENARIOS = ['settings:data:unfinished', 'settings:data:unfinished-question', 'library:name-taken'];
export const isUnfinishedScenario = (sc) => (sc?.kind === 'settings' && sc.tab === 'data' && ['unfinished', 'unfinished-question'].includes(sc.variant)) || (sc?.kind === 'library' && sc.tab === 'name-taken');

/** What the backend says; storage.rs and wine_installer.rs have the words in their tests. */
export const REFUSAL = 'The installer of this game may still be running. Close it, then try again. If you see no installer, restart your computer first.';
export const NAME_TAKEN = 'An earlier install of "Sample Game" did not finish. Choose another name, or clean it in Settings > Data > Disk space if it is listed there.';
export const NO_MARK = 'The install did not start: Vuretro cannot write to its data folder (the disk is full).';

export const GROUP = { title: 'Installs that did not finish', line: 'Vuretro closed before these installs were finished. The games are not in the library.', name: 'sample-odyssey', size: '2.4 GB', button: 'Clean' };
export const QUESTION = {
  title: 'Clean “sample-odyssey”?',
  message: 'This install did not finish, so the game is not in the library.\n• Gives back about 2.4 GB.\n• Deletes what was installed so far.',
  warn: 'If you already played it from its installer, those saves are deleted too. This cannot be undone.',
  note: 'The file or folder you installed from is not touched.',
  buttons: ['Cancel', 'Clean'],
};

/** Problems of the place of the question: whole in the window, both buttons in view, nothing scrolls (VWC-3). */
export function placeProblems(m) {
  const bad = [];
  const whole = (r) => r.left >= 0 && r.top >= 0 && r.right <= m.win.w && r.bottom <= m.win.h;
  for (const [what, r] of [['the question', m.dialog], ...m.buttons.map((b, i) => [`button ${i + 1}`, b])]) if (!whole(r)) bad.push(`${what} is not whole in the window (VWC-3)`);
  if (m.longer > 0) bad.push(`the message is ${m.longer} px longer than its place (VWC-3)`);
  return bad;
}

const ROW = `[...document.querySelectorAll('#spanel-data .row.item')].find((r) => r.querySelector('.t').textContent === '${GROUP.name}')`;
const GROUP_NOW = `(() => {
  const head = [...document.querySelectorAll('#spanel-data .gh')].find((g) => g.firstElementChild.textContent === '${GROUP.title}');
  const row = ${ROW};
  return head && row ? { title: head.firstElementChild.textContent, line: head.nextElementSibling.textContent, name: row.querySelector('.t').textContent, size: row.querySelector('.size').textContent, button: row.querySelector('button').textContent } : null;
})()`;
const ASKED = `(() => { const q = (s) => document.querySelector('.dialog ' + s)?.textContent.trim(); return { title: q('h2'), message: q('.msg'), warn: q('.warn span'), note: q('.note span'), buttons: [...document.querySelectorAll('.dialog .buttons button')].map((b) => b.textContent.trim()) }; })()`;
const PLACE = `(() => { const at = (e) => { const { left, top, right, bottom } = e.getBoundingClientRect(); return { left, top, right, bottom }; }; const d = document.querySelector('.dialog'), m = d.querySelector('.msg');
  return { win: { w: innerWidth, h: innerHeight }, dialog: at(d), buttons: [...d.querySelectorAll('.buttons button')].map(at), longer: m.scrollHeight - m.clientHeight }; })()`;

export async function runUnfinished(page, sc, waitFor, openSettings) {
  const bad = [];
  const see = async (js, wanted, what) => {
    const got = await page.evaluate(js);
    if (JSON.stringify(got) !== JSON.stringify(wanted)) bad.push(`${what}: ${JSON.stringify(got)} (wanted ${JSON.stringify(wanted)})`);
  };
  const done = (note) => {
    if (bad.length) throw new Error(bad.join('\n  '));
    return note;
  };
  if (sc.tab === 'name-taken') {
    await nameTaken(page, waitFor, see);
    return done(' (both messages of the wizard are whole; the first is shown)');
  }

  await openSettings(page, 'data');
  await waitFor(page, `!!${ROW}`, 'the row');
  await see(GROUP_NOW, GROUP, 'the group (VWC-1)');
  await page.evaluate(`(() => { ${ROW}.scrollIntoView({ block: 'center' }); return true; })()`);
  if (sc.variant === 'unfinished') return done(' (Data scrolled to the install that did not finish)');

  // here, not above: ui-shots.home.mjs and ui-shots.lib.mjs import each other
  const { FAKE_PAD, hold } = await import('./ui-shots.home.mjs');
  await page.evaluate(`(() => { ${FAKE_PAD} return true; })()`);
  const centre = (js) => page.evaluate(`(() => { const r = (${js}).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  const mouse = async ({ x, y }) => {
    for (const type of ['mousePressed', 'mouseReleased']) await page.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
    await sleep(60);
  };
  const key = async (name, code, times = 1) => {
    const common = { key: name, code: name, windowsVirtualKeyCode: code };
    for (let n = 0; n < times; n++) await page.send('Input.dispatchKeyEvent', { type: 'keyDown', ...common, autoRepeat: n > 0, ...(name === 'Enter' ? { text: '\r' } : {}) });
    await page.send('Input.dispatchKeyEvent', { type: 'keyUp', ...common });
    await sleep(60);
  };
  const pad = (name) => hold(page, name, 180).then(() => sleep(180));
  const dialogButton = (n) => `document.querySelectorAll('.dialog .buttons button')[${n}]`;
  const open = async () => {
    await mouse(await centre(`${ROW}.querySelector('button')`));
    await waitFor(page, `!!document.querySelector('[role=alertdialog]')`, 'the question');
    await sleep(350);
  };
  const cleaned = `globalThis.mockUnfinished.cleaned`;
  const closed = () => waitFor(page, `!document.querySelector('[role=alertdialog]')`, 'the question to go');

  await open();
  await see(ASKED, QUESTION, 'the words (VWC-2)');
  await see(`[!!document.querySelector('.dialog.danger'), document.querySelector('.dialog .icon path')?.getAttribute('d').startsWith('M4.5 7h15'), document.activeElement.textContent.trim()]`, [true, true, 'Cancel'], 'the tone, the bin and the focus (VWC-2)');
  await see(`(() => { const [m, w, n, b] = ['.msg', '.warn', '.note', '.buttons'].map((s) => document.querySelector('.dialog ' + s).getBoundingClientRect().top); return m < w && w < n && n < b; })()`, true, 'the order (VWC-2)');
  bad.push(...placeProblems(await page.evaluate(PLACE)));
  // the pad starts on Cancel, and a held Enter that opened the question cannot say yes to it
  const noes = {
    'Cancel with the mouse': () => centre(dialogButton(0)).then(mouse),
    'a click beside the question': () => mouse({ x: 8, y: 320 }),
    Esc: () => key('Escape', 27),
    'Enter on the focus': () => key('Enter', 13),
    'A of the pad on the focus': () => pad('a'),
    'B of the pad': () => pad('b'),
  };
  let first = true;
  for (const [what, no] of Object.entries(noes)) {
    if (!first) await open();
    first = false;
    await no();
    await closed();
    await sleep(120);
    await see(cleaned, [], `${what}: what was cleaned (VWC-4)`);
    await see(`!!(${ROW})`, true, `${what}: the row is there (VWC-4)`);
  }
  // Enter held down on the row's own button: it opens the question, and its repeats only answer Cancel
  await page.evaluate(`(() => { ${ROW}.querySelector('button').focus(); return true; })()`);
  await key('Enter', 13, 6);
  await sleep(200);
  await see(cleaned, [], 'Enter held on Clean: what was cleaned');
  if (await page.evaluate(`!!document.querySelector('[role=alertdialog]')`)) await key('Escape', 27);
  await closed();

  // a yes that is refused
  await page.evaluate(`(() => { mockUnfinished.refusal = ${JSON.stringify(REFUSAL)}; return true; })()`);
  await open();
  await centre(dialogButton(1)).then(mouse);
  await waitFor(page, `!!document.querySelector('.toast.error')`, 'the refusal');
  await sleep(350);
  await see(cleaned, ['unfinished:sample-odyssey'], 'one yes, one call');
  await see(`(() => { const t = document.querySelector('.toast.error'), r = t.getBoundingClientRect(); return [t.textContent.includes(${JSON.stringify(REFUSAL)}), t.scrollWidth <= t.clientWidth && t.scrollHeight <= t.clientHeight, r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth]; })()`, [true, true, true], 'the refusal is whole (VWC-5)');
  await waitFor(page, `!!(${ROW}) && !${ROW}.querySelector('button').disabled`, 'the row after the refusal (VWC-5)');
  // a yes with the pad: right, then A
  await page.evaluate(`(() => { mockUnfinished.refusal = null; document.querySelectorAll('.toast .x').forEach((x) => x.click()); return true; })()`);
  await open();
  await pad('right');
  await see(`document.activeElement.textContent.trim()`, 'Clean', 'the pad reaches the yes');
  await pad('a');
  await waitFor(page, `!(${ROW})`, 'the row to go');
  await see(cleaned, ['unfinished:sample-odyssey', 'unfinished:sample-odyssey'], 'the second yes, the second call');
  await see(GROUP_NOW, null, 'no install, no group (VWC-1)');
  await see(`document.querySelector('.toast')?.textContent.includes('Gave back 2.4 GB.')`, true, 'the room given back');

  await page.evaluate(`(() => { mockUnfinished.gone = false; document.querySelectorAll('.toast .x').forEach((x) => x.click()); [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'Measure again').click(); return true; })()`);
  await waitFor(page, `!!(${ROW}) && !document.querySelector('.toast')`, 'the row again');
  await page.evaluate(`(() => { ${ROW}.scrollIntoView({ block: 'center' }); return true; })()`);
  await open();
  return done(' (Clean pressed on an install that did not finish)');
}

async function nameTaken(page, waitFor, see) {
  const button = (text) => `[...document.querySelectorAll('button')].find((b) => b.textContent.trim() === ${JSON.stringify(text)})`;
  const press = (text) => waitFor(page, `(() => { const b = ${button(text)}; if (!b || b.disabled) return false; b.click(); return true; })()`, `the button "${text}"`);
  const step = `document.querySelector('.wizard h3')?.textContent`;
  const fails = (words) => page.evaluate(`(() => { mockUnfinished.installFails = ${JSON.stringify(words)}; return true; })()`);
  const whole = async (words) => {
    await waitFor(page, `document.querySelector('.wizard .bad')?.textContent === ${JSON.stringify(words)}`, 'the message');
    await see(`(() => { const p = document.querySelector('.wizard .bad'), c = document.querySelector('.wizard .content'); p.scrollIntoView({ block: 'nearest' }); const r = p.getBoundingClientRect(), b = c.getBoundingClientRect(); return [p.scrollWidth <= p.clientWidth, r.top >= b.top && r.bottom <= b.bottom && r.right <= b.right]; })()`, [true, true], `"${words.slice(0, 30)}…" is whole (VWC-6)`);
  };
  await waitFor(page, `!!globalThis.mockUnfinished && !!${button('+ Windows game')}`, 'the library');
  await fails(NO_MARK);
  await press('+ Windows game');
  await press('Next');
  await waitFor(page, `!!document.querySelector('.wizard .check input')`, 'the agreement');
  await page.evaluate(`(() => { const c = document.querySelector('.wizard .check input'); if (!c.checked) c.click(); return true; })()`);
  await press('Next');
  await waitFor(page, `${step} === 'Advanced settings'`, 'the Advanced step');
  await press('Next');
  await press('Choose the installer…');
  await waitFor(page, `!!${button('Next')} && !${button('Next')}.disabled`, 'the file to be read');
  await press('Next');
  const name = `document.querySelector('.wizard input[type=text], .wizard input:not([type])')?.value`;
  await waitFor(page, `!!(${name})`, 'the name');
  const before = await page.evaluate(name);
  await press('Next');
  await whole(NO_MARK);
  await fails(NAME_TAKEN);
  await press('Try again');
  await whole(NAME_TAKEN);
  await press('Back');
  await see(name, before, 'the name in the field (VWC-6)');
  await press('Next');
  await whole(NAME_TAKEN);
}
