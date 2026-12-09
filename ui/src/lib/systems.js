// Per-system accent colors (docs/03-design/UI.md) and display helpers.
export const SYSTEM_COLORS = {
  neogeo: '#ffb347',
  psx: '#5ad1ff',
  snes: '#b79cff',
  gba: '#9be36b',
  nes: '#ff6b6b',
  gb: '#a3c46a',
  gbc: '#e08be0',
  genesis: '#4fb0ff',
  sms: '#ff8a3d',
  gg: '#6fd0c0',
  pce: '#ffd24d',
  atari2600: '#d98c4a',
  atari7800: '#c9a15c',
  lynx: '#e0b04a',
  ngp: '#7fb3ff',
  wonderswan: '#8fd0ff',
  virtualboy: '#ff5f5f',
  sega32x: '#5f8dff',
  nds: '#c2c8d6',
  arcade: '#ff9f43',
  n64: '#ff7b54',
  psp: '#7aa2ff',
  gamecube: '#a58cff',
  ps2: '#5a7dff',
  '3ds': '#ff5b6e',
  saturn: '#6c8cff',
  dreamcast: '#ff8a3d',
  jaguar: '#d9534f',
  c64: '#8fa6ff',
  amiga: '#ff9f6b',
  msx: '#ff5d73',
  windows: '#6ea8fe', // D16: the same blue on Home, the Library tiles and the rail (contrast in screen-spec V89-V93)
};
export const colorOf = (id) => SYSTEM_COLORS[id] ?? '#8b93a7';

export function formatPlaytime(secs) {
  if (!secs) return '—';
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  if (h) return `${h}h ${m}m`;
  return m ? `${m}m` : '<1m';
}

/**
 * An estimate of a play time that was only measured by the wall clock (Windows and native games, DR-2): under a
 * minute "about <1m", under an hour whole minutes "about 47m", from an hour whole hours "about 2h" (never "2h 0m").
 */
export function formatPlaytimeApprox(secs) {
  const s = secs || 0;
  if (s < 60) return 'about <1m';
  if (s < 3600) return `about ${Math.floor(s / 60)}m`;
  return `about ${Math.round(s / 3600)}h`;
}

export function formatAgo(ts) {
  if (!ts) return 'never';
  const s = Math.max(0, Date.now() / 1000 - ts);
  if (s < 90) return 'just now';
  if (s < 3600) return `${Math.floor(s / 60)} min ago`;
  if (s < 86400) return `${Math.floor(s / 3600)} h ago`;
  return `${Math.floor(s / 86400)} d ago`;
}

export const isMac = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);
export const modKey = isMac ? '⌘' : 'Ctrl';
