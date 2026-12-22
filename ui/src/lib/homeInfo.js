// The words on Home's title block, progress panel and Play button (R32, R36-R38, R75, R76) and the
// clock (R44, R45). Pure: every text is decided here so the empty states cannot drift from the
// spec (DR-1..DR-8). Copy is the screen spec's table.
import { formatAgo, formatPlaytime, formatPlaytimeApprox } from './systems.js';
import { sourceWords } from './steamGames.js';

/** Windows games and native programs: wall-clock time (approximate), no save states of vuretro's. */
const ownsItsSaves = (g) => g.system === 'windows' || g.system === 'native' || String(g.path ?? '').startsWith('native:');

/** The "Last played ..." part of the info line: "Not played yet", "Last played <ago>", or null (cleared from Recent but has play time). */
function lastPlayedText(game) {
  if (!game.last_played && !game.play_secs) return 'Not played yet';
  return game.last_played ? `Last played ${formatAgo(game.last_played)}` : null;
}

/**
 * The one line under the title: "<system> · Last played 2 h ago". Alone because the title block shows it for the game under the frame
 * while the shelf is dragged (UI-39), and `homeInfo` uses this same function, so the two can never differ.
 */
export function captionLine(game, opts = {}) {
  const lastPlayed = lastPlayedText(game);
  // SL1: a Steam game says where it comes from after its system (STEAM-1 screen spec 2.5)
  const system = (opts.systemName ?? game.system) + sourceWords(game);
  return lastPlayed ? `${system} · ${lastPlayed}` : system;
}

/**
 * Every text for the focused game. `slots` is the answer of `saveSlots` and `loaded` says it has
 * arrived (a stale or failed one is `loaded` false). `opts.systemName` is the system's display name.
 * - `lastPlayed`: "Last played <ago>", "Not played yet" (only when last_played and play_secs are both
 *   0), or null when the game was cleared from Recent but has play time (nothing true to say).
 * - `playTime`: "Play time 2h 5m", "Play time about 2h" (Windows, native, D17), "No time recorded",
 *   or null for a game never played (no row at all).
 * - `saveStates`: "Save states 3", "No save states", "No save states (the game saves by itself)",
 *   or null until the slots have loaded.
 * - `unavailable`: the reason a game cannot be played, or null.
 */
export function homeInfo(game, slots, loaded, opts = {}) {
  const never = !game.last_played && !game.play_secs;
  const approximate = ownsItsSaves(game);
  const lastPlayed = lastPlayedText(game);

  let playTime = null;
  if (!never) {
    playTime = game.play_secs ? `Play time ${approximate ? formatPlaytimeApprox(game.play_secs) : formatPlaytime(game.play_secs)}` : 'No time recorded';
  }

  let saveStates = null;
  if (loaded) {
    const n = slots?.length ?? 0;
    if (n) saveStates = `Save states ${n}`;
    else saveStates = approximate ? 'No save states (the game saves by itself)' : 'No save states';
  }

  return {
    infoLine: captionLine(game, opts),
    lastPlayed,
    playTime,
    approximate,
    saveStates,
    unavailable: game.blocked || null,
  };
}

/**
 * The primary button (R32, R75, R76): "Resume" from the slot with the newest `saved_at` (ties go to
 * the lowest slot number) only when the slots have loaded, there is at least one, the game is not
 * blocked and it is not a Windows or native game; otherwise "Play Game" with no slot. A blocked
 * game is disabled with its reason; while `starting` it reads "Starting…" and is disabled.
 */
export function playAction(game, slots, loaded, starting = false) {
  if (starting) return { label: 'Starting…', slot: null, disabled: true, reason: null };
  if (game.blocked) return { label: 'Play Game', slot: null, disabled: true, reason: game.blocked };
  if (loaded && slots?.length && !ownsItsSaves(game)) {
    const newest = slots.reduce((best, s) => (s.saved_at > best.saved_at || (s.saved_at === best.saved_at && s.slot < best.slot) ? s : best));
    return { label: 'Resume', slot: newest.slot, disabled: false, reason: null };
  }
  return { label: 'Play Game', slot: null, disabled: false, reason: null };
}

/** The time of day, no seconds, in the locale's own 12 or 24 hour format (R44). */
export function clockText(date, locale) {
  return new Intl.DateTimeFormat(locale, { hour: 'numeric', minute: '2-digit' }).format(date);
}

/** Milliseconds until the next whole minute, so the clock's one timer fires on :00 (R45). `now` is epoch ms or a Date. */
export function msToNextMinute(now) {
  const ms = now instanceof Date ? now.getTime() : now;
  return 60_000 - (((ms % 60_000) + 60_000) % 60_000);
}
