// The browser half of the hero pipeline (tech-design section 3 (3)): decode a data URL once, draw it into the small
// 160x90 canvas, judge it with `plausible`, blur it and keep the pixels. The rules and numbers are homeHero.js's (pure,
// tested); this file only does what needs `Image` and `canvas`. No network: every source is a `data:` URL already held.
import { api } from './api.js';
import {
  HERO_W, HERO_H, HERO_VARIANT, LruCache, plausible, boxBlur, blurRadius, gradientFor, fingerprint, cacheKey,
} from './homeHero.js';

/** The blurred pictures of this session, bounded by count and bytes (R27, R58). */
export const heroCache = new LruCache();
/** How many times a blur was computed (the Tester reads it under `#home,stats`: a repeat visit must add none). */
export const heroStats = { blurs: 0 };
if (typeof window !== 'undefined' && location.hash.includes('stats')) window.__homeStats = heroStats;

/** Verdicts of `plausible` by picture, so a rejected picture is not decoded again (bounded: oldest first). */
const verdicts = new Map();
const VERDICT_MAX = 400;
const remember = (key, ok) => {
  verdicts.delete(key);
  verdicts.set(key, ok);
  if (verdicts.size > VERDICT_MAX) verdicts.delete(verdicts.keys().next().value);
};
/** The verdict already known for a picture (`true`, `false`) or `undefined`. */
export const verdictOf = (key) => verdicts.get(key);

/** Decode a data URL. Resolves to the HTMLImageElement; rejects when the browser cannot read it. */
async function decode(src) {
  const img = new Image();
  img.src = src;
  await img.decode();
  return img;
}

/** Draw `img` into a w x h canvas, "cover" fit, and give the pixels back. */
function pixelsOf(img, w, h) {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const g = c.getContext('2d', { willReadFrequently: true });
  const k = Math.max(w / img.naturalWidth, h / img.naturalHeight);
  const dw = img.naturalWidth * k;
  const dh = img.naturalHeight * k;
  g.imageSmoothingQuality = 'high';
  g.drawImage(img, (w - dw) / 2, (h - dh) / 2, dw, dh);
  return g.getImageData(0, 0, w, h).data;
}

/**
 * Judge and blur one picture. `key` is the cache key without the variant (a fingerprint, or `path|slotN|saved_at`).
 * Resolves to `{ ok, reason, key, pixels?, gradient?, natural? }`: pixels are the blurred 160x90 RGBA, gradient the two
 * colours of the picture. A picture seen before costs nothing (cache hit, no blur). Never throws: an unreadable picture
 * is `{ ok: false, reason: 'unreadable' }`.
 */
export async function analyze(key, src) {
  const ck = cacheKey(key);
  const hit = heroCache.get(ck);
  if (hit) return { ok: true, reason: null, key, ...hit };
  if (verdicts.get(key) === false) return { ok: false, reason: 'seen', key };
  try {
    const img = await decode(src);
    const raw = pixelsOf(img, HERO_W, HERO_H);
    const verdict = plausible(raw, HERO_W, HERO_H);
    remember(key, verdict.ok);
    if (!verdict.ok) return { ok: false, reason: verdict.reason, key };
    heroStats.blurs++;
    const entry = {
      pixels: boxBlur(raw, HERO_W, HERO_H, blurRadius(HERO_W)),
      gradient: gradientFor(raw, HERO_W, HERO_H),
      natural: { w: img.naturalWidth, h: img.naturalHeight },
      variant: HERO_VARIANT,
    };
    heroCache.set(ck, entry);
    return { ok: true, reason: null, key, ...entry };
  } catch {
    remember(key, false);
    return { ok: false, reason: 'unreadable', key };
  }
}

/** The fingerprint key of a data URL (same picture under two paths is one entry). */
export const keyOfPicture = (dataUrl) => fingerprint(dataUrl);

/** Paint blurred pixels into a canvas of the hero's size. */
export function paint(canvas, pixels) {
  if (!canvas || !pixels) return;
  canvas.width = HERO_W;
  canvas.height = HERO_H;
  canvas.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(pixels), HERO_W, HERO_H), 0, 0);
}

// ---- slot pictures: one read per slot, shared by the hero and the progress panel ---------------------------------
const thumbs = new Map();
const THUMB_MAX = 24;
/** The data URL of a slot's picture (or null), read once per `path|slot|saved_at`. */
export async function slotPicture(path, slot, savedAt) {
  const key = `${path}|slot${slot}|${savedAt}`;
  if (thumbs.has(key)) return thumbs.get(key);
  const p = api.slotThumbnail(path, slot).then((v) => v || null).catch(() => null);
  thumbs.set(key, p);
  if (thumbs.size > THUMB_MAX) thumbs.delete(thumbs.keys().next().value);
  return p;
}

/** The key under which `analyze` keeps a slot picture (the slot candidate's own key from homeHero.js). */
export const slotKey = (path, slot, savedAt) => `${path}|slot${slot}|${savedAt}`;

/**
 * A small blurred copy of a cover for the tile backdrop (an action): the browser's own downscale into a 24x24 canvas, which
 * the page stretches, is the blur. No `filter` and no per-tile JS blur (screen-spec 3.3, R27).
 */
export function tileBackdrop(canvas, src) {
  let gone = false;
  const draw = (url) => {
    const img = new Image();
    img.onload = () => {
      if (gone || !img.naturalWidth) return;
      const w = 24, h = 24;
      canvas.width = w;
      canvas.height = h;
      const g = canvas.getContext('2d');
      const k = Math.max(w / img.naturalWidth, h / img.naturalHeight);
      g.imageSmoothingQuality = 'high';
      g.drawImage(img, (w - img.naturalWidth * k) / 2, (h - img.naturalHeight * k) / 2, img.naturalWidth * k, img.naturalHeight * k);
    };
    img.src = url;
  };
  draw(src);
  return { update: draw, destroy: () => (gone = true) };
}
