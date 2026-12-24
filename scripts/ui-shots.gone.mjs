// DEF-021: a chosen game leaves the library while a page is about it (docs/03-design/SET-13/screen-spec.md 9.4, T-GONE-1 to 12).
//   library:gone-settings, library:gone-controls, library:gone-macros
// Fed by the mock's "#gonegames" (see the end of ui/src/lib/mock.js). Measured checks throw; the picture is the page after the game went.
const GAME = { title: 'Sample Adventure', path: '/roms/snes/adventure.sfc', key: 'adventure' };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/** Problems of the texts a card showed one after the other: each must be one of `names`; [] when they are. */
export const goneProblems = (seen, names) => [...new Set(seen)].filter((t) => !names.includes(t)).map((t) => `the card showed "${t}" (T-GONE-3)`);

function tools(page, waitFor) {
  const bad = [];
  const check = (ok, what) => ok || bad.push(what);
  const press = async (find, what) => {
    if (!(await page.evaluate(`(() => { const e = ${find}; e?.click(); return !!e; })()`))) throw new Error(`no ${what} to press`);
    await sleep(80);
  };
  const key = async (code, k) => {
    for (const type of ['keyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type, code, key: k });
    await sleep(120);
  };
  const gone = (js) => page.evaluate(`(() => { const g = globalThis.mockGone; return ${js}; })()`);
  const reload = async (js) => {
    await gone(`(${js}, g.refresh(), true)`);
    await sleep(250);
  };
  /** Follow every text the button of a list shows. */
  const watch = (label) =>
    page.evaluate(`(() => { const b = document.querySelector('button[aria-label="${label}"]'); const seen = (globalThis.seenChoices = []); const see = () => seen.push(b.textContent.trim()); see(); new MutationObserver(see).observe(b, { subtree: true, childList: true, characterData: true }); return true; })()`);
  const seen = () => page.evaluate('globalThis.seenChoices');
  const choose = async (label, option) => {
    await press(`document.querySelector('button[aria-label="${label}"]')`, `${label} list`);
    await waitFor(page, `!!document.querySelector('[role=listbox]')`, 'the list');
    await press(`[...document.querySelectorAll('[role=option]')].find((o) => o.querySelector('.lab').textContent === ${JSON.stringify(option)})`, `"${option}"`);
  };
  const tile = async (name) => {
    await press(`[...document.querySelectorAll('aside .tile')].find((b) => b.textContent.trim() === '${name}')`, `${name} tile`);
    await waitFor(page, `document.querySelector('section.page h1')?.textContent === '${name}'`, `the ${name} page`);
    await sleep(150);
  };
  return { bad, check, press, key, gone, reload, watch, seen, choose, tile };
}

const APPLIES = 'Settings apply to';
const card = (label) => `document.querySelector('button[aria-label="${label}"]').textContent.trim()`;

async function runControls(page, waitFor, t) {
  const row = `[...document.querySelectorAll('.map tbody tr')][4]`; // the button named B
  const state = () => page.evaluate(`({ card: ${card(APPLIES)}, note: document.querySelector('.scopenote')?.textContent.replace(/\\s+/g, ' ').trim() ?? null, keys: [...${row}.querySelectorAll('td')[1].querySelectorAll('.chip:not(.waiting)')].map((c) => c.firstChild.textContent), waiting: !!document.querySelector('.chip.waiting') })`);
  await waitFor(page, `!!${row}`, 'the button mapping');
  await t.watch(APPLIES);
  const general = (await state()).keys;
  t.check(general.length > 0, 'the B button has no key to begin with');
  await t.press(`${row}.querySelector('.chip button')`, 'key of B');
  const own = await state();
  t.check(own.card === GAME.title && /has its own/.test(own.note ?? '') && !own.keys.length, `the game's own bindings: ${JSON.stringify(own)}`);

  await t.reload('g.fail = true');
  t.check(same(await state(), own), `a failed refresh changed the page to ${JSON.stringify(await state())} (T-GONE-8)`);
  await t.reload('g.fail = false');
  t.check(same(await state(), own), 'a refresh changed the page (T-GONE-8)');

  // it goes while a key is awaited: the wait ends, and a key pressed then is not saved
  await t.press(`${row}.querySelector('.add')`, 'Set button of B');
  t.check((await state()).waiting, 'no key is awaited');
  const n = await t.gone('g.writes.length');
  await t.reload(`g.drop('${GAME.path}')`);
  const after = await state();
  const wanted = { card: 'All games', note: null, keys: general, waiting: false };
  t.check(same(after, wanted), `after the game went: ${JSON.stringify(after)}, wanted ${JSON.stringify(wanted)} (T-GONE-2, 5, 6)`);
  await t.key('KeyM', 'm');
  t.check((await t.gone('g.writes.length')) === n, 'the key pressed after the game went was saved (T-GONE-6)');

  // it comes back (T-GONE-9), and goes again while its bindings are still being read: the late answer is not shown
  await t.reload(`g.restore('${GAME.path}')`);
  t.check(same(await state(), own), `listed again: ${JSON.stringify(await state())} (T-GONE-9)`);
  await t.tile('Macros');
  await t.gone('(g.slow = 700, true)');
  await t.tile('Controls');
  await t.reload(`g.drop('${GAME.path}')`);
  await sleep(900);
  t.check(same(await state(), wanted), `after the late answer: ${JSON.stringify(await state())} (T-GONE-5)`);

  // it goes while a change of it is being saved, and while a player is being put back; until the general bindings have come,
  // a press is about bindings that are not those of All games, so it is not saved either
  for (const [what, find] of [['a saved change', `${row}.querySelector('.add, .chip button')`], ['a player put back', `[...document.querySelectorAll('.map .btn')].find((b) => b.textContent.startsWith('Reset player'))`]]) {
    await t.gone('(g.slow = 0, true)');
    await t.reload(`g.restore('${GAME.path}')`);
    await t.gone('(g.slow = 700, true)');
    await t.press(find, what);
    if (what === 'a saved change') await t.key('KeyM', 'm');
    const m = await t.gone('g.writes.length');
    await t.reload(`g.drop('${GAME.path}')`);
    await t.press(`document.querySelector('.map .chip button')`, 'key of a button');
    await sleep(1700);
    t.check(same(await state(), wanted), `after ${what} was answered late: ${JSON.stringify(await state())} (T-GONE-5)`);
    t.check((await t.gone('g.writes.length')) === m, `after ${what}, saved once the game had gone: ${JSON.stringify(await t.gone(`g.writes.slice(${m}).map((w) => w.cmd)`))} (T-GONE-4)`);
  }
  await t.gone('(g.slow = 0, true)');

  // a change now is for All games, on top of the general bindings
  await t.press(`${row}.querySelector('.chip button')`, 'key of B');
  const last = await t.gone('g.writes.at(-1)');
  t.check(last.cmd === 'set_controls' && !('path' in last), `a button changed after the game went was saved with ${last.cmd} (T-GONE-4)`);

  t.bad.push(...goneProblems(await t.seen(), ['All games', GAME.title]));
  return 'the choice reads All games with the general bindings, the awaited key and a late answer are dropped, a change is saved for All games';
}

async function runSettings(page, waitFor, t) {
  const crt = `[...document.querySelectorAll('.tabpanel [role=switch]')].find((b) => b.getAttribute('aria-label').startsWith('CRT scanlines'))`;
  const state = () => page.evaluate(`({ card: ${card(APPLIES)}, crt: ${crt}?.getAttribute('aria-checked') ?? null, own: document.querySelectorAll('.tabpanel .badge').length, all: document.querySelector('.tabpanel').textContent.includes('Smooth motion'), reset: document.querySelector('.tabpanel').textContent.includes('Reset Display to defaults') })`);
  await t.tile('Settings');
  await waitFor(page, `!!${crt}`, 'the rows of the game');
  await t.watch(APPLIES);
  await t.press(crt, 'CRT switch');
  const own = await state();
  t.check(same(own, { card: GAME.title, crt: 'true', own: 1, all: false, reset: false }), `the game's own settings: ${JSON.stringify(own)}`);
  await t.reload('g.fail = true');
  t.check(same(await state(), own), 'a failed refresh changed the page (T-GONE-8)');
  await t.reload(`(g.fail = false, g.drop('${GAME.path}'))`);
  const wanted = { card: 'All games', crt: 'false', own: 0, all: true, reset: true };
  t.check(same(await state(), wanted), `after the game went: ${JSON.stringify(await state())}, wanted ${JSON.stringify(wanted)} (T-GONE-1)`);
  await t.press(crt, 'CRT switch');
  const last = await t.gone('g.writes.at(-1)');
  t.check(last.cmd === 'set_game_settings', `a row changed after the game went was saved with ${last.cmd} (T-GONE-4)`);
  await t.press(crt, 'CRT switch');
  await t.reload(`g.restore('${GAME.path}')`);
  t.check(same(await state(), own), `listed again: ${JSON.stringify(await state())} (T-GONE-9)`);
  await t.reload(`g.drop('${GAME.path}')`);
  await t.choose(APPLIES, 'All games');
  await t.reload(`g.restore('${GAME.path}')`);
  t.check(same(await state(), wanted), `All games was chosen while the game was away: ${JSON.stringify(await state())} (T-GONE-10)`);
  t.bad.push(...goneProblems(await t.seen(), ['All games', GAME.title]));
  return 'the choice reads All games with its rows and Reset link, a change is saved for All games, the game is back with its own when it is listed again';
}

async function runMacros(page, waitFor, t) {
  const FOR = 'Macros for';
  const state = () => page.evaluate(`({ card: ${card(FOR)}, profile: !!document.querySelector('.profiles'), macros: [...document.querySelectorAll('article.card input.name')].map((i) => i.value), waiting: !!document.querySelector('.chip.waiting'), recording: !!document.querySelector('.recnote') })`);
  const kind = (name) => `[...document.querySelectorAll('.newk')].find((b) => b.textContent.includes('${name}'))`;
  await t.tile('Macros');
  await t.choose(FOR, GAME.title);
  await t.watch(FOR);
  await t.press(kind('Sequence'), 'Sequence button');
  await t.key('KeyQ', 'q');
  await waitFor(page, `mockGone.writes.at(-1)?.config.games['${GAME.key}']?.[0]?.key`, 'the macro of the game to be saved');
  const kept = await t.gone(`g.writes.at(-1).config.games['${GAME.key}']`);

  // it goes while a sequence is recorded: the recording ends, and the steps it had stay
  await t.press(`[...document.querySelectorAll('.steps button')].find((b) => b.textContent.includes('Record'))`, 'Record button');
  await t.key('ArrowRight', 'ArrowRight');
  t.check((await state()).recording, 'nothing is recorded');
  const n = await t.gone('g.writes.length');
  await t.reload(`g.drop('${GAME.path}')`);
  const wanted = { card: 'Every game', profile: false, macros: [], waiting: false, recording: false };
  t.check(same(await state(), wanted), `after the game went: ${JSON.stringify(await state())}, wanted ${JSON.stringify(wanted)} (T-GONE-6, 12)`);
  await t.key('ArrowLeft', 'ArrowLeft');
  await sleep(300);
  t.check((await t.gone('g.writes.length')) === n, 'the recording was saved after the game went (T-GONE-6)');
  await t.press(kind('Turbo'), 'Turbo button');
  await waitFor(page, `mockGone.writes.length > ${n}`, 'the new macro to be saved');
  const cfg = await t.gone('g.writes.at(-1).config');
  t.check(cfg.global.length === 1 && cfg.global[0].kind === 'turbo', `the macro is not for every game: ${JSON.stringify(cfg.global)} (T-GONE-12)`);
  t.check(same(cfg.games[GAME.key], kept), `the macros of the game changed from ${JSON.stringify(kept)} to ${JSON.stringify(cfg.games[GAME.key])} (T-GONE-14)`);
  await t.key('KeyE', 'e');

  // the same while a trigger key is awaited
  await t.reload(`g.restore('${GAME.path}')`);
  t.check((await state()).card === GAME.title, `listed again the list is on "${(await state()).card}" (T-GONE-9)`);
  await t.press(kind('Combo'), 'Combo button');
  await sleep(350);
  t.check((await state()).waiting, 'no key is awaited');
  const n2 = await t.gone('g.writes.length');
  await t.reload(`g.drop('${GAME.path}')`);
  await t.key('KeyR', 'r');
  await sleep(300);
  t.check(!(await state()).waiting && (await t.gone('g.writes.length')) === n2, 'the awaited key was still taken after the game went (T-GONE-6)');

  // the last game of a chosen system
  await t.reload(`g.restore('${GAME.path}')`);
  await t.choose(FOR, 'All Super Nintendo games');
  await t.reload(`g.drop('${GAME.path}')`);
  t.check((await state()).card === 'Every game', `without games of its system the list is on "${(await state()).card}" (T-GONE-12)`);
  t.bad.push(...goneProblems(await t.seen(), ['Every game', GAME.title, 'All Super Nintendo games']));
  return 'the choice reads Every game, a running recording and an awaited key end with nothing saved, and the macros of the game keep their steps';
}

export async function runGone(page, sc, waitFor) {
  const t = tools(page, waitFor);
  await waitFor(page, `[...document.querySelectorAll('.card .title')].some((e) => e.textContent === '${GAME.title}')`, `the card of ${GAME.title}`);
  if (sc.tab !== 'gone-macros') {
    await t.press(`[...document.querySelectorAll('.card')].find((c) => c.querySelector('.title').textContent === '${GAME.title}')`, 'card');
    await waitFor(page, `!!document.querySelector('aside.detail')`, 'the details panel');
    await t.press(`[...document.querySelectorAll('aside.detail button')].find((b) => b.textContent.startsWith('Key bindings for this game'))`, 'Key bindings button');
    await waitFor(page, `document.querySelector('section.page h1')?.textContent === 'Controls'`, 'the Controls page');
  }
  const note = await { 'gone-settings': runSettings, 'gone-controls': runControls, 'gone-macros': runMacros }[sc.tab](page, waitFor, t);
  if (t.bad.length) throw new Error(t.bad.join('; '));
  return ` (${note})`;
}
