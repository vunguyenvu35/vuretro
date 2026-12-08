// Small pure rules of the app shell that Home touches (UI-09 W3 step 4): which dev hash opens which
// view, where Escape leads, and how the Home shortcut is written. No Svelte here.
import { backTarget } from './homeNav.js';

/** The name of the sidebar row, the rail's `aria-label` and the menu item (R2). */
export const HOME_ROW_LABEL = 'Home screen';

const HASH_VIEWS = ['home', 'cores', 'controls', 'macros', 'settings', 'native'];

/** The view a development hash (`#home`) opens, or null. The packaged app has no hash. */
export function viewFromHash(name) {
  return HASH_VIEWS.includes(name) ? name : null;
}

/**
 * Where Escape (or the gamepad's B, which is sent as Escape) leads from `view`, or null when it is
 * not the shell's business: a menu, dialog or search is open (`overlayOpen`), a text field has the
 * focus, or another handler already used the key. See `backTarget` for the views themselves.
 */
export function escapeTarget({ view, origin, key, defaultPrevented, overlayOpen, inField }) {
  if (key !== 'Escape' || defaultPrevented || overlayOpen || inField) return null;
  return backTarget(view, origin);
}

/** How the Home shortcut reads: ⌘⇧H on macOS, Ctrl+Shift+H elsewhere (the native menu item owns the key). */
export function shortcutLabel(mac) {
  return mac ? '⌘⇧H' : 'Ctrl+Shift+H';
}
