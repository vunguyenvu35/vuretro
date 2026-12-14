// home:system (UI-40, VS1-VS18): Home's System button and menu in the real page (mock library of #home: Neo Geo 3, PlayStation 2, Super Nintendo 3,
// Game Boy Advance 2, PC (Windows) 2; Nintendo 64 is switched off). Real mouse, key and (fake) pad events over the DevTools protocol; the numeric
// judging is homeSystemBarProblems and homeSystemMenuProblems in ui-shots.lib.mjs. UI_SHOTS_SYSTEM_SHOTS=<folder> also writes a picture of each state.
import { homeSystemBarProblems, homeSystemMenuProblems, homeBarProblems } from './ui-shots.lib.mjs';
import { openHome, key, NOW, setWindow, FAKE_PAD, hold } from './ui-shots.home.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const WINDOWS = [{ w: 1920, h: 1080 }, { w: 1280, h: 800 }, { w: 1000, h: 640 }];
const ROWS = [['All', '12'], ['Neo Geo', '3'], ['PlayStation', '2'], ['Super Nintendo', '3'], ['Game Boy Advance', '2'], ['PC (Windows)', '2']];

const R = `const r = (e) => { const b = e.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom, width: b.width, height: b.height }; };`;
const SYS_BAR = `(() => { ${R}
  const s = document.querySelector('[data-system]'); const val = s.querySelector('.val'); const g = document.createRange(); g.selectNodeContents(val);
  const bar = document.querySelector('[data-bar]'); const f = document.querySelector('[data-bar] .field'); const clock = document.querySelector('[data-bar] .clock');
  return { u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')), bar: r(bar), back: r(document.querySelector('[data-bar] .back')),
    tabs: [...document.querySelectorAll('[role=tab]')].map(r), field: f ? r(f) : null, search: { box: r(document.querySelector('[data-search]')) }, settings: { box: r(document.querySelector('[data-settings]')) }, clock: { box: r(clock) },
    system: { box: r(s), text: s.textContent.replace(/\\s+/g, ' ').trim(), aria: s.getAttribute('aria-label'), textWidth: g.getBoundingClientRect().width, valScroll: val.scrollWidth, valClient: val.clientWidth, title: s.getAttribute('title'), radius: parseFloat(getComputedStyle(s).borderTopLeftRadius),
      expanded: s.getAttribute('aria-expanded'), haspopup: s.getAttribute('aria-haspopup'), chosen: s.classList.contains('chosen'), outline: getComputedStyle(s, '::before').boxShadow, bg: getComputedStyle(s).backgroundColor } }; })()`;
const SYS_MENU = `(() => { ${R}
  const m = document.querySelector('[role=menu][aria-label=System]'); if (!m) return null; const cs = getComputedStyle(m);
  const rows = [...m.querySelectorAll('[role=menuitemradio]')]; const act = document.activeElement;
  return { u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')), sx: innerWidth * 0.05, sy: innerHeight * 0.05, role: m.getAttribute('role'),
    bar: { bottom: document.querySelector('[data-bar]').getBoundingClientRect().bottom }, button: { right: document.querySelector('[data-system]').getBoundingClientRect().right },
    menu: { box: r(m), radius: parseFloat(cs.borderTopLeftRadius), padding: parseFloat(cs.paddingLeft), animation: cs.animationDuration },
    rows: rows.map((e) => ({ name: e.querySelector('.nm').textContent, count: e.querySelector('.cnt').textContent, checked: e.getAttribute('aria-checked') === 'true', box: r(e), cntRight: e.querySelector('.cnt').getBoundingClientRect().right, tickLeft: e.querySelector('.tick').getBoundingClientRect().left, tick: !!e.querySelector('.tick svg') })),
    seps: [...m.querySelectorAll('[role=separator]')].map((e) => { const c = getComputedStyle(e); return { height: e.getBoundingClientRect().height, marginTop: parseFloat(c.marginTop), marginBottom: parseFloat(c.marginBottom) }; }),
    veil: r(document.querySelector('.veil')), focusName: rows.includes(act) ? act.querySelector('.nm').textContent : (act?.getAttribute('aria-label') ?? act?.tagName), focusIsRow: rows.includes(act) }; })()`;
