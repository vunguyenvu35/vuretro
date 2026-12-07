// Pure helpers of scripts/ui-shots.mjs: arguments, browser choice, scenario list, output paths.
// Nothing here starts a process or opens a socket, so node:test can run it.
import { extname } from 'node:path';

export const SIDEBAR_STATES = ['expanded', 'expanded-hover', 'expanded-narrow', 'expanded-narrow-hover', 'rail', 'rail-hover', 'rail-short', 'rail-short-bar15', 'expanded-short'];

/** Problems of the fold button from page measurements { fold, name, tag, opacity, display, inner }; [] when it is fine.
 * `inner` is the x of the sidebar's inner right edge (its right border and any scrollbar excluded): the button box (the hover
 * box, not only the glyph) must end 3 to 8 px before it, flush but never touching or over the border. */
export function foldProblems(m) {
  const out = [];
  if (m.display === 'none') out.push('the fold button is not shown (display none)');
  else if (Number(m.opacity) < 1) out.push(`the fold button is not visible (opacity ${m.opacity})`);
  if (boxesOverlap(m.fold, m.name)) out.push('the fold button covers the brand name');
  if (boxesOverlap(m.fold, m.tag)) out.push('the fold button covers the brand tagline');
  if (m.inner !== undefined) {
    const gap = m.inner - m.fold.right;
    if (gap < 0) out.push(`the fold button overlaps the sidebar border by ${Math.round(-gap)} px`);
    else if (gap < FOLD_GAP_MIN || gap > FOLD_GAP_MAX) out.push(`the fold button is ${Math.round(gap)} px from the sidebar border (wanted ${FOLD_GAP_MIN} to ${FOLD_GAP_MAX})`);
  }
  return out;
}

const FOLD_GAP_MIN = 3;
const FOLD_GAP_MAX = 8;

/** True when two {left, top, right, bottom} boxes share area (touching edges do not count). */
export function boxesOverlap(a, b) {
  return a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
}
export const SETTINGS_TABS = ['display', 'gameplay', 'sound', 'data', 'shortcuts', 'help'];

/** States a mockup file may be asked for besides the six tabs (a file's default is the six tabs). */
export const MOCKUP_EXTRA_STATES = ['data-leftover', 'data-confirm-clean', 'library-confirm-remove'];

const BROWSERS = [
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Brave Browser.app/Contents/MacOS/Brave Browser',
];

/** '1280x800' -> { w, h }; null when it is not two sensible numbers. */
export function parseSize(text) {
  const m = /^(\d{2,5})x(\d{2,5})$/i.exec(String(text ?? ''));
  if (!m) return null;
  const w = Number(m[1]);
  const h = Number(m[2]);
  if (w < 1 || h < 1 || w > 10000 || h > 10000) return null;
  return { w, h };
}

/** Command line -> { item, out, size, scenarios, help } or { error }. */
export function parseArgs(argv) {
  const a = { item: null, out: null, size: { w: 1280, h: 800 }, scenarios: [], help: false };
  const list = [...argv];
  while (list.length) {
    const raw = list.shift();
    if (!raw.startsWith('--')) {
      a.scenarios.push(raw);
      continue;
    }
    const eq = raw.indexOf('=');
    const name = eq < 0 ? raw : raw.slice(0, eq);
    const value = () => (eq < 0 ? list.shift() : raw.slice(eq + 1));
    if (name === '--help') a.help = true;
    else if (name === '--item') {
      const v = value();
      if (!v || !/^[A-Za-z0-9][A-Za-z0-9_-]*$/.test(v)) return { error: '--item needs an id such as SET-13 (letters, digits, - and _)' };
      a.item = v;
    } else if (name === '--out') {
      const v = value();
      if (!v) return { error: '--out needs a folder' };
      a.out = v;
    } else if (name === '--size') {
      const s = parseSize(value());
      if (!s) return { error: '--size needs WIDTHxHEIGHT, for example 1280x800' };
      a.size = s;
    } else if (name === '--scenario') {
      const v = value();
      if (!v) return { error: '--scenario needs a name' };
      a.scenarios.push(v);
    } else return { error: `unknown option ${raw}` };
  }
  return a;
}

/** The browser to use: $CHROME (must exist), else Chrome, else Brave; null when none. */
export function pickBrowser({ env, exists }) {
  if (env.CHROME) return exists(env.CHROME) ? env.CHROME : null;
  return BROWSERS.find((p) => exists(p)) ?? null;
}

/** Names of the scenarios of the real page. */
export function listScenarios() {
  return [
    ...SETTINGS_TABS.map((t) => `settings:${t}`),
    'settings:data:system-scope',
    'settings:data:leftover',
    'settings:data:confirm-clean',
    'library:confirm-remove',
    ...SIDEBAR_STATES.map((s) => `sidebar:${s}`),
  ];
}

