// The rail's tooltip: text, position and timing rules (UI-03 / UI-05, docs/work/design/UI-03/screen-spec.md section 4).
// Pure functions; Sidebar.svelte owns the element and the events.

/** Pointer: the tooltip appears this long after the pointer rests on an item. */
export const TIP_DELAY = 400;
/** A neighbouring item shows its tooltip at once while one is shown or within this long of one hiding. */
export const TIP_GRACE = 300;
/** Distance from the rail's right edge to the tooltip. */
export const TIP_GAP = 8;
/** The tooltip stays this far inside the window. */
export const TIP_MARGIN = 8;

/** "32 games", "1 game", "0 games". */
export const plural = (n) => `${n} game${n === 1 ? '' : 's'}`;

/** "Nintendo 64 · 32 games", with an optional last note ("no core"). */
export const tipLabel = (name, count, note = '') => `${name} · ${plural(count)}${note ? ` · ${note}` : ''}`;

/** The name (bright) and the rest, from the first " · " on (dim). */
export function splitTip(text) {
  const i = text.indexOf(' · ');
  return i < 0 ? { name: text, rest: '' } : { name: text.slice(0, i), rest: text.slice(i) };
}

/**
 * Where the tooltip goes: left = rail right edge + 8, vertically centred on the item's box, then kept 8 px inside the window.
 * `item` has top and bottom (viewport px); w and h are the tooltip's size.
 */
export function tipPlace({ item, railRight, w, h, vw, vh }) {
  const left = Math.max(TIP_MARGIN, Math.min(railRight + TIP_GAP, vw - TIP_MARGIN - w));
  const centre = (item.top + item.bottom) / 2;
  const top = Math.max(TIP_MARGIN, Math.min(centre - h / 2, vh - TIP_MARGIN - h));
  return { left, top };
}

/** How long to wait before showing: the keyboard never waits; a pointer waits unless a tooltip is up or just went away. */
export function tipDelay({ via, visible, hiddenAt, now }) {
  if (via === 'focus' || visible || now - hiddenAt < TIP_GRACE) return 0;
  return TIP_DELAY;
}

/** The part of an item its scroll container shows: its box cut by the container's box (the whole box without a container). */
export function visiblePart(item, container) {
  if (!container) return item;
  return {
    left: Math.max(item.left, container.left),
    right: Math.min(item.right, container.right),
    top: Math.max(item.top, container.top),
    bottom: Math.min(item.bottom, container.bottom),
  };
}
