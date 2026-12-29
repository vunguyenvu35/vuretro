// BACKUP-SAVES-SKIPPED-1: Settings, Data, with a backup that lacks something (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 3c).
// Fed by the mock's "#backupmock" (ui/src/lib/mock.js). Run with --size 1000x640. Measured checks throw; the exact words of every
// case are in ui/src/lib/backupText.test.js.
//   settings:data:backup-made      the longest message after a backup (VBK-17, VBK-21)
//   settings:data:backup-question  the longest question before a restore (VBK-19, VBK-21)
//   settings:data:backup-long      its message scrolls by key and by pad, title and buttons stay (VBK-21b)
//   settings:data:backup-fits      three questions that fit, with their places in the note, to compare two builds (VBK-21c)
//   settings:data:backup-pad       a question that fits: the pad stays inside it, and is free after it (PAD-CONFIRM-BEHIND-1)
//   settings:data:backup-refused   each refusal, whole (VBK-20, VBK-21)
//   settings:data:backup-times     20 s for Back up and Restore, 8 s for Export (VBK-17c); takes 21 s
//   home:backup-line               line 1 is whole on Home (VBK-22)
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export const BACKUP_SCENARIOS = ['settings:data:backup-made', 'settings:data:backup-question', 'settings:data:backup-long', 'settings:data:backup-fits', 'settings:data:backup-pad', 'settings:data:backup-refused', 'settings:data:backup-times', 'home:backup-line'];
export const isBackupScenario = (sc) => (sc?.kind === 'settings' && sc.tab === 'data' && String(sc.variant).startsWith('backup-')) || (sc?.kind === 'home' && sc.tab === 'backup-line');

/** Made up, as long as they can be: a path of 60 characters without a space, in the place with the longest name. */
const place = (n) => `Cover pictures (folder covers/${String(n).padEnd(53, 'W')})`;
const lacks = (count) => Array.from({ length: Math.min(count, 200) }, (_, n) => ({ area: 'covers', file: 'covers/x', folder: true, place: place(n), why: 'away' }));
const DEST = `/Volumes/Backups/${'b'.repeat(41)} (not complete).zip`;
const made = (count) => ({ path: DEST, older_kept: true, left_out: lacks(count), left_out_more: Math.max(0, count - 200) });

const UNCHANGED = 'Your older backup is unchanged.';
const NOTHING = 'Nothing was restored, and nothing was changed';
const THESE = 'Vuretro could not copy these first, and the restore would replace them:';
const LAST = 'Check these places, or move them to another folder, then restore again.';
/** What the backend says (core/src/backup.rs, library/src/adapters/archive.rs; their tests hold the words). */
export const REFUSALS = {
  made: [
    ['The file you chose is read-only', 'Vuretro did not replace it. Save under another name, or in another folder.', UNCHANGED],
    ['No backup was made: nothing could be read', 'Check that the Vuretro data folder can be opened, then back up again.', UNCHANGED],
  ],
  restored: [
    [NOTHING, 'Vuretro could not copy this first, and the restore would replace it:', place(0), 'It leads to a place that is not there. If that is a drive, connect it, then restore again.'],
    [NOTHING, 'Vuretro could not read what you have now, so it could not copy it first.', 'Check that the Vuretro data folder can be opened, then restore again.'],
    [NOTHING, THESE, place(0), place(1), 'and 248 more', LAST],
    [NOTHING, THESE, place(0), place(1), place(2), LAST],
  ],
};

/** Problems of a box in the window; [] when it is whole, with 20 px above and below, and its text fits (VBK-21). */
export function fitProblems(m) {
  const bad = [];
  const { left, top, right, bottom } = m.box;
  if (left < 0 || right > m.win.w) bad.push(`it goes from ${left} to ${right} of ${m.win.w} px`);
  if (top < 19 || m.win.h - bottom < 19) bad.push(`${top.toFixed(1)} px above and ${(m.win.h - bottom).toFixed(1)} px below (wanted 20)`);
  for (const [what, by] of Object.entries(m.over)) if (by > 0) bad.push(`${what} is ${by} px too big for its box`);
  return bad.map((p) => `${m.what}: ${p} (VBK-21)`);
}

