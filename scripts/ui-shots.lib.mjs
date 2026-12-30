// Pure helpers of scripts/ui-shots.mjs: arguments, browser choice, scenario list, output paths.
// Nothing here starts a process or opens a socket, so node:test can run it.
import { extname } from 'node:path';
import { homeScale, TILE, PITCH, CAPTION_TOP, FOCUS_SCALE } from '../ui/src/lib/homeLayout.js';
import { DATA_SCENARIOS, dataHash } from './ui-shots.datanotices.mjs';
import { BACKUP_SCENARIOS, isBackupScenario } from './ui-shots.backup.mjs';
import { UNFINISHED_SCENARIOS, isUnfinishedScenario } from './ui-shots.unfinished.mjs';
import { STEAM_OPENING_SCENARIOS, steamOpeningHash } from './ui-shots.steamopen.mjs';
import { PLAY_LOCK_SCENARIOS, playLockHash } from './ui-shots.playlock.mjs';
import { STEAM_PLAY_SCENARIOS, STEAM_OPEN_SCENARIOS, steamPlayHash } from './ui-shots.steamplay.mjs';

export const SIDEBAR_STATES = ['expanded', 'expanded-hover', 'expanded-narrow', 'expanded-narrow-hover', 'rail', 'rail-hover', 'rail-short', 'rail-short-bar15', 'expanded-short', 'rail-tip-hover', 'rail-tip-focus', 'rail-short-tip', 'rail-hover-column', 'rail-short-hover-column'];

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

/** Whole pages of the app, named after the development hash that opens them. */
export const PAGE_SCENARIOS = ['cores', 'controls'];

/** Names of the scenarios of the real page. */
export function listScenarios() {
  return [
    ...SETTINGS_TABS.map((t) => `settings:${t}`),
    'settings:data:system-scope',
    'settings:data:leftover',
    'settings:data:confirm-clean',
    'library:confirm-remove',
    'library:menu:normal',
    'library:menu:blocked',
    'library:menu:windows',
    'library:menu:wine',
    'library:menu:steam-game',
    'library:menu:steam-updating',
    'library:details:steam-game',
    'library:details:steam-updating',
    'library:windows-macros',
    'library:archive-ask',
    ...UNFINISHED_SCENARIOS,
    'library:gone-settings',
    'library:gone-controls',
    'library:gone-macros',
    'home:steam-game',
    'home:steam-updating',
    'home:menu-bottom',
    'home:open',
    'home:keys',
    'home:settings',
    'home:states',
    'home:pad',
    'home:reduced',
    'home:many',
    'home:drag',
    'home:contrast',
    'home:system',
    'home:shell',
    'home:shell:rail',
    'home:cold',
    'home:update-toast',
    'library:quick-exit',
    'library:quick-exit:generic',
    'library:quick-exit:steam',
    'library:quick-exit:long',
    'library:quick-exit:esc',
    'library:quick-exit:x',
    'library:quick-exit:play',
    'library:quick-exit:toast',
    'home:quick-exit',
    'home:quick-exit:long',
    'home:quick-exit:esc',
    'library:quick-exit:steam-game',
    // REN-04: a game whose graphics parts could not be changed
    'library:quick-exit:dxvk',
    'library:quick-exit:parts',
    'home:quick-exit:dxvk',
    ...PLAY_LOCK_SCENARIOS,
    ...STEAM_PLAY_SCENARIOS,
    ...STEAM_OPEN_SCENARIOS,
    ...STEAM_OPENING_SCENARIOS,
    // STEAM-1 slice 1 (screen spec 9)
    'library:menu:steam-setup',
    'library:menu:steam-open',
    'steam:intro',
    'steam:working',
    'steam:engine',
    'steam:signin',
    'steam:ready',
    'steam:failed',
    'settings:data:steam',
    'settings:data:steam-confirm',
    ...SIDEBAR_STATES.map((s) => `sidebar:${s}`),
    // DOCREF-RESHOOT-1: the pictures of docs/03-design/UI.md
    'home:empty',
    ...PAGE_SCENARIOS,
    ...DATA_SCENARIOS,
    ...BACKUP_SCENARIOS,
  ];
}

/**
 * The page a real-page scenario boots on. The app starts on Home (UI-31), so every scenario that needs the Library or its
 * sidebar asks for it with the development hash `#library` (as `#settings` and `#home` already work); the Home scenarios
 * that open Home themselves navigate again, so for them it is only the first page.
 */
export function bootUrl(base, sc) {
  if (sc.kind === 'page') return `${base}/#${sc.tab}`;
  if (sc.kind === 'home' && sc.tab === 'empty') return `${base}/#home,empty`;
  // DEF-RESHOOT-01: the blocked game is one whose required BIOS is missing; every other scenario has all it needs
  if (sc.kind === 'library' && sc.tab === 'archive-ask') return `${base}/#library,archive=ask,busy`;
  if (sc.kind === 'library' && sc.tab === 'menu' && sc.variant === 'blocked') return `${base}/#library,nobios`;
  const pl = playLockHash(sc);
  if (pl) return `${base}/#${pl}`;
  if (isUnfinishedScenario(sc)) return `${base}/#library,unfinished`;
  if (isBackupScenario(sc)) return `${base}/#library,backupmock${sc.variant === 'backup-fits' ? ',steam=stopped,steamgames' : ''}`;
  const dn = dataHash(sc);
  if (dn) return `${base}/#${dn}`;
  const so = steamOpeningHash(sc);
  if (so) return `${base}/#${so}`;
  const st = steamHash(sc);
  if (st) return `${base}/#library,${st}`;
  const qx = quickExitHash(sc) ?? steamPlayHash(sc);
  if (qx) return `${base}/#${sc.kind === 'home' ? 'home' : 'library'},${qx}`;
  // STEAM-1 slice 2: the Steam game scenarios boot on the mock's two Steam games; nothing else has any (VST-1)
  if (sc.kind === 'library' && ['menu', 'details'].includes(sc.tab) && String(sc.variant).startsWith('steam-')) return `${base}/#library,steamgames`;
  if (String(sc.tab).startsWith('gone-')) return `${base}/#library,gonegames`;
  if (sc.tab === 'windows-macros') return `${base}/#library,steamgames,winmacros`;
  if (sc.kind === 'home' && String(sc.tab).startsWith('steam-')) return `${base}/#home,steamgames`;
  return `${base}/#library${sc.kind === 'sidebar' && sc.hoverColumn ? ',collections' : ''}`;
}

// ---- PC-QUICKEXIT-1: the quick-exit card (screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md 8) ----

/** The mock's `#quickexit=` value a quick-exit scenario boots with (see ui/src/lib/mock.js), or null for any other scenario. */
export function quickExitHash(sc) {
  if (sc?.tab !== 'quick-exit') return null;
  return `quickexit=${{ generic: 'unknown', steam: 'steam', long: 'long', 'steam-game': 'steamgame', dxvk: 'dxvk', parts: 'parts' }[sc.variant] ?? 'onlinefix'}`;
}

/**
 * Problems of the shown card from page measurements; [] when it is fine. Boxes are {left, top, right, bottom, width, height}.
 * Off Home: { home: false, win, card } (VQ-1, VQ-2, VQ-3). On Home also { u, play, more, panel, frame, bar, slot } (VQ-15,
 * VQ-16, VQ-18, VQ-19). Both: { role, ariaLive, dismiss, focusKept, overflowX } (VQ-26, VQ-34, VQ-35).
 */
export function quickExitProblems(m) {
  const bad = [];
  const near = (a, b, tol = 1) => Math.abs(a - b) <= tol;
  const c = m.card;
  if (!m.home) {
    if (!near(m.win.width - c.right, 20)) bad.push(`the card's right edge is ${(m.win.width - c.right).toFixed(1)} px from the window (wanted 20)`);
    if (!near(m.win.height - c.bottom, 20)) bad.push(`the card's bottom is ${(m.win.height - c.bottom).toFixed(1)} px from the window (wanted 20)`);
    const w = Math.min(380, m.win.width - 40);
    if (!near(c.width, w)) bad.push(`the card width is ${c.width.toFixed(1)} px (wanted ${w})`);
  } else {
    const u = m.u;
    if (!near(c.left, 0.05 * m.win.width)) bad.push(`the card's left is ${c.left.toFixed(1)} (wanted the safe x ${(0.05 * m.win.width).toFixed(1)})`);
    if (!near(c.bottom, m.play.top - 24 * u)) bad.push(`the card's bottom is ${c.bottom.toFixed(1)} (wanted Play top - 24u = ${(m.play.top - 24 * u).toFixed(1)})`);
    if (!near(c.width, m.slot)) bad.push(`the card width is ${c.width.toFixed(1)} px (wanted --home-slot ${m.slot})`);
    for (const [what, b] of [['Play', m.play], ['the "…" button', m.more], ['the panel', m.panel], ['the selection frame', m.frame], ['the top bar', m.bar]]) {
      if (b && boxesOverlap(c, b)) bad.push(`the card covers ${what}`);
    }
    if (m.frame && c.top < m.frame.bottom + 16 * u - 1) bad.push(`the card's top ${c.top.toFixed(1)} is above the selection frame's bottom + 16u (${(m.frame.bottom + 16 * u).toFixed(1)})`);
  }
  if (m.role !== 'status') bad.push(`the card's role is ${m.role} (wanted status)`);
  if (m.ariaLive !== 'polite') bad.push(`the card's aria-live is ${m.ariaLive} (wanted polite)`);
  if (m.dismiss !== 'Dismiss') bad.push(`the X is named ${m.dismiss} (wanted Dismiss)`);
  if (!m.focusKept) bad.push('the card took the focus when it appeared');
  if ((m.overflowX ?? []).some((x) => x > 0)) bad.push('a text of the card scrolls sideways');
  return bad;
}

/**
 * Problems of the card about a game's graphics parts (REN-04 screen spec 3: V2, V5, V6), besides those of quickExitProblems.
 * `m`: { cards, after (ms from the end of the game), title, body, buttons (names), rows (log rows, paths, Open Steam), cut
 * (hidden height of the texts and of the card), sameFocus }; `want`: { title, body }.
 */
export function graphicsCardProblems(m, want) {
  const bad = [];
  if (m.cards !== 1) bad.push(`${m.cards} cards are shown (wanted 1, V2)`);
  if (m.after > 1000) bad.push(`the card came ${m.after} ms after the end of the game (wanted 1000 at most, V2)`);
  if (m.title !== want.title) bad.push(`the title is "${m.title}" (wanted "${want.title}", V2)`);
  if (m.body !== want.body) bad.push(`the body is "${m.body}" (wanted "${want.body}", V2)`);
  if (m.buttons.join() !== 'Dismiss') bad.push(`the buttons are ${m.buttons.join(', ')} (wanted Dismiss alone, V5)`);
  if (m.rows) bad.push('the card has a log row, a path or Open Steam (V5)');
  if (m.cut.some((x) => x > 0)) bad.push(`a text of the card is cut (${m.cut.join(', ')} px, V5)`);
  if (!m.sameFocus) bad.push('the focus is not where it was before the card came (V6)');
  return bad;
}

