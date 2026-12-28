// STEAM-1 slice 3 (screen spec docs/03-design/STEAM-1/screen-spec.md 2.7-2.9, 7): what the page says while a Steam game
// starts through Steam, when it could not, and when it closed right after it started. The backend decides (the
// `pc-preparing` lines L1-L3, the SteamIssue of `play_steam_game`, the `game-exited` payload); the page only words it.
// Pure: no DOM, no store.

import { T } from './steamGames.js';

const LINES = {
  'Starting Steam': 'W1', // L1
  'Waiting for Steam sign-in': 'W2', // L2
  'Starting the game through Steam': 'W3', // L3
};

/** The card appears this long after Play when the game is not running yet (no flash for a fast start, VST-40/41). */
export const WAIT_DELAY_MS = 1000;

const SIGN_IN = 'Sign in there with your account name and password, or scan the QR code with the Steam mobile app.';
const name = (title) => title || 'The game';

/** A library key of a Steam game: `steam:<appid>`. */
export function isSteamKey(path) {
  return typeof path === 'string' && /^steam:[1-9]\d*$/.test(path);
}

/** The backend call of Play: a Steam key goes to `play_steam_game`, every other game to `launch_game` (INTERFACE-SPEC 2.8). */
export function launchCall(path, slot = null) {
  return isSteamKey(path) ? { cmd: 'play_steam_game', args: { key: path } } : { cmd: 'launch_game', args: { path, slot } };
}

/** The wait state of a `pc-preparing` line: W1 / W2 / W3 for L1 / L2 / L3, null for any other line. */
export function waitState(line) {
  return typeof line === 'string' ? LINES[line] ?? null : null;
}

export function isSteamLine(line) {
  return waitState(line) !== null;
}

/** W1-W5: the card of a wait state for the game `title` (W2b: the page was loaded again and does not know the state); `body` is the W2 style (the sentence to act on). */
export function waitCard(state, title) {
  const t = name(title);
  if (state === 'W1') {
    return { title: 'Starting Steam…', text: `Steam may update itself first. ${t} starts when Steam is ready.`, body: false, openSteam: false, label: 'Starting Steam' };
  }
  if (state === 'W2') {
    return {
      title: 'Waiting for Steam sign-in…',
      text: `Steam’s window is open. ${SIGN_IN} ${t} starts when you are signed in.`,
      body: true,
      openSteam: true,
      label: 'Waiting for Steam sign-in',
    };
  }
  if (state === 'W3') {
    return {
      title: `Starting ${t}…`,
      text: 'Steam is starting the game. If it installs or updates something first, Steam shows it in its own window.',
      body: false,
      openSteam: true,
      label: `Starting ${t}`,
    };
  }
  if (state === 'W2b') {
    return {
      title: 'Waiting for Steam…',
      text: `If Steam’s window asks you to sign in, sign in there with your account name and password, or scan the QR code with the Steam mobile app. ${t} starts when Steam is ready.`,
      body: true,
      openSteam: true,
      label: 'Waiting for Steam',
    };
  }
  return null;
}

/** The SteamIssue of a rejected `play_steam_game` (an object, or its JSON text), or null for a plain error. */
export function issueOf(e) {
  let v = e;
  if (typeof v === 'string') {
    try {
      v = JSON.parse(v);
    } catch {
      return null;
    }
  }
  return v && typeof v === 'object' && typeof v.kind === 'string' ? v : null;
}

const MORE = ' The log below may say more.';
const card = (title, body, { openSteam = false, log = null, issue }) => ({
  card: { title, body: log ? body + MORE : body, openSteam, log: log ? issue.log : null, logShown: log ? issue.logShown ?? null : null },
});

/**
 * `busy` on Play (2.8 "busy routing", revision 2026-12-22): the backend has one kind for three causes, so the page words
 * it from its own state, in the backend's order of checks: setup running (T14), the game updating in Steam (T14u),
 * another game open or starting (T14b); with none of these known, T14u and the library is reloaded (`reload`).
 */
export function busyToast({ settingUp = false, updating = false, otherOpen = false } = {}, title) {
  const t = name(title);
  if (settingUp) return { toast: `Steam is being set up. Play ${t} when the setup has finished.`, tone: 'info' };
  const updatingText = `Steam is updating ${t}. Play it when the update has finished.`;
  if (updating) return { toast: updatingText, tone: 'info' };
  if (otherOpen) return { toast: `Another game is open or starting. Close it, then play ${t}.`, tone: 'info' };
  return { toast: updatingText, tone: 'info', reload: true };
}