/** Problems of the parts of a question: title and buttons whole inside it, and not over the message (VBK-21). */
export function questionProblems(q) {
  const bad = [];
  const within = (a, b) => a.left >= b.left - 0.5 && a.right <= b.right + 0.5 && a.top >= b.top - 0.5 && a.bottom <= b.bottom + 0.5;
  for (const [what, r] of [['the title', q.title], ...q.buttons.map((r, i) => [`button ${i + 1}`, r])]) {
    if (!within(r, q.dialog)) bad.push(`${what} is not whole in the question (VBK-21)`);
    if (r.top < q.msg.bottom - 0.5 && r.bottom > q.msg.top + 0.5) bad.push(`${what} is over the message (VBK-21)`);
  }
  return bad;
}
/** The places of the parts of the open question, its scrolling, fade and focus. */
const QUESTION = `(() => {
  const d = document.querySelector('.dialog'), m = d.querySelector('.msg'), css = getComputedStyle(m);
  const at = (e) => { const { left, top, right, bottom } = e.getBoundingClientRect(); return { left, top, right, bottom }; };
  return { dialog: at(d), title: at(d.querySelector('h2')), msg: at(m), buttons: [...d.querySelectorAll('.buttons button')].map(at),
    scrollTop: m.scrollTop, left: m.scrollHeight - m.clientHeight - m.scrollTop, longer: m.scrollHeight - m.clientHeight, mask: css.maskImage, focus: document.activeElement?.textContent.trim() };
})()`;

const MEASURE = (what, box, wide, high) => `(() => {
  const r = document.querySelector('${box}').getBoundingClientRect(), over = {};
  for (const s of ${JSON.stringify(wide)}) { const e = document.querySelector(s); over[s + ' wide'] = e.scrollWidth - e.clientWidth; }
  for (const s of ${JSON.stringify(high)}) { const e = document.querySelector(s); over[s + ' high'] = e.scrollHeight - e.clientHeight; }
  return { what: ${JSON.stringify(what)}, win: { w: innerWidth, h: innerHeight }, box: { left: r.left, top: r.top, right: r.right, bottom: r.bottom }, over };
})()`;
const TOASTS = `[...document.querySelectorAll('.toast')].map((t) => ({ error: t.classList.contains('error'), text: [...t.querySelectorAll('.line')].map((l) => l.textContent) }))`;

/** One press in ms: seen also when the headless page draws slowly, and shorter than the first repeat (380). */
const PRESS = 180;

