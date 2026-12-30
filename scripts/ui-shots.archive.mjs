// WIZ-ARCHIVE S8, the question "Which one is the game?" (docs/03-design/WIZ-ARCHIVE/screen-spec.md, VW20 to VW28d):
//   library:archive-ask   the wizard with an archive of five rows with long names (mock `#archive=ask,busy`)
// The list is measured, then driven with real keys and a fake pad; a problem throws. The picture is the open question.

export const isArchiveScenario = (sc) => sc.kind === 'library' && sc.tab === 'archive-ask';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const KEYS = { ArrowDown: 40, ArrowUp: 38, Enter: 13, Escape: 27 };

/** Problems of the measured list; [] when it is as the screen spec has it. */
export function askProblems(m) {
  const bad = [];
  if (m.rows.length !== 6) bad.push(`${m.rows.length} rows (VW20 wants 5 and the last one)`);
  if (m.rows.at(-1)?.text !== 'None of these') bad.push(`the last row is "${m.rows.at(-1)?.text}" (VW20)`);
  for (const r of m.rows) if (r.height < 44) bad.push(`"${r.text}" is ${r.height} px high (VW21)`);
  m.rows.slice(1).forEach((r, i) => Math.abs(r.top - m.rows[i].bottom - 6) <= 1 || bad.push(`the gap over "${r.text}" is ${r.top - m.rows[i].bottom} px (VW22)`));
  if (m.checked.join() !== '0') bad.push(`the chosen rows are [${m.checked}] (VW23)`);
  if (!m.nextOn) bad.push('Next is off (VW23)');
  if (m.focus !== 0) bad.push(`the focus is on row ${m.focus}, not on the chosen one`);
  if (m.border !== m.accent) bad.push(`the border of the chosen row is ${m.border}, not ${m.accent} (VW24)`);
  if (m.outline !== `2px ${m.accent} 2px`) bad.push(`the focus ring is "${m.outline}" (VW25)`);
  if (Math.abs(m.list.left - m.column.left) > 1 || Math.abs(m.list.right - m.column.right) > 1) bad.push('the list is not as wide as the column (VW26)');
  if (m.over.x > 0 || m.over.y > 0) bad.push(`the content scrolls: ${m.over.x} px sideways, ${m.over.y} px down`);
  if (Math.abs(m.under - 12) > 1) bad.push(`"Choose another file…" is ${m.under} px under the list (VW28b)`);
  if (m.explained) bad.push('the explanation shows with the question (VW28b)');
  if (m.paths.length !== 2) bad.push(`${m.paths.length} rows with a long path that differ in the last folder (VW28c wants 2)`);
  for (const p of m.paths) {
    if (!p.inView) bad.push(`the folder "${p.last}" and the file name are not in view (VW28c)`);
    if (!p.start) bad.push(`the path of "${p.last}" is not cut at its start (VW28c)`);
    if (p.lines !== 1) bad.push(`the path of "${p.last}" takes ${p.lines} lines (VW28c)`);
  }
  return bad;
}

/** Where the end of a path is drawn: `chars(el, from, to)` is the box of some letters. In view and in reading order: the
 *  last folder, its "/", then the whole file name, all inside the row. */
const PATHS = `
  const chars = (el, from, to) => { const t = document.createTreeWalker(el, NodeFilter.SHOW_TEXT).nextNode(); const r = document.createRange(); r.setStart(t, from); r.setEnd(t, to); return r.getBoundingClientRect(); };
  const pathOf = (row) => {
    const dir = row.querySelector('.dir'); const base = row.querySelector('.base'); const d = dir.textContent; const n = base.textContent.length; const slash = d.length - 1; const last = d.slice(d.lastIndexOf('/', slash - 1) + 1, slash);
    const folder = chars(dir, slash - last.length, slash); const sl = chars(dir, slash, slash + 1); const name = chars(base, 0, n); const box = dir.getBoundingClientRect(); const room = row.querySelector('.ctext').getBoundingClientRect();
    const near = (a, b) => Math.abs(a - b) <= 1.5;
    return { last, inView: folder.width > 0 && folder.left >= box.left + 5 && near(folder.right, sl.left) && near(sl.right, box.right) && near(name.left, box.right) && name.right <= room.right + 1 && base.scrollWidth <= base.clientWidth + 1,
      start: chars(dir, 0, 1).left < box.left && dir.scrollWidth > dir.clientWidth, lines: Math.round(row.querySelector('.file').getBoundingClientRect().height / parseFloat(getComputedStyle(row.querySelector('.file')).lineHeight)) };
  };
  const pair = () => [...document.querySelectorAll('.ask .choice')].filter((r) => /\\/x(64|86)\\//.test(r.querySelector('.file')?.textContent ?? ''));`;

