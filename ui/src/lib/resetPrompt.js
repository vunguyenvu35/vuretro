// The prompt "Reset game settings", offered when a Windows game that is on the list of
// `game_desktops.json` closes at once or fails to start: what it saved (the game's own Window mode)
// may be the cause. It always asks first; the backend moves the file aside as a `.bak`.

/** The box: short, plain, and the choice is the person's. */
export function resetCopy(game) {
  return {
    title: `${game.title} did not start properly`,
    message: 'The settings the game saved may be the cause. Reset them and it starts with its defaults.',
    note: 'Your current settings are kept next to them as a .bak file.',
    confirmLabel: 'Reset game settings',
    cancelLabel: 'Cancel',
  };
}

/**
 * Offer the reset when the game has one; resolves to whether the box was shown.
 * `deps` = { api, confirm, toast } (the page's own; tests pass fakes).
 */
export async function offerReset(game, { api, confirm, toast }) {
  try {
    if (!(await api.pcResetOffer(game.path))) return false;
  } catch {
    return false; // not knowing is not a reason to ask
  }
  if (!(await confirm(resetCopy(game)))) return true;
  try {
    const kept = await api.resetGameSettings(game.path);
    toast(kept ? 'Game settings reset. Press Play to start the game again.' : 'The game had no saved settings to reset.');
  } catch (e) {
    toast(String(e), 'error');
  }
  return true;
}
