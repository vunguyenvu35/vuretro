// PC-QUICKEXIT-1 (screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md): what the page says when a Windows game closed
// by itself right after it started, and when the card comes and goes. The backend decides (the `game-exited` payload,
// ADR-007); the page only words what it is given and never reads a log or a folder itself. Pure: no DOM, no store.
// STEAM-1 slice 3: a game Steam started (`game` = `steam:<appid>`) gets the Steam body QXS1 and the Open Steam row, and the
// same card carries a failed Play through Steam (`steamFailure`, PF1-PF5; screen spec STEAM-1 2.8, 2.9).
// REN-04 (ADR-017): the payload also says when the graphics parts of the game could not be changed. On its own that is a card
// (`{game, graphics}`); with a quick exit it is one sentence more on that card (`alsoGraphics`).
import { isSteamKey, steamQuickExitBody } from './steamPlay.js';

export const QX_TITLE_NONE = 'The game closed right after it started'; // QX1b
export const QX_LOG_LABEL = 'Log (the next launch replaces it)'; // QX5
export const QX_BUTTON = 'Show in folder'; // QX7
export const QX_DISMISS = 'Dismiss'; // QX8

const NEEDS_STEAM = 'This copy needs the Windows Steam client running.';
const EMULATOR = 'A release with a built-in Steam emulator runs without it.';
const NO_CAUSE = 'No known cause was found; the log below may say more.';

/** The quick exit of a `game-exited` payload, or null: `null`, a missing payload and `{quickExit: null}` alike. */
export function quickExitFrom(payload) {
  const q = payload && typeof payload === 'object' ? payload.quickExit : null;
  return q && typeof q === 'object' ? q : null;
}

/** The sentence about the graphics parts of a `game-exited` payload, `{game, text}`, or null. */
function graphicsFrom(payload) {
  const g = payload && typeof payload === 'object' ? payload.graphics : null;
  return g && typeof g.text === 'string' && g.text ? g : null;
}

/** A text as its first sentence, which a title can take, and the rest. The texts come from Rust and are never empty. */
function firstSentence(text) {
  const end = text.indexOf('. ');
  return end < 0 ? { first: text, rest: '' } : { first: text.slice(0, end + 1), rest: text.slice(end + 2) };
}

/** The library title of the game the quick exit is about, or null when the library has no game at that path. */
export function titleFor(qx, games) {
  return (Array.isArray(games) ? games.find((g) => g.path === qx?.game)?.title : null) ?? null;
}

/** QX2 / QX2b / QX2c: the run time in words. A value that is not a number (never sent) drops the sentence, so no
 * wording is made up and the body is never empty. */
function ranFor(n) {
  if (n === 0) return 'It ran for less than a second. ';
  if (n === 1) return 'It ran for 1 second. ';
  return Number.isFinite(n) ? `It ran for ${n} seconds. ` : '';
}

function bodyText(qx) {
  if (qx.cause === 'onlineFix') {
    const files = Array.isArray(qx.files) && qx.files.length ? ` (${qx.files.join(', ')})` : '';
    return `OnlineFix files were found next to the game${files}. ${NEEDS_STEAM} ${EMULATOR}`; // QX3 / QX3b
  }
  if (qx.cause === 'steamClient') return `It could not reach the Steam client. ${NEEDS_STEAM}`; // QX4
  return `${ranFor(qx.runSecs)}${NO_CAUSE}`; // QX2, also for a cause this page does not know
}

/** The texts of the card for a quick exit and the game's library title (or null): QX1..QX7; `openSteam` for the Steam row. */
export function cardText(qx, title) {
  const f = qx.steamFailure;
  if (f) {
    return { title: f.title, body: f.body, label: 'Log', path: f.log ? f.logShown || f.log : '', button: QX_BUTTON, openSteam: !!f.openSteam };
  }
  if (qx.graphics) {
    const { first, rest } = firstSentence(qx.graphics);
    const said = first.replace(/\.$/, '');
    return { title: title ? `${title}: ${said}` : said, body: rest, label: '', path: '', button: QX_BUTTON, openSteam: false };
  }
  const steam = isSteamKey(qx.game);
  const body = steam ? steamQuickExitBody(qx.runSecs) : bodyText(qx);
  return {
    title: title ? `${title} closed right after it started` : QX_TITLE_NONE,
    body: qx.alsoGraphics ? `${body} ${firstSentence(qx.alsoGraphics).first}` : body,
    label: QX_LOG_LABEL,
    path: qx.logShown || qx.log || '',
    button: QX_BUTTON,
    openSteam: steam,
  };
}

/**
 * `game-exited` arrived: a quick exit shows its card (in place of one already shown, 2.2 item 3) and closes the BASE-RETRY
 * notice (2.3). So does a sentence about the graphics parts, but a failed Steam message in the place stays (REN-04 screen
 * spec, section 2). Any other end leaves things as they are. True when a card is shown.
 */
export function showQuickExit(state, payload) {
  const qx = quickExitFrom(payload);
  const graphics = graphicsFrom(payload);
  if (!qx && (!graphics || state.quickExit?.steamFailure)) return false;
  if (!qx) state.quickExit = { game: graphics.game, graphics: graphics.text };
  else state.quickExit = graphics ? { ...qx, alsoGraphics: graphics.text } : qx;
  state.baseNotice = null;
  return true;
}

/** A game is asked to start (any game, any way): the card goes at once, its log is about to be replaced (2.2 item 2). */
export function launchStarts(state) {
  state.quickExit = null;
}

/**
 * Escape or the pad's B (sent as Escape) closes the card, and does nothing else, when it is shown and no menu, dialog,
 * wizard, search, rename or capture takes the key first and the focus is not in a field (screen spec 5, D-5 = A).
 */
export function escapeClosesCard({ key, defaultPrevented, overlayOpen, inField, shown }) {
  return key === 'Escape' && !!shown && !defaultPrevented && !overlayOpen && !inField;
}