const MEASURE = `(() => {${PATHS}
  const other = [...document.querySelectorAll('.wizard .content button')].find((b) => b.textContent.trim() === 'Choose another file…');
  const box = (e) => { const r = e.getBoundingClientRect(); return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, height: r.height }; };
  const rows = [...document.querySelectorAll('.ask .choice')]; const inputs = rows.map((r) => r.querySelector('input'));
  const c = document.querySelector('.wizard .content'); const cs = getComputedStyle(c); const cb = c.getBoundingClientRect();
  const o = getComputedStyle(inputs[0]); const probe = document.createElement('i'); probe.style.color = 'var(--accent)'; c.append(probe); const accent = getComputedStyle(probe).color; probe.remove();
  return { under: other.getBoundingClientRect().top - document.querySelector('.ask').getBoundingClientRect().bottom, explained: !!document.querySelector('.wizard .content > p'), paths: pair().map(pathOf), rows: rows.map((r) => ({ text: r.textContent.trim(), ...box(r) })), checked: inputs.flatMap((e, i) => (e.checked ? [i] : [])), focus: inputs.indexOf(document.activeElement),
    nextOn: ![...document.querySelectorAll('footer button')].at(-1).disabled, border: getComputedStyle(rows[0]).borderTopColor, accent, outline: o.outlineWidth + ' ' + o.outlineColor + ' ' + o.outlineOffset,
    list: box(document.querySelector('.ask')), column: { left: cb.left, right: cb.right - parseFloat(cs.paddingRight) }, over: { x: c.scrollWidth - c.clientWidth, y: c.scrollHeight - c.clientHeight } };
})()`;

