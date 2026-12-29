// SEC-AUDIT-1.3: a data notice drawn by the message card on the server side of Vite (no DOM). Places, sizes, keys and colours are
// measured by the ui-shots scenarios library:data-*, home:data-* and home:data-empty*.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';

const CARD = { key: 'L1:1', title: 'A title', body: 'A body.', label: 'library.json', show: '/x/library.json', mono: true };
const noop = () => {};

async function draw(cases) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const C = (await vite.ssrLoadModule('/src/components/QuickExitCard.svelte')).default;
    return cases.map((props) => render(C, { props: { qx: null, ondismiss: noop, onreveal: noop, ...props } }).body);
  } finally {
    await vite.close();
  }
}
const text = (html) => html.replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const buttons = (html) => [...html.matchAll(/<button([^>]*)>([^<]*)/g)].map((m) => /aria-label="([^"]*)"/.exec(m[1])?.[1] ?? m[2]);

test('a data notice: title, body, label and "Show in folder", then X; a polite status that takes no focus', async () => {
  const [row, bare, empty] = await draw([
    { data: CARD },
    { data: { ...CARD, label: '', show: null, mono: false } },
    { data: CARD, home: true, floor: 400 },
  ]);
  assert.equal(text(row), 'A title A body. library.json Show in folder ✕');
  assert.deepEqual(buttons(row), ['Show in folder', 'Dismiss']);
  assert.match(row, /class="[^"]*loglabel[^"]*mono/);
  assert.match(row, /role="status"[^>]*aria-live="polite"/);
  assert.doesNotMatch(row, /autofocus|tabindex/);
  assert.equal(text(bare), 'A title A body. ✕');
  assert.deepEqual(buttons(bare), ['Dismiss']);
  assert.match(empty, /class="qx[^"]* he/);
  assert.match(empty, /--he-floor: ?400px/);
  assert.doesNotMatch(row, /class="qx[^"]* he/);
});
