// UI-32: the shelf drawn on the server side of Vite (no DOM, no jsdom), in the style of pcwizard.render.test.js, plus
// reads of the wiring that only a real page could otherwise show. Events (pointer, keys) are covered by the ui-shots
// scenario home:drag; this file holds what a render and the source can prove.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

const here = (f) => fileURLToPath(new URL(f, import.meta.url));
const games = (n) => Array.from({ length: n }, (_, i) => ({ system: 'snes', title: `Game ${i}`, path: `/roms/g${i}.sfc`, favorite: false, blocked: null, last_played: 0, added_at: 0 }));
const tilesIn = (html) => [...html.matchAll(/data-tile="(\d+)"/g)].map((m) => +m[1]);

async function draw(cases) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const Shelf = (await vite.ssrLoadModule('/src/components/home/Shelf.svelte')).default;
    const noop = () => {};
    return cases.map((props) => render(Shelf, { props: { covers: {}, onpick: noop, onplay: noop, oncontext: noop, onstep: noop, u: 1, ...props } }).body);
  } finally {
    await vite.close();
  }
}

test('the shelf draws at rest: 41 tiles of 1000 (20 each side), the track transform is the resting one plus 0px, no drag marks', async () => {
  const [html] = await draw([{ list: games(1000), cur: 500 }]);
  const t = tilesIn(html);
  assert.equal(t.length, 41);
  assert.equal(Math.min(...t), 480);
  assert.equal(Math.max(...t), 520);
  assert.match(html, /transform: translateX\(calc\(-105980 \* var\(--u\) \+ 0px\)\)/);
  assert.doesNotMatch(html, /data-dragging/);
  assert.doesNotMatch(html, /class="[^"]*\bdragging\b/);
});

test('the grab cursor class is there with 2 or more tiles and absent with 1 or 0 (VD35, VD37)', async () => {
  const [two, one, none] = await draw([{ list: games(2), cur: 0 }, { list: games(1), cur: 0 }, { list: [], cur: 0 }]);
  assert.match(two, /class="shelf[^"]*\bgrab\b/);
  assert.doesNotMatch(one, /\bgrab\b/);
  assert.doesNotMatch(none, /\bgrab\b/);
  assert.equal(tilesIn(one).length, 1);
  assert.equal(tilesIn(none).length, 0);
});

test('the window at the first tile and at the end is clipped, never more than 41', async () => {
  const [a, b] = await draw([{ list: games(1000), cur: 0 }, { list: games(1000), cur: 999 }]);
  assert.equal(tilesIn(a).length, 21);
  assert.equal(tilesIn(b).length, 21);
});

test('while dragging the window follows the view tile, not the current one, and stays under 60 (DRG20)', async () => {
  const [html] = await draw([{ list: games(1000), cur: 10, view: 700 }]);
  const t = tilesIn(html);
  assert.ok(t.includes(700));
  assert.ok(!t.includes(10));
  assert.ok(t.length <= 60, `${t.length} tiles`);
  assert.ok(t.includes(700 + 20) && t.includes(700 - 20), 'the same 20 on each side as at rest: nothing mounts at the first drag frame');
  assert.equal(t.length, 41);
});

