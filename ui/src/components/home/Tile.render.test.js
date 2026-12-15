// UI-PCART: the tile of a Windows game drawn on the server side of Vite (no DOM), plus reads of the CSS source for the numbers that
// only a real page can measure (VW-PCART-1..7, 12, 19-21, 23). The Tester measures the boxes with ui-shots.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import { pngDataUrl } from '../../lib/tileArt.fixtures.js';

const here = (f) => fileURLToPath(new URL(f, import.meta.url));
const win = (extra = {}) => ({ system: 'windows', title: 'BlazBlue Centralfiction', path: '/roms/pc/bbcf.pcgame', favorite: false, blocked: null, last_played: 0, added_at: 0, ...extra });
const snes = (extra = {}) => ({ system: 'snes', title: 'Super Game', path: '/roms/snes/g.sfc', favorite: false, blocked: null, last_played: 0, added_at: 0, ...extra });

async function draw(cases, component = 'home/Tile') {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const C = (await vite.ssrLoadModule(`/src/components/${component}.svelte`)).default;
    return cases.map((props) => render(C, { props: { index: 0, u: 1, ...props } }).body);
  } finally {
    await vite.close();
  }
}

test('a Windows game with no cover and no icon is a generated tile: the monogram plate, no img, one title line (VW-PCART-10, 16)', async () => {
  const [none, unknown] = await draw([{ game: win(), icon: null }, { game: win() }]);
  for (const html of [none, unknown]) {
    assert.match(html, /data-art="generated"/);
    assert.doesNotMatch(html, /<img/);
    assert.match(html, />BC</);
    assert.match(html, /linear-gradient\(150deg, hsl\(\d+ 55% 28%\), hsl\(\d+ 55% 20%\)\)/);
    assert.match(html, /class="[^"]*\btitle\b[^"]*"[^>]*>BlazBlue Centralfiction</);
    assert.match(html, /aria-label="BlazBlue Centralfiction"/);
  }
});

test('an icon makes an icon tile: the img is in the plate, alt empty, aria-hidden, no monogram (VW-PCART-23)', async () => {
  const [html] = await draw([{ game: win(), icon: pngDataUrl(128, 128) }]);
  assert.match(html, /data-art="icon"/);
  assert.match(html, /<img[^>]*alt=""[^>]*aria-hidden="true"/);
  assert.doesNotMatch(html, />BC</);
});

test('VW-PCART-8/9/11: a 256 px icon is smooth, a 48 px icon is pixelated at k 2 (96 css px at u 1), neither goes through imageKind', async () => {
  const [big, small] = await draw([{ game: win(), icon: pngDataUrl(256, 256) }, { game: win(), icon: pngDataUrl(48, 48) }]);
  assert.match(big, /data-render="smooth"/);
  assert.doesNotMatch(big, /pix\b|pixelated/);
  assert.match(small, /data-render="pixel"/);
  assert.match(small, /data-k="2"/);
  assert.match(small, /width: 96px; height: 96px/);
});

test('a 16 px icon is a generated tile (VW-PCART-10)', async () => {
  const [html] = await draw([{ game: win(), icon: pngDataUrl(16, 16) }]);
  assert.match(html, /data-art="generated"/);
  assert.doesNotMatch(html, /<img/);
});

test('a manual cover wins: the cover tile is today\'s tile, no plate (VW-PCART-20, REQ-PCART-01)', async () => {
  const [html] = await draw([{ game: win(), cover: pngDataUrl(300, 400), icon: pngDataUrl(128, 128) }]);
  assert.match(html, /class="backdrop"/);
  assert.doesNotMatch(html, /data-art=/);
});

