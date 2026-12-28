// UI-LAUNCHCARD-TEXT: the raw `pc-preparing` line becomes one plain status string (screen spec section 4),
// and the card renders only that string (VW-LC-5..11, 17 on the server-side render).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createServer } from 'vite';
import { stepText } from './launchcard.js';

const HASH = '8f28985b06e9e04b5268e2aef3429b2a0f6abd4fd12c4a30472dfe66355128fa';
const BANNER = `Using winetricks 20240105 - sha256sum: ${HASH} with wine-11.21 (Staging) and WINEARCH=win64.`;
const GENERIC = 'Getting things ready';

test('the winetricks banner reads as the components line and echoes no hash, version or arch (VW-LC-5)', () => {
  const s = stepText(BANNER);
  assert.equal(s, 'Setting up Windows components for this game');
  assert.doesNotMatch(s, /sha256|WINEARCH|[0-9a-f]{64}|20240105|wine-11/i);
});

test('fonts and runtimes come before winetricks (VW-LC-7, VW-LC-8)', () => {
  assert.equal(stepText('Installing corefonts (winetricks)'), 'Installing fonts');
  assert.equal(stepText('Adding the Windows runtimes the game needs'), 'Installing Windows runtimes');
  assert.equal(stepText('Installing vcrun2019 (winetricks)'), 'Installing Windows runtimes');
  assert.equal(stepText('Installing d3dcompiler_47 (winetricks)'), 'Installing Windows runtimes');
  assert.equal(stepText('Installing dotnet48 (winetricks)'), 'Installing Windows runtimes');
});

test('the other installer lines', () => {
  assert.equal(stepText('Getting winetricks (libraries that Windows programs expect)'), 'Setting up Windows components for this game');
  assert.equal(stepText('Making the Windows of the game'), 'Preparing a Windows for this game');
  assert.equal(stepText('Making a Windows to copy for every game: this is done once, and takes about a minute'), 'Preparing a Windows for this game');
  assert.equal(stepText('Getting the renderer (DXVK 2.5 for the game)'), 'Getting the graphics parts');
  assert.equal(stepText('Getting the cnc-ddraw files'), 'Getting the graphics parts');
  assert.equal(stepText('Running setup.exe (settings of the game)'), 'Starting the game');
});

test('T4: the line about putting back, as Rust says it (REN-04, R24)', () => {
  const rust = readFileSync(new URL('../../../crates/library/src/adapters/wine_installer.rs', import.meta.url), 'utf8');
  const begin = rust.match(/pub const LINE_PUTTING_BACK: &str = "([^"]+)";/)?.[1];
  assert.equal(begin, "Putting back Wine's own Direct3D libraries");
  for (const before of ['', ' (before: DXMT)', ' (before: DXVK, DXMT)', ' (before: D3DMetal)']) {
    assert.equal(stepText(begin + before), "Putting Wine's own graphics parts back", before);
  }
  assert.equal(stepText('Starting the game with the renderer: DXVK'), 'Getting the graphics parts', 'as before');
});

test('matching is case-insensitive', () => {
  assert.equal(stepText('INSTALLING COREFONTS'), 'Installing fonts');
  assert.equal(stepText('using WineTricks'), 'Setting up Windows components for this game');
});

test('unknown, empty, undefined, error and over-long lines are generic (VW-LC-6)', () => {
  assert.equal(stepText('A'.repeat(200)), GENERIC);
  assert.equal(stepText('Could not set up the game: boom'), GENERIC);
  assert.equal(stepText(''), GENERIC);
  assert.equal(stepText(undefined), GENERIC);
  assert.equal(stepText(null), GENERIC);
  assert.equal(stepText('fonts ' + 'x'.repeat(250)), GENERIC); // over 200 chars is generic even when a keyword is in it
});

async function draw(state) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const { app } = await vite.ssrLoadModule('/src/lib/store.svelte.js');
    const Banner = (await vite.ssrLoadModule('/src/components/DownloadBanner.svelte')).default;
    Object.assign(app, state);
    return render(Banner, { props: {} }).body;
  } finally {
    await vite.close();
  }
}
const text = (h) => h.replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+>/g, '|').replace(/\|+/g, '|');

test('the card shows the mapped text only, never the raw banner (VW-LC-5, 10, 11, 17)', async () => {
  const html = await draw({ preparing: BANNER, downloading: null });
  assert.match(html, /role="status"/);
  assert.match(html, /aria-live="polite"/);
  assert.equal((html.match(/aria-live/g) || []).length, 1, 'aria-live on the wrapper only');
  assert.match(html, /role="progressbar"/);
  assert.match(html, /aria-label="Setting the game up"/);
  assert.doesNotMatch(html, /aria-value(now|min|max)/);
  assert.match(html, /<[^>]*class="[^"]*status[^"]*"[^>]*>Setting up Windows components for this game</);
  assert.match(html, /<[^>]*class="[^"]*note[^"]*"[^>]*>The first time can take a few minutes\.</);
  assert.doesNotMatch(html, /sha256|WINEARCH|8f28985b/);
  assert.match(text(html), /Setting the game up…/);
});

test('a 200-character unbreakable line shows the generic string (VW-LC-6)', async () => {
  const html = await draw({ preparing: 'A'.repeat(200), downloading: null });
  assert.match(html, />Getting things ready</);
  assert.doesNotMatch(html, /AAAAAAAAAA/);
});

test('"Starting" and nothing keep the card hidden (VW-LC-9)', async () => {
  assert.doesNotMatch(await draw({ preparing: 'Starting', downloading: null }), /Setting the game up/);
  assert.doesNotMatch(await draw({ preparing: null, downloading: null }), /Setting the game up/);
});

// Round 2 (Designer ruling): widths read from the CSS source, since a server-side render has no layout.
// VW-LC-3 (350 at 1280, 260 at 300), VW-LC-3b (download card stays 350: 320 content + padding + border).
const css = readFileSync(new URL('../components/DownloadBanner.svelte', import.meta.url), 'utf8');
const rule = (sel) => css.match(new RegExp(`^\\s*${sel.replace(/[.]/g, '\\.')}\\s*\\{([^}]*)\\}`, 'm'))?.[1] ?? '';

test('the setup card is min(350px, 100vw - 40px) and border-box, on .banner.prep only (VW-LC-3)', () => {
  const prep = rule('.banner.prep');
  assert.match(prep, /width:\s*min\(350px,\s*calc\(100vw - 40px\)\)/);
  assert.match(prep, /box-sizing:\s*border-box/);
  assert.doesNotMatch(css, /640px/);
});

test('the shared .banner keeps width 320px content-box so the download card stays 350 px outer (VW-LC-3b)', () => {
  const banner = rule('.banner');
  assert.match(banner, /width:\s*320px/);
  assert.doesNotMatch(banner, /box-sizing/);
});

test('the raw line is rendered nowhere in the card source', () => {
  assert.doesNotMatch(css, /\{app\.preparing\}/);
});
