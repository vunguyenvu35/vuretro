// What kind of picture an image is, from its natural size alone (R73, DR-10, DR-12). The hero and the tiles use it to
// decide how to show it: never sharp full-bleed when it is low-resolution, contained (not stretched) when it is
// portrait or tiny, and scaled with `image-rendering: pixelated` only when it is a screenshot (box art stays smooth).
//
// A heuristic by design (tech-design risk 11): box art is large, screenshots and slot thumbnails are 160-640 px wide.
// It only decides pixelated against smooth when an image is upscaled, so a wrong guess is cosmetic.

/** The longest side under which a frame is a handheld's own small frame (Game Boy 160x144, Lynx 160x102, ...). */
const TINY = 200;
/** The longest side above which a picture is full-size art, not a screenshot (R73: screenshots are 160-640 px wide). */
const SCREENSHOT_MAX = 640;
/** Below this width/height ratio a low-resolution frame is a vertical (portrait) arcade frame. */
const PORTRAIT = 0.9;

/** 'tiny' | 'portrait' | 'screenshot' | 'boxart' for an image of w x h natural pixels; 'boxart' when the size is unusable. */
export function imageKind(w, h) {
  if (!(w > 0) || !(h > 0) || !Number.isFinite(w) || !Number.isFinite(h)) return 'boxart';
  const long = Math.max(w, h);
  if (long < TINY) return 'tiny';
  if (long > SCREENSHOT_MAX) return 'boxart';
  return w / h < PORTRAIT ? 'portrait' : 'screenshot';
}

/** True for the kinds that are scaled with nearest-neighbour (everything low-resolution), false for box art. */
export const isPixelated = (kind) => kind === 'screenshot' || kind === 'portrait' || kind === 'tiny';
