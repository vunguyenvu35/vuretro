// UI-PCART: the plate on its own (one rule for every place that shows a Windows game's picture, screen-spec 6).
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';
import { pngDataUrl } from '../lib/tileArt.fixtures.js';

async function draw(cases) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const C = (await vite.ssrLoadModule('/src/components/ArtPlate.svelte')).default;
    return cases.map((props) => render(C, { props }).body);
  } finally {
    await vite.close();
  }
}

test('VW-PCART-9 at a 2x display: 32 px -> k 6, 48 px -> k 4, 64 px -> k 3, all whole device pixels', async () => {
  const [a, b, c] = await draw([32, 48, 64].map((n) => ({ title: 'T', icon: pngDataUrl(n, n), side: 96, dpr: 2 })));
  assert.match(a, /data-k="6"/);
  assert.match(b, /data-k="4"/);
  assert.match(c, /data-k="3"/);
  assert.match(a, /width: 96px; height: 96px/);
});

test('a measured side that is not known yet gives a smooth contained icon', async () => {
  const [html] = await draw([{ title: 'T', icon: pngDataUrl(48, 48), side: 0 }]);
  assert.match(html, /data-render="smooth"/);
});

test('the monogram of the Windows icon (empty title) and of an emoji title', async () => {
  const [empty, emoji] = await draw([{ title: '' }, { title: '🎮 Night' }]);
  assert.match(empty, /data-initials="windows"/);
  assert.match(empty, /<svg/);
  assert.match(emoji, />🎮</);
});

test('the plate is hidden from assistive tools (VW-PCART-23)', async () => {
  const [html] = await draw([{ title: 'T' }]);
  assert.match(html, /aria-hidden="true"/);
});

test('VW-PCART-25: a 64 px icon in a 28.6 px plate is drawn smooth, with no fixed pixel size (CSS contains it, aspect kept)', async () => {
  const [html] = await draw([{ title: 'T', icon: pngDataUrl(64, 40), side: 28.6, dpr: 1 }]);
  assert.match(html, /data-render="smooth"/);
  assert.doesNotMatch(html, /width: \d/);
  assert.doesNotMatch(html, /class="pixel/);
});
