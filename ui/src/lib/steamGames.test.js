import test from 'node:test';
import assert from 'node:assert/strict';
import { closeFirst, showsFileRow, showsCoresButton, isSteam, sourceWords, withSteamLocks, steamKeys, addedToast, isOpen, uninstallToast, UPDATING, T } from './steamGames.js';

const steam = (id, extra = {}) => ({ path: `steam:${id}`, title: `Game ${id}`, system: 'windows', source: 'steam', steam: { app_id: id, playable: true }, blocked: null, imported: false, ...extra });
const pc = { path: '/data/roms/windows/a.pcgame', title: 'A', system: 'windows', source: null, steam: null, blocked: null, imported: true };

test('a Steam game is told by its source and its key', () => {
  assert.equal(isSteam(steam(620)), true);
  assert.equal(isSteam({ path: 'steam:620' }), true);
  assert.equal(isSteam(pc), false);
  assert.equal(isSteam(null), false);
  assert.equal(sourceWords(steam(620)), ' · Steam');
  assert.equal(sourceWords(pc), '');
});

test('a game Steam is updating is locked with U1, nothing else changes', () => {
  const ov = { games: [steam(1), steam(2, { steam: { app_id: 2, playable: false } }), steam(3, { blocked: 'PC (Windows) is switched off', steam: { app_id: 3, playable: false } }), pc], other: 7 };
  const out = withSteamLocks(ov);
  assert.equal(out.other, 7);
  assert.equal(out.games[0].blocked, null);
  assert.equal(out.games[1].blocked, UPDATING);
  assert.equal(UPDATING, 'Updating in Steam');
  assert.equal(out.games[2].blocked, 'PC (Windows) is switched off', 'an existing reason stays');
  assert.equal(out.games[3], pc);
  assert.equal(ov.games[1].blocked, null, 'the answer itself is not changed');
  assert.equal(withSteamLocks(null), null);
});

test('new Steam games are told once: T3 for one, T3b for several, nothing on the first load', () => {
  const before = steamKeys([steam(1), pc]);
  assert.deepEqual([...before], ['steam:1']);
  assert.equal(addedToast(null, [steam(1), steam(2)]), null);
  assert.equal(addedToast(before, [steam(1), pc]), null);
  assert.equal(addedToast(before, [steam(1), steam(2, { title: 'Hades' })]), 'Hades from Steam is in your library now.');
  assert.equal(addedToast(before, [steam(2), steam(3), steam(4)]), '3 games from Steam are in your library now.');
  assert.equal(addedToast(steamKeys([steam(1), steam(2)]), [steam(1)]), null, 'a game that left says nothing');
});

test('the open or starting game is this one only, told by its key (TA review: not by title)', () => {
  const g = steam(620, { title: 'Portal 2' });
  assert.equal(isOpen({ playing: 'Portal 2', playingPath: 'steam:620' }, g), true);
  assert.equal(isOpen({ playing: 'Portal 2', playingPath: '/roms/pc/Portal 2.pcgame' }, g), false, 'another game with the same title');
  assert.equal(isOpen({ playing: 'Other', playingPath: 'steam:1' }, g), false);
  assert.equal(isOpen({ playing: null, playingPath: 'steam:620' }, g), false, 'a game that ended');
  assert.equal(isOpen({ preparing: 'Starting Steam', preparingPath: 'steam:620' }, g), true);
  assert.equal(isOpen({ preparing: null, preparingPath: 'steam:620' }, g), false, 'a finished preparation is not a start');
  assert.equal(isOpen({}, g), false);
});

test('uninstall toasts: T2 when asked, T10 when Steam did not start, nothing when the game left', () => {
  assert.equal(T.uninstallAsked, 'Confirm the uninstall in Steam’s window.');
  assert.deepEqual(uninstallToast(null), { text: T.uninstallAsked, kind: 'info' });
  assert.deepEqual(uninstallToast({ kind: 'steamDidNotStart', log: null, logShown: null }), { text: T.notStarted, kind: 'error' });
  assert.deepEqual(uninstallToast({ kind: 'other' }), { text: T.notStarted, kind: 'error' });
  assert.equal(uninstallToast({ kind: 'notInstalled' }), null);
  assert.equal(uninstallToast({ kind: 'cancelled' }), null);
});

