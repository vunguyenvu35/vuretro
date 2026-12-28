// STEAM-STARTING-1: what the page says while Steam opens (sign A), when it did not open (the failure card), and when it runs
// without the Dock and menu bar fix (notice B). Screen spec: docs/03-design/STEAM-STARTING-1/screen-spec.md; the fields are
// ADR-013's. The backend owns every limit and the result; the page owns only the first second of A, the 12 s of B and which
// card has the place. Pure: no DOM, no store, no API. The caller feeds it and draws `view`.
import { issueOf } from './steamPlay.js';
import { rowLabel, T as ST } from './steam.js';
import { uninstallToast } from './steamGames.js';

export const OPENING_TITLE = 'Opening Steam…'; // S1
export const OPENING_HIDE = 'Hide'; // S5, the X of A
export const NOTICE_DISMISS = 'Dismiss'; // S5, the X of B
/** A card that was drawn stays at least this long when the window comes (A3). */
export const OPENING_MIN_MS = 1000;
/** B stays this long, counted only while it can be seen (section 5). */
export const FIX_NOTICE_MS = 12000;

const WAIT = 'This can take a minute or more.';
const S2 = `${WAIT} Steam’s window opens by itself.`;
const S3 = `${WAIT} Then confirm the uninstall in Steam’s window.`;
const S4 = 'This is taking longer than usual. Steam may be updating itself. You can keep using Vuretro.';
const B0 = 'Steam is running without Vuretro’s fix for the Dock and menu bar.';
const B1 = 'To bring the fix back, quit and reopen Vuretro, then open Steam.';
const B2 = 'To bring the fix back, finish your game, then quit and reopen Vuretro.';
const F0 = 'Steam did not open';
const F1 = 'Steam closed before its window appeared. Open Steam to try again.';
const F2 = 'Steam is running, but its window has not appeared. Open Steam to try again.';
const F2_QUIT = ' If that does not help, quit and reopen Vuretro.';
const F3 = ' The log below may say more.';

const isFailure = (end) => end?.result === 'closed' || end?.result === 'noWindow';
const isGood = (end) => end?.result === 'window' || end?.result === 'unknown';
const isDue = (value) => value === 'leftover' || value === 'other';

/** Sign A: `action` is 'open' or 'uninstall', `stage` the backend's. `label` names the bar. */
export function openingCard(action, stage) {
  return { title: OPENING_TITLE, text: stage === 'slow' ? S4 : action === 'uninstall' ? S3 : S2, label: 'Opening Steam' };
}

/** Notice B: `more` only when something still running prevented the copy, by whether a game is open in vuretro now. */
export function noticeText(cause, gameOpen) {
  return { text: B0, more: cause === 'leftover' ? (gameOpen ? B2 : B1) : null };
}

/** F1 / F2 as the `steamFailure` of the message card (quickExit.js cardText); null for an `openEnd` that is no failure. */
export function failureCard(end, gameOpen) {
  if (!isFailure(end)) return null;
  const body = end.result === 'closed' ? F1 : F2 + (gameOpen ? '' : F2_QUIT);
  const log = end.log ?? null;
  return { title: F0, body: log ? body + F3 : body, openSteam: true, log, logShown: log ? end.logShown ?? null : null };
}

/** The label of the "Open Steam" row (section 4); the rows of a Steam that is not set up keep theirs. */
export function openRowLabel(status, view) {
  const label = rowLabel(status);
  return label === rowLabel({ available: true, state: 'stopped' }) && view.row ? OPENING_TITLE : label;
}

/** What the page tells about itself; everything is false but `front`. */
const CONTEXT = {
  home: false, // the Home view
  playWait: false, // a Play press waits for Steam (its card may not be drawn yet)
  play: false, // Play's Steam card is drawn
  setup: false, // the setup card or the core download card is drawn
  steamSetup: false, // Steam's setup dialog is open, or its setup runs
  message: false, // a message card is there (quick exit, failed Play, failed opening)
  components: false, // the "Windows components" notice is there
  playing: false, // a game is open in vuretro
  toast: false, // a toast shows
  covered: false, // a dialog or menu lies over the card
  held: false, // the pointer or the focus is in B
  front: true, // vuretro is the front app
};

