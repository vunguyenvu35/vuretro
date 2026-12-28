// STEAM-1 slice 1: the Steam dialog drawn on the server side of Vite (no DOM), in the style of QuickExitCard.render.test.js.
// Sizes, focus, Esc and positions are measured by the ui-shots scenarios steam:* (screen spec 9.1).
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';
import { dialogSign } from '../lib/steamOpening.js';

const LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam.log';
const SHOWN = '~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log';
const noop = () => {};

async function draw(cases) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const C = (await vite.ssrLoadModule('/src/components/SteamDialog.svelte')).default;
    return cases.map((props) => render(C, { props: { onsetup: noop, onclose: noop, onstop: noop, onopen: noop, onretry: noop, onreveal: noop, ...props } }).body);
  } finally {
    await vite.close();
  }
}

const text = (html) =>
  html
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/\s+/g, ' ')
    .trim();

const buttons = (html) => [...html.matchAll(/<button[^>]*>([\s\S]*?)<\/button>/g)].map((m) => text(m[1]));

test('the intro states the facts and has one action (SD1-SD6, 2.2)', async () => {
  const [intro, again] = await draw([{ phase: 'intro' }, { phase: 'intro', incomplete: true }]);
  const t = text(intro);
  assert.match(t, /^Set up Steam /);
  assert.ok(t.includes('Vuretro installs Steam for Windows from Valve and runs it on this Mac. You then sign in and install your games in Steam’s own window, and they appear in your library by themselves.'));
  assert.ok(t.includes('You sign in only in Steam’s window, with your password or with the QR code in the Steam mobile app. Vuretro never sees your password.'));
  assert.ok(t.includes('Needs about 5 GB of free space, and more for games.'));
  assert.ok(t.includes('Takes a few minutes. You can keep using Vuretro meanwhile.'));
  assert.ok(!t.includes('The last setup stopped'));
  assert.deepEqual(buttons(intro), ['Cancel', 'Set up Steam']);
  assert.ok(text(again).includes('The last setup stopped before it finished. It picks up where it stopped.'));
  assert.match(intro, /role="dialog"/);
  assert.match(intro, /aria-modal="true"/);
  assert.match(intro, /aria-labelledby="steam-dlg-title"/);
});

test('working shows the five steps, the current detail and the footnote (SD7-SD12, VST-19..VST-23)', async () => {
  const [w, eng, engNull] = await draw([
    { phase: 'working', step: 'firstStart', percent: null },
    { phase: 'working', step: 'engine', percent: 40 },
    { phase: 'working', step: 'engine', percent: null },
  ]);
  const t = text(w);
  assert.match(t, /^Setting up Steam /);
  for (const s of ['Preparing a Windows for Steam', 'Downloading Steam from Valve', 'Installing Steam', 'Starting Steam for the first time', 'Sign in in Steam’s window']) assert.ok(t.includes(s), s);
  assert.equal((w.match(/<li/g) || []).length, 5);
  assert.equal((w.match(/aria-current="step"/g) || []).length, 1);
  assert.ok(t.includes('Steam updates itself first. This can take a few minutes.'));
  assert.ok(t.includes('You can close this window. Setup keeps going, and Steam’s window opens when it is ready.'));
  assert.deepEqual(buttons(w), ['Stop setup', 'Close']);
  for (const word of ['done', 'in progress', 'not started']) assert.ok(t.includes(word), word);
  assert.ok(text(eng).includes('Getting the Windows engine: 40 %'));
  assert.match(eng, /width:\s*40%/);
  assert.ok(text(engNull).includes('Getting the Windows engine'));
  assert.doesNotMatch(text(engNull), /\d+ ?%/);
  assert.match(engNull, /class="[^"]*busy/);
});

