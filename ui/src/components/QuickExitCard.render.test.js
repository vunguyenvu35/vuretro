// PC-QUICKEXIT-1: the card drawn on the server side of Vite (no DOM), in the style of ArtPlate.render.test.js.
// Positions, sizes and real key presses are measured by the ui-shots scenarios library:quick-exit* and home:quick-exit*.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

const LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/native.log';
const SHOWN = '~/Library/Application Support/dev.vuvn.vuretro/logs/native.log';
const qx = (over = {}) => ({ game: '/roms/pc/BBTAG.iso', runSecs: 4, cause: 'onlineFix', files: ['OnlineFix.dll', 'OnlineFix.ini'], log: LOG, logShown: SHOWN, ...over });
const noop = () => {};

async function draw(cases) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const C = (await vite.ssrLoadModule('/src/components/QuickExitCard.svelte')).default;
    return cases.map((props) => render(C, { props: { ondismiss: noop, onreveal: noop, ...props } }).body);
  } finally {
    await vite.close();
  }
}

/** The text a reader gets: tags dropped, entities read, spaces folded. */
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

test('nothing is drawn without a quick exit (REQ-QEXIT-13, screen spec 7)', async () => {
  const [none, undef] = await draw([{ qx: null, title: null }, { qx: undefined, title: null }]);
  assert.doesNotMatch(none, /class="qx/);
  assert.doesNotMatch(undef, /class="qx/);
});

test('VQ-42: each cause draws QX1 + its body + QX5 + the path + QX7, in that order', async () => {
  const [fix, steam, unknown, untitled] = await draw([
    { qx: qx(), title: 'BlazBlue Cross Tag Battle' },
    { qx: qx({ cause: 'steamClient', files: [] }), title: 'Sample Tycoon' },
    { qx: qx({ cause: 'unknown', files: [], runSecs: 4 }), title: 'Mega Man X8' },
    { qx: qx({ cause: 'unknown', files: [], runSecs: 0 }), title: null },
  ]);
  assert.equal(
    text(fix),
    `BlazBlue Cross Tag Battle closed right after it started ✕ OnlineFix files were found next to the game (OnlineFix.dll, OnlineFix.ini). This copy needs the Windows Steam client running. A release with a built-in Steam emulator runs without it. Log (the next launch replaces it) Show in folder ${SHOWN}`,
  );
  assert.equal(text(steam), `Sample Tycoon closed right after it started ✕ It could not reach the Steam client. This copy needs the Windows Steam client running. Log (the next launch replaces it) Show in folder ${SHOWN}`);
  assert.equal(text(unknown), `Mega Man X8 closed right after it started ✕ It ran for 4 seconds. No known cause was found; the log below may say more. Log (the next launch replaces it) Show in folder ${SHOWN}`);
  assert.match(text(untitled), /^The game closed right after it started ✕ It ran for less than a second\./);
});

test('VQ-35: a polite status labelled by its title; the X is "Dismiss"; the button is named by its text', async () => {
  const [html] = await draw([{ qx: qx(), title: 'T' }]);
  assert.match(html, /role="status"/);
  assert.match(html, /aria-live="polite"/);
  const id = /aria-labelledby="([^"]+)"/.exec(html)?.[1];
  assert.ok(id, 'aria-labelledby');
  assert.match(html, new RegExp(`id="${id}"[^>]*>T closed right after it started<`));
  assert.match(html, /<button[^>]*aria-label="Dismiss"[^>]*>✕<\/button>/);
  assert.match(html, /<button[^>]*>Show in folder<\/button>/);
});

