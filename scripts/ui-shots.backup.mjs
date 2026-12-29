// BACKUP-SAVES-SKIPPED-1: Settings, Data, with a backup that lacks something (docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 3c).
// Fed by the mock's "#backupmock" (ui/src/lib/mock.js). Run with --size 1000x640. Measured checks throw; the exact words of every
// case are in ui/src/lib/backupText.test.js.
//   settings:data:backup-made      the longest message after a backup (VBK-17, VBK-21)
//   settings:data:backup-question  the longest question before a restore (VBK-19, VBK-21)
//   settings:data:backup-refused   each refusal, whole (VBK-20, VBK-21)
//   settings:data:backup-times     20 s for Back up and Restore, 8 s for Export (VBK-17c); takes 21 s
//   home:backup-line               line 1 is whole on Home (VBK-22)
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export const BACKUP_SCENARIOS = ['settings:data:backup-made', 'settings:data:backup-question', 'settings:data:backup-refused', 'settings:data:backup-times', 'home:backup-line'];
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

const MEASURE = (what, box, wide, high) => `(() => {
  const r = document.querySelector('${box}').getBoundingClientRect(), over = {};
  for (const s of ${JSON.stringify(wide)}) { const e = document.querySelector(s); over[s + ' wide'] = e.scrollWidth - e.clientWidth; }
  for (const s of ${JSON.stringify(high)}) { const e = document.querySelector(s); over[s + ' high'] = e.scrollHeight - e.clientHeight; }
  return { what: ${JSON.stringify(what)}, win: { w: innerWidth, h: innerHeight }, box: { left: r.left, top: r.top, right: r.right, bottom: r.bottom }, over };
})()`;
const TOASTS = `[...document.querySelectorAll('.toast')].map((t) => ({ error: t.classList.contains('error'), text: [...t.querySelectorAll('.line')].map((l) => l.textContent) }))`;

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
      const q = await page.evaluate(`({ lines: document.querySelector('.dialog .msg').textContent.split('\\n'), focus: document.activeElement?.textContent.trim() })`);
      const at = q.lines.findIndex((l) => l.startsWith('• Replaces'));
      if (!q.lines[at + 1]?.startsWith('• Not in this backup: ')) bad.push(`after "Replaces" comes "${q.lines[at + 1]}" (VBK-19)`);
      if (q.focus !== 'Cancel') bad.push(`the focus is on "${q.focus}" (VBK-19)`);
    }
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