/** Scenario names -> { list: [{ name, kind, tab, file?, id }] } or { error }. No names or "all": every real-page scenario. */
export function expandScenarios(names) {
  const wanted = names.length === 0 || names.includes('all') ? listScenarios() : names;
  const list = [];
  for (const name of wanted) {
    if (name.startsWith('mockup:')) {
      const [file, state] = name.slice('mockup:'.length).split('#');
      if (!file) return { error: 'mockup:<file> needs a file, for example mockup:docs/work/design/SET-13/mockup.html' };
      const tabs = state === undefined ? SETTINGS_TABS : [state];
      for (const tab of tabs) {
        if (!SETTINGS_TABS.includes(tab) && !MOCKUP_EXTRA_STATES.includes(tab)) return { error: `unknown mockup state "${tab}" in ${name}` };
        list.push({ name: `mockup:${file}#${tab}`, kind: 'mockup', tab, file, id: tab });
      }
    } else if (name.startsWith('sidebar:') && listScenarios().includes(name)) {
      const state = name.slice('sidebar:'.length);
      list.push({ name, kind: 'sidebar', tab: null, folded: state.startsWith('rail'), hover: state.endsWith('-hover'), checkFold: true, width: state.includes('narrow') ? 180 : null, height: state.includes('short') ? 400 : null, bar: state.includes('bar15') ? 15 : null, id: `sidebar-${state}` });
    } else if (listScenarios().includes(name)) {
      const [kind, tab, variant] = name.split(':');
      const id = variant ? `${tab}-${variant}` : kind === 'library' ? `library-${tab}` : tab;
      list.push({ name, kind, tab, variant: variant ?? null, id });
    } else {
      return { error: `unknown scenario ${name}; known: ${listScenarios().join(', ')}, mockup:<file>[#tab]` };
    }
  }
  return { list };
}

/** Where a scenario's PNG goes (relative to the repository root unless --out is absolute). */
export function outputPath(scenario, { item, out }) {
  const dir = out ?? `docs/work/design/${item ?? '_unsorted'}/${scenario.kind === 'mockup' ? 'mockup' : 'real'}`;
  return `${dir.replace(/\/+$/, '')}/${scenario.id}.png`;
}

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.ico': 'image/x-icon',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.wasm': 'application/wasm',
};

export const contentType = (file) => TYPES[extname(file).toLowerCase()] ?? 'application/octet-stream';

/**
 * Problems of the rail column from { fold, glyph, icons: [{ what, box }] } (boxes { left, top, right, bottom }): the rail icons
 * share one column (within 1 px of the first), the fold button's hover box and glyph are centred on it, and the active
 * item's box (optional `active`) is symmetric around it; [] when it is fine. Must hold with any scrollbar of the list.
 */
export function railAlignProblems(m) {
  const out = [];
  const cx = (b) => (b.left + b.right) / 2;
  const ref = cx(m.icons[0].box);
  for (const i of m.icons.slice(1)) if (Math.abs(cx(i.box) - ref) > 1) out.push(`the rail icon "${i.what}" is at x ${Math.round(cx(i.box))}, the first rail icon is at x ${Math.round(ref)}`);
  if (Math.abs(cx(m.glyph) - ref) > 1) out.push(`the fold button glyph is at x ${Math.round(cx(m.glyph))}, the rail icons are at x ${Math.round(ref)}`);
  if (Math.abs(cx(m.fold) - ref) > 1) out.push(`the fold button box is at x ${Math.round(cx(m.fold))}, the rail icons are at x ${Math.round(ref)}`);
  if (m.active && Math.abs(cx(m.active) - ref) > 1) out.push(`the active item box is at x ${Math.round(m.active.left)}-${Math.round(m.active.right)}, not symmetric around x ${Math.round(ref)}`);
  return out;
}

/**
 * Problems of the sidebar list's overlay scrollbar from { rest, scrolling, idle } (rest: the list at rest; scrolling: just after
 * a scroll; idle: after the fade) where each is { thumb (opacity), barWidth (offsetWidth - clientWidth of the list), boxes:
 * [{ what, left, right }] }. Wanted: no layout width at any time, the thumb invisible at rest, shown while scrolling, gone
 * again when idle, and no box moving sideways between the states. [] when it is fine.
 */
export function scrollbarProblems(m) {
  const out = [];
  for (const k of ['rest', 'scrolling', 'idle']) if (m[k].barWidth !== 0) out.push(`the list reserves ${m[k].barWidth} px for a scrollbar (${k})`);
  if (Number(m.rest.thumb) !== 0) out.push(`the scrollbar thumb is visible at rest (opacity ${m.rest.thumb})`);
  if (Number(m.scrolling.thumb) < 0.5) out.push('the scrollbar thumb does not show while scrolling');
  if (Number(m.idle.thumb) !== 0) out.push(`the scrollbar thumb did not fade out when idle (opacity ${m.idle.thumb})`);
  for (const k of ['scrolling', 'idle']) {
    m.rest.boxes.forEach((b, i) => {
      const c = m[k].boxes[i];
      if (Math.abs(c.left - b.left) > 0.5 || Math.abs(c.right - b.right) > 0.5) out.push(`"${b.what}" moved from x ${b.left}-${b.right} to x ${c.left}-${c.right} (${k})`);
    });
  }
  return out;
}
