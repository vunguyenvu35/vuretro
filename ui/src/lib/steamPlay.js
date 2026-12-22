// STEAM-1 slice 3 (screen spec docs/03-design/STEAM-1/screen-spec.md 2.7-2.9, 7): what the page says while a Steam game
// starts through Steam, when it could not, and when it closed right after it started. The backend decides (the
// `pc-preparing` lines L1-L3, the SteamIssue of `play_steam_game`, the `game-exited` payload); the page only words it.
// Pure: no DOM, no store.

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

/** W1-W5: the card of a wait state for the game `title`; `body` is the W2 style (the sentence to act on). */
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
 * What a failed Play through Steam shows (2.8): PF1-PF5 as the message card, T12-T14 as toasts, nothing for `cancelled`
 * (the person pressed Stop waiting). The log row only where the spec has one, and only with a log.
 */
export function playFailure(issue, title) {
  const t = name(title);
  const log = issue?.log ? issue : null;
  switch (issue?.kind) {
    case 'cancelled':
      return null;
    case 'notInstalled':
      return { toast: `${t} is no longer installed in Steam, so it left your library. Its play time is kept.`, tone: 'info' };
    case 'notSetUp':
      return { toast: 'Steam is not set up any more. Set it up from the Add games menu.', tone: 'info' };
    case 'busy':
      return { toast: `Steam is being set up. Play ${t} when the setup has finished.`, tone: 'info' };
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
