// The documentation screens of scripts/ui-shots.mjs (DOCREF-RESHOOT-1; the pictures of docs/03-design/UI.md):
//   home:empty       Home with no games: the Welcome, as at the first start (mock `#empty`), its first button focused;
//   cores, controls  the Cores & BIOS and Controls pages at the top, with the sidebar, the pointer parked away.
// Real page, mock backend, headless Chrome. Each checks what the picture must show before it is taken.
import { boxesOverlap } from './ui-shots.lib.mjs';
import { WELCOME } from '../ui/src/lib/welcome.js';
import { HOME_ROW_LABEL } from '../ui/src/lib/shellNav.js';

/** What each page scenario wants: its heading, the sidebar tile that is lit, and the cards that show it has loaded. */
const PAGES = {
  cores: { heading: 'Cores & BIOS', tile: 'Cores', blocks: 'section.page .cards article' },
  controls: { heading: 'Controls', tile: 'Controls', blocks: 'section.page .players article, section.page .pads .pad, section.page .card.map' },
};

/** Problems of the Welcome from { win, title, asides, focusFirst, boxes: [{ what, left, top, right, bottom }] } (title first, then the buttons); [] when it is fine. */
export function homeEmptyProblems(m) {
  const bad = [];
  if (m.title !== WELCOME.titleFirst) bad.push(`the title is "${m.title}" (wanted "${WELCOME.titleFirst}")`);
  if (m.asides) bad.push('the sidebar is on screen with the Welcome');
  if (!m.focusFirst) bad.push('the focus is not on the first Welcome button');
  if (m.boxes.length < 2) bad.push('the Welcome has no buttons');
  for (const b of m.boxes) if (b.left < 0 || b.top < 0 || b.right > m.win.width || b.bottom > m.win.height) bad.push(`"${b.what}" is cut by the window`);
  m.boxes.forEach((a, i) => m.boxes.slice(i + 1).forEach((b) => boxesOverlap(a, b) && bad.push(`"${a.what}" and "${b.what}" overlap`)));
  return bad;
}

/**
 * The mock leaves `renderer_ready` out of its 2D systems; the backend sends `!hardware` (crates/core/src/model.rs), so without
 * it Cores & BIOS would call the Neo Geo "3D not supported yet". Installed at document start: a missing field reads true, and
 * the mock's one 3D system keeps its own false. Not enumerable, so nothing else sees it.
 */
export const RENDERER_DEFAULT = `Object.defineProperty(Object.prototype, 'renderer_ready', { value: true, writable: true, configurable: true, enumerable: false });`;

/** Problems of a page with the sidebar from { heading, wanted, homeRow, activeTile, tile, blocks, overflowX, statuses? }; [] when it is fine. */
export function pageProblems(m) {
  const bad = [];
  if (m.heading !== m.wanted) bad.push(`the page heading is "${m.heading}" (wanted "${m.wanted}")`);
  if (m.homeRow !== HOME_ROW_LABEL) bad.push(`the sidebar has no "${HOME_ROW_LABEL}" row`);
  if (m.activeTile !== m.tile) bad.push(`the lit sidebar tile is "${m.activeTile}" (wanted "${m.tile}")`);
  if (!m.blocks) bad.push('the page has no content cards');
  if (m.overflowX > 0) bad.push(`the page scrolls sideways by ${m.overflowX} px`);
  if (m.statuses?.some((s) => s.includes('3D not supported'))) bad.push('a 2D system reads "3D not supported yet"');
  return bad;
}

const parkPointer = (page, size) => page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: size.w - 4, y: size.h - 4 });

export async function runHomeEmpty(page, size, waitFor) {
  await waitFor(page, `!!document.querySelector('section.home[data-state="empty"] [data-zone="welcome"]')`, 'the Welcome on Home');
  await waitFor(page, `!!document.activeElement?.closest('[data-zone="welcome"]')`, 'the focus on a Welcome button');
  await page.evaluate(`document.fonts.ready.then(() => true)`);
  const m = await page.evaluate(`(() => {
    const box = (e, what) => { const b = e.getBoundingClientRect(); return { what, left: b.left, top: b.top, right: b.right, bottom: b.bottom }; };
    const h = document.querySelector('section.home .empty h1');
    const buttons = [...document.querySelectorAll('section.home [data-zone="welcome"]')];
    return { win: { width: innerWidth, height: innerHeight }, title: h?.textContent.trim() ?? null, asides: document.querySelectorAll('aside').length,
      focusFirst: document.activeElement === buttons[0], boxes: [...(h ? [box(h, 'title')] : []), ...buttons.map((b) => box(b, b.textContent.trim()))] };
  })()`);
  const bad = homeEmptyProblems(m);
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${size.w}x${size.h}: the Welcome of an empty library, ${m.boxes.length - 1} buttons, the first one focused)`;
}

export async function runPage(page, sc, size, waitFor) {
  const want = PAGES[sc.tab];
  await waitFor(page, `document.querySelectorAll(${JSON.stringify(want.blocks)}).length > 0`, `the content of ${want.heading}`);
  await parkPointer(page, size);
  await page.evaluate(`document.fonts.ready.then(() => true)`);
  const m = await page.evaluate(`(() => {
    const text = (s) => document.querySelector(s)?.textContent.trim() ?? null;
    const p = document.querySelector('section.page');
    return { heading: text('section.page h1'), homeRow: text('aside .homerow'), activeTile: text('aside .tile.active'),
      blocks: document.querySelectorAll(${JSON.stringify(want.blocks)}).length, overflowX: p ? p.scrollWidth - p.clientWidth : 0,
      statuses: [...document.querySelectorAll('section.page .cards article:not(.off) .status')].map((e) => e.textContent.trim()) };
  })()`);
  const bad = pageProblems({ ...m, wanted: want.heading, tile: want.tile });
  if (bad.length) throw new Error(bad.join('; '));
  return ` (${want.heading}: the top of the page, ${m.blocks} cards, the sidebar with its Home row)`;
}