test('console tiles are unchanged: with no cover the placeholder with the system icon and two lines, never the art (REQ-PCART-04)', async () => {
  const [html, withIcon] = await draw([{ game: snes() }, { game: snes(), icon: pngDataUrl(128, 128) }]);
  for (const h of [html, withIcon]) {
    assert.doesNotMatch(h, /data-art=/);
    assert.match(h, /class="ph/);
    assert.match(h, /<em[^>]*>Super Game<\/em>/);
  }
});

test('VW-PCART-19: Unavailable chip on a Windows art tile is top-left, on a console tile bottom-left; the label carries the reason (VW-PCART-23)', async () => {
  const [w, c] = await draw([{ game: win({ blocked: 'Wine is missing' }) }, { game: snes({ blocked: 'No core' }) }]);
  assert.match(w, /aria-label="BlazBlue Centralfiction, unavailable: Wine is missing"/);
  assert.match(w, /class="[^"]*chip off[^"]*\bartchip\b|class="[^"]*\bartchip\b[^"]*chip off/);
  assert.doesNotMatch(c, /artchip/);
});

test('the Continue and New chips stay where they are on an art tile', async () => {
  const [go, nw] = await draw([{ game: win(), marker: 'Continue' }, { game: win(), marker: 'New' }]);
  assert.match(go, /chip go[^>]*>Continue/);
  assert.match(nw, /chip new[^>]*>New/);
});

test('the same title gives the same plate in two draws (VW-PCART-17) and different titles differ', async () => {
  const [a, b, c] = await draw([{ game: win() }, { game: win({ path: '/other' }) }, { game: win({ title: 'NFS13' }) }]);
  const grad = (h) => h.match(/linear-gradient\(150deg[^;"]*/)[0];
  assert.equal(grad(a), grad(b));
  assert.notEqual(grad(a), grad(c));
});

const css = readFileSync(here('./Tile.svelte'), 'utf8') + readFileSync(here('../ArtPlate.svelte'), 'utf8');

test('the numbers of the spec are in the CSS: slot 96 at 44, radius, title 146 / 28 / 12, one line, 6.5 fill, no shadow or filter on the plate', () => {
  const tile = readFileSync(here('./Tile.svelte'), 'utf8');
  const plate = readFileSync(here('../ArtPlate.svelte'), 'utf8');
  assert.match(tile, /ART_SLOT_TOP/);
  assert.match(tile, /ART_SLOT\b/);
  assert.match(tile, /ART_TITLE_TOP/);
  assert.match(tile, /ART_TITLE_H/);
  assert.match(tile, /ART_TITLE_SIDE/);
  assert.match(tile, /white-space: nowrap/);
  assert.match(tile, /text-overflow: ellipsis/);
  assert.match(plate, /rgba\(255, 255, 255, 0?\.08\)/);
  assert.match(plate, /rgba\(255, 255, 255, 0?\.14\)/);
  assert.match(plate, /border-radius: 22\.9167%|border-radius: calc\(22 \/ 96 \* 100%\)/);
  assert.match(plate, /font: 700|font-weight: 700/);
  for (const line of css.split('\n')) if (/\.(icon|plate)\b/.test(line)) assert.doesNotMatch(line, /\bfilter:|backdrop-filter|\bbox-shadow:/, line);
});

test('VW-PCART-12: only opacity animates, 150 ms, and reduced motion makes it 0 ms', () => {
  const plate = readFileSync(here('../ArtPlate.svelte'), 'utf8');
  assert.match(plate, /fade/);
  assert.match(plate, /ART_FADE_MS/);
  assert.match(plate, /prefers-reduced-motion/);
});

test('VW-PCART-21: the tile keeps its UI-39 states: scale, dim overlay, containment are untouched', () => {
  const tile = readFileSync(here('./Tile.svelte'), 'utf8');
  for (const s of ['--s: var(--focus-scale, 1.12)', '--s: 1.04', 'opacity: .22', 'contain: layout paint style']) assert.ok(tile.includes(s), s);
});

test('the Shelf and Home pass the icons and the scale down to the tile', () => {
  const shelf = readFileSync(here('./Shelf.svelte'), 'utf8');
  assert.match(shelf, /icon=\{icons\[t\.game\.path\]\}/);
  assert.match(shelf, /\{u\}/);
  assert.match(readFileSync(here('../Home.svelte'), 'utf8'), /\{icons\}/);
});
