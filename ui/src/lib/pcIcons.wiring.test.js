// UI-PCART: wiring that only the source can prove here (events, store, Library places, no refresh control).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const src = (f) => readFileSync(fileURLToPath(new URL(f, import.meta.url)), 'utf8');

test('api.js has the two commands and the two events', () => {
  const api = src('./api.js');
  assert.match(api, /pcIcons: \(paths\) => call\('get_pc_icons', \{ paths \}\)/);
  assert.match(api, /generatePcIcons: \(games\) => call\('generate_pc_icons', \{ games \}\)/);
  assert.match(api, /onIconsUpdated: \(fn\) => on\('icons-updated', fn\)/);
  assert.match(api, /onIconsDone: \(fn\) => on\('icons-done', fn\)/);
});

test('the store keeps an icons state, loads it for what is on screen and asks the backend only for unknown Windows games', () => {
  const s = src('./store.svelte.js');
  assert.match(s, /export const icons = \$state\(\{\}\)/);
  assert.match(s, /api\.pcIcons\(/);
  assert.match(s, /api\.generatePcIcons\(/);
  assert.match(s, /iconWanted\(/);
});

test('App.svelte reloads a game\'s icon when the backend says it is ready; icons-done asks for nothing new in a loop', () => {
  const a = src('../App.svelte');
  assert.match(a, /api\.onIconsUpdated\(\(path\) => loadIcons\(\[path\]\)\)/);
  assert.doesNotMatch(a, /onIconsDone\([^)]*scheduleCovers/);
});

test('choosing or resetting a cover reloads the icon of the game (tech-design 4)', () => {
  const s = src('./store.svelte.js');
  const reset = s.slice(s.indexOf('export async function resetCover'));
  assert.match(reset.slice(0, reset.indexOf('\n}')), /loadIcons\(\[game\.path\]\)/);
});

test('Library shows the plate for a Windows game with no cover in the grid card, the list thumb, the detail picture and the Continue card (VW-PCART-24)', () => {
  const l = src('../components/Library.svelte');
  assert.match(l, /import ArtPlate from '\.\/ArtPlate\.svelte'/);
  assert.equal((l.match(/<ArtPlate /g) ?? []).length, 4);
  assert.match(l, /<ArtPlate [^>]*title=\{hero\.title\}[^>]*icon=\{icons\[hero\.path\]\}/);
  assert.match(l, /<ArtPlate [^>]*title=\{selected\.title\}/);
  assert.match(l, /<ArtPlate [^>]*title=\{g\.title\}/);
});

test('the Home hero is unchanged and there is no refresh control for icons (Q-09, Q-11)', () => {
  assert.doesNotMatch(src('../components/home/Hero.svelte'), /icon[s]?\b.*ArtPlate|ArtPlate/);
  for (const f of ['../components/Library.svelte', '../components/home/Actions.svelte', '../lib/gameMenu.js']) assert.doesNotMatch(src(f), /refresh icon|Refresh icon|regenerate.?icons/i);
});
