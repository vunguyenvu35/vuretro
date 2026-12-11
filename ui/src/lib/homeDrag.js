// Dragging a row of tiles with the pointer (UI-32, DRG1-DRG10, DRG22). Pure: no DOM, no Svelte, no import, so another row can
// reuse it. Units: `x`, `dx`, `pitch` and the threshold are CSS pixels; `pitch` (PITCH * --u = 212 * --u) is passed in, nothing is measured.
// Only the horizontal position goes in (DRG4). There is no speed and no time anywhere (DRG8, no momentum).

/** The pointer must move this far sideways from the press before it is a drag. CSS px: it does not scale with --u (DRG1). */
export const DRAG_THRESHOLD = 6;

/**
 * The rubber band's limit, in pitches (DRG10): 122 design px, which was half of the old 244 pitch. UI-39 (screen spec section 6) keeps it at
 * 122u while the pitch is 212, so it is a little more than half a pitch now (0.575); snapping to the nearest tile still uses half a pitch.
 */
export const RUBBER_LIMIT = 122 / 212;

/** Is there anything to drag? One tile or none: no (DRG10). */
export const canDrag = (count) => Number.isFinite(count) && count >= 2;

const finite = (...n) => n.every(Number.isFinite);

/**
 * The tile the strip settles on: `start - dx / pitch` rounded to the nearest tile, a tie (exactly half a pitch, or an odd
 * multiple of it) toward the start tile (DRG7), clamped to the ends (DRG10). Dragging left (dx < 0) goes to later tiles.
 * A number that is not finite, or no tile, gives `start`.
 */
export function targetIndex({ start, dx, pitch, count }) {
  if (!finite(start, dx, pitch) || !(pitch > 0) || !(count >= 1)) return start;
  const move = -dx / pitch;
  const whole = Math.sign(move) * Math.ceil(Math.abs(move) - 0.5 - 1e-9);
  return Math.min(count - 1, Math.max(0, start + whole)) + 0; // + 0: never -0
}

/**
 * How far to move the track from its resting place, in px: `dx` while the strip can still go that way, and past the first or the
 * last tile a rubber band: the excess e is shown as L * e / (e + L) with L = RUBBER_LIMIT * pitch (slope 1 at the end, never
 * more than L, monotonic). Fewer than 2 tiles, or a bad number: 0.
 */
export function trackOffset({ start, dx, pitch, count }) {
  if (!finite(start, dx, pitch) || !(pitch > 0) || !canDrag(count)) return 0;
  const L = RUBBER_LIMIT * pitch;
  const toFirst = start * pitch; // the most dx may be to the right before the first tile sits at the anchor
  const toLast = (count - 1 - start) * pitch; // and to the left for the last
  if (dx > toFirst) {
    const e = dx - toFirst;
    return toFirst + (L * e) / (e + L);
  }
  if (-dx > toLast) {
    const e = -dx - toLast;
    return -(toLast + (L * e) / (e + L));
  }
  return dx;
}

// ---- the state machine: plain frozen objects, every function returns a new one -----------------------------------------
export const IDLE = Object.freeze({ phase: 'idle' });

/** The press: `pressed` (still a possible click), or IDLE when there is nothing to drag. */
export function dragPress(x, { start, count, pitch }) {
  if (!finite(x, start, pitch) || !canDrag(count)) return IDLE;
  return Object.freeze({ phase: 'pressed', x0: x, start, count, pitch, dx: 0 });
}

/** The pointer moved to `x`: `pressed` becomes `dragging` once |x - x0| reaches the threshold and stays so (latched, DRG9, DRG13). */
export function dragMove(s, x) {
  if (s.phase === 'idle' || !Number.isFinite(x)) return s;
  const dx = x - s.x0;
  if (s.phase === 'pressed' && Math.abs(dx) < DRAG_THRESHOLD) return s;
  return Object.freeze({ ...s, phase: 'dragging', dx });
}

/**
 * The button went up at `x` (the x of the event, so the last pixels count). `result`: `click` (the threshold was never crossed),
 * `drag` with the `index` to settle on and whether it `changed` from the start, or `none` (the state was idle: a cancelled drag).
 */
export function dragRelease(s, x) {
  if (s.phase === 'idle') return { state: IDLE, result: { kind: 'none' } };
  const d = dragMove(s, x);
  if (d.phase !== 'dragging') return { state: IDLE, result: { kind: 'click' } };
  const index = targetIndex(d);
  return { state: IDLE, result: { kind: 'drag', index, changed: index !== d.start } };
}

/** The drag is lost or refused (Esc, blur, pointercancel...): back to the start tile; `crossed` tells whether a click will still follow. */
export function dragCancel(s) {
  if (s.phase === 'idle') return { state: IDLE, result: { kind: 'none' } };
  return { state: IDLE, result: { kind: 'cancel', index: s.start, crossed: s.phase === 'dragging' } };
}

export const isDragging = (s) => s.phase === 'dragging';

/** The tile nearest to the anchor right now: the DOM window follows it. `null` when idle. */
export function viewIndex(s) {
  if (s.phase === 'idle') return null;
  return s.phase === 'pressed' ? s.start : targetIndex(s);
}