test('the shelf adds no child, text, title or label for the drag (VD39)', async () => {
  const [html] = await draw([{ list: games(3), cur: 0 }]);
  assert.doesNotMatch(html, /drag|Drag/);
  assert.equal([...html.matchAll(/class="track/g)].length, 1);
});

// ---- reads of the wiring ------------------------------------------------------------------------------------------
const shelf = readFileSync(here('./Shelf.svelte'), 'utf8');
const tile = readFileSync(here('./Tile.svelte'), 'utf8');
const home = readFileSync(here('../Home.svelte'), 'utf8');
const infoBlock = readFileSync(here('./InfoBlock.svelte'), 'utf8');

test('Shelf: the strip does not scroll, select or ghost-drag; touch hands the move to the script (DRG5, VD10, DRG28)', () => {
  assert.match(shelf, /touch-action:\s*none/);
  assert.match(shelf, /user-select:\s*none/);
  assert.match(shelf, /-webkit-user-select:\s*none/);
  assert.match(shelf, /ondragstart=/);
});

test('Shelf: the cursor is grab on the shelf and its tiles, grabbing everywhere while data-dragging is set (DRG18, DRG19)', () => {
  assert.match(shelf, /cursor:\s*grab/);
  assert.match(shelf, /:root\[data-dragging\][^{]*\{[^}]*cursor:\s*grabbing\s*!important/);
});

test('Shelf: nothing is captured at the press, only after the threshold; the window gets the nets (design 4, 6, 8)', () => {
  const down = /function onpointerdown[\s\S]*?\n  }/.exec(shelf)?.[0] ?? '';
  assert.ok(down.length > 50, 'onpointerdown found');
  assert.doesNotMatch(down, /setPointerCapture|preventDefault/);
  for (const ev of ['pointermove', 'pointerup', 'pointercancel', 'blur', 'visibilitychange', 'keydown']) assert.match(shelf, new RegExp(`'${ev}'`), ev);
  assert.match(shelf, /requestAnimationFrame/);
  assert.match(shelf, /buffer:\s*SHELF_BUFFER/);
  assert.doesNotMatch(shelf, /view === null \?/, 'the same buffer at rest and while dragging');
  assert.match(shelf, /e\.buttons\s*===\s*0/);
  assert.match(shelf, /e\.key === 'Escape'[\s\S]{0,120}preventDefault[\s\S]{0,60}stopPropagation/);
});

test('Shelf: the click after a drag is swallowed only for a real click within 250 ms (design 10)', () => {
  assert.match(shelf, /onclickcapture/);
  assert.match(shelf, /e\.detail\s*>\s*0/);
  assert.match(shelf, /250/);
});

test('Shelf: the end of a drag asks for one pick at most, and removes the root mark on teardown (DRG14, DRG24)', () => {
  assert.match(shelf, /result\.changed/);
  assert.match(shelf, /onrefocus/);
  assert.match(shelf, /delete document\.documentElement\.dataset\.dragging/);
  assert.match(shelf, /\$effect\(\(\) => \(\) =>|return \(\) => \{[\s\S]{0,200}dataset\.dragging/);
});

test('Tile: hover and pressed looks are suspended while a drag is on (VD12), the tile cannot be hit by it', () => {
  assert.match(tile, /:root\[data-dragging\]/);
  assert.match(tile, /pointer-events:\s*none/);
});

test('Home: the cover effect and the pad follow the drag (design 5, 6)', () => {
  assert.match(home, /view \?\? cur/);
  assert.match(home, /if \(dragging\) return true/);
  assert.match(home, /bind:dragging/);
  assert.match(home, /bind:view/);
  assert.match(home, /locked=\{overlay\}/);
  assert.match(home, /onrefocus=\{focusTile\}/);
});

// ---- UI-39: the fixed selection frame ------------------------------------------------------------------------------
test('UI-39-VF1: exactly one frame, outside the moving track, aria-hidden, at rest and with a drag view', async () => {
  const [rest, dragged, two] = await draw([{ list: games(30), cur: 5 }, { list: games(30), cur: 5, view: 9 }, { list: games(2), cur: 1 }]);
  for (const html of [rest, dragged, two]) {
    assert.equal([...html.matchAll(/data-frame/g)].length, 1);
    const track = html.indexOf('class="track');
    const frame = html.indexOf('data-frame');
    assert.ok(frame > track, 'the frame comes after the track');
    // the track div is closed before the frame starts: count open and close divs between the two
    const between = html.slice(track, frame);
    assert.ok((between.match(/<\/div>/g) ?? []).length > (between.match(/<div/g) ?? []).length - 1, 'the frame is not inside the track');
    assert.match(html.slice(frame - 40, frame + 60), /aria-hidden="true"/);
  }
});

test('UI-39-VF1-VF2-VF12-VF18: the frame is the only ring (tile has no focus ring), same ring maths and box as the tile, forced-colors outline', () => {
  assert.doesNotMatch(tile, /:focus[^{]*\{[^}]*box-shadow/);
  assert.doesNotMatch(tile, /data-input/);
  assert.match(tile, /outline:\s*none/);
  assert.match(shelf, /\.frame\s*\{[^}]*box-shadow:[^;]*var\(--gap\)[^;]*var\(--bg\)[^;]*var\(--ring\)[^;]*var\(--accent\)/);
  assert.match(shelf, /\.frame\s*\{[^}]*width:\s*calc\(var\(--tile\) \* var\(--u\)\)/);
  assert.match(shelf, /\.frame\s*\{[^}]*transform:\s*scale\(var\(--focus-scale\)\)/);
  assert.match(shelf, /\.frame\s*\{[^}]*pointer-events:\s*none/);
  assert.match(shelf, /@media \(forced-colors: active\)[\s\S]*\.frame[\s\S]*outline:\s*3px solid Highlight/);
  assert.doesNotMatch(shelf, /\.frame[^{]*\{[^}]*transition/);
  assert.doesNotMatch(shelf, /data-input[^}]*\.frame|\.frame[^{]*:focus-within/, 'the frame does not depend on the input mode');
});

test('UI-39: the current tile is aria-current', async () => {
  const [html] = await draw([{ list: games(3), cur: 1 }]);
  assert.equal([...html.matchAll(/aria-current="true"/g)].length, 1);
  assert.match(html, /data-tile="1"[^>]*aria-current="true"|aria-current="true"[^>]*data-tile="1"/);
});

// ---- UI-39: lit and dimmed tiles, the tile that grows -------------------------------------------------------------
const classOf = (html, i) => new RegExp(`<button class="([^"]*)"[^>]*data-tile="${i}"`).exec(html)?.[1].split(/\s+/) ?? [];

test('UI-39-VF3-VF14: at rest the current tile is lit and grown, every other tile is neither; with a drag view the view tile is lit, nobody is grown', async () => {
  const [rest, viewed] = await draw([{ list: games(30), cur: 5 }, { list: games(30), cur: 5, view: 9 }]);
  assert.ok(classOf(rest, 5).includes('lit') && classOf(rest, 5).includes('grow') && classOf(rest, 5).includes('current'));
  for (const i of [3, 4, 6, 7]) assert.ok(!classOf(rest, i).includes('lit') && !classOf(rest, i).includes('grow'), `tile ${i}`);
  assert.equal([...rest.matchAll(/\blit\b/g)].length, 1);
  // the view is only ever set while a drag runs; the start tile stays `current` (tab stop, z-index) but is not lit
  assert.ok(classOf(viewed, 9).includes('lit'));
  assert.ok(!classOf(viewed, 5).includes('lit') && classOf(viewed, 5).includes('current'));
});

test('UI-39-VF3: the dimming is a black overlay whose opacity is switched: no filter on tiles at rest, no tile opacity, the chip stays above it', () => {
  assert.match(tile, /\.tile::after\s*\{[^}]*content:\s*''[^}]*background:\s*#000[^}]*opacity:\s*\.22[^}]*pointer-events:\s*none/);
  assert.match(tile, /\.tile::after\s*\{[^}]*z-index:\s*0/);
  assert.match(tile, /\.tile::after\s*\{[^}]*transition:\s*opacity \.2s/);
  assert.match(tile, /\.tile\.lit::after[^{]*\{[^}]*opacity:\s*0/);
  assert.match(tile, /\.tile:not\(\.lit\):hover::after\s*\{[^}]*opacity:\s*0/);
  assert.doesNotMatch(tile, /brightness\(\.78\)|opacity:\s*\.78/);
  assert.match(tile, /\.chip\s*\{[^}]*z-index:\s*1/);
  // the only filter left is the short pressed look (V29)
  assert.deepEqual([...tile.matchAll(/filter:\s*([^;]+);/g)].map((m) => m[1]), ['brightness(.85)', 'none']);
});

test('UI-39-VF10: reduced motion and the calm class already zero every transition inside Home, pseudo-elements included', () => {
  assert.match(home, /\.home\.calm :global\(\*::after\)[^}]*transition:\s*none !important/);
  assert.match(home, /prefers-reduced-motion: reduce\)[^}]*\.home :global\(\*::after\)[^}]*transition:\s*none !important/);
});

test('UI-39-VF13: the start tile shrinks while dragging: Tile gets `grow`, Shelf passes it as current and not dragging', () => {
  assert.match(shelf, /grow=\{t\.index === cur && !drag\}/);
  assert.match(shelf, /lit=\{t\.index === \(view \?\? cur\)\}/);
  assert.match(tile, /\.tile\.grow\s*\{[^}]*--s:\s*var\(--focus-scale/);
  assert.doesNotMatch(tile, /\.tile\.current\s*\{[^}]*--s/);
});

test('UI-39-VF14-VF15: the caption follows `view ?? cur`; hero, Play, panel, rest timer and slots keep reading the start game', () => {
  assert.match(home, /const capGame = \$derived\(view != null \? \(list\[view\] \?\? game\) : game\)/);
  assert.match(home, /captionLine\(capGame, \{ systemName: sysName\(capGame\.system\) \}\)/);
  assert.match(home, /<InfoBlock[^>]*title=\{capGame\.title\}[^>]*line=\{capLine\}/);
  const code = home.slice(0, home.indexOf('</script>'));
  assert.equal([...code.matchAll(/\bview\b/g)].length, [...code.matchAll(/(?:\bview\b)/g)].length);
  for (const [name, re] of [['rest', /let rest[^\n]*|const g = game;/], ['info', /const info = \$derived\([^\n]*/], ['action', /const action = \$derived\([^\n]*/]]) {
    assert.doesNotMatch(re.exec(code)?.[0] ?? '', /\bview\b/, name);
  }
  assert.match(infoBlock, /title = game\.title, line = info\.infoLine/);
  assert.match(infoBlock, /<h2 title=\{title\}>\{title\}<\/h2>[\s\S]*<p>\{line\}<\/p>/);
  assert.doesNotMatch(infoBlock, /transition|animation/);
});
