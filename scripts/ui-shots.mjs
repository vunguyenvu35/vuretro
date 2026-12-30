#!/usr/bin/env node
// Screenshots of the real UI (the built `ui/dist`, with the mock backend) and of mockup HTML files,
// made with a headless Chrome that this script starts and ends itself (by its own pid).
//
//   npm run build
//   node scripts/ui-shots.mjs --item SET-13                       # every real-page scenario
//   node scripts/ui-shots.mjs --item SET-13 settings:data         # one scenario
//   node scripts/ui-shots.mjs --item SET-13 mockup:docs/03-design/SET-13/mockup.html
//
// It builds nothing, installs nothing, never touches the user's own browser profile or windows
// (a throwaway --user-data-dir under the OS temp folder is made and removed), and never calls the
// Tauri app or the user's data folder: outside Tauri the UI talks to mock.js.
import http from 'node:http';
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs, pickBrowser, expandScenarios, outputPath, listScenarios, bootUrl, contentType, foldProblems, railAlignProblems, scrollbarProblems, pageErrorProblems } from './ui-shots.lib.mjs';
import { runTipChecks, railRestProblems, expandedCountCheck } from './ui-shots.tip.mjs';
import { runHoverColumnChecks } from './ui-shots.hover.mjs';
import { runLibraryMenu, runHomeMenuBottom } from './ui-shots.menu.mjs';
import { runHomeCold, runHomeUpdateToast } from './ui-shots.cold.mjs';
import { runHomeShell, runHomeOpen, runHomeKeys, runHomeSettings, runHomeStates, runHomePad, runHomeReduced, runHomeMany, runHomeDrag, runHomeContrast } from './ui-shots.home.mjs';
import { runHomeSystem } from './ui-shots.system.mjs';
import { runQuickExit } from './ui-shots.quickexit.mjs';
import { runSteamPlay, runSteamOpen } from './ui-shots.steamplay.mjs';
import { runSteamDetails, runHomeSteam } from './ui-shots.steamgames.mjs';
import { runSteamOpening } from './ui-shots.steamopen.mjs';
import { runPlayLock } from './ui-shots.playlock.mjs';
import { isDataScenario, runDataNotice } from './ui-shots.datanotices.mjs';
import { isBackupScenario, runBackup } from './ui-shots.backup.mjs';
import { isArchiveScenario, runArchiveAsk } from './ui-shots.archive.mjs';
import { isUnfinishedScenario, runUnfinished } from './ui-shots.unfinished.mjs';
import { runGone } from './ui-shots.gone.mjs';
import { runWindowsMacros } from './ui-shots.windows.mjs';
import { runSteam } from './ui-shots.steam.mjs';
import { runHomeEmpty, runPage } from './ui-shots.screens.mjs';
import { steamHash } from './ui-shots.lib.mjs';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const DIST = join(ROOT, 'ui', 'dist');
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const HELP = `Usage: node scripts/ui-shots.mjs [--item ID] [--out DIR] [--size WxH] [scenario ...]
Scenarios: ${listScenarios().join(', ')}, mockup:<file>[#tab], all (default)
Run \`npm run build\` first. Browser: $CHROME, else Google Chrome, else Brave.`;

function fail(msg) {
  console.error(`ui-shots: ${msg}`);
  process.exit(1);
}

/** A tiny static server: the built UI at /, files of this repository at /__repo/ (for mockups). */
function serve() {
  const send = (res, file) => {
    try {
      if (!statSync(file).isFile()) throw new Error('not a file');
      res.writeHead(200, { 'content-type': contentType(file), 'cache-control': 'no-store' });
      res.end(readFileSync(file));
    } catch {
      res.writeHead(404).end('not found');
    }
  };
  const inside = (base, rel) => {
    const p = resolve(base, rel);
    return p === base || p.startsWith(base + sep) ? p : null;
  };
  const server = http.createServer((req, res) => {
    const path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    if (path.startsWith('/__repo/')) {
      const p = inside(ROOT, path.slice('/__repo/'.length));
      return p ? send(res, p) : res.writeHead(403).end('forbidden');
    }
    const p = inside(DIST, path === '/' ? 'index.html' : path.slice(1));
    return p ? send(res, p) : res.writeHead(403).end('forbidden');
  });
  return new Promise((ok) => server.listen(0, '127.0.0.1', () => ok(server)));
}

