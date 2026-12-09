// When the one "update available" toast may be shown (UI-31, R83-R89). Pure: the inputs are plain values, so
// node:test covers every rule; updateNotice.svelte.js feeds it the app's state.

/** On Home the toast waits this long after the first tile got the focus, so it never competes with the first ring (R89 c). */
export const ANNOUNCE_AFTER_MS = 1500;

/** The one line of the toast (R83): the same words as the sidebar pill. */
export const announceText = (version) => `Update ${version} available`;

/**
 * -> { announce, waitMs }. `waitMs` is when to ask again (only the Home 1500 ms rule is time based), else null.
 * `homeState` is Home's data-state ('loading' | 'empty' = the Welcome | 'shelf' | 'empty-tab') or null; `firstFocusAgeMs`
 * is the time since the first tile was focused, -1 when not yet; `playing` is a game running or starting.
 */
export function shouldAnnounce({ pending, announced, checkUpdates, loaded, view, homeState, firstFocusAgeMs, playing, overlayOpen, otherToast }) {
  const no = { announce: false, waitMs: null };
  if (!pending || !checkUpdates || pending === announced) return no;
  if (!loaded) return no;
  if (view !== 'home') return { announce: true, waitMs: null }; // any other screen needs only the loaded library (V134)
  if (homeState !== 'shelf' && homeState !== 'empty-tab') return no; // never while loading, never over the Welcome (V138)
  if (playing || overlayOpen || otherToast) return no;
  if (firstFocusAgeMs < 0) return no;
  if (firstFocusAgeMs < ANNOUNCE_AFTER_MS) return { announce: false, waitMs: ANNOUNCE_AFTER_MS - firstFocusAgeMs };
  return { announce: true, waitMs: null };
}
