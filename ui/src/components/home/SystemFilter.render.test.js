// UI-40: the System button (top bar) and the System menu drawn on the server side of Vite, plus reads of the wiring that only the
// source can prove (no storage, no api call, not the Library's filter). Keys, pad and pointer paths are covered by the ui-shots
// scenario home:system; this file holds what a render and the source can prove (REQ-UI40-01, 04, 13, 20, 24, 25, 26, 28).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

const here = (f) => fileURLToPath(new URL(f, import.meta.url));
const src = (f) => readFileSync(here(f), 'utf8');
const noop = () => {};
const TABS = [{ id: 'games', label: 'Games' }, { id: 'recent', label: 'Recent' }];
const sysAll = { shown: true, text: 'System: All', label: 'System: All', prefix: true, chosen: false };
const sysPc = { shown: true, text: 'PC (Windows)', label: 'System: PC (Windows)', prefix: false, chosen: true };
const ROWS = [{ id: null, name: 'All', count: 4 }, { id: 'neogeo', name: 'Neo Geo', count: 2 }, { id: 'windows', name: 'PC (Windows)', count: 2 }];

async function draw(cases) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const Bar = (await vite.ssrLoadModule('/src/components/home/TopBar.svelte')).default;
    const Menu = (await vite.ssrLoadModule('/src/components/home/SystemMenu.svelte')).default;
    return cases.map(({ what, props }) => render(what === 'menu' ? Menu : Bar, { props: what === 'menu' ? { onchoose: noop, onclose: noop, u: 1, anchor: { right: 900, barBottom: 80 }, ...props } : { tabs: TABS, onback: noop, onsettings: noop, onsearch: noop, ontab: noop, oninput: noop, onsystem: noop, ...props } }).body);
  } finally {
    await vite.close();
  }
}
const bar = (props) => ({ what: 'bar', props });
const menu = (props) => ({ what: 'menu', props });

test('REQ-UI40-20: the bar order is Back, tabs, System, Search, Settings, clock; with the search open the button stays', async () => {
  const [tabs, field] = await draw([bar({ system: sysAll }), bar({ system: sysAll, searchOpen: true })]);
  const at = (h, s) => h.indexOf(s);
  for (const h of [tabs, field]) {
    assert.ok(at(h, 'data-system') > 0 && at(h, 'data-system') < at(h, 'data-search') && at(h, 'data-search') < at(h, 'data-settings') && at(h, 'data-settings') < at(h, '<time'), 'System before Search, Settings, clock');
  }
  assert.ok(at(tabs, 'data-tab="recent"') < at(tabs, 'data-system'), 'after the tabs');
  assert.ok(at(field, 'Search games') < at(field, 'data-system'), 'after the field');
});

test('REQ-UI40-19: no button when the control is hidden, and none in the welcome (empty) bar', async () => {
  const [hidden, none, empty] = await draw([bar({ system: { ...sysAll, shown: false } }), bar({}), bar({ system: sysAll, empty: true })]);
  assert.doesNotMatch(hidden, /data-system/);
  assert.doesNotMatch(none, /data-system/);
  assert.doesNotMatch(empty, /data-system/);
});

test('REQ-UI40-01, 25: the button text and accessible name; the prefix is dropped once a system is chosen', async () => {
  const [all, pc] = await draw([bar({ system: sysAll }), bar({ system: sysPc })]);
  assert.match(all, /aria-label="System: All"/);
  assert.match(all, /aria-haspopup="menu"/);
  assert.match(all, /aria-expanded="false"/);
  assert.match(all, />System:<\/span>\s*<b[^>]*>All<\/b>/);
  assert.match(pc, /aria-label="System: PC \(Windows\)"/);
  assert.match(pc, />PC \(Windows\)</);
  assert.doesNotMatch(pc, />System:</);
  assert.match(pc, /class="[^"]*\bchosen\b/);
  assert.doesNotMatch(all, /\bchosen\b/);
});

test('REQ-UI40-25: an open menu sets aria-expanded true on the button', async () => {
  const [open] = await draw([bar({ system: sysAll, systemOpen: true })]);
  assert.match(open, /aria-expanded="true"/);
  assert.match(open, /class="[^"]*\bopen\b/);
});

test('REQ-UI40-02, 04, 25: the menu has role menu, a radio row per entry with aria-checked, counts, a separator after All, and a check on the current one', async () => {
  const [all, neo] = await draw([menu({ rows: ROWS, value: null }), menu({ rows: ROWS, value: 'neogeo' })]);
  assert.match(all, /role="menu"/);
  assert.equal((all.match(/role="menuitemradio"/g) ?? []).length, 3);
  assert.equal((all.match(/role="separator"/g) ?? []).length, 1);
  assert.ok(all.indexOf('role="separator"') > all.indexOf('>All<') && all.indexOf('role="separator"') < all.indexOf('Neo Geo'));
  assert.deepEqual([...all.matchAll(/aria-checked="(true|false)"/g)].map((m) => m[1]), ['true', 'false', 'false']);
  assert.deepEqual([...neo.matchAll(/aria-checked="(true|false)"/g)].map((m) => m[1]), ['false', 'true', 'false']);
  for (const n of ['4', '2']) assert.match(all, new RegExp(`class="cnt[^"]*"[^>]*>${n}<`));
  assert.equal((neo.match(/class="tick[^"]*"[^>]*>(?:<!--[^>]*-->)?<svg/g) ?? []).length, 1, 'one check mark: a non-colour cue');
});

test('REQ-UI40-13, 28, 26: the choice is in the Home state only: no storage, no api call, not the Library\'s app.system', () => {
  const state = src('../../lib/homeState.svelte.js');
  assert.match(state, /system: null/);
  for (const f of ['../../lib/homeSystem.js', './SystemMenu.svelte', './TopBar.svelte', '../Home.svelte', '../../lib/homeState.svelte.js']) {
    const s = src(f);
    assert.doesNotMatch(s, /localStorage|sessionStorage|indexedDB/, f);
  }
  for (const f of ['../../lib/homeSystem.js', './SystemMenu.svelte']) assert.doesNotMatch(src(f), /api\.|app\.system/, f);
  const home = src('../Home.svelte');
  assert.doesNotMatch(home, /app\.system/, 'Home never reads or writes the Library\'s filter');
  assert.match(home, /home\.system/);
});

test('REQ-UI40-24: a click on the layer closes the menu, a click on a row chooses; Escape closes', () => {
  const s = src('./SystemMenu.svelte');
  assert.match(s, /onclick=\{[^}]*onclose/);
  assert.match(s, /onchoose\(/);
  assert.match(s, /'Escape'/);
});
