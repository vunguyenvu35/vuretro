// When Home may blur and fade (R28, R29, R53, R55). Pure rules plus two small helpers that take
// everything from outside (a matchMedia function, frame timestamps), so `npm test` covers them.

export const REDUCED_MOTION_QUERY = '(prefers-reduced-motion: reduce)';

/** The Home background blur setting: `auto`, `on` or `off`; anything else is `auto`. */
export function parseBlurSetting(v) {
  return v === 'on' || v === 'off' ? v : 'auto';
}

/**
 * Whether the hero is blurred (R29). On and Off are absolute; Auto drops the blur for reduced
 * motion and once slow frames were seen (`slowLevel` 1 or more).
 */
export function blurOn(setting, reducedMotion, slowLevel) {
  const s = parseBlurSetting(setting);
  if (s === 'on') return true;
  if (s === 'off') return false;
  return !reducedMotion && slowLevel < 1;
}

/** Whether the hero cross-fades and the tiles animate: not with reduced motion, not at slow level 2 (R53, R55). */
export function fadeOn(reducedMotion, slowLevel) {
  return !reducedMotion && slowLevel < 2;
}

/**
 * Slow-frame detector, fed with animation-frame timestamps (ms) during a motion window only.
 * A frame whose delta is over 40 ms is slow; 6 slow frames within 1.5 s raise `level` (0 -> 1: the
 * blur goes; 1 -> 2: the fade goes too, after a second run that starts at least 1 s later). The
 * level only goes up. Ignored: the first 800 ms after `open`, deltas over 400 ms (a hidden or
 * blocked page) and frames while the window has no focus.
 */
export class SlowFrames {
  constructor({ slowMs = 40, windowMs = 1500, needed = 6, startMs = 800, hiddenMs = 400, gapMs = 1000 } = {}) {
    Object.assign(this, { slowMs, windowMs, needed, startMs, hiddenMs, gapMs });
    this.level = 0;
    this.openedAt = -Infinity;
    this.levelAt = -Infinity;
    this.prev = null;
    this.slow = [];
  }

  /** Home was opened at `t`: its start-up frames are not counted. */
  open(t) {
    this.openedAt = t;
    this.prev = null;
    this.slow = [];
  }

  /** The motion window ended: forget the last frame so the idle gap is not measured as one. */
  pause() {
    this.prev = null;
  }

  /** One animation frame at time `t`; `focused` is whether the window has focus. Returns the level. */
  frame(t, focused = true) {
    if (!focused) {
      this.prev = null;
      return this.level;
    }
    const prev = this.prev;
    this.prev = t;
    if (prev === null || this.level >= 2 || t - this.openedAt < this.startMs) return this.level;
    const delta = t - prev;
    if (delta > this.hiddenMs || delta <= this.slowMs) return this.level;
    if (this.level === 1 && t - this.levelAt < this.gapMs) return this.level; // too soon after level 1
    this.slow.push(t);
    while (t - this.slow[0] > this.windowMs) this.slow.shift();
    if (this.slow.length >= this.needed) {
      this.level++;
      this.levelAt = t;
      this.slow = [];
    }
    return this.level;
  }
}

/**
 * Follow the system's "reduce motion" preference. `matchMedia` is `window.matchMedia` (injected so
 * tests can fake it); with none, motion is allowed. `onChange(matches)` runs when the preference
 * changes while the app is open. Returns `{ matches(), stop() }`.
 */
export function watchReducedMotion(onChange, matchMedia = globalThis.matchMedia?.bind(globalThis)) {
  const mql = matchMedia?.(REDUCED_MOTION_QUERY);
  if (!mql) return { matches: () => false, stop() {} };
  const handler = (e) => onChange(!!e.matches);
  if (mql.addEventListener) mql.addEventListener('change', handler);
  else mql.addListener?.(handler);
  return {
    matches: () => !!mql.matches,
    stop() {
      if (mql.removeEventListener) mql.removeEventListener('change', handler);
      else mql.removeListener?.(handler);
    },
  };
}
