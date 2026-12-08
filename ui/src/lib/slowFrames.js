// UI-09 R28 / R55: the slow-frame ladder (docs/work/design/UI-09/tech-design.md section 3).
// A pure object fed with requestAnimationFrame timestamps (ms). The level only goes up for the rest of
// the session (no flapping): 1 = blur off, 2 = cross-fade off too. The thresholds below are the TA's
// numbers and have not been tuned on a real weak GPU.

/** A frame whose delta is over this is slow (under 25 fps). */
export const SLOW_FRAME_MS = 40;
/** This many slow frames within SLOW_WINDOW_MS raise the level by one. */
export const SLOW_FRAMES_TO_RAISE = 6;
export const SLOW_WINDOW_MS = 1500;
/** Frames in the first part after Home opens (first paint, image decode) are not judged. */
export const STARTUP_IGNORE_MS = 800;
/** A longer delta is a hidden or blocked page, not a slow frame. */
export const HIDDEN_GAP_MS = 400;
/** After level 1, slow frames in this time are not counted: level 2 needs a fresh run. */
export const LEVEL2_DELAY_MS = 1000;
export const MAX_SLOW_LEVEL = 2;

export class SlowFrames {
  level = 0;
  #prev = null;
  #startAt = null;
  #slow = [];
  #holdUntil = -Infinity;

  /** Home opened at `ts`: restart the start-up window. The level is kept (it is per session). */
  open(ts) {
    this.#startAt = ts;
    this.#prev = null;
    this.#slow = [];
  }

  /** A new motion window starts (the rAF loop was idle): the gap since the last frame is not a frame. */
  resume() {
    this.#prev = null;
  }

  /** Feed one frame timestamp; `focused` is false while the window has no focus. Returns the level. */
  push(ts, focused = true) {
    if (this.#startAt === null) this.#startAt = ts;
    if (!focused) {
      this.#prev = null;
      return this.level;
    }
    const prev = this.#prev;
    if (prev !== null && ts < prev) return this.level; // clock went backwards: ignore the frame
    this.#prev = ts;
    if (prev === null) return this.level;
    const dt = ts - prev;
    if (ts - this.#startAt < STARTUP_IGNORE_MS) return this.level;
    if (dt > HIDDEN_GAP_MS || dt <= SLOW_FRAME_MS) return this.level;
    if (this.level >= MAX_SLOW_LEVEL || ts < this.#holdUntil) return this.level;
    this.#slow.push(ts);
    while (this.#slow.length && ts - this.#slow[0] > SLOW_WINDOW_MS) this.#slow.shift();
    if (this.#slow.length >= SLOW_FRAMES_TO_RAISE) {
      this.level += 1;
      this.#slow = [];
      this.#holdUntil = ts + LEVEL2_DELAY_MS;
    }
    return this.level;
  }
}