const STATE = `(() => { const s = document.querySelector('[data-system]'); const tiles = [...document.querySelectorAll('[data-zone="shelf"]')]; const first = tiles.find((t) => t.dataset.tile === '0');
  return { button: s ? s.textContent.replace(/\\s+/g, ' ').trim() : null, aria: s?.getAttribute('aria-label') ?? null, expanded: s?.getAttribute('aria-expanded') ?? null, tiles: tiles.length, firstChip: first?.querySelector('.chip')?.textContent.trim() ?? null,
    title: document.querySelector('[data-caption] h2')?.textContent ?? null, msg: document.querySelector('.msg h2')?.textContent ?? null, msgLine: document.querySelector('.msg p')?.textContent ?? null,
    tabs: [...document.querySelectorAll('[role=tab]')].map((t) => t.textContent.trim() + (t.getAttribute('aria-selected') === 'true' ? '*' : '')).join(), menu: !!document.querySelector('[role=menu][aria-label=System]'),
    hints: document.querySelector('.hints')?.textContent.replace(/\\s+/g, ' ').trim() ?? null, inert: document.querySelector('section.home').inert, view: document.querySelector('section.home') ? 'home' : 'other',
    field: document.querySelector('[data-bar] .field input')?.value ?? null, keys: Object.keys(localStorage).sort().join() }; })()`;