export async function runBackup(page, sc, waitFor, openSettings) {
  const bad = [];
  const says = (mock) => page.evaluate(`(() => { Object.assign(globalThis.mockBackup, { dest: ${JSON.stringify(DEST)}, src: '/x/b.zip', made: undefined, holds: undefined, restored: undefined, exported: undefined }, ${JSON.stringify(mock)}); return true; })()`);
  const press = (label) =>
    page.evaluate(`(() => { const b = [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === '${label}' && !b.disabled); b?.click(); return !!b; })()`).then((ok) => {
      if (!ok) throw new Error(`no button "${label}"`);
    });
  const toast = () => waitFor(page, `document.querySelectorAll('.toast').length === 1`, 'one toast').then(() => sleep(350)).then(() => page.evaluate(TOASTS));
  const clear = async () => {
    await page.evaluate(`(() => { document.querySelectorAll('.toast .x').forEach((x) => x.click()); return true; })()`);
    await waitFor(page, `!document.querySelector('.toast')`, 'the toast to go');
  };
  const restore = async () => {
    await press('Restore…');
    await waitFor(page, `!!document.querySelector('[role=alertdialog]')`, 'the question');
  };
  const fits = async (what) => bad.push(...fitProblems(await page.evaluate(MEASURE(what, '.toast', ['.toast', '.toast .body'], ['.toast']))));

  const settings = async () => {
    if (sc.kind === 'settings') return openSettings(page, 'data');
    // a Home scenario starts with no remembered tab
    await page.evaluate(`(() => { document.querySelector('.tile[title^="Settings"]').click(); return true; })()`);
    await waitFor(page, `!!document.querySelector('#stab-data')`, 'the tabs');
    await page.evaluate(`(() => { document.querySelector('#stab-data').click(); return true; })()`);
    await waitFor(page, `!!document.querySelector('#spanel-data')`, 'the Data tab');
  };
  if (sc.kind === 'home') await waitFor(page, `!!document.querySelector('.tile[title^="Settings"]')`, 'the Settings tile');
  await settings();
  await waitFor(page, `[...document.querySelectorAll('button')].some((b) => b.textContent.trim() === 'Back up…')`, 'the Back up button');
  if (sc.variant === 'backup-made') {
    for (const count of [250, 3]) {
      await clear();
      await says({ made: made(count) });
      await press('Back up…');
      const [t] = await toast();
      if (!t.error || t.text[0] !== 'Backup saved, but not everything is in it' || t.text.at(-1) !== UNCHANGED) bad.push(`${count}: ${JSON.stringify(t)} (VBK-17)`);
      if (/files|MB|KB|\/Volumes/.test(t.text.join(' '))) bad.push(`${count}: a size, a count of files or a folder in it (VBK-17)`);
      await fits(`the message with ${count}`);
    }
  } else if (sc.variant === 'backup-question') {
    for (const count of [250, 3]) {
      await page.evaluate(`(() => { [...document.querySelectorAll('[role=alertdialog] button')].find((b) => b.textContent.trim() === 'Cancel')?.click(); return true; })()`);
      await sleep(250);
      await says({ holds: { missing: lacks(count), missing_more: Math.max(0, count - 200) } });
      await restore();
      await sleep(350);
      bad.push(...fitProblems(await page.evaluate(MEASURE(`the question with ${count}`, '.dialog', ['.dialog', '.dialog .msg'], ['.dialog']))));
      bad.push(...questionProblems(await page.evaluate(QUESTION)));
      const q = await page.evaluate(`({ lines: document.querySelector('.dialog .msg').textContent.split('\\n'), focus: document.activeElement?.textContent.trim() })`);
      const at = q.lines.findIndex((l) => l.startsWith('• Replaces'));
      if (!q.lines[at + 1]?.startsWith('• Not in this backup: ')) bad.push(`after "Replaces" comes "${q.lines[at + 1]}" (VBK-19)`);
      if (q.focus !== 'Cancel') bad.push(`the focus is on "${q.focus}" (VBK-19)`);
    }
  } else if (sc.variant === 'backup-long') {
    // here, not above: ui-shots.lib.mjs, which they need first, imports this file
    const [{ FAKE_PAD, hold }, { press: key }] = await Promise.all([import('./ui-shots.home.mjs'), import('./ui-shots.menu.mjs')]);
    await page.evaluate(`(() => { ${FAKE_PAD} return true; })()`);
    await says({ holds: { missing: lacks(3), missing_more: 0 } });
    await restore();
    await sleep(350);
    const look = () => page.evaluate(QUESTION);
    const faded = (q) => /calc\(100% - 24px\)/.test(q.mask);
    let q = await look();
    if (q.longer <= 63) bad.push(`the message is only ${q.longer} px longer than its area: use a lower window`);
    if (q.scrollTop !== 0 || !faded(q)) bad.push(`at first: scrolled ${q.scrollTop}, fade "${q.mask}" (VBK-21b)`);
    const presses = { key: (dir) => key(page, dir === 'down' ? 'ArrowDown' : 'ArrowUp'), pad: (dir) => hold(page, dir, PRESS).then(() => sleep(PRESS)) };
    for (const [by, go] of Object.entries(presses)) {
      for (const dir of ['down', 'up', 'down']) {
        for (let n = 0; n < 40; n++) {
          const end = dir === 'down' ? q.longer : 0;
          const want = dir === 'down' ? Math.min(end, q.scrollTop + 63) : Math.max(0, q.scrollTop - 63);
          await go(dir);
          q = await look();
          if (Math.abs(q.scrollTop - want) > 1) bad.push(`${by} ${dir}: at ${q.scrollTop}, wanted ${want} (VBK-21b)`);
          if (faded(q) !== q.left > 1) bad.push(`${by} ${dir}: ${q.left} px below, fade "${q.mask}" (VBK-21b)`);
          if (q.focus !== 'Cancel') bad.push(`${by} ${dir}: the focus is on "${q.focus}" (VBK-21b)`);
          bad.push(...questionProblems(q));
          if (bad.length || Math.abs(q.scrollTop - end) <= 1) break;
        }
      }
    }
  } else if (sc.variant === 'backup-pad') {
    const { FAKE_PAD, hold } = await import('./ui-shots.home.mjs'); // here for the same reason
    await page.evaluate(`(() => { ${FAKE_PAD}
      globalThis.padClicks = [];
      addEventListener('click', (e) => padClicks.push(!!e.target.closest('.dialog')), true); return true; })()`);
    const tap = (name) => hold(page, name, PRESS).then(() => sleep(PRESS));
    const stick = async (x, y) => {
      await page.evaluate(`(() => { window.__pad.ax = [${x}, ${y}]; return true; })()`);
      await sleep(PRESS);
      await page.evaluate(`(() => { window.__pad.ax = [0, 0]; return true; })()`);
      await sleep(PRESS);
    };
    const by = {
      pad: { up: () => tap('up'), down: () => tap('down'), left: () => tap('left'), right: () => tap('right') },
      stick: { up: () => stick(0, -1), down: () => stick(0, 1), left: () => stick(-1, 0), right: () => stick(1, 0) },
    };
    const focus = () => page.evaluate(`({ inside: !!document.activeElement?.closest('.dialog'), name: document.activeElement?.textContent.trim().slice(0, 40), open: !!document.querySelector('.dialog'), clicks: padClicks.splice(0) })`);
    await says({});
    for (const [what, go] of Object.entries(by)) {
      await restore();
      await sleep(350);
      const first = await focus();
      if (first.name !== 'Cancel') bad.push(`${what}: the first focus is on "${first.name}"`);
      const steps = [['up', 'Cancel'], ['down', 'Cancel'], ['left', 'Cancel'], ['right', 'Restore'], ['right', 'Restore'], ['up', 'Restore'], ['down', 'Restore'], ['left', 'Cancel']];
      for (const [dir, want] of steps) {
        await go[dir]();
        const f = await focus();
        if (!f.inside || f.name !== want) bad.push(`${what} ${dir}: the focus is on "${f.name}", wanted "${want}"`);
      }
      if (bad.length) break; // A would press something of the page
      await tap('a');
      const shut = await focus();
      if (shut.open || JSON.stringify(shut.clicks) !== '[true]') bad.push(`${what} A: open ${shut.open}, clicks in the question ${JSON.stringify(shut.clicks)}`);
      await sleep(250);
      const seen = new Set();
      for (const dir of ['down', 'down', 'right', 'down']) {
        await go[dir]();
        seen.add((await focus()).name);
      }
      if (seen.size < 2) bad.push(`${what}: after the question the focus moved only over ${JSON.stringify([...seen])}`);
    }
    if (!bad.length) await restore();
    await sleep(350);
  } else if (sc.variant === 'backup-fits') {
    const places = {};
    await says({});
    for (const [what, open] of [['short', 'Clean'], ['warn', 'Remove Steam…'], ['restore', 'Restore…']]) {
      await page.evaluate(`(() => { [...document.querySelectorAll('[role=alertdialog] button')].find((b) => b.textContent.trim() === 'Cancel')?.click(); return true; })()`);
      await sleep(250);
      await waitFor(page, `[...document.querySelectorAll('button')].some((b) => b.textContent.trim() === '${open}' && !b.disabled)`, `"${open}"`);
      await press(open);
      await waitFor(page, `!!document.querySelector('[role=alertdialog]')`, 'the question');
      await sleep(350);
      const q = await page.evaluate(QUESTION);
      if (what === 'warn' && !(await page.evaluate(`!!document.querySelector('.dialog .warn')`))) bad.push('no warning in it');
      if (q.longer !== 0 || q.mask !== 'none') bad.push(`${what}: ${q.longer} px longer, fade "${q.mask}" (VBK-21c)`);
      if (q.focus !== 'Cancel') bad.push(`${what}: the focus is on "${q.focus}"`);
      bad.push(...questionProblems(q), ...fitProblems(await page.evaluate(MEASURE(what, '.dialog', ['.dialog', '.dialog .msg'], ['.dialog', '.dialog .msg']))));
      places[what] = [q.dialog, q.title, q.msg, ...q.buttons].map((r) => [r.left, r.top, r.right, r.bottom].map((n) => Math.round(n * 100) / 100));
    }
    if (bad.length) throw new Error(bad.join('; '));
    return ` (dialog, title, message, buttons: ${JSON.stringify(places)})`;
  } else if (sc.variant === 'backup-refused') {
    for (const what of ['made', 'restored']) {
      for (const lines of REFUSALS[what]) {
        await clear();
        await says({ [what]: lines.join('\n') });
        if (what === 'made') await press('Back up…');
        else await restore().then(() => press('Restore'));
        const [t] = await toast();
        if (!t.error || JSON.stringify(t.text) !== JSON.stringify(lines)) bad.push(`shown: ${JSON.stringify(t)} (VBK-20)`);
        await fits(`"${lines.slice(0, 3).join(' / ')}"`);
      }
    }
  } else if (sc.variant === 'backup-times') {
    await says({ made: made(1), restored: 'R failed', exported: 'E failed' });
    await page.evaluate(`(() => {
      const first = (t) => t.querySelector('.line').textContent, seen = (globalThis.toastTimes = {});
      const look = () => { const now = [...document.querySelectorAll('.toast')].map(first); for (const n of now) seen[n] ??= { from: performance.now() }; for (const [n, s] of Object.entries(seen)) if (!now.includes(n)) s.to ??= performance.now(); };
      new MutationObserver(look).observe(document.body, { subtree: true, childList: true });
      return true; })()`);
    await press('Back up…');
    await waitFor(page, `document.querySelectorAll('.toast').length === 1`, 'the message');
    await says({ made: 'B failed', restored: 'R failed', exported: 'E failed' });
    await press('Back up…');
    await waitFor(page, `document.querySelectorAll('.toast').length === 2`, 'the error of Back up');
    await restore();
    await press('Restore');
    await waitFor(page, `document.querySelectorAll('.toast').length === 3`, 'the error of Restore');
    await press('Export…');
    await waitFor(page, `document.querySelectorAll('.toast').length === 4`, 'the error of Export');
    await sleep(21500);
    const times = await page.evaluate(`Object.fromEntries(Object.entries(globalThis.toastTimes).map(([n, s]) => [n, s.to === undefined ? null : (s.to - s.from) / 1000]))`);
    const want = { 'Backup saved, but not everything is in it': 20, 'B failed': 20, 'R failed': 20, 'E failed': 8 };
    for (const [n, s] of Object.entries(want)) if (!(Math.abs((times[n] ?? 99) - s) <= 0.5)) bad.push(`"${n}" stood for ${times[n]} s (wanted ${s}, VBK-17c)`);
  } else {
    for (const [what, text] of [['made', made(3)], ['made', REFUSALS.made[0].join('\n')], ['made', REFUSALS.made[1].join('\n')], ['restored', REFUSALS.restored[2].join('\n')]]) {
      await clear();
      if (!(await page.evaluate(`!!document.querySelector('#spanel-data')`))) await settings();
      await says({ [what]: text });
      if (what === 'made') await press('Back up…');
      else await restore().then(() => press('Restore'));
      await toast();
      await page.evaluate(`(() => { [...document.querySelectorAll('aside button')].find((b) => /home/i.test((b.getAttribute('aria-label') ?? '') + b.textContent)).click(); return true; })()`);
      await waitFor(page, `!!document.querySelector('section.home [data-play]') && !!document.querySelector('.stack.onhome .toast')`, 'Home with the toast');
      await sleep(500);
      const m = await page.evaluate(`(() => { const body = document.querySelector('.toast .body'), line = document.querySelector('.toast .line'), r = document.createRange(); r.selectNodeContents(line);
        return { text: line.textContent, right: r.getBoundingClientRect().right, end: body.getBoundingClientRect().right, em: parseFloat(getComputedStyle(body).fontSize) }; })()`);
      // the ellipsis is at most one em wide, at the end of the box
      if (m.right > m.end - m.em) bad.push(`"${m.text}" ends at ${m.right.toFixed(1)}, the box at ${m.end.toFixed(1)} (VBK-22)`);
      if (text !== REFUSALS.restored[2].join('\n')) {
        await page.evaluate(`(() => { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true; })()`);
        await waitFor(page, `!document.querySelector('section.home')`, 'the Library');
      }
    }
  }
  if (bad.length) throw new Error(bad.join('; '));
  return ' (measured)';
}
