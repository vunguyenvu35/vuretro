// STEAM-1 slice 3: the Steam wait card (screen spec 2.7, 4.3, 7 W1-W5) and the message card's Open Steam row (2.8, 2.9,
// 4.4), drawn on the server side of Vite (no DOM). Positions, sizes and the 1 s delay in a real page are measured by the
// ui-shots scenarios library:steam-wait:*, home:steam-wait, library:steam-failed and library:quick-exit:steam-game.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

const noop = () => {};
const wait = { path: 'steam:570', title: 'Dota 2', since: 0 };

async function draw(file, cases, base) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const C = (await vite.ssrLoadModule(file)).default;
    return cases.map((props) => render(C, { props: { ...base, ...props } }).body);
  } finally {
    await vite.close();
  }
}

const text = (html) =>
  html
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/&#39;/g, "'")
    .replace(/&quot;/g, '"')
    .replace(/\s+/g, ' ')
    .trim();

const card = (cases) => draw('/src/components/SteamWaitCard.svelte', cases, { onopensteam: noop, onstop: noop, delay: 0 });

test('W1 / W2 / W3: title, text and buttons in that order; W1 has Stop waiting only', async () => {
  const [w1, w2, w3] = await card([
    { wait, line: 'Starting Steam' },
    { wait, line: 'Waiting for Steam sign-in' },
    { wait, line: 'Starting the game through Steam' },
  ]);
  assert.equal(text(w1), 'Starting Steam… Steam may update itself first. Dota 2 starts when Steam is ready. Stop waiting');
  assert.equal(
    text(w2),
    'Waiting for Steam sign-in… Steam’s window is open. Sign in there with your account name and password, or scan the QR code with the Steam mobile app. Dota 2 starts when you are signed in. Open Steam Stop waiting',
  );
  assert.equal(text(w3), 'Starting Dota 2… Steam is starting the game. If it installs or updates something first, Steam shows it in its own window. Open Steam Stop waiting');
  // VST-37: W2's sentence is body text, W1 and W3 are small muted text
  assert.match(w2, /<p class="body/);
  assert.match(w1, /<small/);
  assert.match(w3, /<small/);
});

test('W5 and roles: a polite status, a progress bar named by the title without the ellipsis, no field, no focus taken', async () => {
  const [w2, w3] = await card([{ wait, line: 'Waiting for Steam sign-in' }, { wait, line: 'Starting the game through Steam' }]);
  assert.match(w2, /role="status"/);
  assert.match(w2, /aria-live="polite"/);
  assert.match(w2, /role="progressbar"[^>]*aria-label="Waiting for Steam sign-in"/);
  assert.match(w3, /aria-label="Starting Dota 2"/);
  assert.doesNotMatch(w2, /<input|<textarea|contenteditable|autofocus|tabindex/);
  const source = readFileSync(fileURLToPath(new URL('./SteamWaitCard.svelte', import.meta.url)), 'utf8');
  assert.doesNotMatch(source, /\.focus\(|autofocus|aria-modal|role="dialog"/);
});

test('nothing is drawn without a Steam wait, for a line that is not Steam’s, or before the delay', async () => {
  const [none, generic, early] = await card([
    { wait: null, line: 'Starting Steam' },
    { wait, line: 'Installing corefonts (winetricks)' },
    { wait, line: 'Starting Steam', delay: 1000 },
  ]);
  for (const html of [none, generic, early]) assert.doesNotMatch(html, /class="sw/);
});

test('the place: the setup card’s corner off Home, the banner slot on Home (2.7, 4.3)', async () => {
  const [lib, home] = await card([{ wait, line: 'Starting Steam' }, { wait, line: 'Starting Steam', home: true }]);
  assert.match(lib, /class="sw(?!\s+sh)/);
  assert.match(home, /class="sw sh/);
});

const LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/native.log';
const qxCard = (cases) => draw('/src/components/QuickExitCard.svelte', cases, { ondismiss: noop, onreveal: noop, onopensteam: noop });

test('QXS1: a Steam game’s quick exit has the Steam body, then Open Steam, then the log row', async () => {
  const [html] = await qxCard([{ qx: { game: 'steam:570', runSecs: 4, cause: 'steamClient', files: [], log: LOG, logShown: '~/x/native.log' }, title: 'Dota 2' }]);
  assert.equal(
    text(html),
    'Dota 2 closed right after it started It ran for 4 seconds. Steam’s window may say why, for example an update to finish or an agreement to accept. Open Steam Log (the next launch replaces it) Show in folder ~/x/native.log ✕',
  );
});

test('PF1: the message card with Open Steam and no log row; PF2: a log row and no Open Steam', async () => {
  const pf1 = { title: 'Steam was not signed in', body: 'Dota 2 did not start. Sign in in Steam’s window, then press Play again.', openSteam: true, log: null, logShown: null };
  const pf2 = { title: 'Steam did not start', body: 'Dota 2 could not start because Steam closed or showed no window. Press Play to try again. The log below may say more.', openSteam: false, log: '/l/steam.log', logShown: '~/l/steam.log' };
  const [a, b] = await qxCard([
    { qx: { game: 'steam:570', steamFailure: pf1, log: null }, title: 'Dota 2' },
    { qx: { game: 'steam:570', steamFailure: pf2, log: '/l/steam.log' }, title: 'Dota 2' },
  ]);
  assert.equal(text(a), 'Steam was not signed in Dota 2 did not start. Sign in in Steam’s window, then press Play again. Open Steam ✕');
  assert.doesNotMatch(a, /class="logrow/);
  assert.equal(text(b), 'Steam did not start Dota 2 could not start because Steam closed or showed no window. Press Play to try again. The log below may say more. Log Show in folder ~/l/steam.log ✕');
});

test('any other game’s card is unchanged: no Open Steam row', async () => {
  const [html] = await qxCard([{ qx: { game: '/roms/pc/a.iso', runSecs: 4, cause: 'unknown', files: [], log: LOG }, title: 'A' }]);
  assert.doesNotMatch(text(html), /Open Steam/);
});

test('VST-49b: the card fades in on opacity only in 200 ms, like the quick-exit card, and not under reduced motion', () => {
  const css = readFileSync(fileURLToPath(new URL('./SteamWaitCard.svelte', import.meta.url)), 'utf8');
  assert.match(css, /\.sw \{[^}]*animation: sw-in \.2s ease-out;/);
  assert.match(css, /@keyframes sw-in \{ from \{ opacity: 0; \} \}/);
  assert.match(css, /@media \(prefers-reduced-motion: reduce\) \{[^}]*\.sw \{ animation: none; \}/);
  const kf = css.match(/@keyframes sw-in \{[^}]*\}/)[0];
  assert.doesNotMatch(kf, /transform|translate/);
});
