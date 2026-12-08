// Where a menu opened from a button goes (R19). `openMenu` places a menu at the pointer, which is
// (0, 0) when the button was pressed with Enter or the pad's A; this anchors it to the button.

/**
 * The anchor for a menu opened from the element whose rectangle is `rect`: `x`, `y` is the point
 * just under the button's left edge (the menu's own clamping keeps it inside the window);
 * `top` and `bottom` tell a menu that prefers to open above the button where the button is.
 */
export function anchorFor(rect) {
  const left = rect?.left ?? rect?.x ?? 0;
  const top = rect?.top ?? rect?.y ?? 0;
  const bottom = rect?.bottom ?? top + (rect?.height ?? 0);
  return { x: left, y: bottom, top, bottom };
}

/**
 * Where a menu of size `menu` goes in a window of size `win` (R19). `at` is `{ anchor, x, y }`: the
 * pointer point for a right-click (no anchor), or `ctx`'s `x`, `y` and the button's `anchor` { top, bottom }.
 *
 * - No anchor: today's clamp, unchanged: `x` and `y` kept `pad` inside the window.
 * - With an anchor: below the button (`y = anchor.bottom + 4`) when the whole menu fits under it within
 *   `win.height - pad`, else above (`y = anchor.top - 4 - height`) when it fits there; the button is never covered.
 *   Fits neither side: the side with more room, with `maxHeight` set to that room (the menu scrolls).
 *   `prevAbove` (the side of the last placement, when the menu is placed again after it grew) is tried first,
 *   so a menu does not jump from one side to the other while it still fits where it was.
 * - `x` is kept in `[pad, win.width - menu.width - pad]`.
 *
 * Returns `{ x, y, above, maxHeight }`; `maxHeight` is `null` unless the menu has to be capped.
 */
export function placeMenu({ anchor, x, y }, menu, win, pad = 20, prevAbove) {
  const px = Math.max(pad, Math.min(x, win.width - menu.width - pad));
  if (!anchor) return { x: px, y: Math.max(pad, Math.min(y, win.height - menu.height - pad)), above: false, maxHeight: null };
  const gap = 4;
  const below = anchor.bottom + gap;
  const roomBelow = Math.max(0, win.height - pad - below);
  const roomAbove = Math.max(0, anchor.top - gap - pad);
  const fits = { below: menu.height <= roomBelow, above: menu.height <= roomAbove };
  const order = prevAbove ? ['above', 'below'] : ['below', 'above'];
  const side = order.find((s) => fits[s]);
  if (side === 'below') return { x: px, y: below, above: false, maxHeight: null };
  if (side === 'above') return { x: px, y: anchor.top - gap - menu.height, above: true, maxHeight: null };
  if (roomAbove > roomBelow) return { x: px, y: anchor.top - gap - roomAbove, above: true, maxHeight: roomAbove };
  return { x: px, y: below, above: false, maxHeight: roomBelow };
}
