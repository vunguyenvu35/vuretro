// The art of a Windows game's tile (UI-PCART, screen-spec 3.2 and 4): the generated plate from the title (a hash, so the same title gives
// the same colours on every run), the initials, and how an icon is drawn (pixelated at a whole factor, or smooth). Pure.
import { ICON_MIN, ICON_SMOOTH_MIN } from './homeLayout.js';

/** FNV-1a, 32 bit, of the UTF-8 bytes of `s`. */
export function fnv1a32(s) {
  let h = 0x811c9dc5;
  for (const b of new TextEncoder().encode(s)) {
    h ^= b;
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h >>> 0;
}

/** What is hashed: NFC, trimmed, whitespace collapsed to one space, lower case. The system and the file do not enter. */
export const normalizeTitle = (t) => String(t ?? '').normalize('NFC').trim().replace(/\s+/g, ' ').toLowerCase();

/** Designer's salt (screen-spec 4.1): put before the normalised title so the five example titles are 15+ degrees apart in hue. */
export const HUE_SALT = '5:';

/** The first hue of a title, 0..359. */
export const hueOf = (title) => fnv1a32(HUE_SALT + normalizeTitle(title)) % 360;

/** The gradient of the generated plate. */
export function plateGradient(title) {
  const h1 = hueOf(title);
  return `linear-gradient(150deg, hsl(${h1} 55% 28%), hsl(${(h1 + 40) % 360} 55% 20%))`;
}

function hslToRgb(h, s, l) {
  const a = s * Math.min(l, 1 - l);
  const f = (n) => {
    const k = (n + h / 30) % 12;
    return l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1));
  };
  return [f(0), f(8), f(4)];
}

/** Contrast of white on the lighter end of the gradient at hue `h` (WCAG relative luminance). */
export function monogramContrast(h) {
  const lin = (c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  const [r, g, b] = hslToRgb(h, 0.55, 0.28).map(lin);
  return 1.05 / (0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05);
}

const SPLIT = /[\s\-_.:;,'’/&+()[\]]+/u;
const CJK = /^[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]/u;
const RTL = /^[\p{Script=Arabic}\p{Script=Hebrew}]/u;
const graphemes = (s) => [...new Intl.Segmenter(undefined, { granularity: 'grapheme' }).segment(s)].map((x) => x.segment);
const up = (s) => s.toLocaleUpperCase();

/**
 * The monogram of a title (spec 4.2): `{ kind: 'text', text }`, `{ kind: 'emoji', text }` (one pictograph, not tinted) or
 * `{ kind: 'windows', text: '' }` (nothing to read: the system icon is drawn instead).
 */
export function initials(title) {
  const t = String(title ?? '').trim();
  const first = graphemes(t)[0];
  if (first && /\p{Extended_Pictographic}/u.test(first)) return { kind: 'emoji', text: first };
  let words = t.split(SPLIT).filter((w) => /[\p{L}\p{N}]/u.test(w));
  if (!words.length) return { kind: 'windows', text: '' };
  if (words.length >= 3 && /^(the|a|an)$/i.test(words[0])) words = words.slice(1);
  const text = (s) => ({ kind: 'text', text: s });
  if (words.length >= 2) return text(up(graphemes(words[0])[0] + graphemes(words[1])[0]));
  const w = words[0];
  const g = graphemes(w);
  if (CJK.test(w)) return text(g.slice(0, 2).join(''));
  if (RTL.test(w)) return text(g[0]);
  if (/\p{Ll}\p{Lu}/u.test(w)) {
    const caps = g.filter((c) => /^\p{Lu}$/u.test(c));
    if (caps.length >= 2) return text(caps.slice(0, 2).join(''));
  }
  return text(up(g.slice(0, 2).join('')));
}

/** Width and height of a PNG data URL, read from its header (no decoding); null for anything else. */
export function pngSize(url) {
  const m = /^data:image\/png;base64,([A-Za-z0-9+/]{32})/.exec(url ?? '');
  if (!m) return null;
  try {
    const b = atob(m[1]);
    if (b.slice(1, 4) !== 'PNG' || b.slice(12, 16) !== 'IHDR') return null;
    const n = (i) => ((b.charCodeAt(i) << 24) | (b.charCodeAt(i + 1) << 16) | (b.charCodeAt(i + 2) << 8) | b.charCodeAt(i + 3)) >>> 0;
    return { w: n(16), h: n(20) };
  } catch {
    return null;
  }
}

/**
 * How an icon of `w` x `h` pixels is drawn in a plate `side` CSS px wide on a screen with `dpr` device pixels per CSS px (spec 3.2):
 * `none` under 32 px, `smooth` (contained) from 96 px or when the plate is smaller than the icon, else `pixel` at k = max(1, floor(side * dpr / n)) device pixels per icon pixel,
 * with the CSS size to draw it at. An unmeasured plate (side 0) draws smooth.
 */
export function iconRender(w, h, { side, dpr = 1 }) {
  const n = Math.max(w, h);
  if (!Number.isFinite(n) || !(Math.min(w, h) > 0) || n < ICON_MIN) return { mode: 'none', k: null, width: null, height: null };
  if (n >= ICON_SMOOTH_MIN || !(side > 0)) return { mode: 'smooth', k: null, width: null, height: null };
  // a plate smaller than the icon cannot show it at a whole factor of 1 or more: it is scaled down to fit, smooth (DEF-PCARTUI-01)
  if (side * dpr < n) return { mode: 'smooth', k: null, width: null, height: null };
  const k = Math.floor((side * dpr) / n);
  return { mode: 'pixel', k, width: (w * k) / dpr, height: (h * k) / dpr };
}
