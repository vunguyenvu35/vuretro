import test from 'node:test';
import assert from 'node:assert/strict';
import { colorOf, SYSTEM_COLORS, formatPlaytime, formatPlaytimeApprox } from './systems.js';

test('UI-09-D16-V88: colorOf("windows") is exactly #6ea8fe, never the grey fallback', () => {
  assert.equal(colorOf('windows'), '#6ea8fe');
  assert.notEqual(colorOf('windows'), colorOf('no-such-system'));
});

test('UI-09-V94: only the Windows colour was added: every other system keeps its colour, unknown ids keep the grey', () => {
  assert.equal(colorOf('no-such-system'), '#8b93a7');
  assert.equal(colorOf(undefined), '#8b93a7');
  const FROZEN = {
    neogeo: '#ffb347', psx: '#5ad1ff', snes: '#b79cff', gba: '#9be36b', nes: '#ff6b6b', gb: '#a3c46a', gbc: '#e08be0', genesis: '#4fb0ff',
    sms: '#ff8a3d', gg: '#6fd0c0', pce: '#ffd24d', atari2600: '#d98c4a', atari7800: '#c9a15c', lynx: '#e0b04a', ngp: '#7fb3ff',
    wonderswan: '#8fd0ff', virtualboy: '#ff5f5f', sega32x: '#5f8dff', nds: '#c2c8d6', arcade: '#ff9f43', n64: '#ff7b54', psp: '#7aa2ff',
    gamecube: '#a58cff', ps2: '#5a7dff', '3ds': '#ff5b6e', saturn: '#6c8cff', dreamcast: '#ff8a3d', jaguar: '#d9534f', c64: '#8fa6ff',
    amiga: '#ff9f6b', msx: '#ff5d73',
  };
  assert.deepEqual({ ...SYSTEM_COLORS, windows: undefined }, { ...FROZEN, windows: undefined });
});

test('UI-09-D17-V96: formatPlaytimeApprox rounds a Windows or native time: <1m, whole minutes, whole hours', () => {
  const table = [
    [0, 'about <1m'],
    [30, 'about <1m'],
    [59, 'about <1m'],
    [60, 'about 1m'],
    [2820, 'about 47m'],
    [3599, 'about 59m'],
    [3600, 'about 1h'],
    [7200, 'about 2h'],
    [8400, 'about 2h'],
    [9900, 'about 3h'],
  ];
  for (const [secs, text] of table) assert.equal(formatPlaytimeApprox(secs), text, `${secs} s`);
  for (const secs of [3600, 7200, 8400, 9900]) assert.doesNotMatch(formatPlaytimeApprox(secs), /\dm/, 'never "2h 0m"');
});

test('UI-09-D17: formatPlaytime (the exact one) is unchanged', () => {
  assert.equal(formatPlaytime(0), '—');
  assert.equal(formatPlaytime(20), '<1m');
  assert.equal(formatPlaytime(48 * 60), '48m');
  assert.equal(formatPlaytime(12 * 3600 + 40 * 60), '12h 40m');
  assert.equal(formatPlaytime(3600), '1h 0m');
});
