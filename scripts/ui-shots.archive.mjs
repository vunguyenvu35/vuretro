// WIZ-ARCHIVE S8, the question "Which one is the game?" (docs/03-design/WIZ-ARCHIVE/screen-spec.md, VW20 to VW28):
//   library:archive-ask   the wizard with an archive of five rows with long names (mock `#archive=ask,busy`)
// The list is measured, then driven with real keys and a fake pad; a problem throws. The picture is the open question.

export const isArchiveScenario = (sc) => sc.kind === 'library' && sc.tab === 'archive-ask';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const KEYS = { ArrowDown: 40, ArrowUp: 38, Enter: 13 };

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
  return bad;
}

const MEASURE = `(() => {
  const box = (e) => { const r = e.getBoundingClientRect(); return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, height: r.height }; };
  const rows = [...document.querySelectorAll('.ask .choice')]; const inputs = rows.map((r) => r.querySelector('input'));
  const c = document.querySelector('.wizard .content'); const cs = getComputedStyle(c); const cb = c.getBoundingClientRect();
  const o = getComputedStyle(inputs[0]); const probe = document.createElement('i'); probe.style.color = 'var(--accent)'; c.append(probe); const accent = getComputedStyle(probe).color; probe.remove();
  return { rows: rows.map((r) => ({ text: r.textContent.trim(), ...box(r) })), checked: inputs.flatMap((e, i) => (e.checked ? [i] : [])), focus: inputs.indexOf(document.activeElement),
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
  const open = async () => {
    await press('+ Windows game');
    await press('Next');
    await waitFor(page, `!!document.querySelector('.wizard .check input')`, 'the agreement');
    await page.evaluate(`(() => { const c = document.querySelector('.wizard .check input'); if (!c.checked) c.click(); return true; })()`);
    await press('Next');
    await waitFor(page, `document.querySelector('.wizard h3').textContent === 'Advanced settings'`, 'the Advanced step');
    await press('Next');
    await press('Choose a file…');
    await question();
  };

  const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: FAKE_PAD });
  try {
    await page.send('Page.navigate', { url: 'about:blank' });
    await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
    await page.send('Page.navigate', { url });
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
    await waitFor(page, `!document.querySelector('.wizard')`, 'B to close the wizard');
    await open();
    await key('ArrowDown');
    await key('ArrowUp');
  } catch (e) {
    const at = await page.evaluate(`document.querySelector('.wizard .panel')?.innerText ?? 'no wizard'`).catch(() => 'no page');
    throw new Error([e.message, ...bad, `the page: ${at.replace(/\\s+/g, ' ')}`].join('; '));
  } finally {
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: boot.identifier });
  }
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}: five rows and "None of these" measured; keys, pad, "None of these", another install during an answer, an answer, B)`;
}