/**
 * Problems of a toast shown off Home over the corner card (screen spec 2.3): the lowest toast's bottom is 10 px above the
 * card's top (VQ-13) and both share the 380 px column's left and right edges (VQ-14), each +/- 1 px; [] when it is fine.
 */
export function quickExitToastProblems({ card, toast }) {
  if (!toast) return ['no toast was shown over the card'];
  const bad = [];
  const near = (a, b) => Math.abs(a - b) <= 1;
  const gap = card.top - toast.bottom;
  if (!near(gap, 10)) bad.push(`the lowest toast's bottom is ${gap.toFixed(1)} px above the card's top (wanted 10, VQ-13)`);
  if (!near(toast.left, card.left) || !near(toast.right, card.right)) {
    bad.push(`the toast spans ${toast.left.toFixed(1)}..${toast.right.toFixed(1)}, the card ${card.left.toFixed(1)}..${card.right.toFixed(1)} (wanted the same edges, VQ-14)`);
  }
  return bad;
}

/**
 * Home is one full-window column (UI-09 R3): no sidebar (and so no rail tooltip left in the page) and
 * `main` as big as the window. `main` is the box of the screen's root, `asides` and `tips` are counts.
 */
export function homeShellProblems({ win, main, asides, tips }) {
  const bad = [];
  if (asides) bad.push('the sidebar is still mounted on Home');
  if (tips) bad.push('a rail tooltip element is still in the page on Home');
  const fills = main && main.left <= 0 && main.top <= 0 && main.right >= win.width && main.bottom >= win.height;
  if (!fills) bad.push(`Home does not fill the window (box ${JSON.stringify(main)} in ${win.width}x${win.height})`);
  return bad;
}

/** Scenario names -> { list: [{ name, kind, tab, file?, id }] } or { error }. No names or "all": every real-page scenario. */
export function expandScenarios(names) {
  const wanted = names.length === 0 || names.includes('all') ? listScenarios() : names;
  const list = [];
  for (const name of wanted) {
    if (name.startsWith('mockup:')) {
      const [file, state] = name.slice('mockup:'.length).split('#');
      if (!file) return { error: 'mockup:<file> needs a file, for example mockup:docs/03-design/SET-13/mockup.html' };
      const tabs = state === undefined ? SETTINGS_TABS : [state];
      for (const tab of tabs) {
        if (!SETTINGS_TABS.includes(tab) && !MOCKUP_EXTRA_STATES.includes(tab)) return { error: `unknown mockup state "${tab}" in ${name}` };
        list.push({ name: `mockup:${file}#${tab}`, kind: 'mockup', tab, file, id: tab });
      }
    } else if (name.startsWith('sidebar:') && listScenarios().includes(name)) {
      const state = name.slice('sidebar:'.length);
      list.push({ name, kind: 'sidebar', tab: null, folded: state.startsWith('rail'), hover: state.endsWith('-hover') && !state.includes('tip'), hoverColumn: state.endsWith('hover-column'), tip: state.includes('tip') ? (state.endsWith('focus') ? 'focus' : 'hover') : null, checkFold: true, width: state.includes('narrow') ? 180 : null, height: state.includes('short') ? 400 : null, bar: state.includes('bar15') ? 15 : null, id: `sidebar-${state}` });
    } else if (PAGE_SCENARIOS.includes(name)) {
      list.push({ name, kind: 'page', tab: name, variant: null, id: name });
    } else if (listScenarios().includes(name)) {
      const [kind, tab, variant] = name.split(':');
      const id = kind === 'library' || kind === 'home' || kind === 'steam' ? [kind, tab, variant].filter(Boolean).join('-') : variant ? `${tab}-${variant}` : tab;
      list.push({ name, kind, tab, variant: variant ?? null, id, ...(name === 'home:menu-bottom' ? { height: 480 } : {}) });
    } else {
      return { error: `unknown scenario ${name}; known: ${listScenarios().join(', ')}, mockup:<file>[#tab]` };
    }
  }
  return { list };
}

/** Where a scenario's PNG goes (relative to the repository root unless --out is absolute). */
export function outputPath(scenario, { item, out }) {
  const dir = out ?? `docs/03-design/${item ?? '_unsorted'}/${scenario.kind === 'mockup' ? 'mockup' : 'real'}`;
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

// ---- UI-03 + UI-05: the rail without a bare count, and its tooltips (docs/03-design/UI-03/screen-spec.md, C1-C4, T1-T13) ----

/** The tooltip text the spec table asks for. `count` undefined: no count (tiles, buttons); `off`: a system with no core. */
export function expectedRailTip({ name, count, off = false }) {
  if (count === undefined) return name;
  return `${name} · ${count} game${count === 1 ? '' : 's'}${off ? ' · no core' : ''}`;
}

/** 'rgb(1, 2, 3)', 'rgba(1, 2, 3, 1)' or 'color(srgb 0.1 0.2 0.3)' -> [1, 2, 3]; null for transparent or anything else. */
export function parseRgb(css) {
  // a colour made by color-mix() is reported as color(srgb 0.13 0.14 0.17) (channels 0-1) by Chrome
  const c = /^color\(srgb\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*([\d.]+))?\s*\)$/.exec(String(css).trim());
  if (c) return c[4] !== undefined && Number(c[4]) === 0 ? null : [c[1], c[2], c[3]].map((v) => Math.round(Number(v) * 255));
  const m = /^rgba?\(\s*(\d+)[ ,]+(\d+)[ ,]+(\d+)(?:[ ,/]+([\d.]+))?\s*\)$/.exec(String(css).trim());
  if (!m) return null;
  if (m[4] !== undefined && Number(m[4]) === 0) return null;
  return [Number(m[1]), Number(m[2]), Number(m[3])];
}

