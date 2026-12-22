import test from 'node:test';
import assert from 'node:assert/strict';
import { homeInfo, captionLine, playAction, clockText, msToNextMinute } from './homeInfo.js';

const ago = (secs) => Math.floor(Date.now() / 1000) - secs;
const game = (extra = {}) => ({ path: '/g', title: 'Game', system: 'snes', last_played: 0, play_secs: 0, blocked: null, ...extra });
const slot = (n, saved_at) => ({ slot: n, saved_at, has_thumb: true });
const opts = { systemName: 'Super Nintendo' };

test('UI-09-R38: never played = last_played 0 AND play_secs 0: "Not played yet", no play-time row', () => {
  const i = homeInfo(game(), [], true, opts);
  assert.equal(i.infoLine, 'Super Nintendo · Not played yet');
  assert.equal(i.lastPlayed, 'Not played yet');
  assert.equal(i.playTime, null);
  assert.doesNotMatch(JSON.stringify(i), /1970|0 min|No saves"/);
});

test('UI-09-R38: last played but no time recorded', () => {
  const i = homeInfo(game({ last_played: ago(7200) }), [], true, opts);
  assert.equal(i.infoLine, 'Super Nintendo · Last played 2 h ago');
  assert.equal(i.playTime, 'No time recorded');
});

test('UI-09-R37: a libretro game with time shows it exactly (formatPlaytime), not approximate', () => {
  const i = homeInfo(game({ last_played: ago(60 * 60 * 5), play_secs: 12 * 3600 + 40 * 60 }), [slot(1, 5)], true, opts);
  assert.equal(i.playTime, 'Play time 12h 40m');
  assert.equal(i.approximate, false);
  assert.equal(homeInfo(game({ last_played: ago(10), play_secs: 20 }), [], true, opts).playTime, 'Play time <1m');
  assert.equal(homeInfo(game({ last_played: ago(10), play_secs: 48 * 60 }), [], true, opts).playTime, 'Play time 48m');
});

test('UI-09-R38 and DR-2: a Windows game shows its time as approximate, never "-"', () => {
  const i = homeInfo(game({ system: 'windows', last_played: ago(100), play_secs: 3 * 3600 + 5 * 60 }), [], true, { systemName: 'Windows' });
  assert.equal(i.playTime, 'Play time about 3h'); // D17: whole hours, never "about 3h 5m"
  assert.equal(i.approximate, true);
});

test('UI-09-D17-V96: a Windows game with 7200 s reads exactly "Play time about 2h"; 2820 s "about 47m"; 30 s "about <1m"', () => {
  const win = (secs) => homeInfo(game({ system: 'windows', last_played: ago(100), play_secs: secs }), [], true, { systemName: 'Windows' }).playTime;
  assert.equal(win(7200), 'Play time about 2h');
  assert.equal(win(2820), 'Play time about 47m');
  assert.equal(win(30), 'Play time about <1m');
  assert.doesNotMatch(win(7200), /2h 0m/);
  const native = homeInfo(game({ system: 'native', last_played: ago(100), play_secs: 8400 }), [], true).playTime;
  assert.equal(native, 'Play time about 2h');
});

test('UI-09-R72: a native game is approximate too, from its system or its path', () => {
  assert.equal(homeInfo(game({ system: 'native', last_played: ago(100), play_secs: 600 }), [], true).approximate, true);
  assert.equal(homeInfo(game({ path: 'native:road-rash', system: 'windows', last_played: ago(1), play_secs: 600 }), [], true).approximate, true);
});

test('UI-09-R38: save states by case', () => {
  assert.equal(homeInfo(game(), [], true).saveStates, 'No save states');
  assert.equal(homeInfo(game({ system: 'windows' }), [], true).saveStates, 'No save states (the game saves by itself)');
  assert.equal(homeInfo(game({ system: 'native' }), [], true).saveStates, 'No save states (the game saves by itself)');
  assert.equal(homeInfo(game(), [slot(1, 5), slot(4, 9)], true).saveStates, 'Save states 2');
  assert.equal(homeInfo(game({ last_played: ago(5), play_secs: 3600 }), [slot(1, 5), slot(2, 6), slot(3, 7)], true).saveStates, 'Save states 3');
});

test('UI-09-R39: before the slots have loaded no save-state text is given (no wrong number)', () => {
  assert.equal(homeInfo(game(), [slot(1, 5)], false).saveStates, null);
  assert.equal(homeInfo(game(), [], false).saveStates, null);
});

test('UI-09-R38: last played 0 with play time (after "Clear recent") is not "Not played yet" and not "never"', () => {
  const i = homeInfo(game({ play_secs: 3600 }), [], true, opts);
  assert.equal(i.lastPlayed, null);
  assert.equal(i.infoLine, 'Super Nintendo');
  assert.equal(i.playTime, 'Play time 1h 0m');
});

test('UI-09-R11: a blocked game carries its reason', () => {
  assert.equal(homeInfo(game({ blocked: 'Needs the SNES core' }), [], true).unavailable, 'Needs the SNES core');
  assert.equal(homeInfo(game(), [], true).unavailable, null);
});

test('the system name falls back to the system id', () => {
  assert.equal(homeInfo(game(), [], true).infoLine, 'snes · Not played yet');
});

test('UI-09-R32: a game with slots reads Resume and starts from the newest saved_at, not the highest number', () => {
  const a = playAction(game(), [slot(1, 900), slot(7, 100), slot(3, 500)], true);
  assert.deepEqual(a, { label: 'Resume', slot: 1, disabled: false, reason: null });
  assert.equal(playAction(game(), [slot(1, 100), slot(2, 900)], true).slot, 2);
});

test('UI-09-R76: reverse-order slots resume from the later saved_at', () => {
  assert.equal(playAction(game(), [slot(2, 100), slot(1, 200)], true).slot, 1);
  assert.equal(playAction(game(), [slot(3, 100), slot(1, 200)], true).slot, 1);
});

test('UI-09-R76: ties on saved_at go to the lowest slot number', () => {
  assert.equal(playAction(game(), [slot(5, 300), slot(2, 300), slot(9, 300)], true).slot, 2);
});

test('UI-09-R76: until the slots have loaded, or with none, the button reads Play Game with no slot', () => {
  assert.deepEqual(playAction(game(), [slot(1, 5)], false), { label: 'Play Game', slot: null, disabled: false, reason: null });
  assert.deepEqual(playAction(game(), [], true), { label: 'Play Game', slot: null, disabled: false, reason: null });
  assert.equal(playAction(game(), null, true).label, 'Play Game');
});

test('UI-09-R76: Windows and native games never read Resume', () => {
  assert.equal(playAction(game({ system: 'windows' }), [slot(1, 5)], true).label, 'Play Game');
  assert.equal(playAction(game({ system: 'native' }), [slot(1, 5)], true).label, 'Play Game');
});

test('UI-09-R11: a blocked game is disabled with its reason and never reads Resume', () => {
  const a = playAction(game({ blocked: 'No core' }), [slot(1, 5)], true);
  assert.deepEqual(a, { label: 'Play Game', slot: null, disabled: true, reason: 'No core' });
});

test('UI-09-R75: while starting the button says so and is disabled', () => {
  const a = playAction(game(), [slot(1, 5)], true, true);
  assert.equal(a.label, 'Starting…');
  assert.equal(a.disabled, true);
  assert.equal(a.slot, null);
});

test('UI-09-R44: clockText has hours and minutes, no seconds, in the locale format', () => {
  const d = new Date(2026, 11, 8, 9, 41, 27);
  assert.match(clockText(d, 'en-US'), /^9:41\s?AM$/);
  assert.match(clockText(new Date(2026, 11, 8, 21, 5, 0), 'en-US'), /^9:05\s?PM$/);
  assert.match(clockText(d, 'de-DE'), /^0?9:41$/);
  assert.match(clockText(new Date(2026, 11, 8, 21, 5, 0), 'de-DE'), /^21:05$/);
  assert.doesNotMatch(clockText(d, 'en-US'), /27/);
});

test('UI-09-R45: msToNextMinute lands on :00', () => {
  assert.equal(msToNextMinute(60_000 * 5 + 15_000), 45_000);
  assert.equal(msToNextMinute(60_000 * 5 + 59_999), 1);
  assert.equal(msToNextMinute(60_000 * 5), 60_000, 'on the minute: the next one');
  assert.equal(msToNextMinute(new Date(2026, 11, 8, 9, 41, 27, 500)), 32_500);
});

test('UI-09-D18-V97: last_played 0 with play_secs 3600 (libretro): caption is the system name only, panel has the time and no "Last played" row', () => {
  const i = homeInfo(game({ play_secs: 3600 }), [], true, opts);
  assert.equal(i.infoLine, 'Super Nintendo');
  assert.equal(i.lastPlayed, null);
  assert.equal(i.playTime, 'Play time 1h 0m');
  assert.doesNotMatch(JSON.stringify(i), /never|1970|0 min|Last played/i);
});

test('UI-09-D18: the same for a Windows game: caption is the system name, the time is the approximate one', () => {
  const i = homeInfo(game({ system: 'windows', play_secs: 7200 }), [], true, { systemName: 'Windows' });
  assert.equal(i.infoLine, 'Windows');
  assert.equal(i.playTime, 'Play time about 2h');
  assert.equal(i.lastPlayed, null);
});

test('UI-39-VF14: captionLine is the info line of homeInfo for every kind of game (the caption during a drag and at rest cannot differ)', () => {
  const games = [
    game(), game({ last_played: ago(7200) }), game({ play_secs: 90 }), game({ last_played: ago(60), play_secs: 5000, system: 'windows' }),
    game({ blocked: 'No core' }), game({ system: 'native', path: 'native:x' }),
  ];
  for (const g of games) {
    for (const o of [opts, {}, { systemName: '' }]) assert.equal(captionLine(g, o), homeInfo(g, [], true, o).infoLine);
    assert.equal(captionLine(g, opts), homeInfo(g, [slot(1, 5)], false, opts).infoLine, 'slots and loaded do not matter');
  }
  assert.equal(captionLine(game(), opts), 'Super Nintendo · Not played yet');
  assert.equal(captionLine(game({ play_secs: 90 }), {}), 'snes');
});

test('VST-57: a Steam game says where it comes from after its system (SL1)', () => {
  const g = { system: 'windows', path: 'steam:620', source: 'steam', steam: { app_id: 620, playable: true }, last_played: 0, play_secs: 0 };
  const opts = { systemName: 'PC (Windows)' };
  assert.equal(captionLine(g, opts), 'PC (Windows) · Steam · Not played yet');
  assert.ok(homeInfo(g, [], true, opts).infoLine.startsWith('PC (Windows) · Steam'));
  const pc = { ...g, path: '/data/roms/windows/a.pcgame', source: null, steam: null };
  assert.equal(captionLine(pc, opts), 'PC (Windows) · Not played yet');
  const blocked = homeInfo({ ...g, blocked: 'Updating in Steam' }, [], true, opts);
  assert.equal(blocked.unavailable, 'Updating in Steam');
  assert.equal(playAction({ ...g, blocked: 'Updating in Steam' }, [], true).disabled, true);
});
