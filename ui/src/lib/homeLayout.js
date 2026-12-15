// The numbers of Home's layout that are code, not CSS (screen-spec 3.1, 3.2): the one scale `--u`, the tile size and
// pitch, the part of the shelf that exists in the DOM (R14), and how wheel and swipe step the focus (R49). Pure.

/** Tile edge and the distance between neighbouring tiles, in design pixels at 1080p (V14, V15). */
export const TILE = 184;
export const PITCH = 212;
/** The shelf band (20 above and below the tile) and where the caption starts below the shelf top (80), in design pixels. */
export const BAND = 20 + TILE + 20;
export const CAPTION_TOP = 80 + BAND + 16;
/** The enlarged look of the tile in the frame (V16). */
export const FOCUS_SCALE = 1.12;
/** UI-PCART (screen-spec 8): the art of a Windows game's tile, in design pixels; the plate is 96 square at 44 from the left and the top. */
export const ART_SLOT = 96;
export const ART_SLOT_TOP = 44;
export const ART_SLOT_RADIUS = 22;
export const ART_TITLE_TOP = 146;
export const ART_TITLE_H = 28;
export const ART_TITLE_SIDE = 12;
/** An icon whose longer side is under ICON_MIN is no icon; from ICON_SMOOTH_MIN up it is drawn smooth, in between pixelated at a whole factor. */
export const ICON_MIN = 32;
export const ICON_SMOOTH_MIN = 96;
/** The crossfade from the generated plate to the icon, in ms (opacity only). */
export const ART_FADE_MS = 150;

/** Tiles mounted on each side of the focus: enough to fill 32:9 (5120x1440) up to the right fade (UI-39 VF19). */
export const SHELF_BUFFER = 20;

/**
 * `--u`: the size of one design pixel (V1). `clamp(floor, min(h / 1080, w / 1920), 2)` where the floor is 0.70 for a
 * window of at least 1000 x 640 and 0.5 below it (the 200 % zoom case). A size that is not a number gives the floor.
 */
export function homeScale(width, height) {
  const floor = width >= 1000 && height >= 640 ? 0.70 : 0.5;
  const raw = Math.min(height / 1080, width / 1920);
  if (!Number.isFinite(raw)) return floor;
  return Math.min(2, Math.max(floor, raw));
}

/**
 * The sizes in CSS px at one window size, for tests and for anything that must know them without a browser (VF7, VF17):
 * `u`, the tile, the pitch, the shelf band, the shelf + caption block (404u) and the body (24u) and smallest (20u) text.
 */
export function homeGeometry(width, height) {
  const u = homeScale(width, height);
  return { u, tile: TILE * u, pitch: PITCH * u, band: BAND * u, block: 404 * u, bodyPx: 24 * u, smallPx: 20 * u };
}

/**
 * The tiles that are in the DOM: `buffer` on each side of the focused one, never more than `max` in all, always
 * including the focus; `{ start, end }` with `end` exclusive. An empty shelf is `{ 0, 0 }`; a focus outside the shelf
 * is clamped into it.
 */
export function shelfWindow(focus, count, { buffer = 15, max = 60 } = {}) {
  if (!(count > 0)) return { start: 0, end: 0 };
  const f = Math.min(count - 1, Math.max(0, focus));
  let start = Math.max(0, f - buffer);
  let end = Math.min(count, f + buffer + 1);
  if (end - start > max) {
    start = Math.max(start, f - Math.floor(max / 2));
    end = Math.min(end, start + max);
  }
  return { start, end };
}

/**
 * Wheel or swipe movement into tile steps: one tile per `threshold` px accumulated, either direction; the remainder
 * is kept in `acc` for the next event. Returns `{ steps, acc }`.
 */
export function wheelSteps(acc, delta, threshold = 60) {
  const total = acc + delta;
  const steps = Math.trunc(total / threshold);
  return { steps, acc: total - steps * threshold };
}

/**
 * The tallest the "..." menu may be (V102): its bottom stands 16u above Play and its top never rises above the
 * bar's bottom + 24u, so the cap is `(Play top - 16u) - (bar bottom + 24u)` in px. `null` when the numbers make no
 * room (a broken measurement): the caller then keeps the window-based cap.
 */
export function homeMenuCap({ playTop, barBottom, u }) {
  const cap = playTop - 16 * u - (barBottom + 24 * u);
  return Number.isFinite(cap) && cap > 0 ? cap : null;
}

/**
 * The room of a Home menu that has no button to hang from, the right-click menu on a tile (V102b): its top never rises above the
 * bar's bottom + 24u and its bottom stays inside the bottom safe margin (5 % of the window height). `null` when the numbers make no room.
 */
export function homeTileMenuLimits({ barBottom, winHeight, u }) {
  const top = barBottom + 24 * u;
  const bottom = winHeight - winHeight * 0.05;
  const cap = bottom - top;
  return Number.isFinite(cap) && cap > 0 ? { top, bottom, cap } : null;
}

/**
 * The width of the slot of the "Playing" banner and of a toast on Home (V104, V105): `min(760u, panel left - 24u -
 * safe x)`. The panel is `panel` design px wide (560 with a thumbnail, 400 without, 0 when Home shows none) at the
 * right safe margin; the slot starts at the left safe margin (5 % of the window width).
 */
export function homeSlotWidth({ width, u, panel }) {
  const sx = width * 0.05;
  const panelLeft = width - sx - panel * u;
  return Math.max(0, Math.min(760 * u, panelLeft - 24 * u - sx));
}

/**
 * Is a `mousemove` real (V52)? Browsers also send one when the layout moves under a still pointer. `last` is the
 * position of the previous event (`{ x, y }`) or null; a first event only sets the baseline unless it reports movement.
 */
export function pointerMoved(last, e) {
  if (Math.abs(e.movementX ?? 0) + Math.abs(e.movementY ?? 0) > 0) return true;
  return !!last && (last.x !== e.clientX || last.y !== e.clientY);
}