test('VQ-34: nothing takes the focus when it appears (no autofocus, no tabindex, no focus call)', async () => {
  const [html] = await draw([{ qx: qx(), title: 'T' }]);
  assert.doesNotMatch(html, /autofocus|tabindex/);
  const source = readFileSync(fileURLToPath(new URL('./QuickExitCard.svelte', import.meta.url)), 'utf8');
  assert.doesNotMatch(source, /\.focus\(|autofocus/);
  assert.doesNotMatch(source, /inert|disabled|aria-modal|role="dialog"|role="alert"/, 'it blocks nothing (REQ-QEXIT-11)');
});

test('VQ-43: a fixture of raw lines never reaches the card', async () => {
  const raw = ['[mvk-info]', 'warn:seh', 'err:seh', 'c0000409', '[S_API FAIL]', 'SteamAPI_Init', 'http', '://'];
  const htmls = await draw(['onlineFix', 'steamClient', 'unknown'].map((cause) => ({ qx: qx({ cause }), title: 'BlazBlue' })));
  for (const html of htmls) for (const bad of raw) assert.ok(!text(html).includes(bad), bad);
});

test('the place: the corner card off Home, the Home slot on Home, hidden (box kept) under a Home toast (2.1, 2.3, VQ-25)', async () => {
  const [lib, home, covered] = await draw([
    { qx: qx(), title: 'T' },
    { qx: qx(), title: 'T', home: true },
    { qx: qx(), title: 'T', home: true, covered: true },
  ]);
  assert.match(lib, /class="qx(?!\s+qh)/);
  assert.match(home, /class="qx qh/);
  assert.doesNotMatch(home, /covered/);
  assert.match(covered, /class="qx qh[^"]*covered/);
});

test('a 200-character unbreakable title and path wrap (no ellipsis anywhere in the card, VQ-28)', async () => {
  const long = 'A'.repeat(200);
  const [html] = await draw([{ qx: qx({ logShown: `~/${'p'.repeat(200)}/native.log` }), title: long }]);
  assert.ok(html.includes(`${long} closed right after it started`));
  const source = readFileSync(fileURLToPath(new URL('./QuickExitCard.svelte', import.meta.url)), 'utf8');
  assert.doesNotMatch(source, /ellipsis|nowrap/);
  assert.match(source, /overflow-wrap: anywhere/);
});

test('motion: a 200 ms opacity fade, none with reduced motion (VQ-40, VQ-41)', () => {
  const source = readFileSync(fileURLToPath(new URL('./QuickExitCard.svelte', import.meta.url)), 'utf8');
  assert.match(source, /animation: qx-in \.2s ease-out/);
  assert.match(source, /@keyframes qx-in \{ from \{ opacity: 0; \} \}/);
  assert.match(source, /@media \(prefers-reduced-motion: reduce\) \{ \.qx \{ animation: none; \} \}/);
});

// BLOCKED (r2): moving the X after the path in the DOM also moves its "✕" in the reading order that VQ-42 asserts above
// ("… started ✕ OnlineFix …"), an expected value the Engineer may not change. Kept as todo until the PM decides (handoff r2).
test('screen spec 5 (DEF-QEXIT-02): Tab reaches "Show in folder", then the X; the X keeps its cell (row 1, column 3)', { todo: 'DEF-QEXIT-02 blocked on the VQ-42 expected text' }, async () => {
  const [lib, home] = await draw([{ qx: qx(), title: 'T' }, { qx: qx(), title: 'T', home: true }]);
  for (const html of [lib, home]) {
    const reveal = html.indexOf('>Show in folder</button>');
    const x = html.indexOf('aria-label="Dismiss"');
    assert.ok(reveal > 0 && x > 0, 'both buttons are drawn');
    assert.ok(reveal < x, '"Show in folder" comes before the X in document order');
  }
  const source = readFileSync(fileURLToPath(new URL('./QuickExitCard.svelte', import.meta.url)), 'utf8');
  assert.match(source, /\.x \{[^}]*grid-row: 1; grid-column: 3;/, 'the X is placed in row 1, column 3 whatever its DOM place');
});

test('screen spec 2.3 (DEF-QEXIT-01): off Home the toast stack is lifted to 10 px above the card; on Home it is not', () => {
  const card = readFileSync(fileURLToPath(new URL('./QuickExitCard.svelte', import.meta.url)), 'utf8');
  const toasts = readFileSync(fileURLToPath(new URL('./Toasts.svelte', import.meta.url)), 'utf8');
  // the card publishes its height + the stack's 10 px gap as --qx-lift, only off Home, and takes it back when it goes
  assert.match(card, /t && !home \? [^;]*\+ 10/);
  assert.match(card, /setProperty\('--qx-lift'/);
  assert.match(card, /removeProperty\('--qx-lift'\)/);
  // the stack's own bottom (20 px) plus the lift; the Home rule keeps its own bottom (V105, VQ-25)
  assert.match(toasts, /\.stack \{[^}]*bottom: calc\(20px \+ var\(--qx-lift, 0px\)\);/);
  assert.match(toasts, /\.stack\.onhome \{[^}]*bottom: calc\(5vh \+ 152 \* var\(--u\)\);/);
});