test('VST-62d, VST-62e: the details panel hides the File row and Open Cores & BIOS for a Steam game', () => {
  assert.equal(showsFileRow(steam(620)), false);
  assert.equal(showsFileRow(pc), true);
  assert.equal(showsCoresButton(steam(220, { blocked: UPDATING, steam: { app_id: 220, playable: false } })), false);
  assert.equal(showsCoresButton(steam(220, { blocked: 'PC (Windows) is switched off' })), false);
  assert.equal(showsCoresButton({ ...pc, blocked: 'BIOS missing' }), true, 'a blocked non-Steam game still shows it');
  assert.equal(showsCoresButton(pc), false);
});

test('S3: Uninstall in Steam pressed on the game that is open says so (never a silent key)', () => {
  assert.equal(closeFirst(steam(620, { title: 'Portal 2' })), 'Close Portal 2 first, then uninstall it in Steam.');
});

test('VST-62g: Uninstall answered busy says T5d while setup runs, else T5c; never T10', () => {
  const g = steam(620, { title: 'Portal 2' });
  assert.deepEqual(uninstallToast({ kind: 'busy' }, { game: g, settingUp: true }), { text: 'Steam is being set up. Uninstall Portal 2 when the setup has finished.', kind: 'info' });
  assert.deepEqual(uninstallToast({ kind: 'busy' }, { game: g, settingUp: false }), { text: 'Close Portal 2 first, then uninstall it in Steam.', kind: 'info' });
  assert.deepEqual(uninstallToast({ kind: 'busy' }, { game: g }), { text: 'Close Portal 2 first, then uninstall it in Steam.', kind: 'info' });
  assert.deepEqual(uninstallToast({ kind: 'steamDidNotStart' }, { game: g, settingUp: true }), { text: T.notStarted, kind: 'error' }, 'other kinds unchanged');
});

// ---- reconciliation with slice 1 (TA conformance report, section 7) ----

test('VST-62f (F-4): Uninstall in Steam… answered notSetUp shows the T13 text, as info', () => {
  assert.deepEqual(uninstallToast({ kind: 'notSetUp' }), { text: 'Steam is not set up any more. Set it up from the Add games menu.', kind: 'info' });
  assert.deepEqual(uninstallToast({ kind: 'notSetUp' }, { game: steam(620), settingUp: true }), { text: 'Steam is not set up any more. Set it up from the Add games menu.', kind: 'info' });
});

test('VST-62g wiring: uninstallSteam takes settingUp from slice 1’s Steam state, not a constant', async () => {
  const { readFileSync } = await import('node:fs');
  const store = readFileSync(new URL('./store.svelte.js', import.meta.url), 'utf8');
  const body = store.slice(store.indexOf('export async function uninstallSteam'));
  const fn = body.slice(0, body.indexOf('\n}\n'));
  assert.doesNotMatch(fn, /settingUp:\s*false/);
  assert.match(fn, /steam\.running\s*\|\|\s*steam\.status\?\.state === 'settingUp'/);
  assert.match(store, /from '\.\/steam\.svelte\.js'/);
});

test('one Open Steam: the API has one openSteam, and the game menus use slice 1’s', async () => {
  const { readFileSync } = await import('node:fs');
  const read = (p) => readFileSync(new URL(p, import.meta.url), 'utf8');
  assert.equal((read('./api.js').match(/\bopenSteam:/g) ?? []).length, 1);
  assert.doesNotMatch(read('./store.svelte.js'), /export async function openSteam/);
  for (const c of ['../components/Home.svelte', '../components/Library.svelte']) {
    assert.match(read(c), /import \{[^}]*\bopenSteam\b[^}]*\} from '\.\.\/lib\/steam\.svelte\.js'/, c);
  }
});
