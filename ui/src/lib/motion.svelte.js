// Home's motion state (R28, R29, R53, R55): the OS "reduce motion" preference, the slow-frame level of this session and
// the "Home background blur" setting (a per-machine preference, so `localStorage` and not a backup). The rules are the
// pure ones of motion.js; this file only holds the live values and feeds them.
import { SlowFrames, blurOn, fadeOn, parseBlurSetting, watchReducedMotion } from './motion.js';

const KEY = 'vuretro.homeBlur';
function read() {
  try {
    return parseBlurSetting(localStorage.getItem(KEY));
  } catch {
    return 'auto';
  }
}

export const motion = $state({ reduced: false, slow: 0, setting: read() });

/** Choose Auto, On or Off; remembered (a private window keeps it for the session). */
export function setBlurSetting(v) {
  motion.setting = parseBlurSetting(v);
  try {
    localStorage.setItem(KEY, motion.setting);
  } catch {
    /* it applies until the app is closed */
  }
}

/** Is the hero blurred now? Derived from the setting, the OS preference and the slow-frame level. */
export const blurIsOn = () => blurOn(motion.setting, motion.reduced, motion.slow);
/** Do the tiles and the hero animate (cross-fade, enlarge, slide) now? */
export const fadeIsOn = () => fadeOn(motion.reduced, motion.slow);

let watcher;
const frames = new SlowFrames();
let loop = 0;
let lastInput = -Infinity;
let opened = false;

/** Start following the OS preference (once, while Home is open) and start the slow-frame start-up window. */
export function startMotion() {
  if (!watcher) {
    watcher = watchReducedMotion((v) => (motion.reduced = v));
    motion.reduced = watcher.matches();
  }
  frames.open(performance.now());
  opened = true;
}

/** Home closed: stop the sampler. The reduced-motion listener stays (it is one listener for the page). */
export function stopMotion() {
  opened = false;
  cancelAnimationFrame(loop);
  loop = 0;
}

/**
 * An input moved the focus or changed the tab: sample frames until 600 ms after the last such input (R56: at idle there
 * is no animation-frame loop at all, so a stuttering page nobody touches costs nothing). Only the level goes up.
 */
export function motionWindow() {
  if (!opened) return;
  lastInput = performance.now();
  if (loop) return;
  frames.resume();
  const tick = (ts) => {
    const level = frames.push(ts, document.hasFocus());
    if (level !== motion.slow) motion.slow = level;
    if (performance.now() - lastInput < 600) loop = requestAnimationFrame(tick);
    else loop = 0;
  };
  loop = requestAnimationFrame(tick);
}
