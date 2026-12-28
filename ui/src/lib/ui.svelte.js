// Presentation infrastructure shared by the components: the confirmation box, the
// right-click menu and toast notifications. No app rules live here.
import { anchorFor } from './menuAnchor.js';

/**
 * Our own confirmation box. The browser's confirm() cannot be used here: inside the app it
 * answers at once instead of waiting (the dialog plugin makes it asynchronous), so a
 * "Remove?" question would run its action before anyone had a chance to say no.
 */
export const dlg = $state({ open: false, title: '', message: '', warn: '', note: '', confirmLabel: 'OK', cancelLabel: 'Cancel', danger: false, glyph: null });
let dlgResolve = null;

/** Ask a yes/no question (`glyph: 'warn'`: a danger that deletes nothing, so no bin); resolves to true only when the user confirms. */
export function confirmDialog(opts) {
  dlgResolve?.(false);
  Object.assign(dlg, { warn: '', note: '', confirmLabel: 'OK', cancelLabel: 'Cancel', danger: false, glyph: null, ...opts, open: true });
  return new Promise((resolve) => (dlgResolve = resolve));
}
export function answerDialog(yes) {
  dlg.open = false;
  dlgResolve?.(yes);
  dlgResolve = null;
}

/** The right-click menu: where it is, what it says, what each entry does. */
export const ctx = $state({ open: false, x: 0, y: 0, anchor: null, home: false, cap: null, limits: null, title: '', items: [] });

/**
 * Open the menu at the pointer. `items` are { label, hint?, danger?, disabled?, action } or { separator: true }.
 * `opts.limits` { top, bottom, cap } (Home's tile menu, screen-spec V102b) keeps the menu between `top` and `bottom` and no taller than `cap`: a taller one scrolls.
 */
export function openMenu(e, items, title = '', opts = {}) {
  e.preventDefault();
  e.stopPropagation();
  opener = null;
  Object.assign(ctx, { open: true, x: e.clientX, y: e.clientY, anchor: null, home: !!opts.home, cap: null, limits: opts.limits ?? null, title, items });
}

/**
 * Open the menu from a button (Home's "..."), anchored to the button's rectangle instead of the
 * pointer, which is (0, 0) for a click made by Enter or the pad's A. `ctx.anchor` holds the
 * button's top and bottom so the menu can choose to open above it. `opts.home` draws the menu at Home's size
 * (10-foot rows, a veil behind it); `opts.cap` is the tallest it may be in px (Home keeps it below the top bar, screen-spec V102):
 * a taller menu scrolls inside that height.
 */
export function openMenuAt(rect, items, title = '', opts = {}) {
  const { x, y, top, bottom } = anchorFor(rect);
  // a menu opened from a button gives the focus back to it when it closes (a pad user would be lost otherwise)
  opener = typeof document !== 'undefined' && document.activeElement !== document.body ? document.activeElement : null;
  Object.assign(ctx, { open: true, x, y, anchor: { top, bottom }, home: !!opts.home, cap: opts.cap ?? null, limits: null, title, items });
}
/** The element that had the focus when a menu was opened from a button; right-click menus set none. */
let opener = null;
export function closeMenu() {
  const back = ctx.open ? opener : null;
  opener = null;
  ctx.open = false;
  if (back?.isConnected) back.focus({ preventScroll: true });
}


/** Notifications in the bottom-right corner; the newest is at the bottom. */
export const toasts = $state([]);
let toastId = 0;

export function toast(text, kind = 'info', ms = kind === 'error' ? 8000 : 4200) {
  toasts.push({ id: ++toastId, text, kind, ms });
  if (toasts.length > 4) toasts.splice(0, toasts.length - 4);
}
export function dismissToast(id) {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}