/** WCAG contrast ratio of two [r, g, b]. */
export function contrastRatio(a, b) {
  const lum = ([r, g, bl]) => {
    const f = (v) => ((v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(bl);
  };
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** T7: the name and the count part of the tooltip are at least 4.5:1 on its background. m: { name: { fg, bg }, count: { fg, bg } } (CSS colours). */
export function tipContrastProblems(m) {
  const out = [];
  for (const k of ['name', 'count']) {
    const fg = parseRgb(m[k].fg);
    const bg = parseRgb(m[k].bg);
    if (!fg || !bg) out.push(`the tooltip ${k} colours cannot be read (${m[k].fg} on ${m[k].bg})`);
    else if (contrastRatio(fg, bg) < 4.5) out.push(`the tooltip ${k} contrast is ${contrastRatio(fg, bg).toFixed(2)}:1 (wanted 4.5:1)`);
  }
  return out;
}

/**
 * C1-C3, rail at rest. m: { numbers: [{ text }] visible elements whose text is only digits; hidden: { cnt, small: [display], nm: [display] };
 * rightmostText: x of the right edge of the right-most visible text; headrow: { height, rowCy, sep: { height, cy, width } | null }; maxGap: the
 * tallest empty gap in the list between the last Library/Native icon and the first system icon, separator excluded }.
 */
export function railCountProblems(m) {
  const out = [];
  for (const n of m.numbers) out.push(`a bare number "${n.text}" is visible in the rail`);
  if (m.hidden.cnt !== 'none') out.push(`the Systems .cnt is shown in the rail (display ${m.hidden.cnt})`);
  if (m.hidden.small.some((d) => d !== 'none')) out.push('a small count is shown in the rail');
  if (m.hidden.nm.some((d) => d !== 'none')) out.push('a .nm name is shown in the rail');
  if (m.rightmostText > 52) out.push(`text is visible right of x 52 in the rail (to x ${Math.round(m.rightmostText)})`);
  const h = m.headrow;
  if (Math.abs(h.height - 9) > 1) out.push(`the Systems heading row is ${Math.round(h.height)} px tall (wanted 9 px)`);
  if (!h.sep) out.push('the Systems heading row has no separator line');
  else {
    if (Math.abs(h.sep.height - 1) > 0.5) out.push(`the separator is ${h.sep.height} px high (wanted 1 px)`);
    if (Math.abs(h.sep.cy - h.rowCy) > 1) out.push('the separator is not centred in its row');
    if (Math.abs(h.sep.width - 36) > 1) out.push(`the separator is ${Math.round(h.sep.width)} px wide (wanted 36 px)`);
  }
  if (m.maxGap > 10) out.push(`an empty gap of ${Math.round(m.maxGap)} px in the rail list (wanted 10 px at most)`);
  return out;
}

/** C4: in the expanded sidebar the Systems heading count is still shown and equals the number of systems. */
export function expandedCountProblems(m) {
  const out = [];
  if (m.display === 'none' || m.width <= 0) out.push('the Systems heading count is not shown in the expanded sidebar');
  else if (Number(m.text) !== m.expected) out.push(`the Systems heading count is ${m.text}, wanted ${m.expected}`);
  return out;
}

/**
 * One shown tooltip (T1, T3, T4, T6, T7, T11). m: { expected, text, label, hasTitle, box, item, railRight, vw, vh, pointerEvents, hit,
 * clippers: [what], fontSize }. Boxes are { left, top, right, bottom } in viewport px; `item` is the item's whole box.
 */
export function tipProblems(m) {
  const out = [];
  if (m.text !== m.expected) out.push(`the tooltip text is "${m.text}", wanted "${m.expected}"`);
  if (m.label !== m.expected) out.push(`the aria-label is "${m.label}", wanted "${m.expected}"`);
  if (m.hasTitle) out.push('the item still has a native title attribute (two tooltips would show)');
  const b = m.box;
  const inside = b.top >= 8 - 1 && b.bottom <= m.vh - 8 + 1 && b.right <= m.vw - 8 + 1 && b.left >= 7;
  if (!inside) out.push(`the tooltip is not inside the window with 8 px margins (${Math.round(b.left)},${Math.round(b.top)} to ${Math.round(b.right)},${Math.round(b.bottom)} in ${m.vw}x${m.vh})`);
  const wide = b.right - b.left;
  if (Math.abs(b.left - m.railRight - 8) > 1 && !(b.right > m.vw - 8 - 1 && wide > 0 && m.vw - 8 - wide < m.railRight + 8)) out.push(`the tooltip is ${Math.round(b.left - m.railRight)} px from the rail, wanted 8 px`);
  const dy = (b.top + b.bottom) / 2 - (m.item.top + m.item.bottom) / 2;
  // off-centre is allowed only when the centred position would have left the 8 px margins
  const half = (b.bottom - b.top) / 2;
  const icy = (m.item.top + m.item.bottom) / 2;
  const clamped = icy - half < 8 - 1 || icy + half > m.vh - 8 + 1;
  if (Math.abs(dy) > 1 && !clamped) out.push(`the tooltip centre is ${Math.round(dy)} px from the item centre`);
  if (!m.hit) out.push('the tooltip is clipped or covered (nothing of it is at its centre point)');
  for (const c of m.clippers) out.push(`an ancestor of the tooltip clips it: ${c} (wanted overflow visible)`);
  if (m.pointerEvents !== 'none') out.push(`the tooltip has pointer-events ${m.pointerEvents}, wanted none`);
  if (Math.abs(m.fontSize - 12.5) > 0.5) out.push(`the tooltip font is ${m.fontSize} px, wanted 12.5`);
  return out;
}

/** T5: the boxes of the rail items, the dock and the page, and the document's scroll size, are identical with and without the tooltip. */
export function tipShiftProblems(before, during) {
  const out = [];
  if (before.boxes.length !== during.boxes.length) return [`the number of boxes changed from ${before.boxes.length} to ${during.boxes.length}`];
  before.boxes.forEach((a, i) => {
    const c = during.boxes[i];
    for (const k of ['left', 'top', 'right', 'bottom']) {
      if (Math.abs(a[k] - c[k]) > 0.5) {
        out.push(`box ${i} moved: ${k} ${a[k]} -> ${c[k]} while the tooltip shows`);
        break;
      }
    }
  });
  if (before.scroll.w !== during.scroll.w || before.scroll.h !== during.scroll.h) out.push(`the document scroll size changed from ${before.scroll.w}x${before.scroll.h} to ${during.scroll.w}x${during.scroll.h}`);
  return out;
}

/** T2, T8, T9, T11 from booleans (true = the wanted outcome); null = the check does not apply to this run. */
export function tipTimingProblems(m) {
  const out = [];
  const want = (v, msg) => v === false && out.push(msg);
  want(m.hidden250, 'the tooltip is already visible 250 ms after the pointer rests (wanted about 400 ms)');
  want(m.shown600, 'the tooltip is not visible 600 ms after the pointer rests');
  want(m.neighbour100, 'moving to a neighbouring item while one is shown did not show the new tooltip within 100 ms');
  want(m.focus150, 'the tooltip is not visible 150 ms after keyboard focus');
  want(m.goneAfterLeave, 'the tooltip did not go within 100 ms of the pointer leaving the item');
  want(m.goneAfterClick, 'the tooltip did not go within 100 ms of a click');
  want(m.goneAfterScroll, 'the tooltip did not go within 100 ms of a scroll of the list');
  want(m.goneAfterEscape, 'the tooltip did not go within 100 ms of Escape');
  want(m.focusKept, 'Escape moved the focus away from the item');
  want(m.goneAfterBlur, 'the tooltip did not go within 100 ms of the focus leaving');
  if (m.maxVisible > 1) out.push(`${m.maxVisible} tooltips were visible at once (wanted one)`);
  if (m.expandedVisible > 0) out.push('the custom tooltip showed in the expanded sidebar');
  return out;
}

// ---- UI-06: the rail without the hover nudge (docs/03-design/UI-06/screen-spec.md, C1-C8) ----

/** The rail's centre line as measured (DES-17 calls it 32; spec rev 2: 31.5 +/- 1) and the fill of a hovered row measured before the change (C4 reference). */
export const RAIL_CENTRE = 31.5;
export const RAIL_FILL_REF = { rest: 'rgba(0, 0, 0, 0)', hover: 'rgb(32, 35, 43)', rail: 'rgb(15, 18, 26)', ratio: 1.19, ratioTol: 0.03, channelTol: 2, active: 'rgb(19, 23, 36)', minVsActive: 1.10 };
/** The row width of the rail (spec rev 2: 51 +/- 1). */
export const RAIL_ROW_WIDTH = 51;

const BOX_KEYS = ['left', 'top', 'right', 'bottom'];
const cxOf = (b) => (b.left + b.right) / 2;
const cyOf = (b) => (b.top + b.bottom) / 2;
const isIdentity = (t) => t === 'none' || /^matrix\(1, 0, 0, 1, 0, 0\)$/.test(String(t));

/**
 * C1-C3 for one rail item. m: { what, rest, hover, focus, prev?, next? } where rest/hover/focus are { btn, icon, transform } (boxes
 * { left, top, right, bottom }) and prev/next are the neighbours as { rest, hover, focus } of boxes only. [] when it is fine.
 * The icon is judged by its centre: a row's own icon effect (the system icon grows 12 % on hover) is not the nudge. `waiveY`: the logo's own
 * 1 px vertical lift is not checked (only x).
 */
export function railHoverItemProblems(m) {
  const out = [];
  const x0 = cxOf(m.rest.icon);
  if (Math.abs(x0 - RAIL_CENTRE) > 1) out.push(`"${m.what}": the icon is at x ${x0.toFixed(1)} at rest, wanted ${RAIL_CENTRE} +/- 1`);
  for (const k of ['hover', 'focus']) {
    const x = cxOf(m[k].icon);
    if (Math.abs(x - x0) > 1) out.push(`"${m.what}": the icon is at x ${x.toFixed(1)} at ${k}, at rest it is at ${x0.toFixed(1)} (wanted the same +/- 1)`);
  }
  for (const k of ['hover', 'focus']) {
    const a = m.rest.btn;
    const b = m[k].btn;
    for (const e of BOX_KEYS) if (Math.abs(a[e] - b[e]) > 0.5) { out.push(`"${m.what}": the button box moved at ${k} (${e} ${a[e]} -> ${b[e]})`); break; }
    if (Math.abs(cxOf(m.rest.icon) - cxOf(m[k].icon)) > 0.5 || (!m.waiveY && Math.abs(cyOf(m.rest.icon) - cyOf(m[k].icon)) > 0.5)) out.push(`"${m.what}": the icon centre moved at ${k}`);
    if (!isIdentity(m[k].transform)) out.push(`"${m.what}": the button has transform ${m[k].transform} at ${k}, wanted none`);
  }
  for (const [side, n] of [['above', m.prev], ['below', m.next]]) {
    if (!n) continue;
    for (const k of ['hover', 'focus']) for (const e of BOX_KEYS) if (Math.abs(n.rest[e] - n[k][e]) > 0.5) { out.push(`"${m.what}": the item ${side} moved at ${k} (${e} ${n.rest[e]} -> ${n[k][e]})`); break; }
  }
  return out;
}

/**
 * UI-10 C1-C3 (it supersedes UI-06 C4, "the fill is unchanged") for one row or the fold button with a hover fill.
 * m: { what, rest, hover (CSS background colours), rail (the sidebar's), width (the hovered button's, rail only: leave out in the expanded sidebar),
 * active (the active row's fill, optional), ref }.
 * Problems: no change of colour, a fill other than rgb(32, 35, 43) (+/- 2 per channel), a contrast against the sidebar other than 1.19 (+/- 0.03),
 * a contrast against the active fill under 1.10, a fill narrower than the row (51 +/- 1).
 */
export function railFillProblems(m) {
  const out = [];
  const ref = m.ref ?? RAIL_FILL_REF;
  const hover = parseRgb(m.hover);
  const rail = parseRgb(m.rail);
  if (m.hover === m.rest) out.push(`"${m.what}": the hover background is the same as at rest (${m.rest})`);
  if (!hover || !rail) return [...out, `"${m.what}": the hover colours cannot be read (${m.hover} on ${m.rail})`];
  const want = parseRgb(ref.hover);
  if (hover.some((v, i) => Math.abs(v - want[i]) > ref.channelTol)) out.push(`"${m.what}": the hover fill is ${m.hover}, wanted ${ref.hover} +/- ${ref.channelTol} per channel`);
  const ratio = contrastRatio(hover, rail);
  if (Math.abs(ratio - ref.ratio) > ref.ratioTol) out.push(`"${m.what}": the hover fill contrast against the sidebar is ${ratio.toFixed(2)}:1, wanted ${ref.ratio} +/- ${ref.ratioTol}`);
  const active = m.active ? parseRgb(m.active) : null;
  if (m.active && !active) out.push(`"${m.what}": the active fill cannot be read (${m.active})`);
  else if (active) {
    const r = contrastRatio(hover, active);
    if (r < ref.minVsActive) out.push(`"${m.what}": the hover fill against the active fill is ${r.toFixed(2)}:1, wanted at least ${ref.minVsActive}`);
  }
  if (m.width !== undefined && Math.abs(m.width - RAIL_ROW_WIDTH) > 1) out.push(`"${m.what}": the hover fill is ${m.width} px wide (wanted the whole ${RAIL_ROW_WIDTH} px row)`);
  return out;
}

/** UI-10 C4: a hovered row's text and icon are --text and the icon is fully opaque. m: { what, color, text (the token), svgOpacity }. */
export function hoverInkProblems(m) {
  const out = [];
  if (m.color !== m.text) out.push(`"${m.what}": the hover text colour is ${m.color}, wanted --text ${m.text}`);
  if (m.svgOpacity !== undefined && Number(m.svgOpacity) !== 1) out.push(`"${m.what}": the icon opacity is ${m.svgOpacity} on hover, wanted 1`);
  return out;
}

/**
 * UI-10 C5: the active row, hovered, keeps the accent text and the 3 px accent left bar. m: { what, color, accent, barColor, barWidth, noBar }.
 * `noBar`: the rail has no left bar at all (border-left-width 0 since before UI-10), so only the text is judged there.
 */
export function activeHoverProblems(m) {
  const out = [];
  if (m.color !== m.accent) out.push(`"${m.what}": the active row's text is ${m.color} on hover, wanted the accent ${m.accent}`);
  if (m.noBar) return out;
  if (m.barColor !== m.accent) out.push(`"${m.what}": the active row's bar is ${m.barColor} on hover, wanted the accent ${m.accent}`);
  if (parseFloat(m.barWidth) !== 3) out.push(`"${m.what}": the active row's bar is ${m.barWidth} wide on hover, wanted 3px`);
  return out;
}

/**
 * UI-10 C5 for an active system row: it has its own colour (text --text, bar --c, a gradient), not the accent, and hover must not change
 * it. m: { what, rest, hover } each { color, bar: { color, width } }.
 */
export function activeSystemHoverProblems(m) {
  const out = [];
  if (m.hover.color !== m.rest.color) out.push(`"${m.what}": the active system row's text went from ${m.rest.color} to ${m.hover.color} on hover`);
  if (m.hover.bar.color !== m.rest.bar.color || m.hover.bar.width !== m.rest.bar.width) out.push(`"${m.what}": the active system row's bar went from ${m.rest.bar.width} ${m.rest.bar.color} to ${m.hover.bar.width} ${m.hover.bar.color} on hover`);
  return out;
}

/**
 * UI-10 C10: in a hovered expanded row the count is --muted (+/- 2 per channel) with at least 4.5:1 on the row's fill; at rest it is --faint.
 * m: { what, rest, hover, bg, muted, faint, ratio? } colours are CSS strings; `ratio` (expected contrast, +/- 0.05) is judged when given.
 */
export function countHoverProblems(m) {
  const out = [];
  const near = (a, b) => { const x = parseRgb(a), y = parseRgb(b); return !!x && !!y && x.every((v, i) => Math.abs(v - y[i]) <= 2); };
  if (!near(m.rest, m.faint)) out.push(`"${m.what}": the count at rest is ${m.rest}, wanted --faint ${m.faint}`);
  if (!near(m.hover, m.muted)) out.push(`"${m.what}": the count on hover is ${m.hover}, wanted --muted ${m.muted}`);
  const fg = parseRgb(m.hover), bg = parseRgb(m.bg);
  if (fg && bg) {
    const r = contrastRatio(fg, bg);
    if (r < 4.5) out.push(`"${m.what}": the count on hover has contrast ${r.toFixed(2)}:1 on the row fill, wanted at least 4.5`);
    else if (m.ratio !== undefined && Math.abs(r - m.ratio) > 0.05) out.push(`"${m.what}": the count on hover has contrast ${r.toFixed(2)}:1, expected ${m.ratio} +/- 0.05`);
  }
  return out;
}

/** UI-10 C6: the focus-visible outline is 2 px solid accent. m: { what, width, style, color, accent }. */
export function focusRingProblems(m) {
  const out = [];
  if (parseFloat(m.width) !== 2 || m.style !== 'solid') out.push(`"${m.what}": the focus outline is ${m.width} ${m.style}, wanted 2px solid`);
  if (m.color !== m.accent) out.push(`"${m.what}": the focus outline colour is ${m.color}, wanted the accent ${m.accent}`);
  return out;
}

/**
 * UI-10 C9: hover, active and focus are three distinct looks. m: { what, states: { hover, active, focus } }, each { bg, color, bar, ring }
 * (strings). Two states are the same when none of the four differs. [] when all three pairs differ.
 */
export function distinctStatesProblems(m) {
  const out = [];
  const names = Object.keys(m.states);
  for (let i = 0; i < names.length; i++) for (let j = i + 1; j < names.length; j++) {
    const a = m.states[names[i]];
    const b = m.states[names[j]];
    if (['bg', 'color', 'bar', 'ring'].every((k) => a[k] === b[k])) out.push(`"${m.what}": ${names[i]} and ${names[j]} look the same (${JSON.stringify(a)})`);
  }
  return out;
}

/**
 * UI-10 C8: a hover UI-10 leaves alone keeps its value. m: { what, hover: { bg, color, transform }, want: { bg, color, transform } }. [] when equal.
 */
export function untouchedHoverProblems(m) {
  return ['bg', 'color', 'transform'].filter((k) => m.want[k] !== undefined && m.hover[k] !== m.want[k]).map((k) => `"${m.what}": the hover ${k} is ${m.hover[k]}, wanted ${m.want[k]} (unchanged by UI-10)`);
}

/**
 * C4 for the other item types. m: { what, kind: 'tile' | 'add', rest, hover } with { bg, border, color, filter } and faint, text (the
 * tokens as CSS colours). Tile: border goes to --faint and text to --text, background unchanged. Add games: filter brightness(1.08),
 * background unchanged. [] when it is fine.
 */
export function railCueProblems(m) {
  const out = [];
  if (m.hover.bg !== m.rest.bg) out.push(`"${m.what}": the background changed on hover (${m.rest.bg} -> ${m.hover.bg}), wanted unchanged`);
  if (m.kind === 'tile') {
    if (m.hover.border !== m.faint) out.push(`"${m.what}": the border is ${m.hover.border} on hover, wanted --faint ${m.faint}`);
    if (m.hover.color !== m.text) out.push(`"${m.what}": the text is ${m.hover.color} on hover, wanted --text ${m.text}`);
  } else if (m.hover.filter !== 'brightness(1.08)') out.push(`"${m.what}": the filter is ${m.hover.filter} on hover, wanted brightness(1.08)`);
  return out;
}

/** C6: in the expanded sidebar a hovered row still moves 2 px right and comes back. m: { what, rest, hover, left } (button left edges). */
export function expandedNudgeProblems(m) {
  const out = [];
  if (Math.abs(m.hover - m.rest - 2) > 0.5) out.push(`"${m.what}": the expanded row moved ${(m.hover - m.rest).toFixed(1)} px on hover (wanted 2 +/- 0.5)`);
  if (Math.abs(m.left - m.rest) > 0.5) out.push(`"${m.what}": the expanded row did not return after the pointer left (x ${m.left}, at rest ${m.rest})`);
  return out;
}

/** C7: after a fold or unfold with the pointer resting on an item, nothing is stuck. m: { what, when, cx, transform }. */
export function railStuckProblems(m) {
  const out = [];
  if (Math.abs(m.cx - RAIL_CENTRE) > 1) out.push(`"${m.what}": ${m.when}, the hovered icon is at x ${m.cx.toFixed(1)}, wanted ${RAIL_CENTRE} +/- 1`);
  if (!isIdentity(m.transform)) out.push(`"${m.what}": ${m.when}, the button has transform ${m.transform}, wanted none`);
  return out;
}

// ---- UI-09 W3 step 2: where a menu opened from a button goes (R19) ----

/**
 * Problems of an open menu opened from `button` in `win` ({ left, top, right, bottom } boxes; `win` { width, height }):
 * the menu must lie inside the window (`pad` px from each edge, default 20 minus 1 for rounding) and must not
 * share area with the button. [] when it is fine.
 */
export function menuPlacementProblems({ menu, button, win, pad = 19 }) {
  const out = [];
  if (menu.left < pad || menu.top < pad || menu.right > win.width - pad || menu.bottom > win.height - pad) {
    out.push(`the menu is outside the window (${Math.round(menu.left)},${Math.round(menu.top)} to ${Math.round(menu.right)},${Math.round(menu.bottom)} in ${win.width}x${win.height}, wanted ${pad} px inside)`);
  }
  if (boxesOverlap(menu, button)) out.push('the menu covers the button it opened from');
  return out;
}

// ---- UI-09 W3 step 5: the real Home screen (screen-spec section 7) ----

const near = (a, b, tol = 1) => Math.abs(a - b) <= tol;

/**
 * Problems of the first state of Home against the spec's numbers (V1, V3, V5, V6, V7, V14-V17, V30, V33, V34), from what
 * the page measured: `win`, `u` (the page's `--u`), `hero`, `bar` and `current` and `play` and `more` (boxes, the current
 * tile's box is the transformed one), `tiles` ([{ w, h, scale }] layout size and transform scale of every tile in the DOM),
 * `pitches` (left-to-left distances of neighbouring tiles that are not enlarged), `caption` ({ left, top }) and `atEdge`
 * (what lies at the point 2 px in from the left edge, mid-height: 'hero' or a sidebar). `[]` when it is right.
 */
export function homeOpenProblems(m) {
  const bad = [];
  const { width: W, height: H } = m.win;
  const u = m.u;
  const sx = W * 0.05, sy = H * 0.05;
  const want = homeScale(W, H);
  if (!near(u, want, 0.01)) bad.push(`--u is ${u}, wanted ${want.toFixed(2)}`);
  if (m.atEdge !== 'hero') bad.push(`the sidebar (or something else, "${m.atEdge}") lies at the left edge of Home, wanted the hero`);
  const h = m.hero;
  if (h.left !== 0 || h.top !== 0 || h.right < W || h.bottom < H) bad.push(`the hero box is ${JSON.stringify(h)}, wanted 0,0 to ${W},${H}`);
  if (!near(m.bar.left, sx) || !near(m.bar.right, W - sx)) bad.push(`top bar is at x ${m.bar.left.toFixed(1)} to ${m.bar.right.toFixed(1)}, wanted ${sx} to ${W - sx}`);
  if (!near(m.bar.top, sy)) bad.push(`top bar top is ${m.bar.top.toFixed(1)}, wanted ${sy}`);
  if (!near(m.bar.bottom - m.bar.top, 56 * u)) bad.push(`top bar is ${(m.bar.bottom - m.bar.top).toFixed(1)} high, wanted ${(56 * u).toFixed(1)}`);
  for (const t of m.tiles) {
    if (!near(t.w, TILE * u) || !near(t.h, TILE * u)) bad.push(`a tile is ${t.w} x ${t.h}, wanted ${(TILE * u).toFixed(1)} x ${(TILE * u).toFixed(1)}`);
  }
  const big = m.tiles.filter((t) => t.scale > 1.04);
  if (big.length !== 1) bad.push(`${big.length} tiles are enlarged, wanted exactly 1`);
  else if (!near(big[0].scale, FOCUS_SCALE, 0.005)) bad.push(`the enlarged tile has scale ${big[0].scale}, wanted ${FOCUS_SCALE}`);
  for (const p of m.pitches) if (!near(p, PITCH * u)) bad.push(`tile pitch ${p}, wanted ${(PITCH * u).toFixed(1)}`);
  // the enlarged box starts (20 - (TILE x 1.12 - TILE) / 2)u = 8.96u inside the shelf corner (it was 7.04u, "7u", with the 216 tile; screen spec VF9 still says 7u)
  const grown = 20 - (TILE * FOCUS_SCALE - TILE) / 2;
  if (!near(m.current.left, sx + grown * u)) bad.push(`current tile left is ${m.current.left.toFixed(1)}, wanted ${(sx + grown * u).toFixed(1)}`);
  const shelfTop = m.bar.bottom + 24 * u;
  if (!near(m.current.top, shelfTop + grown * u)) bad.push(`current tile top is ${m.current.top.toFixed(1)}, wanted ${(shelfTop + grown * u).toFixed(1)}`);
  if (!near(m.caption.left, sx)) bad.push(`caption left is ${m.caption.left.toFixed(1)}, wanted ${sx}`);
  if (!near(m.caption.top, sy + CAPTION_TOP * u)) bad.push(`caption top is ${m.caption.top.toFixed(1)}, wanted ${(sy + CAPTION_TOP * u).toFixed(1)}`);
  const p = m.play;
  if (!near(p.height, 72 * u)) bad.push(`Play is ${p.width.toFixed(1)} x ${p.height.toFixed(1)}, wanted ${(72 * u).toFixed(1)} high`);
  if (p.width < 280 * u - 1) bad.push(`Play is ${p.width.toFixed(1)} wide, wanted at least ${(280 * u).toFixed(1)}`);
  if (!near(p.left, sx)) bad.push(`Play left is ${p.left.toFixed(1)}, wanted ${sx}`);
  if (!near(p.bottom, H - sy - 56 * u)) bad.push(`Play bottom is ${p.bottom.toFixed(1)}, wanted ${(H - sy - 56 * u).toFixed(1)}`);
  const r = m.more;
  if (!near(r.width, 72 * u) || !near(r.height, 72 * u)) bad.push(`"..." is ${r.width.toFixed(1)} x ${r.height.toFixed(1)}, wanted ${(72 * u).toFixed(1)} square`);
  if (!near(r.left, p.right + 16 * u)) bad.push(`"..." left is ${r.left.toFixed(1)}, wanted ${(p.right + 16 * u).toFixed(1)}`);
  if (!near((r.top + r.bottom) / 2, (p.top + p.bottom) / 2)) bad.push('"..." is not centred on Play');
  // V37: the panel with a thumbnail is 196u high, the 1 px border inside it (an inset shadow, not a border that adds 2 px)
  const q = m.panel;
  if (q && typeof q === 'object') {
    if (!near(q.bottom, p.bottom)) bad.push(`panel bottom is ${q.bottom.toFixed(1)}, wanted Play bottom ${p.bottom.toFixed(1)}`);
    if (q.thumb && !near(q.height, 196 * u)) bad.push(`panel is ${q.height.toFixed(1)} high, wanted ${(196 * u).toFixed(1)} (196u, border inside)`);
  }
  return bad;
}

/** What each Escape closes on Home, from the open layers: the menu, the search text, the search field, then Home itself. */
export function escapeLadder({ menu, query, search }) {
  const steps = [];
  if (menu) steps.push('menu');
  if (search && query) steps.push('clear');
  if (search) steps.push('close');
  steps.push('leave');
  return steps;
}

/** Problems of one key press on Home: `want` { tile, zone } against `after`. `before` is only for the message. */
export function homeNavProblems({ step, before, after, want }) {
  const bad = [];
  if (after.zone !== want.zone) bad.push(`${step}: focus is in the ${after.zone}, wanted the ${want.zone} (it was in the ${before.zone})`);
  if (want.tile !== undefined && after.tile !== want.tile) bad.push(`${step}: tile ${after.tile}, wanted ${want.tile}`);
  return bad;
}


// ---- the checks added after the Tester's FAIL of step 5 (screen-spec 15, V99-V106, V45b) ----

const px = (n) => n.toFixed(1);
const cx = (b) => (b.top + b.bottom) / 2;

/**
 * V9-V12, V99, V100: the top bar at one window. `m`: `win`, `u`, `bar` (box, `scrollWidth`, `clientWidth`), `back` { box },
 * `sep` { width, height, marginLeft, marginRight }, `tabs` [{ box, textWidth, textHeight }], `strip` { scrollWidth, clientWidth },
 * `search`, `settings` { box }, `clock` { box, textHeight }. The tab padding is 28u from 1280 css px wide, 16u below.
 */
export function homeBarProblems(m) {
  const bad = [];
  const { u } = m;
  const narrow = m.win.width < 1280;
  const pad = (narrow ? 16 : 28) * u;
  const centre = cx(m.bar);
  const off = (name, b) => {
    if (Math.abs(cx(b) - centre) > 1) bad.push(`${name} is ${Math.abs(cx(b) - centre).toFixed(1)} px off the bar centre (V12)`);
  };
  off('Back', m.back.box);
  m.tabs.forEach((t, i) => {
    const n = i + 1;
    if (!near(t.box.height, 56 * u)) bad.push(`tab ${n} is ${px(t.box.height)} high, wanted ${px(56 * u)} (56u)`);
    if (t.textHeight > 32 * u + 1) bad.push(`the label of tab ${n} is not on one line (text height ${px(t.textHeight)}, at most ${px(32 * u + 1)})`);
    const want = t.textWidth + 2 * pad;
    if (!near(t.box.width, want, 2)) bad.push(`tab ${n} is ${px(t.box.width)} wide, wanted ${px(want)} = text ${px(t.textWidth)} + 2 x ${px(pad)} padding`);
    if (i && !near(t.box.left - m.tabs[i - 1].box.right, 8 * u)) bad.push(`the gap before tab ${n} is ${px(t.box.left - m.tabs[i - 1].box.right)}, wanted ${px(8 * u)} (8u)`);
    off(`tab ${n}`, t.box);
  });
  for (const [name, b] of [['Search', m.search.box], ['Settings', m.settings.box]]) {
    if (!near(b.width, 56 * u) || !near(b.height, 56 * u)) bad.push(`${name} is ${px(b.width)} x ${px(b.height)}, wanted ${px(56 * u)} square (56u)`);
    off(name, b);
  }
  const c = m.clock;
  if (c.textHeight > 32 * u + 1 || c.box.height > 32 * u + 1) bad.push(`the clock is not on one line (text height ${px(c.textHeight)}, box ${px(c.box.height)}, at most ${px(32 * u + 1)})`);
  if (!narrow && c.box.width < 72 * u - 1) bad.push(`the clock is ${px(c.box.width)} wide, wanted at least 72u (${px(72 * u)})`);
  off('the clock', c.box);
  const margin = (narrow ? 8 : 16) * u;
  if (!near(m.sep.width, 1) || !near(m.sep.height, 28 * u)) bad.push(`separator is ${px(m.sep.width)} x ${px(m.sep.height)}, wanted 1 x ${px(28 * u)}`);
  if (!near(m.sep.marginLeft, margin) || !near(m.sep.marginRight, margin)) bad.push(`separator margin ${px(m.sep.marginLeft)} / ${px(m.sep.marginRight)}, wanted ${px(margin)} (${narrow ? 8 : 16}u) each side`);
  const last = m.tabs[m.tabs.length - 1];
  if (last) {
    const gap = m.search.box.left - last.box.right;
    if (gap < 16 * u - 1) bad.push(`only ${px(gap)} px between the last tab and Search, wanted ${px(16 * u)} (16u)`);
  }
  // V10: the underline of the selected tab is as wide as its label (its inset is the tab padding)
  if (m.underline && !near(m.underline.width, m.tabs[m.underline.tab].textWidth, 1)) bad.push(`the selected tab underline is ${px(m.underline.width)} wide, wanted the label width ${px(m.tabs[m.underline.tab].textWidth)} +/- 1 (inset = the ${narrow ? 16 : 28}u padding, V10)`);
  if (m.bar.scrollWidth !== m.bar.clientWidth) bad.push(`the bar scrolls (scrollWidth ${m.bar.scrollWidth}, clientWidth ${m.bar.clientWidth})`);
  // scrollWidth and clientWidth are rounded separately: a strip at a fractional position (298.6 px wide, as the System button shrinks by a fraction, UI-40) can read 299 and 298 without being scrollable
  if (Math.abs(m.strip.scrollWidth - m.strip.clientWidth) > 1) bad.push(`the tab strip is scrolled or scrollable (scrollWidth ${m.strip.scrollWidth}, clientWidth ${m.strip.clientWidth})`);
  return bad;
}

/**
 * V102, V103: the "..." menu at one window. `m`: `win`, `u`, `bar` { bottom }, `play` { top }, `menu` (box), `natural` (the height
 * the content wants, px), `scrolls` (scrollHeight > clientHeight), `overflowY`, `headerTop` (after scrolling the list to the end) and
 * `lastRowInside` (after Down to the last row, that row is fully inside the menu box).
 */
export function homeMenuProblems(m) {
  const bad = [];
  const { u, menu } = m;
  const floor = m.bar.bottom + 24 * u;
  const bottom = m.play.top - 16 * u;
  const cap = bottom - floor;
  if (menu.top < floor - 1) bad.push(`menu top ${px(menu.top)} is above the bar bottom + 24u (${px(floor)})`);
  if (!near(menu.bottom, bottom)) bad.push(`menu bottom ${px(menu.bottom)}, wanted Play top - 16u (${px(bottom)})`);
  if (menu.height > cap + 1) bad.push(`menu is ${px(menu.height)} high, taller than the cap ${px(cap)}`);
  if (m.natural > cap + 1) {
    if (!m.scrolls) bad.push(`the menu does not scroll although its content (${px(m.natural)}) is taller than the cap ${px(cap)}`);
    if (m.overflowY !== 'auto') bad.push(`overflow-y is ${m.overflowY}, wanted auto`);
    if (!near(m.headerTop, menu.top + 8 * u)) bad.push(`header row top ${px(m.headerTop)} after scrolling to the end, wanted menu top + 8u (${px(menu.top + 8 * u)})`);
    if (!m.lastRowInside) bad.push('the last row of the menu is not fully inside the menu box after Down presses');
  } else {
    if (m.scrolls) bad.push('the menu scrolls although its content fits');
    if (!near(menu.height, m.natural)) bad.push(`menu is ${px(menu.height)} high, wanted its natural height ${px(m.natural)}`);
  }
  return bad;
}

/**
 * V104-V106: the "Playing" banner and a toast share one slot. `m`: `win`, `u`, `banner`, `toast` (boxes), `others` { shelf, caption,
 * play, more, panel }, `infoBottom` (the bottom of the info line) and `bannerAfterToast` (the banner's box once the toast left).
 */
export function homeSlotProblems(m) {
  const bad = [];
  const { u, banner, toast } = m;
  const { width: W, height: H } = m.win;
  const sx = W * 0.05, sy = H * 0.05;
  const o = m.others;
  const playTop = o.play.top;
  const slotRight = o.panel.left - 24 * u;
  const touches = (name, b) => {
    for (const [what, other] of Object.entries(o)) if (boxesOverlap(b, other)) bad.push(`${name} overlaps the ${what}`);
  };
  if (banner.height > 80 * u + 1) bad.push(`the banner is ${px(banner.height)} high, wanted at most 80u (${px(80 * u)})`);
  if (banner.top < m.infoBottom + 8 * u - 1) bad.push(`banner top ${px(banner.top)} is closer than 8u to the info line bottom (${px(m.infoBottom)})`);
  if (!near(banner.bottom, playTop - 24 * u)) bad.push(`banner bottom ${px(banner.bottom)}, wanted Play top - 24u (${px(playTop - 24 * u)})`);
  if (banner.right > slotRight + 1) bad.push(`banner right ${px(banner.right)} is past panel left - 24u (${px(slotRight)})`);
  if (!near(banner.left, sx) || banner.right > W - sx + 1 || banner.bottom > H - sy + 1) bad.push(`the banner is outside the safe area (${px(banner.left)}, ${px(banner.right)}, ${px(banner.bottom)})`);
  touches('the banner', banner);
  if (toast) {
    if (!near(toast.left, sx)) bad.push(`toast left ${px(toast.left)}, wanted safe x ${px(sx)}`);
    if (!near(toast.bottom, playTop - 24 * u)) bad.push(`toast bottom ${px(toast.bottom)}, wanted Play top - 24u (${px(playTop - 24 * u)})`);
    if (toast.right > slotRight + 1) bad.push(`toast right ${px(toast.right)} is past panel left - 24u (${px(slotRight)})`);
    if (toast.height > 56 * u + 1) bad.push(`the toast is ${px(toast.height)} high, wanted at most 56u (${px(56 * u)})`);
    touches('the toast', toast);
  }
  // 15.3 (a) (b) (c): the pointer goes through the toast to Stop, the toast and the banner carry their full text, no banner text shows above the toast
  if (toast) {
    if (m.stopHit !== undefined && m.stopHit !== 'stop') bad.push(`the element at the centre of Stop is the ${m.stopHit}, wanted the Stop button (toast pointer-events none, 15.3 b)`);
    if (m.toastPointerEvents !== undefined && m.toastPointerEvents !== 'none') bad.push(`the toast has pointer-events ${m.toastPointerEvents}, wanted none (15.3 b)`);
    if (m.toastTitle !== undefined && !m.toastTitle) bad.push('the toast has no title with its full text (15.3 a)');
    if (m.bannerTitle !== undefined && !m.bannerTitle) bad.push('the banner has no title with its full text (15.3 c)');
    if (m.bannerOpacityUnderToast !== undefined && banner.top < toast.top - 1 && m.bannerOpacityUnderToast > 0) bad.push(`part of the banner shows above the toast (${px(toast.top - banner.top)} px, its opacity ${m.bannerOpacityUnderToast}), wanted none (15.3, V106)`);
  }
  if (m.bannerLines && (m.bannerLines.title > 30 * u * 1.5 || m.bannerLines.small > 26 * u * 1.5)) bad.push(`the banner title line wraps (title ${px(m.bannerLines.title)}, stop keys ${px(m.bannerLines.small)} high; one line is ${px(30 * u)} and ${px(26 * u)}, V104)`);
  if (m.bannerAfterToast && ['left', 'top', 'right', 'bottom'].some((k) => !near(m.bannerAfterToast[k], banner[k]))) bad.push('the banner did not return to its place when the toast left (V106)');
  return bad;
}

/**
 * V102b: the right-click menu on a tile. `m`: `win`, `u`, `bar` { bottom }, `menu` (box), `natural`, `scrolls`, `overflowY`, `headerTop` (after scrolling to the end), `lastRowInside`.
 * Inside the safe area (5 % margins), top >= bar bottom + 24u, scrolls (overflow-y auto) when its content is taller than the room.
 */
export function homeTileMenuProblems(m) {
  const bad = [];
  const { u, menu, win } = m;
  const floor = m.bar.bottom + 24 * u;
  const ceil = win.height - win.height * 0.05;
  const room = ceil - floor;
  if (menu.top < floor - 1) bad.push(`menu top ${px(menu.top)} is above the bar bottom + 24u (${px(floor)})`);
  if (menu.bottom > ceil + 1) bad.push(`menu bottom ${px(menu.bottom)} is past the bottom safe margin (${px(ceil)})`);
  if (menu.left < win.width * 0.05 - 1 || menu.right > win.width * 0.95 + 1) bad.push(`menu is outside the side safe margins (${px(menu.left)} to ${px(menu.right)})`);
  if (m.natural > room + 1) {
    if (!m.scrolls) bad.push(`the menu does not scroll although its content (${px(m.natural)}) is taller than the room ${px(room)}`);
    if (m.overflowY !== 'auto') bad.push(`overflow-y is ${m.overflowY}, wanted auto`);
    if (!near(m.headerTop, menu.top + 8 * u)) bad.push(`header row top ${px(m.headerTop)} after scrolling to the end, wanted menu top + 8u (${px(menu.top + 8 * u)})`);
    if (!m.lastRowInside) bad.push('the last row of the menu is not fully inside the menu box after Down presses');
  }
  return bad;
}

const toRgb = (c) => (Array.isArray(c) ? c : /^#([0-9a-f]{6})$/i.test(c) ? [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)) : parseRgb(c));

/** V45b: each sample { name, color, bg } (a text colour and the mean colour of a 40 x 20 box of background next to it) must reach `min`:1. */
export function contrastBoxProblems(samples, min = 4.5) {
  const bad = [];
  for (const s of samples) {
    const ratio = contrastRatio(toRgb(s.color), toRgb(s.bg));
    if (ratio < min) bad.push(`${s.name} has ${ratio.toFixed(2)}:1, wanted at least ${min}:1`);
  }
  return bad;
}

const nearTo = (a, b, tol) => Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) <= tol;

/**
 * home:drag (UI-32, DRG1-DRG27, VD4-VD36): the numbers the scenario read from the real page while it dragged the shelf with real mouse
 * events; every figure is a plain number or string, so this judge needs no page. Positions are CSS px; `u` is the page's --u.
 * `frames` are the gaps between animation frames (ms) over the long drag; headless Chrome has no GPU, so the bound is loose (95th percentile 25 ms).
 */
export function homeDragProblems(m) {
  if (!m || typeof m !== 'object' || !m.click || !m.during || !m.release || !m.window) return ['the drag measurements are missing'];
  const bad = [];
  const { u = 1 } = m;
  const c = m.click;
  // 1. a press and 3 px: still a click, the strip stays; the hand is open (VD4, VD35)
  if (!nearTo(c.after3, c.rest, 0.5)) bad.push(`the strip moved from ${c.rest} to ${c.after3} after 3 px (the threshold is 6 px)`);
  if (c.cursor !== 'grab') bad.push(`the cursor of the shelf is "${c.cursor}", wanted grab`);
  if (c.tileCursor !== 'grab') bad.push(`the cursor of a tile is "${c.tileCursor}", wanted grab (not the pointer hand)`);
  if (c.current !== c.expect) bad.push(`a click without a drag made tile ${c.current} current, wanted ${c.expect} (the click is as before)`);
  // 2. the strip follows the pointer one to one (VD8)
  for (const f of m.follow ?? []) if (!nearTo(f.shown, f.dx, 1)) bad.push(`the strip is ${f.shown} px from rest at dx ${f.dx}, wanted ${f.dx} +/- 1`);
  if (!m.follow?.length) bad.push('no follow sample was taken');
  const d = m.during;
  if (d.current !== d.start) bad.push(`during the drag the current tile is ${d.current}, wanted the start tile ${d.start} (DRG3)`);
  // UI-39 VF14: the caption is the game of the tile under the frame (it was the start game before)
  if (d.title !== d.viewTitle) bad.push(`during the drag the caption reads "${d.title}", wanted the title of the tile under the frame "${d.viewTitle}"`);
  if (d.changes !== 0) bad.push(`data-current changed ${d.changes} times during the drag, wanted 0`);
  if (!d.attr) bad.push('no data-dragging on the root while dragging');
  if (d.rootCursor !== 'grabbing') bad.push(`the cursor of the page while dragging is "${d.rootCursor}", wanted grabbing`);
  if (d.belowCursor !== 'grabbing') bad.push(`the cursor 200 px below the shelf while dragging is "${d.belowCursor}", wanted grabbing`);
  if (d.played) bad.push('the drag started a game');
  // 2b. where a press starts a drag and where it does not (VD1-VD3)
  if (!m.area?.length) bad.push('no drag-area sample was taken');
  for (const a of m.area ?? []) {
    if (a.inside && !nearTo(a.off, -40, 1)) bad.push(`a press ${a.what} and 40 px left moved the strip ${a.off} px, wanted -40`);
    if (!a.inside && !nearTo(a.off, 0, 0.5)) bad.push(`a press ${a.what} and 40 px left moved the strip ${a.off} px: not a drag area, wanted 0`);
  }
  // VD10: nothing selected, no ghost picture, no scroll
  const sel = m.select ?? {};
  if (sel.selection !== '') bad.push(`"${sel.selection}" is selected after a drag (nothing may be)`);
  if (sel.ghost !== false) bad.push('a browser ghost image drag started (dragstart was not cancelled)');
  if (sel.scroll !== 0) bad.push(`the page or the shelf scrolled ${sel.scroll} px during a drag`);
  // VD11-VD13, VD15, VD36: the look while dragging
  const lk = m.look ?? {};
  // UI-39 VF13, VF14: every tile is at scale 1 while dragging, and exactly one is lit: the one nearest the frame
  if (lk.enlarged !== 0) bad.push(`${lk.enlarged} enlarged tiles during the drag, wanted none (the start tile shrinks back)`);
  if (!Array.isArray(lk.lit) || lk.lit.length !== 1 || lk.lit[0] !== lk.nearest) bad.push(`the lit tile is ${JSON.stringify(lk.lit)}, wanted only the tile nearest the frame, ${lk.nearest}`);
  const f = m.frame;
  if (!f?.rest || !f?.during) bad.push('the selection frame was not measured');
  else {
    if (!nearTo(f.during.left, f.rest.left, 0.5) || !nearTo(f.during.top, f.rest.top, 0.5)) bad.push(`the frame moved during the drag: ${f.rest.left},${f.rest.top} at rest, ${f.during.left},${f.during.top} during`);
    if (!nearTo(f.during.width, TILE * FOCUS_SCALE * u, 1) || !nearTo(f.during.height, f.during.width, 0.5)) bad.push(`the frame is ${f.during.width} x ${f.during.height} wide, wanted 206u = ${(206 * u).toFixed(1)} square`);
  }
  if (lk.others !== 0) bad.push(`${lk.others} tiles show a hover or pressed look during the drag (scale or outline), wanted none`);
  // V29: pressed is 0.97 of the look it had (a hovered tile is 1.04 already, so 1.0088 under the pointer)
  if (!nearTo(lk.pressed / (lk.hover || 1), 0.97, 0.01)) bad.push(`a pressed tile has scale ${lk.pressed} before the threshold, wanted 0.97 x its hover scale ${lk.hover}`);
  if (!nearTo(lk.released, 1, 0.005)) bad.push(`the pressed tile still looks dimmed (scale ${lk.released}) after the threshold, wanted 1`);
  const ch = lk.chip;
  if (!ch?.found) bad.push('no chip was found on the first tile to check that it travels with its tile');
  else if (!nearTo(ch.during?.dx, ch.rest?.dx, 1) || !nearTo(ch.during?.dy, ch.rest?.dy, 1) || ch.tile !== '0') bad.push(`the chip is ${ch.during?.dx}/${ch.during?.dy} px from its tile during the drag, ${ch.rest?.dx}/${ch.rest?.dy} at rest: it must travel with its tile`);
  if (lk.tabCursor !== 'grabbing') bad.push(`over the tabs during the drag the cursor is "${lk.tabCursor}", wanted grabbing`);
  if (m.after?.belowCursor === 'grabbing') bad.push('the cursor below the shelf is still grabbing after the release');
  if (m.after?.tabCursor !== 'pointer') bad.push(`the cursor over a tab after the release is "${m.after?.tabCursor}", wanted pointer`);
  // a right button, focus, Enter
  const rb = m.rightButton ?? {};
  if (!rb.attr || rb.final !== rb.current + 1) bad.push(`a right button during a drag ended it (dragging ${rb.attr}) or changed the target (tile ${rb.final}, wanted ${rb.current + 1})`);
  if (!m.refocus?.onCurrent) bad.push('after a drag that ends on the start tile the focus is not on the current tile');
  if (!m.enter?.played) bad.push('Enter right after a drag did not start the game (a keyboard click must not be swallowed)');
  // wheel, keys and the pad are dropped during a drag, and leave no half step behind (DRG17, VD30)
  const inp = m.inputs ?? {};
  if (inp.during !== inp.start) bad.push(`during the drag a wheel, a key and the pad moved the current tile to ${inp.during}, wanted ${inp.start}`);
  if (!nearTo(inp.shown, inp.dx, 1)) bad.push(`during the drag the strip is ${inp.shown} px from rest, wanted the pointer's ${inp.dx} (an input moved it too)`);
  if (inp.after59 !== inp.target) bad.push(`a wheel of 59 px after the drag moved to tile ${inp.after59}, wanted ${inp.target}: a half step was left over`);
  if (inp.after60 !== inp.target + 1) bad.push(`a wheel of 60 px after the drag made tile ${inp.after60} current, wanted ${inp.target + 1}`);
  // 3. the release (VD16, VD17, VD21)
  const r = m.release;
  if (r.current !== r.expect) bad.push(`after the release tile ${r.current} is current, wanted the target ${r.expect}`);
  if (r.title !== r.tileTitle) bad.push(`after the release the caption reads "${r.title}", wanted the title of the target game "${r.tileTitle}"`);
  if (r.changes !== 1) bad.push(`data-current changed ${r.changes} times for one drag, wanted 1`);
  if (r.attr) bad.push('data-dragging is still on the root after the release');
  if (r.cursor !== 'grab') bad.push(`the cursor after the release is "${r.cursor}", wanted back to grab`);
  if (!nearTo(r.relLeft, 20 * u, 1.5)) bad.push(`the target tile is ${r.relLeft} px from the left edge of the shelf, wanted 20u = ${20 * u} (the anchor)`);
  if (r.played) bad.push('the drag started a game');
  const w = m.swallow ?? {};
  if (w.immediate !== r.expect) bad.push(`a click right after the drag selected tile ${w.immediate}, wanted it swallowed (still ${r.expect})`);
  if (w.late !== r.expect + 2) bad.push(`a click after 250 ms made tile ${w.late} current, wanted ${r.expect + 2}: the swallow must end`);
  if (w.key !== r.expect + 1) bad.push(`the Right key after the drag made tile ${w.key} current, wanted ${r.expect + 1} (the keys go on from the target)`);
  // 4. past the first tile: rubber band, never 106u (VD26, VD27)
  const M = 106 * u;
  for (const b of m.band ?? []) {
    const want = (M * b.o) / (b.o + M);
    if (!nearTo(b.shown, want, 1.5)) bad.push(`the rubber band shows ${b.shown} px at ${b.o} px past the end, wanted ${want.toFixed(1)}`);
    if (b.shown >= M) bad.push(`the strip went ${b.shown} px past the end, never more than 106u = ${M}`);
  }
  if (!m.band?.length) bad.push('no rubber band sample was taken');
  if (m.end?.current !== 0) bad.push(`after the release past the first tile, tile ${m.end?.current} is current, wanted the first tile`);
  if (!(m.end?.off <= 1)) bad.push(`the strip is ${m.end?.off} px from rest after the release at the end, wanted back`);
  // 5. a long drag in a big library (DRG20, DRG21)
  const win = m.window;
  for (const [i, s] of (win.samples ?? []).entries()) {
    if (s.tiles > 60) bad.push(`sample ${i}: ${s.tiles} tiles in the page, wanted at most 60 (R14)`);
    if (!s.anchor) bad.push(`sample ${i}: a blank area, a tile that the strip shows is not in the page`);
  }
  if (!win.samples?.length) bad.push('no window sample was taken');
  const fr = [...(win.frames ?? [])].sort((a, b) => a - b);
  if (fr.length < 5) bad.push('too few frames were timed');
  else if (fr[Math.min(fr.length - 1, Math.ceil(fr.length * 0.95) - 1)] > 25) bad.push(`95th percentile of the frame time is ${fr[Math.ceil(fr.length * 0.95) - 1]} ms while dragging, wanted at most 25 (loose, headless)`);
  if (win.restTiles !== 41) bad.push(`${win.restTiles} tiles at rest, wanted 41 (20 on each side of the current tile)`);
  if (win.covered !== true) bad.push('the tiles a long drag shows had no cover after 300 ms: the cover effect must follow the view tile');
  if (!(win.layouts <= 2)) bad.push(`${win.layouts} layouts over a short drag, wanted at most 2 (the strip moves by transform only)`);
  // 6. Esc (DRG23, VD31)
  const e = m.esc ?? {};
  if (e.current !== e.start) bad.push(`after Esc tile ${e.current} is current, wanted the start tile ${e.start}`);
  if (e.view !== 'home') bad.push(`Esc during a drag went to "${e.view}", wanted to stay on Home (the Library must not open)`);
  if (e.attr) bad.push('data-dragging is still on the root after Esc');
  if (!nearTo(e.off, 0, 1)) bad.push(`the strip is ${e.off} px from rest after Esc, wanted back`);
  if (e.afterRelease !== e.start) bad.push(`the release after Esc changed the current tile to ${e.afterRelease}, wanted nothing`);
  if (e.second !== 'library') bad.push(`the second Esc left to "${e.second}", wanted the Library as before`);
  // 7. every other way to lose a drag (DRG24, DRG27, VD33)
  if (!m.cancels?.length) bad.push('no cancel case was run');
  for (const k of m.cancels ?? []) {
    if (k.attr) bad.push(`${k.what}: data-dragging is still on the root`);
    if (k.start !== undefined && k.current !== k.start) bad.push(`${k.what}: tile ${k.current} is current, wanted the start tile ${k.start}`);
    if (k.off != null && !nearTo(k.off, 0, 1)) bad.push(`${k.what}: the strip is ${k.off} px from rest`);
    if (k.expectNext !== undefined && k.next !== k.expectNext) bad.push(`${k.what}: the next drag made tile ${k.next} current, wanted ${k.expectNext}`);
    if (k.keyMoved === false) bad.push(`${k.what}: a key did nothing afterwards, Home stayed blocked`);
    if (k.view !== undefined && k.view !== 'library') bad.push(`${k.what}: the view is "${k.view}", wanted the Library`);
  }
  // 8. reduced motion: the snap is at once (DRG11, VD22)
  if (!nearTo(m.reduced?.relLeft, 20 * u, 1.5)) bad.push(`with reduced motion the target tile is ${m.reduced?.relLeft} px from the left edge 2 frames after the release, wanted 20u = ${20 * u}`);
  // 9. a drag never plays, a click still does (DRG12, DRG13)
  if (m.play?.afterDrag) bad.push('a drag started a game');
  if (!m.play?.afterClick) bad.push('a click on the current tile after a drag did not start the game');
  return bad;
}

/** Is the layout counter quiet? True when the last two readings (taken a moment apart) are equal: nothing is still loading or sliding. */
export function layoutsSettled(counts) {
  return counts.length >= 2 && counts.at(-1) === counts.at(-2);
}

/**
 * Layouts caused by the strip moving. `frames` are the moves of a drag, each `{ delta, dirty }`: the LayoutCount change over the move and
 * whether content arrived during it (a tile mounted or unmounted, an image loaded). The strip moves by transform only, so a frame where nothing
 * arrived must add none. A frame where something arrived, and the one after it (the layout of that change runs in the next frame), are not
 * counted: a tile crossing the half pitch is mounted, and its cover (or a late cover of a tile already there) loads some frames later.
 */
export function moveLayouts(frames) {
  let n = 0;
  let after = false;
  for (const f of frames) {
    if (!f.dirty && !after) n += f.delta;
    after = !!f.dirty;
  }
  return n;
}

/**
 * UI-40 VS1-VS3, VS5: the System button in the top bar at one window. `m`: `win`, `u`, `bar` (box), `back` (box), `tabs` (boxes; empty while the
 * search field is open), `field` (box, optional), `search` { box }, `settings` { box }, `clock` { box }, and `system` { box, text (the visible
 * text), label (the accessible name the case expects), aria (the one the page has), textWidth, valScroll, valClient, title, radius }.
 */
export function homeSystemBarProblems(m) {
  const bad = [];
  const { u, system: s } = m;
  const b = s.box;
  const value = s.label.replace(/^System: /, '');
  const before = m.tabs.length ? m.tabs[m.tabs.length - 1] : (m.field ?? m.back);
  if (!(m.back.right <= (m.tabs[0] ?? m.field ?? b).left + 1 && before.right <= b.left + 1 && b.right <= m.search.box.left + 1 && m.search.box.right <= m.settings.box.left + 1 && m.settings.box.right <= m.clock.box.left + 1)) {
    bad.push('the bar order is not Back, tabs (or the field), System, Search, Settings, clock (VS1): the System button must come before Search and after the tabs');
  }
  const gap = m.search.box.left - b.right;
  if (!near(gap, 8 * u)) bad.push(`${px(gap)} px between the System button and Search, wanted ${px(8 * u)} (8u, VS1)`);
  m.tabs.forEach((t, i) => {
    if (t.right > b.left - 8 * u + 1) bad.push(`tab ${i + 1} ends ${px(t.right)}, only ${px(b.left - t.right)} px from the System button, wanted at least ${px(8 * u)} (8u, VS5)`);
  });
  if (!near(b.height, 56 * u)) bad.push(`the System button is ${px(b.height)} high, wanted ${px(56 * u)} (56u, VS2)`);
  if (Math.abs(cx(b) - cx(m.bar)) > 1) bad.push(`the System button is ${px(Math.abs(cx(b) - cx(m.bar)))} px off the bar centre (VS2)`);
  if (b.width < 96 * u - 1) bad.push(`the System button is ${px(b.width)} wide, narrower than 96u (${px(96 * u)}, VS2)`);
  if (b.width > 340 * u + 1) bad.push(`the System button is ${px(b.width)} wide, wider than 340u (${px(340 * u)}, VS2)`);
  if (s.radius !== undefined && !near(s.radius, 28 * u, 1)) bad.push(`the System button radius is ${px(s.radius)}, wanted ${px(28 * u)} (28u, VS2)`);
  const all = value === 'All';
  if (s.text !== (all ? 'System: All' : value)) bad.push(`the visible text is "${s.text}", wanted "${all ? 'System: All' : value}" (the prefix is dropped once a system is chosen, VS3)`);
  if (s.aria !== s.label) bad.push(`the accessible name is "${s.aria}", wanted "${s.label}" (always with the prefix, VS3)`);
  const cut = s.valScroll > s.valClient + 1;
  if (cut && all) bad.push('the "System: All" label is cut, the prefix must never be (11.2)');
  if (cut && s.title !== value) bad.push(`the value is cut but the title is ${JSON.stringify(s.title)}, wanted the full name "${value}" (11.2)`);
  if (!cut && s.title) bad.push(`the value is not cut but there is a title ${JSON.stringify(s.title)}, wanted none (11.2)`);
  if (!cut && !near(b.width, 64 * u + s.textWidth, 3)) bad.push(`the System button is ${px(b.width)} wide, wanted ${px(64 * u + s.textWidth)} = 64u padding, gap and chevron + the text ${px(s.textWidth)} (VS2)`);
  return bad;
}

/**
 * UI-40 VS6-VS10: the open System menu at one window. `m`: `win`, `u`, `sx`, `sy`, `bar` { bottom }, `button` { right }, `value` (the chosen name or
 * "All"), `menu` { box, radius, padding }, `rows` [{ name, count, checked, box, cntRight, tickLeft }], `seps` [{ height, marginTop, marginBottom }],
 * `veil` (box), `expected` [{ name, count }] (All first), `role`, `focusName` and optional `expectFocus`.
 */
export function homeSystemMenuProblems(m) {
  const bad = [];
  const { u, win, menu } = m;
  if (m.role !== 'menu') bad.push(`the menu has role "${m.role}", wanted "menu" (VS9)`);
  if (!near(menu.box.width, 400 * u)) bad.push(`the menu is ${px(menu.box.width)} wide, wanted ${px(400 * u)} (400u, VS7)`);
  if (!near(menu.box.right, m.button.right)) bad.push(`the menu right edge is at ${px(menu.box.right)}, wanted the button's ${px(m.button.right)} (VS7)`);
  if (!near(menu.box.top, m.bar.bottom + 8 * u)) bad.push(`the menu top is ${px(menu.box.top)}, wanted the bar bottom + 8u = ${px(m.bar.bottom + 8 * u)} (VS7)`);
  if (menu.box.bottom > win.height - m.sy + 1) bad.push(`the menu bottom is ${px(menu.box.bottom)}, below the safe margin ${px(win.height - m.sy)} (VS6)`);
  if (menu.box.left < m.sx - 1 || menu.box.right > win.width - m.sx + 1) bad.push(`the menu leaves the safe margins (left ${px(menu.box.left)}, right ${px(menu.box.right)}, VS6)`);
  if (!near(menu.radius, 20 * u, 1)) bad.push(`the menu radius is ${px(menu.radius)}, wanted ${px(20 * u)} (20u, VS7)`);
  if (!near(menu.padding, 8 * u, 1)) bad.push(`the menu padding is ${px(menu.padding)}, wanted ${px(8 * u)} (8u, VS7)`);
  const got = m.rows.map((r) => `${r.name}:${r.count}`).join(',');
  const want = m.expected.map((r) => `${r.name}:${r.count}`).join(',');
  if (got !== want) bad.push(`the rows are ${got}, wanted ${want} (the systems that have games, in the sidebar's order, with their counts; VS9)`);
  m.rows.forEach((r) => {
    if (!near(r.box.height, 56 * u)) bad.push(`row "${r.name}" is ${px(r.box.height)} high, wanted ${px(56 * u)} (56u, VS8)`);
  });
  for (let i = 2; i < m.rows.length; i++) {
    const pitch = m.rows[i].box.top - m.rows[i - 1].box.top;
    if (!near(pitch, 56 * u)) bad.push(`the pitch before row "${m.rows[i].name}" is ${px(pitch)}, wanted ${px(56 * u)} (VS8)`);
  }
  const sep = m.seps[0];
  if (m.seps.length !== 1 || !sep || sep.height !== 1 || !near(sep.marginTop, 6 * u, 1) || !near(sep.marginBottom, 6 * u, 1)) bad.push(`the separator is ${JSON.stringify(m.seps)}, wanted one of 1 px with 6u above and below (VS8)`);
  const spread = (key) => Math.max(...m.rows.map((r) => r[key])) - Math.min(...m.rows.map((r) => r[key]));
  if (spread('cntRight') > 1) bad.push(`the counts are not right aligned in one column (spread ${px(spread('cntRight'))}, VS8)`);
  if (spread('tickLeft') > 1) bad.push(`the check marks are not in one column (spread ${px(spread('tickLeft'))}, VS8)`);
  const checked = m.rows.filter((r) => r.checked);
  if (checked.length !== 1 || checked[0].name !== m.value) bad.push(`checked rows: ${checked.map((r) => r.name).join(', ') || 'none'}, wanted exactly "${m.value}" (VS9)`);
  const v = m.veil;
  if (!v || v.left > 1 || v.right < win.width - 1 || !near(v.top, m.bar.bottom) || v.bottom < win.height - 1) bad.push(`the veil is ${JSON.stringify(v)}, wanted the window from the bar bottom ${px(m.bar.bottom)} down (the bar is not veiled, VS7)`);
  const wantFocus = m.expectFocus ?? m.value;
  if (m.focusName !== wantFocus) bad.push(`the focus is on "${m.focusName}", wanted "${wantFocus}" (VS10)`);
  return bad;
}

// ---- STEAM-1 slice 1: the Steam row, the Steam dialog and the Steam group of Disk space (screen spec docs/03-design/STEAM-1/screen-spec.md 9, 9.1) ----

/** The mock's `#steam=` value a Steam scenario boots with (see ui/src/lib/mock.js), or null for any other scenario. */
export function steamHash(sc) {
  if (!sc) return null;
  if (sc.kind === 'library' && sc.tab === 'menu') return { 'steam-setup': 'steam=notSetUp', 'steam-open': 'steam=stopped' }[sc.variant] ?? null;
  if (sc.kind === 'settings' && sc.tab === 'data' && typeof sc.variant === 'string' && sc.variant.startsWith('steam')) return 'steam=stopped';
  if (sc.kind !== 'steam') return null;
  return { intro: 'steam=notSetUp', working: 'steam=working', engine: 'steam=engine40', signin: 'steam=signedOut', ready: 'steam=ready', failed: 'steam=failed-noWindow' }[sc.tab] ?? null;
}

const steamNear = (a, b, tol = 0.5) => Math.abs(a - b) <= tol;

/**
 * VST-2/VST-3/VST-5: the Steam row is the 4th of the Add games menu, right after "Install a Windows game…", with the wanted
 * label and the anatomy of the Windows row (height, padding, font size, gap, icon; +/- 0.5 px).
 * m: { index, prev, text, wanted, steam, windows } with rows { height, paddingTop, paddingLeft, fontSize, gap, icon }.
 */
export function steamMenuProblems(m) {
  if (m.index < 0) return ['the Steam row is missing from the Add games menu'];
  const bad = [];
  if (m.index !== 3) bad.push(`the Steam row is row ${m.index + 1} of the menu, wanted row 4`);
  if (m.prev !== 'Install a Windows game…') bad.push(`the row before the Steam row is "${m.prev}", wanted "Install a Windows game…"`);
  if (m.text !== m.wanted) bad.push(`the Steam row reads "${m.text}", wanted "${m.wanted}"`);
  const diff = Object.keys(m.windows).filter((k) => !steamNear(m.steam[k], m.windows[k]));
  if (diff.length) bad.push(`the Steam row differs from the Windows row in ${diff.map((k) => `${k} ${m.steam[k]} vs ${m.windows[k]}`).join(', ')}`);
  return bad;
}

/**
 * VST-8..VST-17, VST-19, VST-28: the Steam dialog box. m: { win, box, padding, radius, blur, scrollX, chip, title, lefts,
 * rights, buttons, focus, wantedFocus, steps, wantedSteps }: box and chip are boxes; lefts / rights the left / right edges
 * of the content blocks; buttons [{height, radius, right, left, font}] in order (the last is the rightmost).
 */
export function steamDialogProblems(m) {
  const bad = [];
  const width = Math.min(480, m.win.width - 40);
  if (!steamNear(m.box.width, width, 1)) bad.push(`the dialog is ${m.box.width} px wide, wanted ${width}`);
  if (!steamNear(m.box.left + m.box.width / 2, m.win.width / 2, 1) || !steamNear(m.box.top + m.box.height / 2, m.win.height / 2, 1)) bad.push('the dialog is not in the centre of the window');
  if (m.padding !== '24px') bad.push(`padding ${m.padding}, wanted 24px`);
  if (m.radius !== '14px') bad.push(`radius ${m.radius}, wanted 14px`);
  if (m.blur && m.blur !== 'none') bad.push(`the scrim has a blur (${m.blur}): none wanted`);
  if (m.scrollX > 0) bad.push('the dialog scrolls sideways');
  const inner = m.box.left + 25; // 1 px border + 24 px padding
  if (!steamNear(m.chip.left, inner, 1) || !steamNear(m.chip.width, 36) || !steamNear(m.chip.height, 36)) bad.push(`the chip is ${m.chip.width}x${m.chip.height} at x ${m.chip.left}, wanted 36x36 at ${inner}`);
  if (m.title && !steamNear(m.title.left, m.chip.right + 12, 1)) bad.push(`the title starts at ${m.title.left}, wanted 12 px after the chip`);
  if (m.title && !String(m.title.font).startsWith('600 18px')) bad.push(`the title font is ${m.title.font}, wanted 600 18px`);
  if (m.lefts.some((l) => !steamNear(l, inner, 1))) bad.push(`a content block does not start on the left edge ${inner}: ${m.lefts.join(', ')}`);
  const right = m.box.right - 25;
  if (m.rights.some((r) => r > right + 1)) bad.push(`a content block passes the right edge ${right}`);
  if (m.buttons.length && !steamNear(m.buttons[0].right, right, 1)) bad.push(`the last button ends at ${m.buttons[0].right}, wanted ${right}`);
  for (const b of m.buttons) {
    if (!steamNear(b.height, 36)) bad.push(`a button is ${b.height} px high, wanted 36`);
    if (!steamNear(b.radius, 10)) bad.push(`a button radius is ${b.radius}, wanted 10`);
  }
  if (m.focus !== m.wantedFocus) bad.push(`the focus is on "${m.focus}", wanted "${m.wantedFocus}"`);
  if (m.textColor && (m.stepColors ?? []).some((c) => c !== m.textColor)) bad.push(`the current or failed step label is ${m.stepColors.join(', ')}, wanted --text ${m.textColor}`);
  if (m.wantedSteps && JSON.stringify(m.steps) !== JSON.stringify(m.wantedSteps)) bad.push(`the steps are ${JSON.stringify(m.steps)}, wanted ${JSON.stringify(m.wantedSteps)}`);
  return bad;
}

/**
 * VST-63/VST-64: the Steam group of Disk space. m: { header, hint, label, wantedLabel, button, remove, clean }; remove and
 * clean are the computed { height, padding, radius, font } of "Remove Steam…" and of a "Clean" button (null when none shows).
 */
export function steamGroupProblems(m) {
  if (m.header === null || m.header === undefined) return ['the Steam group is missing from Disk space'];
  const bad = [];
  if (m.header.toLowerCase() !== 'steam') bad.push(`the group title is "${m.header}", wanted "Steam"`);
  const hint = 'Steam for Windows and the games it installed. To remove one game, use “Uninstall in Steam…” in the game’s menu.';
  if (m.hint !== hint) bad.push(`the hint is "${m.hint}"`);
  if (m.label !== m.wantedLabel) bad.push(`the row reads "${m.label}", wanted "${m.wantedLabel}"`);
  if (m.button !== 'Remove Steam…') bad.push(`the button reads "${m.button}", wanted "Remove Steam…"`);
  if (m.clean && m.remove) {
    const diff = Object.keys(m.clean).filter((k) => String(m.clean[k]) !== String(m.remove[k]));
    if (diff.length) bad.push(`"Remove Steam…" differs from "Clean" in ${diff.join(', ')}`);
  }
  return bad;
}

/** APP-IMPORTS-1: one line per uncaught page error (the params of DevTools `Runtime.exceptionThrown`); empty when none. */
export function pageErrorProblems(events) {
  return (events ?? []).map((e) => {
    const d = e?.exceptionDetails ?? {};
    const what = (d.exception?.description ?? d.text ?? 'unknown error').split('\n');
    const at = what.slice(1).map((l) => l.trim()).find((l) => l.startsWith('at ')) ?? (d.url ? `at ${d.url}:${(d.lineNumber ?? 0) + 1}:${(d.columnNumber ?? 0) + 1}` : '');
    return `uncaught page error: ${what[0].trim()}${at ? ` (${at})` : ''}`;
  });
}