/**
 * What a failed Play through Steam shows (2.8): PF1-PF5 as the message card, T12-T14b as toasts, nothing for `cancelled`
 * (the person pressed Stop waiting). The log row only where the spec has one, and only with a log. `ctx` is the page
 * state that words `busy` (busyToast).
 */
export function playFailure(issue, title, ctx = {}) {
  const t = name(title);
  const log = issue?.log ? issue : null;
  switch (issue?.kind) {
    case 'cancelled':
      return null;
    case 'notInstalled':
      return { toast: `${t} is no longer installed in Steam, so it left your library. Its play time is kept.`, tone: 'info' };
    case 'notSetUp':
      return { toast: T.notSetUp, tone: 'info' };
    case 'busy':
      return busyToast(ctx, title);
    case 'notSignedIn':
      return card('Steam was not signed in', `${t} did not start. Sign in in Steam’s window, then press Play again.`, { openSteam: true, issue });
    case 'steamDidNotStart':
    case 'noWindow':
      return card('Steam did not start', `${t} could not start because Steam closed or showed no window. Press Play to try again.`, { log, issue });
    case 'gameDidNotStart':
      return card(`${t} did not start`, 'Steam did not start the game in time. Steam’s window may say why, for example a download still running or a question for you.', { openSteam: true, issue });
    case 'notReady': {
      const c = card('Steam was not ready', `${t} did not start because Steam did not get ready in time. Open Steam to see what it is doing, then press Play again.`, { openSteam: true, log, issue });
      c.card.body = c.card.body.replace(MORE, ''); // PF4 has no "may say more" sentence; its log row stays
      return c;
    }
    default:
      return card(`${t} did not start`, 'Something went wrong while starting it through Steam. Press Play to try again.', { log, issue });
  }
}

/** QXS1 / QXS1b / QXS1c: the quick-exit body of a game Steam started, whatever the cause the backend found (2.9). */
export function steamQuickExitBody(n) {
  const ran = n === 0 ? 'It ran for less than a second.' : n === 1 ? 'It ran for 1 second.' : Number.isFinite(n) ? `It ran for ${n} seconds.` : '';
  return `${ran ? `${ran} ` : ''}Steam’s window may say why, for example an update to finish or an agreement to accept.`;
}

/** The Steam presses of one page: a number for each, and those still waiting for their answer. */
export function createSteamPlays() {
  return { seq: 0, pending: new Set() };
}

/**
 * One Play press on a Steam game (2.7, 2.8; VST-47b-d). A press on the game whose wait is on does nothing (no call, no
 * toast: `{ ignored: true }`). Otherwise the press makes the wait card when no other wait has it, and only its own
 * answer ends that card; another press's answer never touches it. Gives `{ ok: true }`, or `{ ok: false, failure, raw }`:
 * `failure` is what playFailure shows (null for `cancelled`), `raw` a plain error that is not a SteamIssue.
 */
export async function pressSteamPlay(game, { state, plays, launch, settingUp = () => false, now = Date.now }) {
  if (state.steamWait && state.steamWait.path === game.path) return { ignored: true };
  const id = ++plays.seq;
  plays.pending.add(id);
  if (!state.steamWait) state.steamWait = { id, path: game.path, title: game.title, since: now() };
  try {
    await launch();
    return { ok: true };
  } catch (e) {
    const issue = issueOf(e);
    if (!issue) return { ok: false, failure: null, raw: e };
    const ctx = { settingUp: !!settingUp(), updating: game.steam?.playable === false, otherOpen: !!state.playing || plays.pending.size > 1 };
    return { ok: false, failure: playFailure(issue, game.title, ctx), raw: null };
  } finally {
    plays.pending.delete(id);
    if (state.steamWait && state.steamWait.id === id) state.steamWait = null;
  }
}

/** The Steam game Play started is now the open game, by its key as every open game (DEF-STEAM3-06, screen spec 2.6). */
export function steamOpened(state, game) {
  state.playing = game.title;
  state.playingPath = game.path;
  state.playingNote = 'wine';
}