/** Minimal DevTools Protocol client over Node's built-in WebSocket. */
async function connect(url) {
  const ws = new WebSocket(url);
  await new Promise((ok, no) => {
    ws.onopen = ok;
    ws.onerror = () => no(new Error('cannot open the DevTools socket'));
  });
  let id = 0;
  const waiting = new Map();
  const listeners = new Map();
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    if (d.method && d.id === undefined) return (listeners.get(d.method) ?? []).forEach((fn) => fn(d.params));
    const w = waiting.get(d.id);
    if (!w) return;
    waiting.delete(d.id);
    d.error ? w.no(new Error(`${d.error.message} (${w.method})`)) : w.ok(d.result);
  };
  const send = (method, params = {}) =>
    new Promise((ok, no) => {
      const n = ++id;
      const timer = setTimeout(() => {
        waiting.delete(n);
        no(new Error(`the browser did not answer ${method} in 30 s`));
      }, 30000);
      waiting.set(n, { ok: (v) => (clearTimeout(timer), ok(v)), no: (e) => (clearTimeout(timer), no(e)), method });
      ws.send(JSON.stringify({ id: n, method, params }));
    });
  const evaluate = async (expression) => {
    const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error(`page script failed: ${r.exceptionDetails.text} ${r.exceptionDetails.exception?.description ?? ''}`);
    return r.result.value;
  };
  const on = (method, fn) => listeners.set(method, [...(listeners.get(method) ?? []), fn]);
  return { send, evaluate, on, close: () => ws.close() };
}

/** Wait until `expression` is truthy in the page. */
async function waitFor(page, expression, what, ms = 8000) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (await page.evaluate(expression).catch(() => false)) return;
    await sleep(80);
  }
  throw new Error(`timed out waiting for ${what}`);
}

const click = (sel) => `(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return false; e.click(); return true; })()`;

async function openSettings(page, tab) {
  await waitFor(page, `!!document.querySelector('.tile[title^="Settings"]')`, 'the Settings tile in the sidebar');
  await page.evaluate(click('.tile[title^="Settings"]'));
  await waitFor(page, `!!document.querySelector('#spanel-${tab}') && document.querySelector('#stab-${tab}')?.getAttribute('aria-selected') === 'true'`, `the ${tab} tab panel`);
}

/** What the Tester needs next to the picture: does the open tab scroll at this window size? */
const measure = (page) =>
  page.evaluate(`(() => { const s = document.querySelector('.scroller'); return s ? { scrollHeight: s.scrollHeight, clientHeight: s.clientHeight } : null; })()`);