export async function runArchiveAsk(page, size, waitFor, url) {
  // here, not above: ui-shots.home.mjs and ui-shots.lib.mjs import each other, so a unit test could not load this file
  const { FAKE_PAD, hold } = await import('./ui-shots.home.mjs');
  const bad = [];
  const see = async (js, wanted, what) => {
    const got = await page.evaluate(js);
    if (JSON.stringify(got) !== JSON.stringify(wanted)) bad.push(`${what}: ${JSON.stringify(got)} (wanted ${JSON.stringify(wanted)})`);
  };
  const key = async (k) => {
    const common = { key: k, code: k, windowsVirtualKeyCode: KEYS[k] };
    await page.send('Input.dispatchKeyEvent', { type: 'keyDown', ...common, ...(k === 'Enter' ? { text: '\r' } : {}) });
    await page.send('Input.dispatchKeyEvent', { type: 'keyUp', ...common });
    await sleep(80);
  };
  const button = (text) => `[...document.querySelectorAll('button')].find((b) => b.textContent.trim() === ${JSON.stringify(text)})`;
  const press = (text) => waitFor(page, `(() => { const b = ${button(text)}; if (!b || b.disabled) return false; b.click(); return true; })()`, `the button "${text}"`);
  const checked = `[...document.querySelectorAll('.ask input')].findIndex((e) => e.checked)`;
  const focused = `[...document.querySelectorAll('.ask input')].indexOf(document.activeElement)`;
  const focusText = `document.activeElement.textContent.trim()`;
  const question = () => waitFor(page, `${focused} === 0`, 'the question with its first row focused', 15000);
  const open = async (seen = question) => {
    await press('+ Windows game');
    await press('Next');
    await waitFor(page, `!!document.querySelector('.wizard .check input')`, 'the agreement');
    await page.evaluate(`(() => { const c = document.querySelector('.wizard .check input'); if (!c.checked) c.click(); return true; })()`);
    await press('Next');
    await waitFor(page, `document.querySelector('.wizard h3').textContent === 'Advanced settings'`, 'the Advanced step');
    await press('Next');
    await press('Choose a file…');
    await seen();
  };
  const load = async (to) => {
    await page.send('Page.navigate', { url: 'about:blank' });
    await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
    await page.send('Page.navigate', { url: to });
  };
  const closed = () => waitFor(page, `!document.querySelector('.wizard')`, 'the wizard to close');
  const discards = (n, what) => see(`(window.__archiveDiscards ?? []).splice(0).length`, n, `discards after ${what}`);
  /** Every way of leaving, from the question, during an answer and from a result: one discard each. */
  const leaving = async () => {
    for (const [name, leave] of [['Cancel', () => press('Cancel')], ['Esc', () => key('Escape')], ['B', () => hold(page, 'b', 60)]]) {
      for (const at of ['question', 'answer', 'result']) {
        await open();
        if (at !== 'question') await press('Next');
        if (at === 'answer') await see(`document.querySelector('.ask input').disabled`, true, 'an answer on its way');
        if (at === 'result') await waitFor(page, `!!document.querySelector('.result')`, 'the result card');
        await leave();
        await closed();
        await sleep(600); // a late answer
        await discards(1, `${name} at the ${at}`);
      }
    }
  };
  /** "Stop unpacking?" is open and the unpack ends behind it (6 s in the preview). */
  const stopBox = async () => {
    const inBox = `!!document.activeElement.closest('[role="alertdialog"]')`;
    const boxed = () => waitFor(page, `document.querySelector('[role="alertdialog"] h2')?.textContent === 'Stop unpacking?' && ${inBox}`, 'the box "Stop unpacking?"');
    const unpacking = () => waitFor(page, `!!document.querySelector('.working-card .bar')`, 'the unpack');
    const ended = async (what) => {
      await sleep(7000);
      await see(`[${inBox}, !!document.querySelector('.ask, .result'), !!document.querySelector('.wizard').closest('[inert]')]`, [true, false, true], `behind the box, after the unpack ended with ${what}`);
    };
    for (const [scenario, what, shown] of [['askbig', 'a question', '.ask'], ['arena', 'a result', '.result']]) {
      await load(url.replace('ask,busy', scenario));
      await open(unpacking);
      if (scenario === 'askbig') {
        // B answers the box only; the focus is back in the wizard, not on the page
        await press('Cancel unpacking');
        await boxed();
        await hold(page, 'b', 60);
        await see(`[!!document.querySelector('[role="alertdialog"]'), ${focusText}]`, [false, 'Cancel unpacking'], 'after B in the box');
      }
      await press('Cancel unpacking');
      await boxed();
      await ended(what);
      await press('Stop and delete');
      await waitFor(page, `document.querySelector('.notice.info')?.textContent === 'Unpacking was cancelled. The partial files were deleted.'`, `the note of a cancel, after ${what}`);
      await see(`[!!document.querySelector('${shown}'), ${focusText}]`, [false, 'Choose a file…'], `after "Stop and delete", ${what}`);
      await discards(1, `"Stop and delete", ${what}`);
      await press('Choose a file…');
      await unpacking();
      await press('Cancel unpacking');
      await boxed();
      await ended(what);
      await key('Enter'); // "Keep unpacking" has the focus
      await waitFor(page, `!!document.querySelector('${shown}')`, `${what} after "Keep unpacking"`);
      await see(scenario === 'askbig' ? focused : focusText, scenario === 'askbig' ? 0 : 'Next', `the focus on ${what}`);
      await key('Escape');
      await closed();
      await discards(1, `Esc, ${what}`);
    }
  };

  const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: FAKE_PAD });
  try {
    await stopBox();
    await load(url);
    await open();
    await key('ArrowDown'); // a real key first, so that the ring is the keyboard's
    await see(checked, 1, 'Down');
    await key('ArrowUp');
    await see(checked, 0, 'Up');
    bad.push(...askProblems(await page.evaluate(MEASURE)));
    await key('ArrowUp');
    await see(checked, 5, 'Up from the first row wraps to the last (VW27)');
    await key('ArrowDown');
    await see(checked, 0, 'Down from the last row wraps to the first (VW27)');
    // the pad: one row for each press, and A chooses (VW28)
    for (const row of [1, 2, 3, 4, 5]) {
      await hold(page, 'down', 60);
      await see(focused, row, `pad down to row ${row}`);
    }
    await see(checked, 0, 'the pad moves the focus only');
    await hold(page, 'a', 60);
    await see(checked, 5, 'A chooses the row');
    // "None of these" and Enter: the note, and the file button has the focus
    await key('Enter');
    await see(`document.querySelector('.notice.info')?.textContent`, 'Nothing was added. The unpacked files were deleted.', 'the note (T43)');
    await see(focusText, 'Choose a file…', 'the focus after "None of these"');
    // another round: the second row, and what is off while the answer is on its way
    await press('Choose a file…');
    await question();
    await key('ArrowDown');
    await key('Enter');
    await see(`[[...document.querySelectorAll('.ask input')].every((e) => e.disabled), ${button('Next')}.disabled, ${button('Back')}.disabled, ${button('Choose another file…')}.disabled, ${button('Cancel')}.disabled, document.activeElement.matches('.ask')]`, [true, true, true, true, false, true], 'during the answer');
    // the first answer meets another install: the question is there again with its choice, and Enter answers again at once
    await waitFor(page, `!!document.querySelector('.notice.error')`, 'the notice of another install');
    await see(`document.querySelector('.notice.error').textContent.trim()`, '⚠ Another install is still running', 'the notice');
    await see(`[document.querySelectorAll('.notice').length, ${button('Next')}.disabled]`, [1, false], 'one notice, and Next is on (VW28d)');
    await see(`[${checked}, ${focused}]`, [1, 1], 'the choice and the focus after busy');
    await see(`(() => { const c = document.querySelector('.wizard .content'); return c.scrollHeight - c.clientHeight; })()`, 0, 'the content scrolls with the notice, px');
    await key('Enter');
    await waitFor(page, `document.querySelector('.result .lead')?.textContent === 'Installed game found'`, 'the result card');
    await see(focusText, 'Next', 'the focus on the result');
    await see(`document.querySelector('.wizard h3').textContent`, 'Requirements', 'the step after the answer');
    // another file from the result, then B closes the wizard; opened again, it asks again
    await press('Choose another file…');
    await question();
    await hold(page, 'b', 60);
    await closed();
    await page.evaluate(`(window.__archiveDiscards = [], true)`);
    await leaving();
    await open();
    await key('ArrowDown');
    await key('ArrowUp');
    // letters written from right to left, and a name wider than the row: tried on the page's own row, then put back
    const names = await page.evaluate(`(() => {${PATHS}
      const row = pair()[0]; const texts = [...row.querySelectorAll('.dir, .base')].map((e) => document.createTreeWalker(e, NodeFilter.SHOW_TEXT).nextNode()); const old = texts.map((t) => t.data);
      const set = (d, b) => { texts[0].data = d; texts[1].data = b; };
      set('Complete Edition/'.repeat(8) + '\u05de\u05e9\u05d7\u05e7/x64/', 'Game.exe'); const mixed = pathOf(row).inView;
      set('Complete Edition/'.repeat(8) + '(\u05de\u05e9\u05d7\u05e7)/', '\u05de\u05e9\u05d7\u05e7.exe'); const rtl = pathOf(row).inView;
      set('A/B/', 'Long'.repeat(60) + '.exe'); const b = row.querySelector('.base'); const room = row.querySelector('.ctext').getBoundingClientRect(); const long = b.scrollWidth > b.clientWidth && b.getBoundingClientRect().right <= room.right + 1 && b.getBoundingClientRect().left <= room.left + 1;
      set(...old); return { mixed, rtl, long }; })()`);
    if (JSON.stringify(names) !== '{"mixed":true,"rtl":true,"long":true}') bad.push(`names from right to left, or too long: ${JSON.stringify(names)} (VW28c)`);
  } catch (e) {
    const at = await page.evaluate(`document.querySelector('.wizard .panel')?.innerText ?? 'no wizard'`).catch(() => 'no page');
    throw new Error([e.message, ...bad, `the page: ${at.replace(/\\s+/g, ' ')}`].join('; '));
  } finally {
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: boot.identifier });
  }
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}: five rows and "None of these" measured; keys, pad, "None of these", another install during an answer, an answer, B; every way of leaving discards once; an unpack that ends behind "Stop unpacking?")`;
}
