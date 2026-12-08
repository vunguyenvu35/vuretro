// Where Esc / B and the Settings page lead when Home is involved (R4, R5). Pure.

/**
 * The view Esc / B goes to from `view`, or null when it is not Home's business. Home goes to the
 * Library; Settings goes back to Home only when it was opened from Home (`origin`); every other
 * screen keeps today's behaviour.
 */
export function backTarget(view, origin) {
  if (view === 'home') return 'library';
  if (view === 'settings' && origin === 'home') return 'home';
  return null;
}

/** What to record as the origin when Settings is opened from `view`: 'home' from Home, else nothing. */
export function settingsOriginFor(view) {
  return view === 'home' ? 'home' : null;
}