async function runScenario(page, sc, base, size) {
  if (sc.height) size = { ...size, h: sc.height };
  await page.send('Emulation.setDeviceMetricsOverride', { width: size.w, height: size.h, deviceScaleFactor: 1, mobile: false });
  let note = '';
  if (sc.kind === 'mockup') {
    await page.send('Page.navigate', { url: `${base}/__repo/${sc.file}#${sc.tab}` });
    await waitFor(page, `document.readyState === 'complete'`, 'the mockup to load');
  } else if (sc.kind === 'sidebar') {
    // Fresh state, the sidebar folded or not; the pointer is parked away, or put on the fold button.
    const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', {
      source: `try { localStorage.clear(); localStorage.setItem('vuretro.sidebarFolded', ${sc.folded ? "'1'" : "'0'"}); ${sc.width ? `localStorage.setItem('vuretro.sidebar', '${sc.width}');` : ''} } catch (e) {}`,
    });
    // from a blank page every time: a navigation that differs only in the #hash keeps the old document (its state, folded rail, mock data)
    await page.send('Page.navigate', { url: 'about:blank' });
    await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
    await page.send('Page.navigate', { url: bootUrl(base, sc) });
    await waitFor(page, `!!document.querySelector('aside .fold')`, 'the fold button');
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: boot.identifier });
    if (sc.bar) await page.evaluate(`(() => { const st = document.createElement('style'); st.textContent = '::-webkit-scrollbar { width: ${sc.bar}px !important; background: #444 !important }'; document.head.append(st); return true; })()`);
    await sleep(400);
    const at = await page.evaluate(`(() => { const r = document.querySelector('aside .fold').getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
    await page.send('Input.dispatchMouseEvent', sc.hover ? { type: 'mouseMoved', x: at.x, y: at.y } : { type: 'mouseMoved', x: size.w - 40, y: size.h - 40 });
    note = sc.hover ? ' (pointer on the fold button)' : ' (pointer away from the sidebar)';
    if (sc.checkFold) {
      // A real check, not only a picture: the button is visible at rest and does not cover the name or the tagline.
      const m = await page.evaluate(`(() => { const side = document.querySelector('aside'); const sb = side.getBoundingClientRect(); const r = (s, text) => { const el = document.querySelector(s); const rg = document.createRange(); const b = !el ? { left: 0, top: 0, right: 0, bottom: 0 } : text ? (rg.selectNodeContents(el), rg.getBoundingClientRect()) : el.getBoundingClientRect(); return { left: b.left, top: b.top, right: b.right, bottom: b.bottom }; };
        const cs = getComputedStyle(document.querySelector('aside .fold'));
        return { fold: r('aside .fold'), name: r('aside .brand .name', true), tag: r('aside .brand .tag', true), opacity: cs.opacity, display: cs.display, inner: sb.left + side.clientLeft + side.clientWidth }; })()`);
      const bad = foldProblems(m);
      if (sc.folded) {
        // the rail column: the logo, a list icon, a bottom tile icon and the fold button (box and glyph) share one centre line
        const ra = await page.evaluate(`(() => { const b = (s) => { const r = document.querySelector(s).getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom }; };
          return { fold: b('aside .fold'), glyph: b('aside .fold svg'), icons: [{ what: 'logo', box: b('aside .brand .mark') }, { what: 'list icon', box: b('aside nav button:not(.label) svg') }, { what: 'system icon', box: b('aside nav .sysico svg') }, { what: 'tile icon', box: b('aside .tiles .tile svg') }], active: b('aside nav button.active') }; })()`);
        bad.push(...railAlignProblems(ra));
        bad.push(...(await railRestProblems(page)));
      } else bad.push(...(await expandedCountCheck(page)));
      if (sc.height) {
        // the list overflows here: its scrollbar must be an overlay (no width, hidden at rest, shown only while scrolling)
        const snap = () => page.evaluate(`(() => { const n = document.querySelector('aside nav'); const t = document.querySelector('aside .navthumb');
          const sel = ['aside nav button:not(.label) svg', 'aside nav button:not(.label) small', 'aside nav button.active'];
          const boxes = sel.map((q) => { const e = document.querySelector(q); if (!e) return null; const r = e.getBoundingClientRect(); return { what: q.replace('aside nav ', ''), left: r.left, right: r.right }; }).filter(Boolean);
          return { thumb: t ? getComputedStyle(t).opacity : 'missing', barWidth: n.offsetWidth - n.clientWidth - n.clientLeft * 2, boxes, over: n.scrollHeight > n.clientHeight }; })()`);
        const rest = await snap();
        if (!rest.over) throw new Error('the list does not overflow at this window height, so the scrollbar was not tested');
        await page.evaluate(`(() => { document.querySelector('aside nav').scrollTop = 40; return true; })()`);
        await sleep(450);
        const scrolling = await snap();
        await sleep(1900);
        const idle = await snap();
        bad.push(...scrollbarProblems({ rest, scrolling, idle }));
      }
      if (sc.hoverColumn) {
        const t = await runHoverColumnChecks(page, sc, size);
        bad.push(...t.problems);
        if (t.notes.length) note += ` (${[...new Set(t.notes)].join('; ')})`;
      }
      if (sc.tip) {
        const t = await runTipChecks(page, sc, size);
        bad.push(...t.problems);
        if (t.notes.length) note += ` (${[...new Set(t.notes)].join('; ')})`;
      }
      if (bad.length && process.env.UI_SHOTS_KEEP_FAILED) note += ` (${bad.length} problems, picture kept: UI_SHOTS_KEEP_FAILED)`;
      else if (bad.length) throw new Error(bad.join('; '));
      note += ' (button visible, clear of the name and the tagline, 3 to 8 px from the border)';
    }
  } else {
    // Fresh state each time: only the remembered tab is set, then the app starts.
    const viaGameplay = sc.variant === 'system-scope';
    const boot = await page.send('Page.addScriptToEvaluateOnNewDocument', {
      source: `try { localStorage.clear(); localStorage.setItem('vuretro.settingsTab', ${JSON.stringify(viaGameplay ? 'gameplay' : sc.tab)}); ${sc.kind === 'home' && sc.variant === 'rail' ? "localStorage.setItem('vuretro.sidebarFolded', '1');" : ''} } catch (e) {}`,
    });
    // from a blank page: a navigation that differs only in the #hash (the previous scenario left `/#update`) keeps the old document
    await page.send('Page.navigate', { url: 'about:blank' });
    await waitFor(page, `location.href === 'about:blank'`, 'a blank page');
    await page.send('Page.navigate', { url: bootUrl(base, sc) });
    if (sc.kind === 'page') note = await runPage(page, sc, size, waitFor);
    else if (isArchiveScenario(sc)) note = await runArchiveAsk(page, size, waitFor, bootUrl(base, sc));
    else if (isUnfinishedScenario(sc)) note = await runUnfinished(page, sc, waitFor, openSettings);
    else if (isBackupScenario(sc)) note = await runBackup(page, sc, waitFor, openSettings);
    else if (isDataScenario(sc)) note = await runDataNotice(page, sc, size, waitFor);
    else if (sc.kind === 'home' && sc.tab === 'empty') note = await runHomeEmpty(page, size, waitFor);
    else if (sc.tab === 'play-lock') note = await runPlayLock(page, sc, size, waitFor);
    else if (sc.tab === 'steam-opening') note = await runSteamOpening(page, sc, size, waitFor, base);
    else if (steamHash(sc)) note = await runSteam(page, sc, waitFor, openSettings);
    else if (sc.tab === 'quick-exit') note = await runQuickExit(page, sc, size, waitFor);
    else if (sc.tab === 'steam-wait' || sc.tab === 'steam-failed') note = await runSteamPlay(page, sc, size, waitFor);
    else if (sc.tab === 'steam-open') note = await runSteamOpen(page, sc, size, waitFor);
    else if (sc.kind === 'library' && sc.tab === 'menu') note = await runLibraryMenu(page, sc, waitFor);
    else if (sc.kind === 'library' && sc.tab === 'details') note = await runSteamDetails(page, sc, waitFor);
    else if (sc.kind === 'library' && String(sc.tab).startsWith('gone-')) note = await runGone(page, sc, waitFor);
    else if (sc.tab === 'windows-macros') note = await runWindowsMacros(page, waitFor);
    else if (sc.kind === 'home' && String(sc.tab).startsWith('steam-')) note = await runHomeSteam(page, sc, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'shell') note = await runHomeShell(page, sc, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'cold') note = await runHomeCold(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'update-toast') note = await runHomeUpdateToast(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'open') note = await runHomeOpen(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'keys') note = await runHomeKeys(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'settings') note = await runHomeSettings(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'states') note = await runHomeStates(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'pad') note = await runHomePad(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'reduced') note = await runHomeReduced(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'many') note = await runHomeMany(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'drag') note = await runHomeDrag(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'contrast') note = await runHomeContrast(page, size, waitFor, base);
    else if (sc.kind === 'home' && sc.tab === 'system') note = await runHomeSystem(page, size, waitFor, base);
    else if (sc.kind === 'home') note = await runHomeMenuBottom(page, size, waitFor, base);
    else if (sc.kind === 'library') {
      // Select a Windows game of the mock library and press Remove, like a person
      await waitFor(page, `[...document.querySelectorAll('.card')].some((c) => c.textContent.includes('Sample Runner'))`, 'the Windows game in the library');
      await page.evaluate(`[...document.querySelectorAll('.card')].find((c) => c.textContent.includes('Sample Runner')).click()`);
      await waitFor(page, `[...document.querySelectorAll('button')].some((b) => b.textContent.trim() === 'Remove from library')`, 'the Remove button of the details');
      await page.evaluate(`[...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'Remove from library').click()`);
      await waitFor(page, `!!document.querySelector('[role=alertdialog]')`, 'the confirmation box');
      note = ' (a Windows game selected, Remove pressed)';
    } else await openSettings(page, viaGameplay ? 'gameplay' : sc.tab);
    if (sc.variant === 'leftover' || sc.variant === 'confirm-clean') {
      await waitFor(page, `!!document.querySelector('#spanel-data .gd')`, 'the group of folders left behind');
      await page.evaluate(`[...document.querySelectorAll('#spanel-data h2.group')].find((h) => h.textContent.trim() === 'Disk space').scrollIntoView({ block: 'start' })`);
      if (sc.variant === 'confirm-clean') {
        await page.evaluate(`[...document.querySelectorAll('#spanel-data .row.item')].find((r) => r.textContent.includes('sample-runner')).querySelector('button').click()`);
        await waitFor(page, `!!document.querySelector('[role=alertdialog]')`, 'the confirmation box');
      }
      note = sc.variant === 'leftover' ? ' (Data scrolled to Disk space)' : ' (Clean pressed on a folder left behind)';
    }
    if (sc.variant === 'system-scope') {
      // Choose the first system in the "Applies to" list (a real click, like a person), then open Data.
      await waitFor(page, click('button[aria-label="Settings apply to"]'), 'the Applies to box');
      await waitFor(page, `document.querySelectorAll('[role=option]').length > 1`, 'the list of systems');
      await page.evaluate(`document.querySelectorAll('[role=option]')[1].click()`);
      await waitFor(page, `!document.querySelector('[role=listbox]')`, 'the list to close');
      await waitFor(page, `document.querySelector('button[aria-label="Settings apply to"]')?.textContent.trim() !== 'All games'`, 'the system to be chosen');
      await page.evaluate(click('#stab-data'));
      await waitFor(page, `!!document.querySelector('#spanel-data') && document.querySelector('#stab-data')?.getAttribute('aria-selected') === 'true'`, 'the Data tab panel');
      note = ' (a system chosen in Applies to on Gameplay, then Data opened)';
    }
    await page.send('Page.removeScriptToEvaluateOnNewDocument', { identifier: boot.identifier });
    // Game tabs wait for the settings to load: a panel with rows in it.
    if (sc.kind === 'settings' && ['display', 'gameplay', 'sound'].includes(sc.tab) && !sc.variant) await waitFor(page, `!!document.querySelector('#spanel-${sc.tab} .row')`, 'the rows of the tab');
    if (sc.kind === 'settings' && sc.tab === 'data') await waitFor(page, `!!document.querySelector('#spanel-data .group, #spanel-data .panel')`, 'the Data blocks');
  }
  await page.evaluate(`document.fonts.ready.then(() => true)`);
  await sleep(500); // transitions, the disk measurement of the mock
  const fit = sc.kind === 'settings' ? await measure(page) : null;
  const shot = await page.send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false });
  return { png: Buffer.from(shot.data, 'base64'), fit, note };
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  if (args.error) fail(`${args.error}\n${HELP}`);
  if (args.help) return console.log(HELP);
  const plan = expandScenarios(args.scenarios);
  if (plan.error) fail(plan.error);
  const needsDist = plan.list.some((s) => ['settings', 'sidebar', 'library', 'home', 'steam', 'page'].includes(s.kind));
  if (needsDist && !existsSync(join(DIST, 'index.html'))) fail('ui/dist is missing: run `npm run build` first (this script builds nothing).');
  const browser = pickBrowser({ env: process.env, exists: existsSync });
  if (!browser) fail(process.env.CHROME ? `CHROME=${process.env.CHROME} does not exist.` : 'no browser found. Install Google Chrome or Brave, or set CHROME=/path/to/chrome.');

  const server = await serve();
  const base = `http://127.0.0.1:${server.address().port}`;
  const profile = mkdtempSync(join(tmpdir(), 'vuretro-shots-'));
  let child;
  let exited = false;
  const results = [];
  try {
    child = spawn(
      browser,
      [
        '--headless=new',
        // never the person's keychain: without this macOS can ask for it at every start
        '--use-mock-keychain',
        '--remote-debugging-port=0',
        `--user-data-dir=${profile}`,
        `--window-size=${args.size.w},${args.size.h}`,
        // the short-window rail scenarios need the real scrollbars (they are what moved the icons); every other shot hides them
        ...(plan.list.some((sc) => sc.height) ? [] : ['--hide-scrollbars']),
        '--no-first-run',
        '--no-default-browser-check',
        '--disable-extensions',
        '--disable-background-networking',
        'about:blank',
      ],
      { stdio: 'ignore' },
    );
    child.on('exit', () => (exited = true));
    // Chrome writes the chosen debugging port into the profile folder.
    const portFile = join(profile, 'DevToolsActivePort');
    const end = Date.now() + 15000;
    while (!existsSync(portFile) && !exited && Date.now() < end) await sleep(100);
    if (!existsSync(portFile)) throw new Error('the browser did not start in 15 s (no DevTools port)');
    const port = readFileSync(portFile, 'utf8').split('\n')[0].trim();
    const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    const target = targets.find((t) => t.type === 'page');
    if (!target) throw new Error('the browser has no page to drive');
    const page = await connect(target.webSocketDebuggerUrl);
    // APP-IMPORTS-1: an uncaught error in the page fails the real-page scenario it happened in
    const pageErrors = [];
    page.on('Runtime.exceptionThrown', (p) => pageErrors.push(p));
    await page.send('Page.enable');
    await page.send('Runtime.enable');
    // a headless page that has had real key events can lose focus and render slowly for the next scenario: keep it focused
    await page.send('Emulation.setFocusEmulationEnabled', { enabled: true });

    for (const sc of plan.list) {
      const file = resolve(ROOT, outputPath(sc, args));
      try {
        pageErrors.length = 0;
        const r = await runScenario(page, sc, base, args.size);
        const thrown = sc.kind === 'mockup' ? [] : pageErrorProblems(pageErrors);
        if (thrown.length) throw new Error(thrown.join('; '));
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, r.png);
        const fit = r.fit ? `; content ${r.fit.scrollHeight} px in a ${r.fit.clientHeight} px viewport: ${r.fit.scrollHeight > r.fit.clientHeight + 1 ? 'SCROLLS' : 'fits'}` : '';
        console.log(`ok    ${sc.name}${r.note} -> ${file}${fit}`);
        results.push(true);
      } catch (e) {
        console.log(`FAIL  ${sc.name}: ${e.message}`);
        results.push(false);
      }
    }
    page.close();
  } catch (e) {
    console.error(`ui-shots: ${e.message}`);
    results.push(false);
  } finally {
    // Only the process started here, by its own pid; then the throwaway profile.
    if (child && !exited) {
      child.kill('SIGTERM');
      for (let i = 0; i < 50 && !exited; i++) await sleep(100);
      if (!exited) child.kill('SIGKILL');
    }
    await sleep(200);
    if (profile.startsWith(tmpdir()) && profile.includes('vuretro-shots-')) rmSync(profile, { recursive: true, force: true });
    server.close();
  }
  process.exit(results.length && results.every(Boolean) ? 0 : 1);
}

main();
