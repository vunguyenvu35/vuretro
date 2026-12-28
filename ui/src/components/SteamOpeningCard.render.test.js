// STEAM-STARTING-1 run 4: the one card of "Steam is opening" and of the notice without the fix (screen spec 7), drawn on the
// server side of Vite, and how the page wires it. Places, sizes and times in a real page: scripts/ui-shots.steamopen.mjs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createServer } from 'vite';
import { openingCard, noticeText } from '../lib/steamOpening.js';

const src = (p) => readFileSync(new URL(p, import.meta.url), 'utf8');

async function draw(cases) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const C = (await vite.ssrLoadModule('/src/components/SteamOpeningCard.svelte')).default;
    return cases.map((props) => render(C, { props }).body.replace(/<!--[\s\S]*?-->/g, ''));
  } finally {
    await vite.close();
  }
}
const text = (html) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();

test('sign A: title, X, bar, text; a polite status with a bar without a value; nothing takes the focus', async () => {
  const [a, slow, none] = await draw([{ opening: openingCard('open', 'opening'), side: 224 }, { opening: openingCard('open', 'slow'), side: 64 }, {}]);
  assert.equal(text(a), 'Opening Steam… ✕ This can take a minute or more. Steam’s window opens by itself.');
  assert.match(text(slow), /This is taking longer than usual/);
  assert.match(a, /role="status"[^>]*aria-live="polite"/);
  assert.match(a, /role="progressbar"[^>]*aria-label="Opening Steam"/);
  assert.doesNotMatch(a, /aria-valuenow|autofocus|tabindex/);
  assert.match(a, /<button[^>]*aria-label="Hide"/);
  assert.match(a, /--side: ?224px/);
  assert.equal(text(none), '');
});

test('notice B: the icon, the sentences, the X; no bar, no title', async () => {
  const [one, two] = await draw([{ notice: noticeText('other', false), side: 224 }, { notice: noticeText('leftover', true), side: 224, home: true }]);
  assert.equal(text(one), 'Steam is running without Vuretro’s fix for the Dock and menu bar. ✕');
  assert.equal(text(two), 'Steam is running without Vuretro’s fix for the Dock and menu bar. To bring the fix back, finish your game, then quit and reopen Vuretro. ✕');
  assert.match(one, /<button[^>]*aria-label="Dismiss"/);
  assert.doesNotMatch(one, /progressbar/);
  assert.match(two, /class="[^"]*\bhome\b/);
});

test('never both: A wins when it is given both', async () => {
  const [html] = await draw([{ opening: openingCard('open', 'opening'), notice: noticeText('other', false), side: 224 }]);
  assert.equal((html.match(/role="status"/g) ?? []).length, 1);
  assert.match(text(html), /^Opening Steam/);
});

test('the page has one such card, and the cards it wins over wait behind it', () => {
  const app = src('../App.svelte');
  assert.equal((app.match(/<SteamOpeningCard /g) ?? []).length, 1);
  assert.match(app, /<QuickExitCard qx=\{[^}]*hideMessage[^}]*\}/);
  assert.match(app, /<DownloadBanner hideNotice=/);
  const store = src('../lib/store.svelte.js');
  assert.match(store, /shown: !!app\.quickExit && !steamView\.now\.hideMessage/, 'Escape does not close a message that waits behind A');
});

test('Open Steam and Uninstall in Steam go through the opening; no toast T1 or T10 of theirs is left', () => {
  const steam = src('../lib/steam.svelte.js');
  const store = src('../lib/store.svelte.js');
  assert.match(steam, /pressSteam\('open'/);
  assert.match(store, /pressSteam\('uninstall'/);
  assert.doesNotMatch(steam, /T\.(started|notStarted)/);
  assert.doesNotMatch(steam, /steam\.status = (?!st;)/, 'every status goes through setStatus, so none is missed');
});

test('the menu rows say Opening Steam… from the view', () => {
  assert.match(src('./Sidebar.svelte'), /openRowLabel\(steam\.status, steamView\.now\)/);
  for (const f of ['./Library.svelte', './Home.svelte']) assert.match(src(f), /steamOpening: \(\) => steamView\.now\.row/);
});
