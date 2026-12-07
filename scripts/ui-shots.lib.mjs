// Pure helpers of scripts/ui-shots.mjs: arguments, browser choice, scenario list, output paths.
// Nothing here starts a process or opens a socket, so node:test can run it.
import { extname } from 'node:path';

export const SIDEBAR_STATES = ['expanded', 'expanded-hover', 'expanded-narrow', 'expanded-narrow-hover', 'rail', 'rail-hover'];

/**
 * Problems of the fold button (an edge tab) from page measurements
 * { fold, side, strip, texts: [{ what, box }], opacity, display }; [] when it is fine.
 * Wanted: shown, on the sidebar's right edge, at the middle of the sidebar's height and below the top strip (clear of the
 * page's rounded corner), at least 24 px each way, and over no text of the sidebar or of the page.
 */
export function foldProblems(m) {
  const out = [];
  if (m.display === 'none') out.push('the fold button is not shown (display none)');
  else if (Number(m.opacity) < 1) out.push(`the fold button is not visible (opacity ${m.opacity})`);
  for (const t of m.texts ?? []) if (boxesOverlap(m.fold, t.box)) out.push(`the fold button covers the text "${t.what}"`);
  if (m.fold.top < (m.strip ?? 56)) out.push('the fold button is too near the top corner of the page');
  const mid = (m.side.top + m.side.bottom) / 2;
  const centre = (m.fold.top + m.fold.bottom) / 2;
  if (Math.abs(centre - mid) > (m.side.bottom - m.side.top) * 0.15) out.push('the fold button is not at the middle of the sidebar');
  if (m.fold.right - m.fold.left < 24 || m.fold.bottom - m.fold.top < 24) out.push('the fold button hit area is under 24 px');
  if (!(m.fold.left <= m.side.right && m.fold.right >= m.side.right)) out.push('the fold button is not on the sidebar edge');
  return out;
}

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
      list.push({ name, kind: 'sidebar', tab: null, folded: state.startsWith('rail'), hover: state.endsWith('-hover'), checkFold: true,width: state.includes('narrow') ? 180 : null, id: `sidebar-${state}` });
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
