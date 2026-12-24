// DEF-019, library:windows-macros: the Macros page saves its whole file at every change, so what is already saved for Windows
// games must be in what it sends (docs/03-design/SET-13/screen-spec.md 9.3, T-CWN-15, 16, 19 and 25). Boots on the mock's
// "#steamgames,winmacros": with a Steam game selected in the Library, Macros is opened and a macro is added, renamed and deleted.
import { WINDOWS_CONTROLS_NOTE } from '../ui/src/lib/scope.js';

/** Problems of what the page saved (`after`) against what was saved for Windows (`before`); [] when all of it is there, unchanged. */
export function keptProblems(before, after) {
  if (!after) return ['nothing was saved'];
  const bad = [];
  for (const part of ['systems', 'games', 'profiles', 'active']) {
    for (const [key, value] of Object.entries(before[part])) {
      const [was, is] = [value, after[part]?.[key]].map((v) => JSON.stringify(v));
      if (was !== '[]' && is !== was) bad.push(`${part}["${key}"] was ${was} and is ${is} (T-CWN-19)`);
    }
  }
  return bad;
}

const CHOICE = 'button[aria-label="Macros for"]';
const NAME = 'section.page article.card:last-of-type input.name';

export async function runWindowsMacros(page, waitFor) {
  const bad = [];
  const press = async (find, what) => {
    if (!(await page.evaluate(`(() => { const e = ${find}; e?.click(); return !!e; })()`))) throw new Error(`no ${what} to press`);
  };
  const saved = () => page.evaluate('globalThis.mockSavedMacros');
  await waitFor(page, `[...document.querySelectorAll('.card')].some((c) => c.textContent.includes('· Steam'))`, 'a Steam game in the library');
  const before = await saved();
  const titles = await page.evaluate(`[...document.querySelectorAll('.card')].filter((c) => c.textContent.includes('PC (Windows)')).map((c) => c.querySelector('.title').textContent)`);
  await press(`[...document.querySelectorAll('.card')].find((c) => c.textContent.includes('· Steam'))`, 'Steam game');
  await waitFor(page, `!!document.querySelector('aside.detail')`, 'the details panel');
  await press(`[...document.querySelectorAll('aside .tile')].find((b) => b.textContent.trim() === 'Macros')`, 'Macros tile');
  await waitFor(page, `!!document.querySelector('section.page article.card')`, 'the macros of every game');
  const top = await page.evaluate(`({ choice: document.querySelector('${CHOICE}').textContent.trim(), profile: !!document.querySelector('.profiles'), hint: document.querySelector('.scope .muted').textContent })`);
  if (top.choice !== 'Every game') bad.push(`"Macros for" is "${top.choice}" (wanted "Every game", T-CWN-16)`);
  if (top.profile) bad.push('there is a Profile row (T-CWN-16)');
  const hint = `Available in all console games. ${WINDOWS_CONTROLS_NOTE}`;
  if (top.hint !== hint) bad.push(`the hint is "${top.hint}" (wanted "${hint}", T-CWN-25)`);
  await press(`document.querySelector('${CHOICE}')`, 'Macros for list');
  await waitFor(page, `document.querySelectorAll('[role=option]').length > 1`, 'the entries of the list');
  const labels = await page.evaluate(`[...document.querySelectorAll('[role=option] .lab')].map((e) => e.textContent)`);
  const windows = labels.filter((l) => l.includes('PC (Windows)') || titles.includes(l));
  if (windows.length) bad.push(`the list offers ${windows.join(', ')} (T-CWN-15)`);
  await press(`document.querySelector('[role=option]')`, 'first entry');
  await waitFor(page, `!document.querySelector('[role=listbox]')`, 'the list to close');

  const step = async (what, done) => {
    await waitFor(page, `(() => { const g = globalThis.mockSavedMacros.global; return ${done}; })()`, `the page to save (${what})`);
    bad.push(...keptProblems(before, await saved()).map((p) => `${what}: ${p}`));
  };
  await press(`[...document.querySelectorAll('.newk')].find((b) => b.textContent.includes('Turbo'))`, 'Turbo button');
  await step('a macro added', 'g.length === 2');
  await page.evaluate(`(() => { const i = document.querySelector('${NAME}'); i.value = 'Renamed'; i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()`);
  await step('a macro changed', `g[1]?.name === 'Renamed'`);
  await press(`document.querySelector('section.page article.card:last-of-type .del[aria-label="Delete macro"]')`, 'Delete button');
  await step('a macro deleted', 'g.length === 1');
  if (bad.length) throw new Error(bad.join('; '));
  return ' (Every game, no Windows entry; a macro added, renamed and deleted: the Windows macros, profile and profile in use are still in what was saved)';
}
