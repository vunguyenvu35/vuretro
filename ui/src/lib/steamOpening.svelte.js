// STEAM-STARTING-1: the one opening of this page (the rules are in steamOpening.js, tested): it keeps `view` for the
// components, runs its timer and tells the backend which signs were shown.
import { api } from './api.js';
import { toast } from './ui.svelte.js';
import { createSteamOpening } from './steamOpening.js';

const page = createSteamOpening({ report: (sign, id) => api.steamSignShown(sign, id).catch(() => {}) });
let view = $state.raw(page.view);
let timer = null;

/** What the page shows now, see `createSteamOpening`. */
export const steamView = {
  get now() {
    return view;
  },
};

function sync() {
  const next = page.view; // not `view`: an effect that calls this must not depend on what it writes
  view = next;
  clearTimeout(timer);
  timer = next.waitMs === null ? null : setTimeout(() => (page.tick(), sync()), Math.ceil(next.waitMs));
}

/** Every `SteamStatus` the page gets, in its order. */
export const openingStatus = (st) => (page.status(st), sync());
/** Facts of the page: what else is drawn, and whether vuretro is in front. */
export const openingContext = (patch) => (page.context(patch), sync());
export const hideOpening = () => (page.hide(), sync());
export const dismissFixNotice = () => (page.dismissNotice(), sync());
/** Keep the message card (`state.quickExit`) in step with a failed opening. */
export const syncOpeningMessage = (state) => (page.syncMessage(state), sync());

/**
 * Open Steam ('open') or Uninstall in Steam ('uninstall') was pressed; `call` asks the backend. A press while Steam opens asks
 * nothing. `context()` gives `{game, settingUp}` for the toast. Gives what the call was rejected with, or null.
 */
export async function pressSteam(action, call, context = () => ({})) {
  const { call: ask, token } = page.press(action);
  sync();
  if (!ask) return null;
  let error = null;
  try {
    await call();
  } catch (e) {
    error = e ?? 'failed';
  }
  const said = page.answered(token, error, context());
  sync();
  if (said) toast(said.text, said.kind);
  return error;
}
