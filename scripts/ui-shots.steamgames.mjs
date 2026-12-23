// STEAM-1 slice 2: the Steam games on the real page, fed by the mock's "#steamgames" (Sample Puzzle Lab playable, Sample Outpost updating).
//   library:details:steam-game|steam-updating  the game selected, the details panel scrolled to its end (VST-62, VST-62b, VST-62d, VST-62e)
//   home:steam-game|steam-updating             the game focused on Home: caption, panel, Play, then its "…" menu (VST-57, VST-59, VST-62b)
// Measured checks throw; the picture is what is left on screen.
import { openHome } from './ui-shots.home.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const TITLE = { 'steam-game': 'Sample Puzzle Lab', 'steam-updating': 'Sample Outpost' };
const HOME_MENU = ['Set a cover…', 'Add to favorites', 'Rename…', 'Show in folder', 'Open Steam', 'Uninstall in Steam…'];

export async function runSteamDetails(page, sc, waitFor) {
  const title = TITLE[sc.variant];
  const updating = sc.variant === 'steam-updating';
  const bad = [];
  await waitFor(page, `[...document.querySelectorAll('.card .title')].some((t) => t.textContent === ${JSON.stringify(title)})`, `the card of ${title}`);
  await page.evaluate(`[...document.querySelectorAll('.card')].find((c) => c.querySelector('.title')?.textContent === ${JSON.stringify(title)}).click()`);
  await waitFor(page, `document.querySelector('aside.detail h2, aside.detail h3, aside.detail .dbody')?.closest('aside')?.textContent.includes(${JSON.stringify(title)})`, 'the details panel');
  await sleep(300);
  const m = await page.evaluate(`(() => { const a = document.querySelector('aside.detail');
    const texts = [...a.querySelectorAll('*')].filter((e) => !e.children.length).map((e) => e.textContent.trim());
    const btn = (t) => [...a.querySelectorAll('button')].find((b) => b.textContent.trim().startsWith(t));
    const play = [...a.querySelectorAll('button.primary')].pop();
    const u = btn('Uninstall in Steam');
    return { line: [...a.querySelectorAll('p.muted')].map((p) => p.textContent.trim()).find((t) => t.startsWith('PC (Windows)')) ?? null,
      file: [...a.querySelectorAll('dt')].some((d) => d.textContent.trim() === 'File'), keys: texts.filter((t) => /^steam:\\d+$/.test(t)),
      installer: !!btn('Run the disc'), cores: !!btn('Open Cores'), remove: !!btn('Remove from library'),
      uninstall: u ? { danger: u.classList.contains('danger'), disabled: u.disabled } : null, play: play ? { text: play.textContent.trim(), disabled: play.disabled } : null }; })()`);
  if (!m.line?.startsWith('PC (Windows) · Steam · ')) bad.push(`details line "${m.line}" (wanted "PC (Windows) · Steam · {size}")`);
  if (m.file) bad.push('the File row is shown (VST-62d)');
  if (m.keys.length) bad.push(`the panel shows ${m.keys.join(', ')} (VST-62d)`);
  if (m.installer) bad.push('"Run the disc’s installer…" is shown (VST-62)');
  if (m.remove) bad.push('"Remove from library" is shown (VST-62)');
  if (!m.uninstall?.danger || m.uninstall.disabled) bad.push(`"Uninstall in Steam…" is ${JSON.stringify(m.uninstall)} (wanted present, danger, enabled; VST-62)`);
  if (m.cores) bad.push('"Open Cores & BIOS" is shown (VST-62e)');
  if (updating && (m.play?.text !== '🔒 Updating in Steam' || !m.play.disabled)) bad.push(`Play is ${JSON.stringify(m.play)} (wanted "🔒 Updating in Steam", disabled; VST-62b)`);
  if (!updating && (m.play?.text !== '▶ Play' || m.play.disabled)) bad.push(`Play is ${JSON.stringify(m.play)}`);
  // the picture: the panel scrolled to its end, the system line kept in view by the Tester's second look (the line is checked above)
  await page.evaluate(`(() => { const b = document.querySelector('aside.detail .dbody'); b.scrollTop = b.scrollHeight; return true; })()`);
  await sleep(200);
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${title}: details line, no File row, Uninstall in Steam…${updating ? ', Play locked "Updating in Steam"' : ''}; panel scrolled to its end)`;
}

export async function runHomeSteam(page, sc, waitFor, base) {
  const variant = sc.tab;
  const title = TITLE[variant];
  const updating = variant === 'steam-updating';
  const bad = [];
  await openHome(page, base, waitFor, ',steamgames');
  const tile = `[...document.querySelectorAll('[data-zone="shelf"]')].find((t) => (t.getAttribute('aria-label') ?? '').startsWith(${JSON.stringify(title)}))`;
  await waitFor(page, `!!${tile}`, `the tile of ${title}`);
  await page.evaluate(`${tile}.click()`);
  await waitFor(page, `document.querySelector('[data-caption] h2')?.textContent === ${JSON.stringify(title)}`, `${title} under the frame`);
  await sleep(400);
  const m = await page.evaluate(`(() => ({ line: document.querySelector('[data-caption] p')?.textContent.trim(), warn: document.querySelector('.panel .row.warn')?.textContent.replace(/\\s+/g, ' ').trim() ?? null,
    play: (() => { const p = document.querySelector('[data-play]'); return p ? { text: p.textContent.trim(), disabled: p.disabled || p.getAttribute('aria-disabled') === 'true' } : null; })(),
    label: ${tile}.getAttribute('aria-label') }))()`);
  if (!m.line?.startsWith('PC (Windows) · Steam')) bad.push(`caption line "${m.line}" (VST-57)`);
  if (updating) {
    if (m.warn !== 'Unavailable Updating in Steam') bad.push(`panel row "${m.warn}" (wanted "Unavailable Updating in Steam", VST-62b)`);
    if (!m.play?.disabled) bad.push(`Play is ${JSON.stringify(m.play)} (wanted locked, VST-62b)`);
    if (m.label !== `${title}, unavailable: Updating in Steam`) bad.push(`tile label "${m.label}"`);
  } else if (m.warn) bad.push(`panel row "${m.warn}" on a playable game`);
  await page.evaluate(`document.querySelector('section.home [data-more]').click()`);
  await waitFor(page, `!!document.querySelector('.menu')`, 'the "…" menu');
  await sleep(350);
  const rows = await page.evaluate(`[...document.querySelector('.menu:not(.flyout)').querySelectorAll('button')].map((b) => ({ label: b.querySelector('.l').textContent.trim(), disabled: b.disabled }))`);
  if (JSON.stringify(rows.map((r) => r.label)) !== JSON.stringify(HOME_MENU)) bad.push(`menu ${JSON.stringify(rows.map((r) => r.label))} (VST-59)`);
  if (rows.find((r) => r.label === 'Open Steam')?.disabled) bad.push('Open Steam is disabled');
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${title}: caption "${m.line}"${updating ? ', Unavailable Updating in Steam, Play locked' : ''}; "…" menu open, ${rows.length} entries)`;
}