test('sign in, ready and failed (SD13-SD21, SF*, VST-24..VST-27)', async () => {
  const [signin, ready, failed, failedNoLog] = await draw([
    { phase: 'signin' },
    { phase: 'ready' },
    { phase: 'failed', failedAt: 3, issue: { kind: 'noWindow', log: LOG, logShown: SHOWN } },
    { phase: 'failed', failedAt: 1, issue: { kind: 'installerDownload', log: null, logShown: null } },
  ]);
  const s = text(signin);
  assert.match(s, /^Sign in to Steam /);
  assert.ok(s.includes('Sign in in Steam’s window with your Steam account name and password, or scan the QR code with the Steam mobile app. The window can take a minute to appear. If you do not see it, press Open Steam.'));
  assert.ok(!s.includes('window is open'));
  assert.ok(s.includes('Vuretro never sees your password. If Steam asks for a code, it is in your email or in the Steam mobile app.'));
  assert.deepEqual(buttons(signin), ['Open Steam', 'Close']);
  const r = text(ready);
  assert.match(r, /^Steam is ready /);
  assert.ok(r.includes('Install your games in Steam’s window. When Steam has finished installing a game, it appears in your library by itself, under PC (Windows).'));
  assert.deepEqual(buttons(ready), ['Close']);
  const f = text(failed);
  assert.match(f, /^Setting up Steam /);
  assert.ok(f.includes('Steam’s window did not appear'));
  assert.ok(f.includes('Steam started but showed no window in time. Try again; the log below may say more.'));
  assert.ok(f.includes('failed'));
  assert.match(failed, /role="alert"/);
  assert.ok(f.includes('Log'));
  assert.ok(f.includes(SHOWN));
  assert.deepEqual(buttons(failed), ['Show in folder', 'Close', 'Try again']);
  assert.ok(!text(failedNoLog).includes('Show in folder'));
  assert.deepEqual(buttons(failedNoLog), ['Close', 'Try again']);
});

test('sign in: opening, longer than usual and failed in the dialog itself (STEAM-STARTING-1 4.1)', async () => {
  const end = { id: 1, result: 'closed', log: LOG, logShown: SHOWN };
  const [open, slow, failed, noLog] = await draw([
    { phase: 'signin', signin: dialogSign('opening') },
    { phase: 'signin', signin: dialogSign('opening', { slow: true }) },
    { phase: 'signin', signin: dialogSign('failed', { end }) },
    { phase: 'signin', signin: dialogSign('failed', { end: { ...end, log: null, logShown: null } }) },
  ]);
  const small = 'Vuretro never sees your password.';
  for (const html of [open, slow]) {
    assert.ok(text(html).includes('Opening Steam… This'));
    assert.ok(text(html).includes(small));
    assert.match(html, /role="status"[^>]*aria-live="polite"/);
    assert.match(html, /role="progressbar"[^>]*aria-label="Opening Steam"/);
    assert.doesNotMatch(html, /aria-valuenow|<button[^>]*disabled/);
    assert.deepEqual(buttons(html), ['Opening Steam…', 'Close']);
  }
  assert.ok(text(slow).includes('This is taking longer than usual.'));
  assert.match(failed, /role="alert"/);
  assert.ok(text(failed).includes('Steam did not open Steam closed before its window appeared. The log below may say more.'));
  assert.ok(text(failed).includes(SHOWN) && !text(failed).includes(small));
  assert.deepEqual(buttons(failed), ['Show in folder', 'Try again', 'Close']);
  assert.deepEqual(buttons(noLog), ['Try again', 'Close']);
});

test('no field for an account name, a password or a code in any state (REQ-STEAM-08, VST-71)', async () => {
  const all = await draw([
    { phase: 'intro' },
    { phase: 'working', step: 'download', percent: 10 },
    { phase: 'signin' },
    { phase: 'ready' },
    { phase: 'failed', failedAt: 0, issue: { kind: 'noSpace', needed: 5e9, free: 1e9, log: null, logShown: null } },
  ]);
  for (const html of all) {
    assert.doesNotMatch(html, /<input|<textarea|contenteditable/);
    assert.doesNotMatch(html, /https?:|:\/\//);
  }
});

test('nothing is drawn without a phase', async () => {
  const [none] = await draw([{ phase: null }]);
  assert.doesNotMatch(none, /role="dialog"/);
});