export async function runHomeSystem(page, size, waitFor, base) {
  const bad = [];
  const note = {};
  const ev = (x) => page.evaluate(x).catch((e) => { throw new Error(`${e.message} in ${String(x).slice(0, 90)}; problems so far: ${bad.join('; ')}`); });
  const shots = process.env.UI_SHOTS_SYSTEM_SHOTS;
  const shot = async (name) => {
    if (!shots) return;
    const { writeFileSync, mkdirSync } = await import('node:fs');
    mkdirSync(shots, { recursive: true });
    writeFileSync(`${shots}/${name}-${size.w}x${size.h}.png`, Buffer.from((await page.send('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
  };
  const state = () => ev(STATE);
  const now = () => ev(NOW);
  const expect = (what, got, want) => { if (got !== want) bad.push(`${what}: ${JSON.stringify(got)}, wanted ${JSON.stringify(want)}`); };
  const clickAt = async (box) => {
    const x = (box.left + box.right) / 2, y = (box.top + box.bottom) / 2;
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
    await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
    await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', buttons: 0, clickCount: 1 });
    await sleep(250);
  };
  const barBox = async () => (await ev(SYS_BAR)).system.box;
  const openByClick = async () => { await clickAt(await barBox()); await waitFor(page, `!!document.querySelector('[role=menu][aria-label=System]')`, 'the System menu to open', 3000); await sleep(250); };
  const chooseByKeys = async (row) => {
    // the button has the focus: Enter opens, End/Home/Down reach the row, Enter chooses
    await key(page, 'Enter'); await sleep(150);
    await key(page, 'Home');
    for (let i = 0; i < row; i++) await key(page, 'ArrowDown');
    await key(page, 'Enter'); await sleep(250);
  };
  const focusButton = async () => { await ev(`document.querySelector('[data-system]').focus()`); await sleep(80); };

  // 1. the bar and the menu at the three windows (VS1-VS9)
  await openHome(page, base, waitFor);
  for (const win of WINDOWS) {
    await setWindow(page, win.w, win.h);
    const at = `${win.w}x${win.h}`;
    const bar = await ev(SYS_BAR);
    bad.push(...homeSystemBarProblems({ win: { width: win.w, height: win.h }, ...bar, system: { ...bar.system, label: 'System: All' } }).map((p) => `${at} closed: ${p}`));
    if (bar.system.haspopup !== 'menu' || bar.system.expanded !== 'false') bad.push(`${at}: aria-haspopup ${bar.system.haspopup}, aria-expanded ${bar.system.expanded}; wanted menu and false (VS3, REQ-UI40-25)`);
    if (!/rgba\(232, 234, 240, 0\.46\)/.test(bar.system.outline)) bad.push(`${at}: the rest outline is "${bar.system.outline}", wanted rgba(232, 234, 240, 0.46) (VS4)`);
    if (bar.system.bg !== 'rgba(0, 0, 0, 0)') bad.push(`${at}: the rest fill is ${bar.system.bg}, wanted none (VS4)`);
    await openByClick();
    const menu = await ev(SYS_MENU);
    const opened = await ev(SYS_BAR);
    if (!menu) { bad.push(`${at}: a click on the button did not open the menu`); continue; }
    bad.push(...homeSystemMenuProblems({ win: { width: win.w, height: win.h }, ...menu, value: 'All', expected: ROWS.map(([name, count]) => ({ name, count })) }).map((p) => `${at} open: ${p}`));
    if (opened.system.expanded !== 'true') bad.push(`${at}: aria-expanded is ${opened.system.expanded} while open, wanted true`);
    if (menu.menu.animation !== '0.16s') bad.push(`${at}: the menu animation lasts ${menu.menu.animation}, wanted 0.16s (VS17)`);
    if (!menu.rows.find((r) => r.checked).tick) bad.push(`${at}: the checked row has no check mark (REQ-UI40-04)`);
    if (win.w === size.w) await shot('open');
    await key(page, 'Escape');
    await sleep(200);
    const closed = await now();
    if ((await state()).menu || closed.name !== 'System: All') bad.push(`${at}: Escape left menu ${(await state()).menu}, focus "${closed.name}"; wanted closed and the button focused (VS10)`);
  }
  await setWindow(page, size.w, size.h);

  // 2. keyboard alone: reach the button from the shelf, move in the menu, Escape, choose (VS10, VS18)
  await openHome(page, base, waitFor);
  await shot('closed');
  await key(page, 'ArrowUp');
  for (let i = 0; i < 3; i++) await key(page, 'ArrowRight');
  expect('Right x3 from Games reaches the last tab', (await now()).tab, 'added');
  await key(page, 'ArrowRight');
  expect('Right after the last tab reaches the System button', (await now()).name, 'System: All');
  await shot('focus');
  await key(page, 'ArrowRight');
  expect('Right after System reaches Search', (await now()).name, 'Search');
  await key(page, 'ArrowLeft');
  await key(page, 'Enter'); await sleep(200);
  let m = await ev(SYS_MENU);
  if (!m) bad.push('Enter on the button did not open the menu');
  else {
    expect('the menu opens with the focus on All', m.focusName, 'All');
    const tile = (await now()).tile;
    for (const [k, want] of [['ArrowDown', 'Neo Geo'], ['ArrowDown', 'PlayStation'], ['End', 'PC (Windows)'], ['ArrowDown', 'PC (Windows)'], ['Home', 'All'], ['ArrowUp', 'All'], ['ArrowLeft', 'All'], ['ArrowRight', 'All']]) {
      await key(page, k);
      expect(`${k} in the menu`, (await ev(SYS_MENU)).focusName, want);
    }
    await key(page, 'ArrowRight');
    expect('the shelf behind does not move while the menu is open', (await now()).tile, tile);
    const s = await state();
    expect('the pad hint while the menu is open', s.hints, 'A Select B Back');
    await key(page, 'Escape'); await sleep(200);
    const e = await state();
    expect('Escape closes the menu and Home stays open', `${e.menu}/${e.view}`, 'false/home');
    expect('the focus returns to the button', (await now()).name, 'System: All');
    expect('Escape changed nothing', e.button, 'System: All');
  }
  // choose PC (Windows) with the keys: End, Enter
  await key(page, 'Enter'); await sleep(200);
  await key(page, 'End');
  await key(page, 'Enter'); await sleep(300);
  let s = await state();
  expect('the button after choosing PC (Windows)', s.button, 'PC (Windows)');
  expect('its accessible name', s.aria, 'System: PC (Windows)');
  expect('the tabs do not change', s.tabs, 'Games*,Recent,Favorites,Recently added');
  expect('the shelf holds the two PC games', s.tiles, 2);
  expect('Continue is the most recently played PC game', `${s.title}/${s.firstChip}`, 'Sample Tycoon/Continue');
  expect('the focus is on the button after a choice (VS10)', (await now()).name, 'System: PC (Windows)');
  let b = await ev(SYS_BAR);
  bad.push(...homeSystemBarProblems({ win: { width: size.w, height: size.h }, ...b, system: { ...b.system, label: 'System: PC (Windows)' } }).map((p) => `chosen: ${p}`));
  if (!b.system.chosen || b.system.bg === 'rgba(0, 0, 0, 0)') bad.push(`a chosen system has no fill (VS4): chosen ${b.system.chosen}, bg ${b.system.bg}`);
  await shot('filtered');
  // the tight case (VS5): four tabs and "PC (Windows)" at every window, and at 640x400 where the room is least. The value is cut (ellipsis, full name as the title) only
  // when it does not fit, and the button never touches the tabs or Search (the judge). The Designer's arithmetic expected a cut at 1000x640; the real page measures below.
  const tight = [];
  {
    // "System: All" at the narrowest window, for the numbers of the report (first the choice is All)
    await ev(`document.querySelector('[data-system]').focus()`);
    await chooseByKeys(0);
    await setWindow(page, 640, 400);
    const nb = await ev(`(() => { const s = document.querySelector('[data-system]'); const t = document.querySelector('.tabs'); return { btn: s.getBoundingClientRect().width, val: s.querySelector('.val').clientWidth + '/' + s.querySelector('.val').scrollWidth, strip: t.clientWidth + '/' + t.scrollWidth, u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')) }; })()`);
    tight.push(`640x400 All: button ${nb.btn.toFixed(1)} (value ${nb.val}), tab strip ${nb.strip}, u ${nb.u}`);
    await setWindow(page, size.w, size.h);
    await ev(`document.querySelector('[data-system]').focus()`);
    await chooseByKeys(5);
  }
  for (const win of [...WINDOWS, { w: 640, h: 400 }]) {
    await setWindow(page, win.w, win.h);
    const tb = await ev(SYS_BAR);
    bad.push(...homeSystemBarProblems({ win: { width: win.w, height: win.h }, ...tb, system: { ...tb.system, label: 'System: PC (Windows)' } }).map((p) => `${win.w}x${win.h} PC (Windows): ${p}`));
    const cut = tb.system.valScroll > tb.system.valClient + 1;
    const room = tb.system.box.left - (tb.tabs.at(-1)?.right ?? 0) - 8 * tb.u;
    tight.push(`${win.w}x${win.h} ${tb.system.box.width.toFixed(1)} px ${cut ? 'cut' : 'whole'} (${room.toFixed(1)} px to spare)`);
    if (tb.tabs.length !== 4) bad.push(`${win.w}x${win.h}: ${tb.tabs.length} tabs, wanted 4`);
    if (win.w === 640 && !cut) bad.push('640x400 PC (Windows): the value is not cut although the window is the narrowest (the cut path was not exercised)');
    if (win.w === 1000) await shot('worst');
    if (win.w === 640) await shot('narrowest');
  }
  note.tight = tight.join('; ');
  await setWindow(page, size.w, size.h);
  // the same menu now has the check on PC (Windows) and the focus on it
  await key(page, 'Enter'); await sleep(250);
  m = await ev(SYS_MENU);
  bad.push(...homeSystemMenuProblems({ win: { width: size.w, height: size.h }, ...m, value: 'PC (Windows)', expected: ROWS.map(([name, count]) => ({ name, count })) }).map((p) => `chosen, open: ${p}`));
  await shot('filtered-open');
  await key(page, 'Escape'); await sleep(200);

  // 3. tab + system, empty messages, search (VS11, VS13, REQ-UI40-17)
  await ev(`document.querySelector('[data-tab="favorites"]').click()`); await sleep(300);
  s = await state();
  expect('Favorites + PC: title', s.msg, 'No favorites in PC (Windows)');
  expect('Favorites + PC: line', s.msgLine, 'Open the “…” menu on a game and choose Add to favorites.');
  expect('the button stays on an empty result', s.button, 'PC (Windows)');
  expect('the focus is on the selected tab on an empty result', (await now()).tab, 'favorites');
  await shot('empty');
  await ev(`document.querySelector('[data-tab="recent"]').click()`); await sleep(300);
  s = await state();
  expect('Recent + PC holds the played PC game', `${s.tiles}/${s.title}`, '1/Sample Tycoon');
  await ev(`document.querySelector('[data-tab="added"]').click()`); await sleep(300);
  expect('Recently added + PC: title', (await state()).msg, 'Nothing new in PC (Windows) in the last 7 days');
  // search on an empty tab keeps the system and the button
  await key(page, '/'); await sleep(150);
  for (const c of 'zzz') await key(page, c);
  await sleep(200);
  s = await state();
  expect('search + system: title', s.msg, 'No games match');
  expect('search + system: line', s.msgLine, 'Nothing in Recently added for PC (Windows) has “zzz” in its name. Esc clears the search.');
  expect('the button stays while the search field is open', s.button, 'PC (Windows)');
  b = await ev(SYS_BAR);
  bad.push(...homeSystemBarProblems({ win: { width: size.w, height: size.h }, ...b, system: { ...b.system, label: 'System: PC (Windows)' } }).map((p) => `search open: ${p}`));
  await shot('search-none');
  // Esc: the menu first, then the text, then the field; the system stays all along (REQ-UI40-07)
  await focusButton();
  await key(page, 'Enter'); await sleep(150);
  await key(page, 'Escape'); await sleep(150);
  s = await state();
  expect('the first Escape closes the menu, the search stays', `${s.menu}/${s.field}`, 'false/zzz');
  await ev(`document.querySelector('[data-bar] .field input').focus()`);
  await key(page, 'Escape'); await sleep(150);
  expect('the second Escape clears the text', (await state()).field, '');
  await key(page, 'Escape'); await sleep(200);
  s = await state();
  expect('the third Escape closes the field, the system stays', `${s.field}/${s.button}`, 'null/PC (Windows)');
  // a typed search narrows within the system together (REQ-UI40-07)
  await ev(`document.querySelector('[data-tab="games"]').click()`); await sleep(300);
  await key(page, '/'); await sleep(150);
  for (const c of 'sam') await key(page, c);
  await sleep(250);
  expect('"sam" within PC (Windows)', (await state()).tiles, 1);
  await focusButton();
  await chooseByKeys(0);
  s = await state();
  expect('All again: the button', s.button, 'System: All');
  expect('All again: the typed text stays and narrows', `${s.field}/${s.tiles}`, 'sam/11');
  await key(page, 'Escape'); await sleep(100); // clears the text
  await key(page, 'Escape'); await sleep(200); // closes the field

  // 4. Continue per system; a system never played has none (VS12)
  await focusButton();
  await chooseByKeys(2);
  s = await state();
  expect('PlayStation: the button', s.button, 'PlayStation');
  expect('PlayStation (never played): two tiles, no Continue', `${s.tiles}/${s.firstChip}`, '2/null');
  await focusButton();
  await chooseByKeys(1);
  s = await state();
  expect('Neo Geo: Continue is Sample Shooter', `${s.tiles}/${s.title}/${s.firstChip}`, '3/Sample Shooter/Continue');

  // 5. memory for the session, nothing stored (VS15)
  const keysBefore = (await state()).keys;
  await ev(`document.querySelector('[data-bar] .back').click()`);
  await waitFor(page, `!document.querySelector('section.home') && !!document.querySelector('aside .homerow')`, 'the Library');
  await sleep(200);
  await ev(`document.querySelector('aside .homerow').click()`);
  await waitFor(page, `!!document.querySelector('section.home')`, 'Home to open again');
  await sleep(500);
  s = await state();
  expect('Home, Library, Home keeps the system', s.button, 'Neo Geo');
  expect('nothing is written to localStorage for the choice', s.keys, keysBefore);
  await shot('memory');

  // 6. the control is not drawn with one system, or with an empty library (VS14)
  for (const [extra, what] of [[',onesys', 'one system'], [',empty', 'an empty library']]) {
    await openHome(page, base, waitFor, extra);
    s = await state();
    if (s.button !== null) bad.push(`${what}: the System button is drawn (${s.button}), wanted none (REQ-UI40-19)`);
    if (extra === ',onesys') {
      for (const win of WINDOWS) {
        await setWindow(page, win.w, win.h);
        const bar = await ev(`(() => { ${R} const strip = document.querySelector('.tabs'); const bar = document.querySelector('[data-bar]'); const sep = getComputedStyle(document.querySelector('[data-bar] .sep')); const clock = document.querySelector('[data-bar] .clock');
          const text = (e) => { const g = document.createRange(); g.selectNodeContents(e); const b = g.getBoundingClientRect(); return { w: b.width, h: b.height }; };
          return { u: parseFloat(getComputedStyle(document.querySelector('section.home')).getPropertyValue('--u')), bar: { ...r(bar), scrollWidth: bar.scrollWidth, clientWidth: bar.clientWidth }, back: { box: r(document.querySelector('[data-bar] .back')) }, sep: { width: parseFloat(sep.width), height: parseFloat(sep.height), marginLeft: parseFloat(sep.marginLeft), marginRight: parseFloat(sep.marginRight) },
            tabs: [...document.querySelectorAll('[role=tab]')].map((t) => ({ box: r(t), textWidth: text(t).w, textHeight: text(t).h })), strip: { scrollWidth: strip.scrollWidth, clientWidth: strip.clientWidth }, search: { box: r(document.querySelector('[data-search]')) }, settings: { box: r(document.querySelector('[data-settings]')) },
            clock: { box: r(clock), textHeight: text(clock).h, text: clock.textContent }, underline: (() => { const tabs = [...document.querySelectorAll('[role=tab]')]; const at = tabs.findIndex((t) => t.getAttribute('aria-selected') === 'true'); return { tab: at, width: parseFloat(getComputedStyle(tabs[at], '::after').width) }; })() }; })()`);
        bad.push(...homeBarProblems({ win: { width: win.w, height: win.h }, ...bar }).map((p) => `one system ${win.w}x${win.h}: ${p}`));
      }
      await setWindow(page, size.w, size.h);
    }
  }

  // 7. pad alone (VS18): D-pad to the button, A opens, D-pad Down, A chooses; B closes with no change
  const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', { source: FAKE_PAD });
  try {
    await openHome(page, base, waitFor);
    await hold(page, 'up', 60);
    for (let i = 0; i < 4; i++) await hold(page, 'right', 60);
    expect('pad: Right x4 from Games reaches the button', (await now()).name, 'System: All');
    await hold(page, 'a', 60); await sleep(250);
    expect('pad: A opens the menu on All', (await ev(SYS_MENU))?.focusName, 'All');
    expect('pad hints with the menu open', (await state()).hints, 'A Select B Back');
    await hold(page, 'down', 60);
    expect('pad: Down in the menu', (await ev(SYS_MENU)).focusName, 'Neo Geo');
    await hold(page, 'right', 60);
    expect('pad: Right does nothing in the menu', (await ev(SYS_MENU)).focusName, 'Neo Geo');
    await hold(page, 'b', 60); await sleep(250);
    s = await state();
    expect('pad: B closes the menu with no change, Home stays', `${s.menu}/${s.view}/${s.button}`, 'false/home/System: All');
    await hold(page, 'a', 60); await sleep(250);
    await hold(page, 'down', 60);
    await hold(page, 'a', 60); await sleep(300);
    s = await state();
    expect('pad: A on a row chooses it and closes', `${s.menu}/${s.button}/${s.tiles}`, 'false/Neo Geo/3');
    expect('pad: the focus is back on the button', (await now()).name, 'System: Neo Geo');
    await hold(page, 'a', 60); await sleep(250);
    await hold(page, 'up', 60);
    await hold(page, 'a', 60); await sleep(300);
    expect('pad: A on All returns to All', (await state()).button, 'System: All');
  } finally {
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: boot.identifier });
  }

  // the last picture: the menu open on a chosen system, for the file this scenario writes
  await openHome(page, base, waitFor);
  await ev(`document.querySelector('[data-system]').focus()`);
  await chooseByKeys(1);
  await key(page, 'Enter'); await sleep(300);
  if (bad.length) throw new Error(bad.join('; '));
  return ` (the bar and the open menu at 1920x1080, 1280x800 and 1000x640; keyboard: Right from the last tab, Up/Down/Home/End, Escape, Enter; choose PC (Windows), Neo Geo, PlayStation and All; Continue per system; empty messages; search with a system; memory over Library and back with no storage; hidden with one system and with none; pad: D-pad, A, B; the tight case: ${note.tight})`;
}
