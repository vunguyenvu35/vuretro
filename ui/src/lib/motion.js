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

/** The slow-frame detector is slowFrames.js's (one implementation, tech-design 9d). */
export { SlowFrames } from './slowFrames.js';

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