/**
 * The state of one page. `report(sign, id)` is `steam_sign_shown`; `now` is a clock in ms that a change of the Mac's time does
 * not move. After each call read `view`, and call `tick()` again after `view.waitMs` (null: nothing to wait for):
 *   { opening: {title, text, label} | null, notice: {text, more} | null, failure: {id, card} | null,
 *     row: the menu rows read "Opening Steam…", hideMessage / hideComponents: that card waits behind A, waitMs }
 */
export function createSteamOpening({ report = () => {}, now = () => performance.now() } = {}) {
  const ctx = { ...CONTEXT };
  let last = null; // the last status
  let current = null; // the backend's opening
  let guess = null; // our own, from the press until the backend tells: { action, endId, answered }
  let raised = false; // past the quiet stage, or drawn by the press
  let hidden = false; // X
  let endedId = null; // the last opening that is over
  let drawnAt = null; // since when A is drawn
  let lingerUntil = null; // A's first second, after the window came
  let card = null; // A's last text, for that second
  let failure = null; // the `openEnd` that failed, until closed, replaced or over
  let failureOver = null; // its id, once it is
  let placed = null; // the id of the failure in the message place
  let blocked = false; // the opening of this run failed: no B until a window comes
  let notice = null; // { cause, phase: 'due' | 'drawn' | 'done', left, seen: the backend answered `shown` }
  let running = false; // B's time runs
  let clock = now();
  const pending = new Set(); // the presses without an answer
  let view;

  const active = () => !!(current || guess);
  const finish = () => {
    current = guess = null;
    raised = false;
  };
  const dropFailure = () => {
    if (failure) failureOver = failure.id;
    failure = null;
  };

  /** B's time, up to now, as things were until now. */
  function advance() {
    const t = now();
    if (running) notice.left -= t - clock;
    clock = t;
    if (notice?.phase === 'drawn' && notice.left <= 0) {
      notice.phase = 'done';
      running = false;
    }
    return t;
  }

  function update() {
    const t = advance();
    const taken = ctx.play || ctx.setup || ctx.steamSetup || last?.state === 'settingUp' || (ctx.home && ctx.playing);
    const inProgress = active() && raised;
    if (inProgress) {
      const uninstall = [...pending].some((p) => p.action === 'uninstall'); // the backend may not have heard of it yet
      card = openingCard(uninstall ? 'uninstall' : (current ?? guess).action, current?.stage);
    }
    const lingers = lingerUntil !== null && lingerUntil > t;
    const showA = !hidden && !taken && (inProgress || lingers);
    if (!showA) drawnAt = null;
    else if (drawnAt === null) drawnAt = t;
    if (!inProgress && !showA) lingerUntil = null;

    const free = notice && !showA && !inProgress && !taken && !ctx.message && !failure && !ctx.components;
    const drawn = !!free && notice.phase === 'due' && !active() && !blocked && !ctx.playWait;
    if (drawn) notice.phase = 'drawn';
    const showB = !!free && notice.phase === 'drawn';
    if (!showB) ctx.held = false; // a card that is gone sends no "pointer left"
    running = showB && ctx.front && !ctx.held && !ctx.covered && !(ctx.home && ctx.toast);

    view = {
      opening: showA ? card : null,
      notice: showB ? noticeText(notice.cause, ctx.playing) : null,
      failure: failure ? { id: failure.id, card: failureCard(failure, ctx.playing) } : null,
      row: inProgress,
      hideMessage: showA && ctx.home,
      hideComponents: showA || (ctx.home && ctx.message),
      waitMs: showA && !inProgress ? lingerUntil - t : running ? notice.left : null,
    };
    if (drawn) report('notice', null); // last: the answer may come at once
    return view;
  }

  function takeOpening(st) {
    const end = st.openEnd ?? null;
    let open = st.opening ?? null;
    if (open && open.id === endedId) open = null; // sent before its end, arrived after it
    if (open) {
      if (open.id !== current?.id) {
        lingerUntil = null;
        if (!guess) hidden = raised = false;
      }
      current = open;
      guess = null;
      blocked = false;
      dropFailure();
      if (open.stage !== 'quiet') {
        raised = true;
        for (const p of pending) p.carded = true;
      }
      return;
    }
    if (active()) {
      const own = end && (current ? end.id === current.id : end.id !== guess.endId) ? end : null;
      if (!current && !own && !guess.answered) return; // not about our press
      if (isGood(own) && drawnAt !== null) lingerUntil = drawnAt + OPENING_MIN_MS;
      if (current) endedId = current.id;
      finish();
    }
    if (end) endedId = end.id;
    if (isFailure(end) && end.id !== failureOver) {
      if (failure?.id !== end.id) blocked = true;
      failure = end;
    } else if (!isFailure(end)) {
      dropFailure();
      if (isGood(end)) blocked = false;
    }
  }

  function takeNotice(value) {
    if (isDue(value)) {
      if (!notice || notice.seen) notice = { cause: value, phase: 'due', left: FIX_NOTICE_MS, seen: false }; // a new run
      else if (notice.phase === 'due') notice.cause = value;
    } else if (value === 'shown') {
      if (!notice || notice.phase === 'due') notice = { cause: null, phase: 'done', left: 0, seen: true }; // before a reload
      else notice.seen = true;
    } else {
      notice = null;
      running = false;
      blocked = false;
    }
  }

  update();
  return {
    get view() {
      return view;
    },

    /** A `SteamStatus`: the answer of `steam_status` or a `steam-state` event; null when it could not be read. */
    status(st) {
      advance();
      if (!st) {
        if (guess?.answered) finish();
        return update();
      }
      if (st.seq < last?.seq) return view; // made before the last one, arrived after it (design 5.1, C6)
      last = st;
      takeOpening(st);
      takeNotice(st.engineNotice);
      return update();
    },

    /** Facts of the page that changed (the keys of CONTEXT). */
    context(patch) {
      advance();
      Object.assign(ctx, patch);
      return update();
    },

    /** Time passed. */
    tick: () => update(),

    /**
     * Open Steam ('open') or Uninstall in Steam ('uninstall') was pressed. `call`: ask the backend, then give its answer to
     * `answered` with `token`; false: Steam is opening already, and the press only shows the card again.
     */
    press(action) {
      hidden = false;
      const joined = active();
      if (joined && raised && action === 'open') {
        update();
        return { call: false, token: null };
      }
      const token = { action, joined, carded: joined && raised };
      pending.add(token);
      if (!joined) {
        dropFailure();
        if (last?.state === 'stopped') {
          guess = { action, endId: last.openEnd?.id ?? null, answered: false };
          raised = token.carded = true;
        }
      }
      update();
      return { call: true, token };
    },

    /**
     * The backend answered a press: `error` is what the call was rejected with, nothing when it went well. Gives the toast to
     * show, `{text, kind}` or null. How the opening went comes from the status; read the status again after this.
     */
    answered(token, error = null, { game = null, settingUp = false } = {}) {
      pending.delete(token);
      const issue = error ? issueOf(error) ?? { kind: 'other' } : null;
      const refused = issue?.kind === 'notSetUp' || issue?.kind === 'busy';
      if (refused && !token.joined) {
        if (current) endedId = current.id;
        lingerUntil = null;
        finish();
      } else if (guess && !pending.size) guess.answered = true;
      update();
      if (refused) {
        if (token.action === 'uninstall' || issue.kind === 'notSetUp') return uninstallToast(issue, { game, settingUp });
        return { text: ST.busy, kind: 'info' };
      }
      // the call never reached the backend, so no status will tell (C8)
      if (error && !issueOf(error) && !current) return { text: ST.notStarted, kind: 'error' };
      return !issue && token.action === 'uninstall' && !token.carded ? uninstallToast(null) : null;
    },

    /** The X of A: the card only; Steam goes on. */
    hide() {
      hidden = true;
      return update();
    },

    /** The X of B, or Esc in it. */
    dismissNotice() {
      advance();
      if (notice?.phase === 'drawn') notice.phase = 'done';
      return update();
    },

    /**
     * Keep the message place (`state.quickExit`) in step with the failure; call it after every change of `view` or of that
     * place. A failure is put there once. When it is gone from there (closed, or replaced by a newer message) the backend is told.
     */
    syncMessage(state) {
      const mine = state.quickExit?.openingId ?? null;
      if (failure && placed === failure.id && mine !== placed) {
        dropFailure();
        placed = null;
        update();
        report('failure', failureOver);
        return;
      }
      if (!failure) {
        if (mine !== null) state.quickExit = null;
        placed = null;
        return;
      }
      const c = view.failure.card;
      if (mine === failure.id && state.quickExit.steamFailure.body === c.body) return;
      placed = failure.id;
      state.quickExit = { game: null, openingId: failure.id, steamFailure: c, log: c.log };
    },
  };
}
