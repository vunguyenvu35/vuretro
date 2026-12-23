// The tabs of the Settings page and the pure rules around them (SET-13, docs/01-business-analysis/spec/settings-layout.md).
// Kept free of Svelte so `npm test` covers it.

/** Whatever the backend sends, fill in anything missing so a switch never gets stuck. */
export const DEFAULTS = {
  window_scale: 2, sound: true, volume: 100, sync_display: true, pause_on_blur: false, crt: false, rewind: false,
  fast_forward: 4, ff_sound: false, resume: false, lcd: false, scale2x: false, integer_scale: false, smooth: false, fullscreen: false, rumble: true, auto_coin: false,
};

export const withDefaults = (v) => ({ ...DEFAULTS, ...v });

/** The settings a system or a single game can override (what ScopedSettingsEditor offers). */
export const OVERRIDABLE_FIELDS = [
  'window_scale', 'fast_forward', 'sound', 'crt', 'lcd', 'scale2x', 'smooth', 'integer_scale', 'rewind', 'resume', 'auto_coin',
];

const GAME_NOTE = 'Applies the next time you start a game.';

/**
 * kind 'game': edits the game settings (scope bar, reset, "Saved" pill); kind 'app': does not.
 * `fields` are the keys of the game settings the tab shows, each in exactly one tab.
 */
export const SETTINGS_TABS = [
  { id: 'display', label: 'Display', kind: 'game', saved: true, subtitle: `Choose how games look. ${GAME_NOTE}`,
    fields: ['window_scale', 'sync_display', 'fullscreen', 'integer_scale', 'smooth', 'crt', 'lcd', 'scale2x'] },
  { id: 'gameplay', label: 'Gameplay', kind: 'game', saved: true, subtitle: `Choose how games play. ${GAME_NOTE}`,
    fields: ['pause_on_blur', 'rewind', 'fast_forward', 'ff_sound', 'resume', 'auto_coin', 'rumble'] },
  { id: 'sound', label: 'Sound', kind: 'game', saved: true, subtitle: `Choose how games sound. ${GAME_NOTE}`,
    fields: ['sound', 'volume'] },
  { id: 'data', label: 'Data', kind: 'app', saved: false, subtitle: 'Back up, restore and export your library, and see what takes room on disk.', fields: [] },
  { id: 'shortcuts', label: 'Shortcuts', kind: 'app', saved: false, subtitle: 'The keys and gamepad buttons that work in the app and in a game.', fields: [] },
  { id: 'help', label: 'Help', kind: 'app', saved: false, subtitle: 'About Vuretro, and how to support it.', fields: [] },
];

export const DEFAULT_TAB = 'display';

/** The tab with this id, or undefined (ids such as "__proto__" are not tabs). */
export const tabById = (id) => SETTINGS_TABS.find((t) => t.id === id);

/** The game-setting keys shown on a tab (none for app tabs and unknown ids). */
export const tabFields = (id) => tabById(id)?.fields ?? [];

/** The fields of a tab that a system or a game can override; with no tab (the Library details panel) all of them. */
export const overridableFields = (id) => (id === undefined ? OVERRIDABLE_FIELDS : tabFields(id).filter((f) => OVERRIDABLE_FIELDS.includes(f)));

/**
 * Whether games of this system are played by the console runner. Only it reads these settings, the key bindings, the macros
 * and the cheats; Wine or Steam starts a Windows game, so none of them is offered there.
 */
export const hasGameSettings = (system) => system !== 'windows';

export const showsScopeBar = (id) => tabById(id)?.kind === 'game';
export const showsReset = (id) => tabById(id)?.kind === 'game';

/** A copy of `current` with only the fields of this tab put back to `defaults`. */
export function resetTabFields(current, id, defaults) {
  const next = { ...current };
  for (const f of tabFields(id)) next[f] = defaults[f];
  return next;
}

/** The stored text of the last chosen tab: a valid id, else the first tab. */
export function parseTab(saved) {
  return typeof saved === 'string' ? (tabById(saved)?.id ?? DEFAULT_TAB) : DEFAULT_TAB;
}

/** The tab to focus when `key` is pressed on tab `id` (wraps; null for any other key). */
export function moveTab(id, key) {
  const i = SETTINGS_TABS.findIndex((t) => t.id === id);
  if (i < 0) return null;
  const n = SETTINGS_TABS.length;
  switch (key) {
    case 'ArrowRight': return SETTINGS_TABS[(i + 1) % n].id;
    case 'ArrowLeft': return SETTINGS_TABS[(i + n - 1) % n].id;
    case 'Home': return SETTINGS_TABS[0].id;
    case 'End': return SETTINGS_TABS[n - 1].id;
    default: return null;
  }
}
