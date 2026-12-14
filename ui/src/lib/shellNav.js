// Small pure rules of the app shell that Home touches (UI-09 W3 step 4): which dev hash opens which
// view, where Escape leads, and how the Home shortcut is written. No Svelte here.
import { backTarget } from './homeNav.js';

/** The name of the sidebar row, the rail's `aria-label` and the menu item (R2). */
export const HOME_ROW_LABEL = 'Home screen';

/** The screen the app opens on, at every cold start (UI-31, R7). Nothing is remembered between runs (R8). */
export const START_VIEW = 'home';

/** `library` is for development only (the ui-shots scenarios boot into the Library); it is not a start setting (R82 a). */
const HASH_VIEWS = ['home', 'library', 'cores', 'controls', 'macros', 'settings', 'native'];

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

/**
 * Is something open that must take Escape before the screen does (R4)? A menu, a confirm box, About or Support, the
 * PC wizard, a key being recorded on Controls; on Home also its open search, its rename box and its system menu. The Home flags only
 * count on Home, so a stale one can never block Escape on another screen.
 */
export function overlayOpen({ menu, confirm, dialog, wizard, capturing, view, homeSearch, homeRename, homeSystem }) {
  return !!(menu || confirm || dialog || wizard || capturing || (view === 'home' && (homeSearch || homeRename || homeSystem)));
}

/** The kinds of element that keep Escape for themselves (a text field, a select, an open list). */
const FIELD = 'input, textarea, select, [role="listbox"]';

/** Is `target` (an element, or null) inside a field? Takes anything with `closest`, so tests need no DOM. */
export function inField(target) {
  return !!target?.closest?.(FIELD);
}
