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
