// Drive the whole UI with a gamepad: D-pad or left stick moves the focus to the nearest
// control in that direction, A presses it, B goes back. The geometry is a pure function
// (`pickNext`) so it is covered by `npm test`; the rest is thin glue around the browser's
// Gamepad API.

/**
 * Index of the item to focus when moving `dir` ('up' | 'down' | 'left' | 'right') from
 * `current`, or -1 when nothing lies that way. `items` are rectangles { x, y, w, h }.
 * Candidates must lie in the half-plane of the direction; among them the nearest wins,
 * with sideways drift counted double so rows and columns stay in line.
 */
export function pickNext(items, current, dir) {
  const c = items[current];
  if (!c) return items.length ? 0 : -1;
  const cx = c.x + c.w / 2;
  const cy = c.y + c.h / 2;
  let best = -1;
  let bestScore = Infinity;
  items.forEach((it, i) => {
    if (i === current) return;
    const dx = it.x + it.w / 2 - cx;
    const dy = it.y + it.h / 2 - cy;
    const [along, across] = dir === 'up' ? [-dy, dx] : dir === 'down' ? [dy, dx] : dir === 'left' ? [-dx, dy] : [dx, dy];
    if (along <= 1) return; // not in that direction
    const score = along + Math.abs(across) * 2;
    if (score < bestScore) {
      bestScore = score;
      best = i;
    }
  });
  return best;
}

/** Standard-mapping buttons and the stick dead zone. */
const BTN = { a: 0, b: 1, up: 12, down: 13, left: 14, right: 15 };
const STICK = 0.55;
const REPEAT_FIRST = 380; // ms before a held direction repeats
const REPEAT_EVERY = 110;

/** Which commands a pad state asks for right now. */
export function readPad(pad) {
  const b = (i) => !!pad.buttons[i]?.pressed;
  const [ax = 0, ay = 0] = pad.axes;
  return {
    up: b(BTN.up) || ay < -STICK,
    down: b(BTN.down) || ay > STICK,
    left: b(BTN.left) || ax < -STICK,
    right: b(BTN.right) || ax > STICK,
    a: b(BTN.a),
    b: b(BTN.b),
  };
}

/**
 * The shoulder buttons (standard mapping 4 and 5). They are read apart from `readPad` on purpose:
 * a command that went through `move` would be treated by `pickNext` as "right" (any unknown
 * direction is), so LB/RB only ever reach `hooks.onCommand`.
 */
export function readShoulders(pad) {
  const b = (i) => !!pad.buttons[i]?.pressed;
  return { lb: b(4), rb: b(5) };
}

/** Three lines of a question: how far one press of Up or Down scrolls its message. */
const MESSAGE_STEP = 63;
let message = null;

/** ConfirmDialog gives its message here while it is open, and null when it closes. */
export function holdMessage(el) {
  message = el;
}

/**
 * Up and Down scroll the message of the open question while it is longer than its area; true when
 * they did, also at its end, so that the focus stays on the buttons. Keyboard and pad both use it.
 */
export function scrollMessage(cmd) {
  if ((cmd !== 'up' && cmd !== 'down') || !message || message.scrollHeight - message.clientHeight <= 1) return false;
  message.scrollTop += cmd === 'down' ? MESSAGE_STEP : -MESSAGE_STEP;
  return true;
}

const FOCUSABLE = 'button:not([disabled]), [role="button"]:not([aria-disabled="true"]), a[href], input:not([disabled]), [role="switch"]';

/** The dialog that has the pad while it is open: a question lies over every other one, else the last in the page. */
function frontDialog() {
  const open = [...document.querySelectorAll('[aria-modal="true"]')];
  return open.find((d) => d.matches('[role="alertdialog"]')) ?? open.at(-1) ?? null;
}

/** What the pad can reach: only the controls of the open dialog, else those of the page. */
function focusables() {
  const dialog = frontDialog();
  return [...document.querySelectorAll(FOCUSABLE)].filter((el) => {
    if (dialog && !dialog.contains(el)) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && getComputedStyle(el).visibility !== 'hidden' && !el.closest('[inert]')
      && !el.closest('[data-no-pad]'); // a card that goes by itself
  });
}

/**
 * Start listening. Returns a function that stops it. `hooks.onCommand(cmd)` is optional: a screen
 * that moves its own focus (Home) gets every command first ('up' 'down' 'left' 'right' 'a' 'b', and
 * 'lb' 'rb', which nobody else reads) and returns true when it took it; commands it declines go on
 * as before. Without hooks nothing changes. A question that is too long takes Up and Down before them.
 * While a dialog is open the pad reaches only what is in it.
 */
export function startGamepadNav(paused = () => false, hooks = {}) {
  if (typeof window === 'undefined' || !navigator.getGamepads) return () => {};
  let raf = 0;
  const held = {}; // command -> time it was first seen / last repeated
  const was = {};
  const shoulderWas = {};

  const move = (dir) => {
    document.documentElement.dataset.input = 'pad';
    const els = focusables();
    const items = els.map((el) => {
      const r = el.getBoundingClientRect();
      return { x: r.x, y: r.y, w: r.width, h: r.height };
    });
    const cur = els.indexOf(document.activeElement);
    const next = pickNext(items, cur, dir);
    if (next >= 0) {
      els[next].focus({ preventScroll: false });
      els[next].scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
    }
  };

  /** A presses what has the focus, but nothing behind an open dialog. */
  const click = () => {
    const el = document.activeElement;
    if (frontDialog()?.contains(el) ?? true) el?.click?.();
  };

  const press = (cmd, now) => {
    if (scrollMessage(cmd) || hooks.onCommand?.(cmd)) {
      document.documentElement.dataset.input = 'pad';
      held[cmd] = now;
      return;
    }
    if (cmd === 'a') click();
    else if (cmd === 'b') document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    else move(cmd);
    held[cmd] = now;
  };

  const mouse = () => delete document.documentElement.dataset.input;
  window.addEventListener('pointerdown', mouse);
  const tick = (now) => {
    const pad = [...navigator.getGamepads()].find(Boolean);
    if (pad && !paused()) {
      const cmds = readPad(pad);
      for (const cmd of Object.keys(cmds)) {
        if (!cmds[cmd]) {
          was[cmd] = false;
        } else if (!was[cmd]) {
          was[cmd] = true;
          press(cmd, now + REPEAT_FIRST - REPEAT_EVERY);
        } else if (cmd !== 'a' && cmd !== 'b' && now - held[cmd] >= REPEAT_EVERY) {
          press(cmd, now);
        }
      }
      // LB / RB: once per press, no repeat (a jump of ten repeated at 110 ms would cross 90 tiles a second)
      if (hooks.onCommand) {
        for (const [cmd, down] of Object.entries(readShoulders(pad))) {
          if (down && !shoulderWas[cmd]) {
            document.documentElement.dataset.input = 'pad';
            hooks.onCommand(cmd);
          }
          shoulderWas[cmd] = down;
        }
      }
    }
    raf = requestAnimationFrame(tick);
  };
  raf = requestAnimationFrame(tick);
  return () => {
    cancelAnimationFrame(raf);
    window.removeEventListener('pointerdown', mouse);
  };
}
