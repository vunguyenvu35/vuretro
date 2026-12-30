// PLAY-LOCK-01: one game at a time. What is open or starting, why a press cannot play, and how the page takes in what the
// backend says (`overview.playing`). `state` is the store's `app`: `playing`, `playingPath`, `launching`, `steamWait`,
// `playEpoch`, and `dataWork` (a backup or a restore works). Every control asks `busy`; none reads those fields on its own.
import { isSteamKey, isSteamLine } from './steamPlay.js';

/** The demo has no key and no library entry (S19). */
export const DEMO = 'Demo';
/** The backend refused, and the page did not know why (S7). */
export const RACE_LINE = 'A game is already open. Close it to play another one.';

/** The game that keeps the others from being played: `{ kind: 'open' | 'starting', key, title }`, or null. */
export function busy(state) {
  if (state.playing) return { kind: 'open', key: state.playingPath, title: state.playing };
  if (state.launching) return { kind: 'starting', key: state.launching.path, title: state.launching.title };
  return null;
}

/** T8 of BACKUP-SYSTEM-1: no game starts during a backup or a restore. The backend refuses with the same words. */
export const waitLine = (work) => `Wait until the ${work} is done, then play.`;
export const isWaitLine = (error) => ['backup', 'restore'].some((work) => String(error) === waitLine(work));

/** Why a press of Play on the game of `key` does nothing: `{ line }` (null for the busy game itself), or null: it may play. */
export function refusal(state, key) {
  if (state.dataWork) return { line: waitLine(state.dataWork) };
  const b = busy(state);
  if (!b) return null;
  if (b.key === key) return { line: null };
  return { line: b.kind === 'open' ? `${b.title} is open. Close it to play another game.` : `${b.title} is still starting. Only one game can be open.` };
}

/**
 * What a Play control of the game of `key` shows instead of Play (screen spec 4.1), or null when the game may play:
 * `self` is the busy game's own control; `icon` is 'lock', 'dot' or null. The words are the state, the icon goes with them.
 */
export function playLook(state, key) {
  const b = busy(state);
  if (!b) return null;
  const { kind } = b;
  if (b.key !== key) return { self: false, kind, label: kind === 'open' ? `${b.title} is open` : `Starting ${b.title}…`, icon: 'lock' };
  if (kind === 'open') return { self: true, kind, label: 'Playing', icon: 'dot' };
  const line = state.preparingPath === key ? state.preparing : null;
  return { self: true, kind, label: line && line !== 'Starting' && !isSteamLine(line) ? 'Setting up…' : 'Starting…', icon: null };
}

/**
 * Home's pill for `game` while a game is open or starting (screen spec 4.1), or null: it is the usual Play. `words` are what
 * stands before the title, the title (it gives way when it is long) and what stands after it; `name` is for a screen reader.
 */
export function homePill(state, game) {
  const look = playLook(state, game.path);
  if (!look) return null;
  if (look.self) return look.kind === 'open' ? { kind: 'stop', words: ['', '', 'Stop game'], name: `Stop ${game.title}` } : { kind: 'starting', words: ['', '', look.label], name: null };
  const { title } = busy(state);
  return { kind: 'locked', words: look.kind === 'open' ? ['', title, ' is open'] : ['Starting ', title, '…'], name: null };
}

/** The reason in the game menu and on what has no words of its own (a save slot, a cover); null when nothing is locked. */
export function lockNote(state, key) {
  const look = playLook(state, key);
  return look?.self && look.kind === 'open' ? 'This game is open' : (look?.label ?? null);
}

/** The backend's "<title> is already open...", not its "already being set up". */
export const alreadyOpen = (error) => /is already open\. Close it before you open another game\.$/.test(String(error));

/** Play was pressed: everything is locked from here. Gives the number that `endPress` takes. */
export function startPress(state, path, title) {
  const id = ++state.playEpoch;
  state.launching = { id, path, title };
  return id;
}

/** The answer of the press `id`: the game is open, or (`opened` false) it did not start. */
export function endPress(state, id, opened) {
  state.playEpoch++;
  const press = state.launching;
  if (press?.id !== id) return;
  state.launching = null;
  if (opened) [state.playing, state.playingPath] = [press.title, press.path];
}

/** The name the person sees: the backend has the name of the file, the list has the name they gave the game. */
function titleOf(overview, { key, title }) {
  if (key === null) return DEMO;
  return overview.games?.find((g) => g.path === key)?.title ?? title;
}

/**
 * Take in `overview.playing` (tech design 2.3), so that a reload of the page forgets nothing. `epoch` is `playEpoch` as it
 * was when the overview was asked for: after a press, an answer or a newer question, this one is old and is dropped.
 * A start that this page did not ask for is `restored`: no answer will end it, so the store asks again while it lasts.
 */
export function applyPlaying(state, overview, epoch) {
  if (epoch !== state.playEpoch) return;
  const now = overview.playing ?? null;
  const pressed = !!state.launching && !state.launching.restored;
  if (now && !now.open) {
    if (pressed) return;
    const title = titleOf(overview, now);
    [state.playing, state.playingPath] = [null, null];
    if (state.launching?.path === now.key) return;
    state.launching = { path: now.key, title, restored: true };
    // `since: 0`: the wait card is there at once (screen spec 4.6, R4)
    state.steamWait = now.key && isSteamKey(now.key) ? { path: now.key, title, since: 0, restored: true } : null;
    return;
  }
  if (state.launching?.restored) state.launching = null;
  if (state.steamWait?.restored) state.steamWait = null;
  state.playing = now && titleOf(overview, now);
  state.playingPath = now && now.key;
}
